#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod db;
mod plc;
mod printer;
mod remote;
mod state;
mod zpl;

use serde_json::Value;
use state::AppState;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tauri::menu::{MenuBuilder, MenuItemBuilder, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{Emitter, Manager, WindowEvent};

fn app_log(msg: &str) {
    use std::io::Write;
    let dir = db::data_dir();
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("app.log");
    if let Ok(meta) = std::fs::metadata(&path) {
        if meta.len() > db::LOG_MAX_BYTES {
            let old = dir.join("app.log.1");
            let _ = std::fs::remove_file(&old);
            let _ = std::fs::rename(&path, &old);
        }
    }
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = writeln!(
            f,
            "[{}] {}",
            chrono::Local::now().format("%Y-%m-%d %H:%M:%S"),
            msg
        );
    }
}

#[tauri::command]
fn quit_app(app: tauri::AppHandle) {
    app.exit(0);
}

fn main() {
    std::panic::set_hook(Box::new(|info| app_log(&format!("PANIC: {}", info))));
    app_log("=== app start ===");

    let database = match db::Db::open() {
        Ok(d) => d,
        Err(e) => {
            app_log(&format!("DB ERROR: {e}"));
            eprintln!("DB ERROR: {e}");
            std::process::exit(1);
        }
    };
    app_log(&format!("data_dir={:?}", database.dir));

    let state = Arc::new(AppState::new(database));

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.show();
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(state.clone())
        .invoke_handler(tauri::generate_handler![
            quit_app,
            commands::health,
            commands::get_config,
            commands::set_config,
            commands::config_export,
            commands::config_import,
            commands::plc_status,
            commands::plc_test,
            commands::plc_read,
            commands::plc_tags_list,
            commands::plc_tag_save,
            commands::plc_tag_delete,
            commands::plc_simulate_trigger,
            commands::monitor_start,
            commands::monitor_stop,
            commands::trigger_events,
            commands::printer_status,
            commands::printer_list,
            commands::printer_test,
            commands::printer_print,
            commands::templates_list,
            commands::template_save,
            commands::template_delete,
            commands::label_preview,
            commands::label_print,
            commands::audit_list,
            commands::audit_get,
            commands::audit_reprint,
            commands::audit_ensure_table,
            commands::audit_tables_status,
            commands::audit_sync,
            commands::audit_sync_status,
            commands::audit_months,
            commands::logs_tail,
            commands::accent_color,
            commands::data_dir_info,
            commands::data_dir_open,
            commands::data_export,
            commands::data_import,
        ])
        .setup(move |app| {
            let show_item = MenuItemBuilder::with_id("tray_show", "Mostrar EtiquetaUniBody")
                .build(app)
                .unwrap();
            let quit_item = MenuItemBuilder::with_id("tray_quit", "Salir")
                .build(app)
                .unwrap();
            let tray_menu = MenuBuilder::new(app)
                .items(&[
                    &show_item,
                    &PredefinedMenuItem::separator(app).unwrap(),
                    &quit_item,
                ])
                .build()
                .unwrap();

            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&tray_menu)
                .show_menu_on_left_click(true)
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "tray_show" => {
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.unminimize();
                            let _ = w.set_focus();
                        }
                    }
                    "tray_quit" => {
                        let _ = app.emit("tray:quit-request", ());
                    }
                    _ => {}
                })
                .build(app)
                .unwrap();

            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.unminimize();
                let _ = window.set_focus();
            }

            // Monitor de trigger del PLC: siempre activo al iniciar.
            state.monitor_running.store(true, Ordering::SeqCst);
            let monitor_state = state.clone();
            tauri::async_runtime::spawn(async move {
                while monitor_state.monitor_running.load(Ordering::SeqCst) {
                    plc::poll_once(&monitor_state).await;
                    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                }
            });

            // Sincronización remota en segundo plano (solo si hay pendientes).
            let sync_state = state.clone();
            tauri::async_runtime::spawn(async move {
                loop {
                    tokio::time::sleep(std::time::Duration::from_secs(15)).await;
                    let pending = {
                        let db = sync_state.db.lock().unwrap();
                        db.pending_count()
                    };
                    if pending == 0 {
                        continue;
                    }
                    let st = sync_state.clone();
                    let result = tauri::async_runtime::spawn_blocking(move || {
                        let db = st.db.lock().unwrap();
                        remote::sync_all(&db)
                    })
                    .await;
                    if let Ok(v) = result {
                        *sync_state.last_sync.lock().unwrap() = serde_json::json!({
                            "ok": v.get("ok").cloned().unwrap_or(Value::Bool(false)),
                            "sent": v.get("sent").cloned().unwrap_or(serde_json::json!(0)),
                            "error": v.get("error").cloned().unwrap_or(Value::Null),
                            "at": chrono::Local::now().to_rfc3339(),
                        });
                    }
                }
            });

            app_log("app ready");
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main" {
                match event {
                    WindowEvent::CloseRequested { api, .. } => {
                        api.prevent_close();
                        let _ = window.hide();
                    }
                    WindowEvent::Destroyed => {
                        app_log("window destroyed");
                    }
                    _ => {}
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("error building EtiquetaUniBody");

    app.run(|_app_handle, event| match event {
        tauri::RunEvent::ExitRequested { .. } | tauri::RunEvent::Exit => {
            app_log("app exit");
        }
        _ => {}
    });
}

#[allow(dead_code)]
fn _unused(_v: Value) {}
