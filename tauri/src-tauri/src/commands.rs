//! Comandos IPC. Sustituyen a los endpoints HTTP del backend Python.

use crate::state::AppState;
use crate::{db, plc, printer, remote, zpl};
use serde_json::{json, Map, Value};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tauri::State;

fn val(p: &Option<Value>) -> Value {
    p.clone().unwrap_or(Value::Null)
}

fn sget(p: &Value, key: &str) -> String {
    p.get(key).and_then(|v| v.as_str()).unwrap_or("").to_string()
}

fn parse_canvas(v: Option<&Value>) -> String {
    match v {
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
        None => "{}".to_string(),
    }
}

// ---------------- salud / configuración ----------------

#[tauri::command]
pub fn health(_state: State<'_, Arc<AppState>>, _params: Option<Value>) -> Result<Value, String> {
    Ok(json!({"status": "ok"}))
}

#[tauri::command]
pub fn get_config(state: State<'_, Arc<AppState>>, _params: Option<Value>) -> Result<Value, String> {
    let db = state.db.lock().unwrap();
    Ok(db::config_value(&db))
}

#[tauri::command]
pub fn set_config(state: State<'_, Arc<AppState>>, params: Option<Value>) -> Result<Value, String> {
    let p = val(&params);
    let values = p.get("values").and_then(|v| v.as_object()).cloned().unwrap_or_default();
    {
        let db = state.db.lock().unwrap();
        for (k, v) in &values {
            let text = match v {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            db.cfg_set(k, &text)?;
        }
    }
    if values.contains_key("plc_ip") || values.contains_key("plc_slot") {
        plc::reset_client(&state);
    }
    Ok(json!({"ok": true}))
}

#[tauri::command]
pub fn config_export(state: State<'_, Arc<AppState>>, _params: Option<Value>) -> Result<Value, String> {
    let db = state.db.lock().unwrap();
    let mut map = Map::new();
    for (k, v) in db.config_all() {
        map.insert(k, Value::String(v));
    }
    Ok(json!({
        "config": Value::Object(map),
        "plc_tags": db.tags_list(),
        "templates": db.templates_list(),
        "exported_at": chrono::Local::now().to_rfc3339(),
    }))
}

#[tauri::command]
pub fn config_import(state: State<'_, Arc<AppState>>, params: Option<Value>) -> Result<Value, String> {
    let p = val(&params);
    let body = p.get("body").cloned().unwrap_or(p.clone());
    let db = state.db.lock().unwrap();
    if let Some(cfg) = body.get("config").and_then(|v| v.as_object()) {
        for (k, v) in cfg {
            let text = match v {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            db.cfg_set(k, &text)?;
        }
    }
    if let Some(tags) = body.get("plc_tags").and_then(|v| v.as_array()) {
        db.core.execute("DELETE FROM plc_tags", []).map_err(|e| e.to_string())?;
        for t in tags {
            let _ = db.tag_save(t);
        }
    }
    if let Some(templates) = body.get("templates").and_then(|v| v.as_array()) {
        db.core
            .execute("DELETE FROM label_templates", [])
            .map_err(|e| e.to_string())?;
        for t in templates {
            let _ = db.template_save(t);
        }
    }
    drop(db);
    plc::reset_client(&state);
    Ok(json!({"ok": true}))
}

// ---------------- PLC ----------------

#[tauri::command]
pub async fn plc_status(state: State<'_, Arc<AppState>>, _params: Option<Value>) -> Result<Value, String> {
    Ok(plc::test_connection(&state).await)
}

#[tauri::command]
pub async fn plc_test(state: State<'_, Arc<AppState>>, _params: Option<Value>) -> Result<Value, String> {
    Ok(plc::test_connection(&state).await)
}

#[tauri::command]
pub async fn plc_read(state: State<'_, Arc<AppState>>, _params: Option<Value>) -> Result<Value, String> {
    let tags = {
        let db = state.db.lock().unwrap();
        db.tags_list()
    };
    let (by_id, vars) = plc::read_mapped_tags(&state, &tags).await;
    let mut out = by_id;
    out.insert("_vars".to_string(), Value::Object(vars));
    Ok(Value::Object(out))
}

#[tauri::command]
pub fn plc_tags_list(state: State<'_, Arc<AppState>>, _params: Option<Value>) -> Result<Value, String> {
    let db = state.db.lock().unwrap();
    Ok(Value::Array(db.tags_list()))
}

#[tauri::command]
pub fn plc_tag_save(state: State<'_, Arc<AppState>>, params: Option<Value>) -> Result<Value, String> {
    let p = val(&params);
    let tag = p.get("tag").cloned().unwrap_or(p.clone());
    let db = state.db.lock().unwrap();
    let id = db.tag_save(&tag)?;
    Ok(json!({"id": id}))
}

#[tauri::command]
pub fn plc_tag_delete(state: State<'_, Arc<AppState>>, params: Option<Value>) -> Result<Value, String> {
    let id = val(&params).get("id").and_then(|v| v.as_i64()).unwrap_or(0);
    let db = state.db.lock().unwrap();
    db.tag_delete(id)?;
    Ok(json!({"ok": true}))
}

#[tauri::command]
pub async fn plc_simulate_trigger(
    state: State<'_, Arc<AppState>>,
    params: Option<Value>,
) -> Result<Value, String> {
    let value = {
        let v = sget(&val(&params), "value");
        if v.is_empty() { "10".to_string() } else { v }
    };
    let tags = {
        let db = state.db.lock().unwrap();
        db.tags_list()
    };
    plc::handle_trigger(&state, &tags, Some(value.clone())).await;
    Ok(json!({"ok": true, "message": format!("Disparo simulado con valor {}", value)}))
}

#[tauri::command]
pub async fn monitor_start(state: State<'_, Arc<AppState>>, _params: Option<Value>) -> Result<Value, String> {
    if state.monitor_running.swap(true, Ordering::SeqCst) {
        return Ok(json!({"running": true}));
    }
    let st = state.inner().clone();
    tauri::async_runtime::spawn(async move {
        while st.monitor_running.load(Ordering::SeqCst) {
            plc::poll_once(&st).await;
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        }
    });
    Ok(json!({"running": true}))
}

#[tauri::command]
pub fn monitor_stop(state: State<'_, Arc<AppState>>, _params: Option<Value>) -> Result<Value, String> {
    state.monitor_running.store(false, Ordering::SeqCst);
    Ok(json!({"running": false}))
}

#[tauri::command]
pub fn trigger_events(state: State<'_, Arc<AppState>>, _params: Option<Value>) -> Result<Value, String> {
    let mut events = state.events.lock().unwrap();
    let out: Vec<Value> = events.drain(..).collect();
    Ok(Value::Array(out))
}

// ---------------- impresora ----------------

#[tauri::command]
pub fn printer_status(state: State<'_, Arc<AppState>>, _params: Option<Value>) -> Result<Value, String> {
    let db = state.db.lock().unwrap();
    Ok(json!({
        "mode": db.cfg_get("printer_mode", "network"),
        "name": db.cfg_get("printer_name", ""),
        "ip": db.cfg_get("printer_ip", ""),
        "port": db.cfg_get("printer_port", "9100"),
        "dpi": db.cfg_get("printer_dpi", "203"),
    }))
}

#[tauri::command]
pub fn printer_list(_state: State<'_, Arc<AppState>>, _params: Option<Value>) -> Result<Value, String> {
    Ok(printer::list_printers())
}

#[tauri::command]
pub fn printer_test(state: State<'_, Arc<AppState>>, _params: Option<Value>) -> Result<Value, String> {
    let (mode, name, ip, port) = {
        let db = state.db.lock().unwrap();
        (
            db.cfg_get("printer_mode", "network"),
            db.cfg_get("printer_name", ""),
            db.cfg_get("printer_ip", "10.96.18.108"),
            db.cfg_int("printer_port", 9100).clamp(1, 65535) as u16,
        )
    };
    if mode == "usb" {
        Ok(printer::send_zpl_usb(&name, printer::TEST_ZPL))
    } else {
        Ok(printer::send_zpl(&ip, port, printer::TEST_ZPL))
    }
}

#[tauri::command]
pub fn printer_print(state: State<'_, Arc<AppState>>, params: Option<Value>) -> Result<Value, String> {
    let zpl_text = sget(&val(&params), "zpl");
    let (mode, name, ip, port) = {
        let db = state.db.lock().unwrap();
        (
            db.cfg_get("printer_mode", "network"),
            db.cfg_get("printer_name", ""),
            db.cfg_get("printer_ip", "10.96.18.108"),
            db.cfg_int("printer_port", 9100).clamp(1, 65535) as u16,
        )
    };
    Ok(if mode == "usb" {
        printer::send_zpl_usb(&name, &zpl_text)
    } else {
        printer::send_zpl(&ip, port, &zpl_text)
    })
}

// ---------------- plantillas y etiquetas ----------------

#[tauri::command]
pub fn templates_list(state: State<'_, Arc<AppState>>, _params: Option<Value>) -> Result<Value, String> {
    let db = state.db.lock().unwrap();
    Ok(Value::Array(db.templates_list()))
}

#[tauri::command]
pub fn template_save(state: State<'_, Arc<AppState>>, params: Option<Value>) -> Result<Value, String> {
    let p = val(&params);
    let template = p.get("template").cloned().unwrap_or(p.clone());
    let db = state.db.lock().unwrap();
    let id = db.template_save(&template)?;
    Ok(json!({"id": id}))
}

#[tauri::command]
pub fn template_delete(state: State<'_, Arc<AppState>>, params: Option<Value>) -> Result<Value, String> {
    let id = val(&params).get("id").and_then(|v| v.as_i64()).unwrap_or(0);
    let db = state.db.lock().unwrap();
    db.template_delete(id)?;
    Ok(json!({"ok": true}))
}

#[tauri::command]
pub fn label_preview(state: State<'_, Arc<AppState>>, params: Option<Value>) -> Result<Value, String> {
    let p = val(&params);
    let canvas = parse_canvas(p.get("canvas_data"));
    let context = p.get("context").and_then(|v| v.as_object()).cloned();
    let w = p.get("width_mm").and_then(|v| v.as_f64()).unwrap_or(100.0);
    let h = p.get("height_mm").and_then(|v| v.as_f64()).unwrap_or(60.0);
    let dpi = {
        let db = state.db.lock().unwrap();
        db.cfg_int("printer_dpi", 203)
    };
    let ctx = zpl::build_context(None, context.as_ref());
    Ok(json!({"zpl": zpl::canvas_to_zpl(&canvas, &ctx, w, h, dpi)}))
}

#[tauri::command]
pub fn label_print(state: State<'_, Arc<AppState>>, params: Option<Value>) -> Result<Value, String> {
    let p = val(&params);
    let mut canvas = parse_canvas(p.get("canvas_data"));
    let mut w = p.get("width_mm").and_then(|v| v.as_f64()).unwrap_or(100.0);
    let mut h = p.get("height_mm").and_then(|v| v.as_f64()).unwrap_or(60.0);
    let context = p.get("context").and_then(|v| v.as_object()).cloned();
    let template_id = p.get("template_id").and_then(|v| v.as_i64());

    let (mode, name, ip, port, dpi) = {
        let db = state.db.lock().unwrap();
        if let Some(id) = template_id {
            if let Some(t) = db.template_get(id) {
                canvas = t.get("canvas_data").and_then(|v| v.as_str()).unwrap_or("{}").to_string();
                w = t.get("width_mm").and_then(|v| v.as_f64()).unwrap_or(w);
                h = t.get("height_mm").and_then(|v| v.as_f64()).unwrap_or(h);
            }
        }
        (
            db.cfg_get("printer_mode", "network"),
            db.cfg_get("printer_name", ""),
            db.cfg_get("printer_ip", "10.96.18.108"),
            db.cfg_int("printer_port", 9100).clamp(1, 65535) as u16,
            db.cfg_int("printer_dpi", 203),
        )
    };

    let ctx = zpl::build_context(None, context.as_ref());
    let payload = zpl::canvas_to_zpl(&canvas, &ctx, w, h, dpi);
    let result = if mode == "usb" {
        printer::send_zpl_usb(&name, &payload)
    } else {
        printer::send_zpl(&ip, port, &payload)
    };
    let mut out = Map::new();
    out.insert("zpl".to_string(), Value::String(payload));
    if let Value::Object(map) = result {
        for (k, v) in map {
            out.insert(k, v);
        }
    }
    Ok(Value::Object(out))
}

// ---------------- auditoría ----------------

#[tauri::command]
pub fn audit_list(state: State<'_, Arc<AppState>>, params: Option<Value>) -> Result<Value, String> {
    let p = val(&params);
    let limit = p.get("limit").and_then(|v| v.as_i64()).unwrap_or(100);
    let month = sget(&p, "month");
    let db = state.db.lock().unwrap();
    Ok(Value::Array(db.audit_list(limit, &month)))
}

#[tauri::command]
pub fn audit_get(state: State<'_, Arc<AppState>>, params: Option<Value>) -> Result<Value, String> {
    let p = val(&params);
    let id = p.get("id").and_then(|v| v.as_i64()).unwrap_or(0);
    let month = sget(&p, "month");
    let db = state.db.lock().unwrap();
    db.audit_get(id, &month).ok_or_else(|| "registro no encontrado".to_string())
}

#[tauri::command]
pub fn audit_reprint(state: State<'_, Arc<AppState>>, params: Option<Value>) -> Result<Value, String> {
    let p = val(&params);
    let id = p.get("id").and_then(|v| v.as_i64()).unwrap_or(0);
    let month = sget(&p, "month");
    let (payload, mode, name, ip, port) = {
        let db = state.db.lock().unwrap();
        let rec = db
            .audit_get(id, &month)
            .ok_or_else(|| "registro no encontrado".to_string())?;
        let payload = rec.get("zpl").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if payload.is_empty() {
            return Err("sin ZPL".to_string());
        }
        (
            payload,
            db.cfg_get("printer_mode", "network"),
            db.cfg_get("printer_name", ""),
            db.cfg_get("printer_ip", "10.96.18.108"),
            db.cfg_int("printer_port", 9100).clamp(1, 65535) as u16,
        )
    };
    let result = if mode == "usb" {
        printer::send_zpl_usb(&name, &payload)
    } else {
        printer::send_zpl(&ip, port, &payload)
    };
    let mut out = Map::new();
    out.insert("zpl".to_string(), Value::String(payload));
    if let Value::Object(map) = result {
        for (k, v) in map {
            out.insert(k, v);
        }
    }
    Ok(Value::Object(out))
}

#[tauri::command]
pub fn audit_ensure_table(state: State<'_, Arc<AppState>>, _params: Option<Value>) -> Result<Value, String> {
    let cfg = {
        let db = state.db.lock().unwrap();
        db.config_all()
    };
    let exists = remote::table_exists(&cfg).unwrap_or(false);
    if !exists {
        let _ = remote::ensure_table(&cfg);
    }
    let exists = remote::table_exists(&cfg).unwrap_or(false);
    Ok(json!({"ok": true, "exists": exists}))
}

#[tauri::command]
pub fn audit_tables_status(state: State<'_, Arc<AppState>>, _params: Option<Value>) -> Result<Value, String> {
    let cfg = {
        let db = state.db.lock().unwrap();
        db.config_all()
    };
    Ok(remote::status(&cfg))
}

#[tauri::command]
pub async fn audit_sync(state: State<'_, Arc<AppState>>, _params: Option<Value>) -> Result<Value, String> {
    let st = state.inner().clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        let db = st.db.lock().unwrap();
        remote::sync_all(&db)
    })
    .await
    .map_err(|e| e.to_string())?;
    *state.last_sync.lock().unwrap() = json!({
        "ok": result.get("ok").cloned().unwrap_or(Value::Bool(false)),
        "sent": result.get("sent").cloned().unwrap_or(json!(0)),
        "error": result.get("error").cloned().unwrap_or(Value::Null),
        "at": chrono::Local::now().to_rfc3339(),
    });
    Ok(result)
}

