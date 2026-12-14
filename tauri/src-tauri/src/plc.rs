//! PLC Allen-Bradley ControlLogix por EtherNet/IP (rust-ethernet-ip).

use crate::state::AppState;
use crate::{printer, zpl};
use rust_ethernet_ip::{EipClient, PlcValue, RoutePath};
use serde_json::{json, Map, Value};

pub fn plc_json(v: &PlcValue) -> Value {
    match v {
        PlcValue::Bool(b) => json!(b),
        PlcValue::Sint(n) => json!(n),
        PlcValue::Int(n) => json!(n),
        PlcValue::Dint(n) => json!(n),
        PlcValue::Lint(n) => json!(n),
        PlcValue::Usint(n) => json!(n),
        PlcValue::Uint(n) => json!(n),
        PlcValue::Udint(n) => json!(n),
        PlcValue::Ulint(n) => json!(n),
        PlcValue::Real(n) => json!(n),
        PlcValue::Lreal(n) => json!(n),
        PlcValue::String(s) => json!(s.trim()),
        PlcValue::Udt(u) => Value::String(ascii_from_bytes(&u.data)),
    }
}

pub fn ascii_from_bytes(data: &[u8]) -> String {
    let mut out = String::new();
    for &b in data {
        if b == 0 {
            continue;
        }
        if (1..=255).contains(&b) {
            out.push(b as char);
        }
    }
    out.trim().to_string()
}

fn ascii_from_values(values: &[PlcValue]) -> String {
    let mut out = String::new();
    for v in values {
        let code = match v {
            PlcValue::Sint(n) => *n as i64,
            PlcValue::Int(n) => *n as i64,
            PlcValue::Dint(n) => *n as i64,
            PlcValue::Usint(n) => *n as i64,
            PlcValue::Uint(n) => *n as i64,
            PlcValue::Udint(n) => *n as i64,
            _ => 0,
        };
        if code > 0 && code <= 255 {
            out.push(code as u8 as char);
        }
    }
    out.trim().to_string()
}

async fn ensure_client(state: &AppState) -> Result<(), String> {
    let mut guard = state.plc.lock().await;
    if guard.is_some() {
        return Ok(());
    }
    let (ip, slot) = {
        let db = state.db.lock().unwrap();
        (db.cfg_get("plc_ip", "10.96.32.12"), db.cfg_int("plc_slot", 0))
    };
    let addr = format!("{}:44818", ip.trim());
    let route = RoutePath::new().add_slot(slot.clamp(0, 255) as u8);
    match EipClient::with_route_path(&addr, route).await {
        Ok(client) => {
            *guard = Some(client);
            Ok(())
        }
        Err(e) => Err(format!("No se pudo conectar al PLC {}: {}", ip, e)),
    }
}

pub async fn read_value(state: &AppState, tag: &str) -> Option<PlcValue> {
    if tag.trim().is_empty() {
        return None;
    }
    if ensure_client(state).await.is_err() {
        return None;
    }
    let mut guard = state.plc.lock().await;
    let client = guard.as_mut()?;
    match client.read_tag(tag).await {
        Ok(v) => Some(v),
        Err(_) => {
            *guard = None;
            None
        }
    }
}

async fn read_char_array(state: &AppState, tag: &str) -> Option<String> {
    if let Some(v) = read_value(state, tag).await {
        match &v {
            PlcValue::Udt(u) => return Some(ascii_from_bytes(&u.data)),
            PlcValue::String(s) => return Some(s.trim().to_string()),
            _ => {}
        }
    }
    // Fallback: leer como arreglo básico.
    if ensure_client(state).await.is_ok() {
        let mut guard = state.plc.lock().await;
        if let Some(client) = guard.as_mut() {
            for n in [32u32, 16, 11, 8] {
                if let Ok(vals) = client.read_array_range(tag, 0, n).await {
                    if !vals.is_empty() {
                        return Some(ascii_from_values(&vals));
                    }
                }
            }
        }
    }
    None
}

pub async fn test_connection(state: &AppState) -> Value {
    match ensure_client(state).await {
        Ok(_) => {
            let ip = {
                let db = state.db.lock().unwrap();
                db.cfg_get("plc_ip", "")
            };
            json!({"connected": true, "ip": ip})
        }
        Err(e) => {
            let ip = {
                let db = state.db.lock().unwrap();
                db.cfg_get("plc_ip", "")
            };
            json!({"connected": false, "ip": ip, "error": e})
        }
    }
}

