//! Generación de ZPL a partir del canvas del diseñador.
//! Puerto literal de `App/python/label_generator.py`.

use regex::Regex;
use serde_json::{Map, Value};
use std::sync::OnceLock;

fn re_placeholder() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\{([^}]+)\}").unwrap())
}

pub fn dots_per_mm(dpi: i64) -> f64 {
    (dpi as f64 / 25.4).round()
}

fn scale(w_mm: f64, h_mm: f64, dpi: i64) -> (f64, f64, f64) {
    let dpm = dots_per_mm(dpi);
    let canvas_w = 560.0_f64;
    let canvas_h = 340.0_f64;
    (
        (w_mm * dpm) / canvas_w,
        (h_mm * dpm) / canvas_h,
        dpm,
    )
}

fn orient(deg: f64) -> &'static str {
    let d = ((deg % 360.0) + 360.0) % 360.0;
    if d >= 315.0 || d < 45.0 {
        "N"
    } else if (45.0..135.0).contains(&d) {
        "R"
    } else if (135.0..225.0).contains(&d) {
        "I"
    } else {
        "B"
    }
}

pub fn substitute(text: &str, ctx: &Map<String, Value>) -> String {
    re_placeholder()
        .replace_all(text, |caps: &regex::Captures| {
            let key = caps[1].trim();
            if let Some(v) = ctx.get(key) {
                return value_to_text(v);
            }
            if key.contains('.') {
                let mut cur: &Value = &Value::Object(ctx.clone());
                for part in key.split('.') {
                    match cur.get(part) {
                        Some(next) => cur = next,
                        None => return caps[0].to_string(),
                    }
                }
                return value_to_text(cur);
            }
            caps[0].to_string()
        })
        .to_string()
}

pub fn value_to_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        other => other.to_string(),
    }
}

fn num(o: &Map<String, Value>, key: &str, default: f64) -> f64 {
    o.get(key).and_then(|v| v.as_f64()).unwrap_or(default)
}

fn truthy(o: &Map<String, Value>, key: &str) -> bool {
    o.get(key).and_then(|v| v.as_bool()).unwrap_or(false)
}

pub fn build_context(
    plc_vars: Option<&Map<String, Value>>,
    system_vars: Option<&Map<String, Value>>,
) -> Map<String, Value> {
    let mut ctx = Map::new();
    if let Some(sys) = system_vars {
        for (k, v) in sys {
            ctx.insert(k.clone(), v.clone());
        }
    }
    if let Some(plc) = plc_vars {
        ctx.insert("plc".to_string(), Value::Object(plc.clone()));
        for (k, v) in plc {
            let flat = if v.is_object() {
                v.get("value").cloned().unwrap_or_else(|| v.clone())
            } else {
                v.clone()
            };
            ctx.insert(k.clone(), flat);
        }
    }
    let now = chrono::Local::now();
    ctx.entry("FECHA".to_string())
        .or_insert_with(|| Value::String(now.format("%d/%m/%Y").to_string()));
    ctx.entry("HORA".to_string())
        .or_insert_with(|| Value::String(now.format("%H:%M:%S").to_string()));
    ctx.entry("FECHA_HORA".to_string())
        .or_insert_with(|| Value::String(now.format("%d/%m/%Y %H:%M").to_string()));
    ctx
}

pub fn canvas_to_zpl(canvas_data: &str, ctx: &Map<String, Value>, w_mm: f64, h_mm: f64, dpi: i64) -> String {
    let parsed: Value = serde_json::from_str(canvas_data).unwrap_or_else(|_| Value::Object(Map::new()));
    let objs = parsed
        .get("objects")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let label = parsed.get("label").and_then(|v| v.as_object());

    let (w_mm, h_mm) = match label {
        Some(l) => (
            l.get("width_mm").and_then(|v| v.as_f64()).unwrap_or(w_mm),
            l.get("height_mm").and_then(|v| v.as_f64()).unwrap_or(h_mm),
        ),
        None => (w_mm, h_mm),
    };

    let (sx, sy, dpm) = scale(w_mm, h_mm, dpi);
    let mut lines: Vec<String> = Vec::new();
    lines.push("^XA".to_string());
    lines.push(format!("^PW{}", (w_mm * dpm) as i64));
    lines.push(format!("^LL{}", (h_mm * dpm) as i64));

    for obj in objs {
        let Some(o) = obj.as_object() else { continue };
        let kind = o.get("type").and_then(|v| v.as_str()).unwrap_or("");
        let x = (num(o, "x", 0.0) * sx) as i64;
        let y = (num(o, "y", 0.0) * sy) as i64;
        match kind {
            "text" => {
                let content = substitute(o.get("content").and_then(|v| v.as_str()).unwrap_or(""), ctx);
                let mut fs = (num(o, "font_size", 20.0) * sy) as i64;
                if fs < 10 {
                    fs = 10;
                }
                let ori = orient(num(o, "rotation", 0.0));
                lines.push(format!(
                    "^FO{},{}^A0{},{},{}^FD{}^FS",
                    x,
                    y,
                    ori,
                    fs,
                    (fs as f64 * 0.8) as i64,
                    content
                ));
            }
            "rect" => {
                let w = (num(o, "w", 100.0) * sx) as i64;
                let h = (num(o, "h", 50.0) * sy) as i64;
                let th = num(o, "thickness", 2.0) as i64;
                lines.push(format!("^FO{},{}^GB{},{},{}^FS", x, y, w, h, th));
            }
            "line" => {
                let x2 = (num(o, "x2", 0.0) * sx) as i64;
                let y2 = (num(o, "y2", 0.0) * sy) as i64;
                let mut w = (x2 - x).abs();
                let mut h = (y2 - y).abs();
                if w == 0 {
                    w = 1;
                }
                if h == 0 {
                    h = 1;
                }
                let th = num(o, "thickness", 2.0) as i64;
                if h == 1 || w == 1 {
                    lines.push(format!(
                        "^FO{},{}^GB{},{},{}^FS",
                        x.min(x2),
                        y.min(y2),
                        w,
                        h,
                        th
                    ));
                } else {
                    lines.push(format!("^FO{},{}^GB{},{},{}^FS", x, y, w, h, th));
                }
            }
            "barcode" => {
                let data = substitute(o.get("data_source").and_then(|v| v.as_str()).unwrap_or(""), ctx);
                let height = (num(o, "height", 80.0) * sy) as i64;
                let ori = orient(num(o, "rotation", 0.0));
                lines.push(format!(
                    "^FO{},{}^BC{},{},Y,N,N^FD{}^FS",
                    x, y, ori, height, data
                ));
            }
            "qrcode" => {
                let data = substitute(o.get("data_source").and_then(|v| v.as_str()).unwrap_or(""), ctx);
                let mut size = (num(o, "size", 90.0) * sy / 3.0) as i64;
                if size == 0 {
                    size = 3;
                }
                let mag = if size > 10 {
                    (size / 10).clamp(1, 10)
                } else {
                    3
                };
                let ori = orient(num(o, "rotation", 0.0));
                lines.push(format!("^FO{},{}^BQ{},2,{}^FDMA,{}^FS", x, y, ori, mag, data));
            }
            "datamatrix" => {
                let data = substitute(o.get("data_source").and_then(|v| v.as_str()).unwrap_or(""), ctx);
                lines.push(format!("^FO{},{}^BXN,4,200^FD{}^FS", x, y, data));
            }
            _ => {
                let _ = truthy(o, "");
            }
        }
    }
    lines.push("^XZ".to_string());
    lines.join("\n")
}