/// Estado de sincronización para la UI: pendientes reales + último intento.
#[tauri::command]
pub fn audit_sync_status(state: State<'_, Arc<AppState>>, _params: Option<Value>) -> Result<Value, String> {
    let pending = {
        let db = state.db.lock().unwrap();
        db.pending_count()
    };
    let last = state.last_sync.lock().unwrap().clone();
    let configured = {
        let db = state.db.lock().unwrap();
        !db.cfg_get("sql_server", "").trim().is_empty()
    };
    Ok(json!({
        "pending": pending,
        "configured": configured,
        "last": last,
    }))
}

#[tauri::command]
pub fn audit_months(state: State<'_, Arc<AppState>>, _params: Option<Value>) -> Result<Value, String> {
    let db = state.db.lock().unwrap();
    Ok(json!({"months": db.list_months(), "current": db::current_month()}))
}

// ---------------- sistema / datos ----------------

#[tauri::command]
pub fn logs_tail(state: State<'_, Arc<AppState>>, params: Option<Value>) -> Result<Value, String> {
    let tail = val(&params)
        .get("tail")
        .and_then(|v| v.as_i64())
        .unwrap_or(20)
        .clamp(1, 100) as usize;
    let dir = {
        let db = state.db.lock().unwrap();
        db.dir.clone()
    };
    let path = dir.join("app.log");
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let lines: Vec<String> = text
        .lines()
        .rev()
        .take(tail)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .map(|s| s.to_string())
        .filter(|s| !s.trim().is_empty())
        .collect();
    Ok(json!({"lines": lines}))
}