pub fn reset_client(state: &AppState) {
    if let Ok(mut guard) = state.plc.try_lock() {
        *guard = None;
    }
}

/// Lee todos los tags configurados y devuelve:
///  - mapa por id (para la UI), con `value`
///  - mapa de variables de aplicación (`app_variable` -> valor)
pub async fn read_mapped_tags(
    state: &AppState,
    tags: &[Value],
) -> (Map<String, Value>, Map<String, Value>) {
    let mut by_id = Map::new();
    let mut vars = Map::new();
    for tag in tags {
        let id = tag.get("id").and_then(|v| v.as_i64()).unwrap_or(0);
        let tag_name = tag.get("tag_name").and_then(|v| v.as_str()).unwrap_or("");
        let data_type = tag.get("data_type").and_then(|v| v.as_str()).unwrap_or("DINT");
        let app_var = tag.get("app_variable").and_then(|v| v.as_str()).unwrap_or("CUSTOM");

        let value: Value = if data_type.eq_ignore_ascii_case("CHAR_ARRAY") {
            json!(read_char_array(state, tag_name).await.unwrap_or_default())
        } else if let Some(raw) = read_value(state, tag_name).await {
            match data_type.to_uppercase().as_str() {
                "STRING" => json!(plc_json(&raw)
                    .as_str()
                    .map(|s| s.trim().to_string())
                    .unwrap_or_else(|| plc_json(&raw).to_string())),
                "BOOL" => json!(plc_json(&raw).as_bool().unwrap_or(false)),
                _ => plc_json(&raw),
            }
        } else {
            Value::Null
        };

        let entry = json!({
            "id": id,
            "name": tag.get("name").cloned().unwrap_or(Value::Null),
            "tag_name": tag_name,
            "data_type": data_type,
            "app_variable": app_var,
            "is_trigger": tag.get("is_trigger").and_then(|v| v.as_bool()).unwrap_or(false),
            "value": value,
        });
        by_id.insert(id.to_string(), entry);
        if !app_var.is_empty() && app_var != "CUSTOM" {
            vars.insert(app_var.to_string(), value);
        }
    }
    (by_id, vars)
}

