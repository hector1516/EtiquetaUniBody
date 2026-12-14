//! Estado compartido de la aplicación.

use crate::db::Db;
use rust_ethernet_ip::EipClient;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;

pub struct AppState {
    pub db: Mutex<Db>,
    pub events: Mutex<Vec<Value>>,
    pub last_trigger: Mutex<HashMap<i64, String>>,
    pub plc: tokio::sync::Mutex<Option<EipClient>>,
    pub monitor_running: AtomicBool,
    pub last_sync: Mutex<Value>,
}

impl AppState {
    pub fn new(db: Db) -> Self {
        Self {
            db: Mutex::new(db),
            events: Mutex::new(Vec::new()),
            last_trigger: Mutex::new(HashMap::new()),
            plc: tokio::sync::Mutex::new(None),
            monitor_running: AtomicBool::new(false),
            last_sync: Mutex::new(json!({
                "ok": null,
                "sent": 0,
                "error": null,
                "at": null,
            })),
        }
    }
}