#[tauri::command]
pub fn accent_color(_state: State<'_, Arc<AppState>>, _params: Option<Value>) -> Result<Value, String> {
    #[cfg(target_os = "windows")]
    {
        use winreg::enums::HKEY_CURRENT_USER;
        use winreg::RegKey;
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok(key) = hkcu.open_subkey("Software\\Microsoft\\Windows\\DWM") {
            if let Ok(value) = key.get_value::<u32, _>("AccentColor") {
                let r = value & 0xFF;
                let g = (value >> 8) & 0xFF;
                let b = (value >> 16) & 0xFF;
                return Ok(json!({
                    "hex": format!("#{:02x}{:02x}{:02x}", r, g, b),
                    "r": r, "g": g, "b": b,
                }));
            }
        }
    }
    Ok(json!({"hex": "#10b981", "r": 16, "g": 185, "b": 129}))
}

#[tauri::command]
pub fn data_dir_info(state: State<'_, Arc<AppState>>, _params: Option<Value>) -> Result<Value, String> {
    let db = state.db.lock().unwrap();
    let dir = db.dir.clone();
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()));
    let portable = exe_dir
        .map(|d| d.join("data").is_dir() && data_dir_from(&d))
        .unwrap_or(false);
    Ok(json!({
        "path": dir.to_string_lossy(),
        "portable": portable,
        "months": db.list_months(),
        "pending": db.pending_count(),
    }))
}