pub async fn handle_trigger(state: &AppState, tags: &[Value], trigger_value: Option<String>) {
    let (by_id, vars) = read_mapped_tags(state, tags).await;

    let mut plc_vars = Map::new();
    for (_, entry) in &by_id {
        if let Some(app) = entry.get("app_variable").and_then(|v| v.as_str()) {
            if !app.is_empty() && app != "CUSTOM" {
                plc_vars.insert(app.to_string(), entry.clone());
            }
        }
    }
    let mut ctx = zpl::build_context(Some(&plc_vars), None);
    for (k, v) in &vars {
        ctx.entry(k.clone()).or_insert_with(|| v.clone());
    }
    if let Some(tv) = trigger_value.as_deref() {
        ctx.entry("TRIGGER_VALUE".to_string())
            .or_insert_with(|| json!(tv));
    }

    // Datos de configuración y plantilla (sin mantener el lock durante awaits).
    let (canvas, w_mm, h_mm, dpi, labels, mode, printer_name, ip, port) = {
        let db = state.db.lock().unwrap();
        let templates = db.templates_list();
        let chosen = trigger_value
            .as_deref()
            .and_then(|tv| {
                templates.iter().find(|t| {
                    t.get("name")
                        .and_then(|v| v.as_str())
                        .map(|n| n.contains(&format!("trigger_{}", tv)))
                        .unwrap_or(false)
                })
            })
            .or_else(|| {
                templates
                    .iter()
                    .find(|t| t.get("is_default").and_then(|v| v.as_bool()).unwrap_or(false))
            })
            .or_else(|| templates.first());

        let canvas = chosen
            .and_then(|t| t.get("canvas_data").and_then(|v| v.as_str()))
            .unwrap_or("{}")
            .to_string();
        let w = chosen
            .and_then(|t| t.get("width_mm").and_then(|v| v.as_f64()))
            .unwrap_or_else(|| db.cfg_get("label_width_mm", "100").parse().unwrap_or(100.0));
        let h = chosen
            .and_then(|t| t.get("height_mm").and_then(|v| v.as_f64()))
            .unwrap_or_else(|| db.cfg_get("label_height_mm", "60").parse().unwrap_or(60.0));

        (
            canvas,
            w,
            h,
            db.cfg_int("printer_dpi", 203),
            db.cfg_int("labels_per_trigger", 2).max(1),
            db.cfg_get("printer_mode", "network"),
            db.cfg_get("printer_name", ""),
            db.cfg_get("printer_ip", "10.96.18.108"),
            db.cfg_int("printer_port", 9100).clamp(1, 65535) as u16,
        )
    };

    let serial = vars
        .get("SERIAL")
        .or_else(|| vars.get("Serial_Number"))
        .or_else(|| vars.get("SerialNum"))
        .map(zpl::value_to_text);
    let batch = vars
        .get("BATCH")
        .or_else(|| vars.get("Batch_ID"))
        .or_else(|| vars.get("BatchID"))
        .map(zpl::value_to_text);

    let mut vars_flat = vars.clone();
    if let Some(tv) = trigger_value.as_deref() {
        vars_flat.insert("TRIGGER_VALUE".to_string(), json!(tv));
    }

    for i in 0..labels {
        let payload = zpl::canvas_to_zpl(&canvas, &ctx, w_mm, h_mm, dpi);
        let result = if mode == "usb" {
            printer::send_zpl_usb(&printer_name, &payload)
        } else {
            printer::send_zpl(&ip, port, &payload)
        };
        let ok = result.get("ok").and_then(|v| v.as_bool()).unwrap_or(false);
        let status = if ok {
            "OK".to_string()
        } else {
            format!(
                "ERROR: {}",
                result
                    .get("error")
                    .and_then(|v| v.as_str())
                    .unwrap_or("impresión fallida")
            )
        };

        {
            let db = state.db.lock().unwrap();
            let _ = db.insert_audit(
                serial.as_deref(),
                batch.as_deref(),
                &payload,
                &status,
                Some(&Value::Object(vars_flat.clone())),
            );
        }

        let event = json!({
            "timestamp": chrono::Local::now().format("%Y-%m-%dT%H:%M:%S%.6f").to_string(),
            "serial": serial,
            "batch": batch,
            "status": status,
            "zpl": payload,
            "trigger_value": trigger_value,
            "label_num": i + 1,
            "total_labels": labels,
        });
        if let Ok(mut events) = state.events.lock() {
            events.push(event);
            let len = events.len();
            if len > 50 {
                events.drain(0..len - 50);
            }
        }
    }
}

pub async fn poll_once(state: &AppState) {
    let tags = {
        let db = state.db.lock().unwrap();
        db.tags_list()
    };
    if tags.is_empty() {
        return;
    }
    let trigger_tags: Vec<Value> = tags
        .iter()
        .filter(|t| t.get("is_trigger").and_then(|v| v.as_bool()).unwrap_or(false))
        .cloned()
        .collect();
    if trigger_tags.is_empty() {
        return;
    }

    let (mode, values) = {
        let db = state.db.lock().unwrap();
        (
            db.cfg_get("trigger_mode", "boolean"),
            db.cfg_get("trigger_values", "10")
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>(),
        )
    };

    for tt in &trigger_tags {
        let id = tt.get("id").and_then(|v| v.as_i64()).unwrap_or(0);
        let tag_name = tt.get("tag_name").and_then(|v| v.as_str()).unwrap_or("");
        let Some(raw) = read_value(state, tag_name).await else { continue };
        let value = plc_json(&raw);
        let val_str = match &value {
            Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        let prev = state.last_trigger.lock().unwrap().get(&id).cloned();
        let prev_str = prev.clone().unwrap_or_default();

        let fired = if mode == "value" {
            values.contains(&val_str) && !(prev.is_some() && values.contains(&prev_str))
        } else {
            let truthy = !(val_str == "0" || val_str.is_empty() || val_str.eq_ignore_ascii_case("false"));
            let prev_truthy = !(prev_str == "0" || prev_str.is_empty() || prev_str.eq_ignore_ascii_case("false"));
            truthy && !prev_truthy
        };

        if fired {
            handle_trigger(state, &tags, Some(val_str.clone())).await;
        }
        state.last_trigger.lock().unwrap().insert(id, val_str);
    }
}