fn data_dir_from(exe_dir: &std::path::Path) -> bool {
    exe_dir.join("data").is_dir()
}

#[tauri::command]
pub fn data_dir_open(state: State<'_, Arc<AppState>>, _params: Option<Value>) -> Result<Value, String> {
    let dir = {
        let db = state.db.lock().unwrap();
        db.dir.clone()
    };
    let _ = std::process::Command::new("explorer").arg(&dir).spawn();
    Ok(json!({"ok": true, "path": dir.to_string_lossy()}))
}

#[tauri::command]
pub fn data_export(state: State<'_, Arc<AppState>>, params: Option<Value>) -> Result<Value, String> {
    let p = val(&params);
    let path = sget(&p, "path");
    if path.trim().is_empty() {
        return Err("Ruta de destino vacía".to_string());
    }
    let from = sget(&p, "from");
    let to = sget(&p, "to");
    let from = if from.trim().is_empty() { None } else { Some(from) };
    let to = if to.trim().is_empty() { None } else { Some(to) };
    let db = state.db.lock().unwrap();
    db.export_bundle(std::path::Path::new(&path), from.as_deref(), to.as_deref())
}

#[tauri::command]
pub fn data_import(state: State<'_, Arc<AppState>>, params: Option<Value>) -> Result<Value, String> {
    let path = sget(&val(&params), "path");
    if path.trim().is_empty() {
        return Err("Ruta de origen vacía".to_string());
    }
    let mut db = state.db.lock().unwrap();
    db.import_bundle(std::path::Path::new(&path))
}
