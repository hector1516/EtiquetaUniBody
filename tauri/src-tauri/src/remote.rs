//! Auditoría remota en SQL Server (ODBC). Opcional: la app funciona sin ella.

use crate::db::Db;
use odbc_api::handles::DataType;
use odbc_api::{Connection, ConnectionOptions, Cursor, Environment, ResultSetMetadata};
use serde_json::{json, Map, Value};
use std::collections::HashMap;

const DRIVER: &str = "ODBC Driver 17 for SQL Server";
const TABLE: &str = "Espumado_Etiquetas_Emitidas";

pub fn connection_string(cfg: &HashMap<String, String>) -> String {
    let server = cfg.get("sql_server").cloned().unwrap_or_default();
    let database = cfg.get("sql_database").cloned().unwrap_or_default();
    let user = cfg.get("sql_user").cloned().unwrap_or_default();
    let password = cfg.get("sql_password").cloned().unwrap_or_default();
    if user.trim().is_empty() {
        format!(
            "Driver={{{}}};Server={};Database={};Trusted_Connection=yes;TrustServerCertificate=yes;",
            DRIVER, server, database
        )
    } else {
        format!(
            "Driver={{{}}};Server={};Database={};Uid={};Pwd={};TrustServerCertificate=yes;",
            DRIVER, server, database, user, password
        )
    }
}

fn with_connection<T>(
    cfg: &HashMap<String, String>,
    f: impl FnOnce(&mut Connection<'_>) -> Result<T, String>,
) -> Result<T, String> {
    if cfg.get("sql_server").map(|s| s.trim().is_empty()).unwrap_or(true) {
        return Err("Servidor SQL no configurado".to_string());
    }
    let env = Environment::new().map_err(|e| format!("Error ODBC: {}", e))?;
    let options = ConnectionOptions {
        login_timeout_sec: Some(4),
        packet_size: None,
    };
    let mut conn = env
        .connect_with_connection_string(&connection_string(cfg), options)
        .map_err(|e| format!("No se pudo conectar a SQL Server: {}", e))?;
    f(&mut conn)
}

fn query_json(conn: &mut Connection<'_>, sql: &str) -> Result<Vec<Value>, String> {
    let mut cursor = match conn.execute(sql, (), Some(15)).map_err(|e| e.to_string())? {
        Some(c) => c,
        None => return Ok(Vec::new()),
    };
    let cols = cursor.num_result_cols().map_err(|e| e.to_string())?;
    if cols <= 0 {
        return Ok(Vec::new());
    }
    let mut names = Vec::new();
    let mut types = Vec::new();
    for i in 1..=cols as u16 {
        names.push(cursor.col_name(i).map_err(|e| e.to_string())?);
        types.push(cursor.col_data_type(i).map_err(|e| e.to_string())?);
    }
    let mut rows = Vec::new();
    while let Some(mut row) = cursor.next_row().map_err(|e| e.to_string())? {
        let mut obj = Map::new();
        for i in 1..=cols as u16 {
            let mut buf: Vec<u16> = Vec::new();
            let present = row.get_wide_text(i, &mut buf).map_err(|e| e.to_string())?;
            let value = if present {
                let text = String::from_utf16_lossy(&buf);
                match types[(i - 1) as usize] {
                    DataType::Integer | DataType::SmallInt | DataType::BigInt | DataType::TinyInt => {
                        text.trim().parse::<i64>().map(|n| json!(n)).unwrap_or(Value::String(text))
                    }
                    _ => Value::String(text),
                }
            } else {
                Value::Null
            };
            obj.insert(names[(i - 1) as usize].clone(), value);
        }
        rows.push(Value::Object(obj));
    }
    Ok(rows)
}

fn lit(s: &str) -> String {
    format!("N'{}'", s.replace('\'', "''"))
}

pub fn test(cfg: &HashMap<String, String>) -> Value {
    match with_connection(cfg, |conn| {
        let rows = query_json(conn, "SELECT 1 AS ok")?;
        Ok(rows.first().is_some())
    }) {
        Ok(_) => json!({"connected": true}),
        Err(e) => json!({"connected": false, "error": e}),
    }
}

pub fn table_exists(cfg: &HashMap<String, String>) -> Result<bool, String> {
    with_connection(cfg, |conn| {
        let rows = query_json(
            conn,
            &format!(
                "SELECT COUNT(*) AS n FROM INFORMATION_SCHEMA.TABLES WHERE TABLE_NAME = '{}'",
                TABLE
            ),
        )?;
        Ok(rows
            .first()
            .and_then(|r| r.get("n"))
            .and_then(|v| v.as_i64())
            .unwrap_or(0)
            > 0)
    })
}

pub fn ensure_table(cfg: &HashMap<String, String>) -> Result<bool, String> {
    with_connection(cfg, |conn| {
        let sql = format!(
            "IF NOT EXISTS (SELECT * FROM sysobjects WHERE name='{}' AND xtype='U')
             CREATE TABLE {} (
                ID INT IDENTITY(1,1) PRIMARY KEY,
                Timestamp DATETIME NOT NULL DEFAULT GETDATE(),
                SerialNum NVARCHAR(100),
                BatchID NVARCHAR(100),
                ZPL_Payload NVARCHAR(MAX),
                Status NVARCHAR(50),
                Variables_JSON NVARCHAR(MAX)
             )",
            TABLE, TABLE
        );
        conn.execute(&sql, (), Some(30)).map_err(|e| e.to_string())?;
        Ok(true)
    })
}

pub fn status(cfg: &HashMap<String, String>) -> Value {
    match table_exists(cfg) {
        Ok(exists) => json!({"connected": true, "table_exists": exists}),
        Err(e) => json!({"connected": false, "table_exists": false, "error": e}),
    }
}

/// Inserta un registro y devuelve el ID remoto.
pub fn insert(cfg: &HashMap<String, String>, rec: &Value) -> Result<Option<i64>, String> {
    let serial = rec.get("serial").and_then(|v| v.as_str()).unwrap_or("");
    let batch = rec.get("batch").and_then(|v| v.as_str()).unwrap_or("");
    let zpl = rec.get("zpl").and_then(|v| v.as_str()).unwrap_or("");
    let status = rec.get("status").and_then(|v| v.as_str()).unwrap_or("");
    let vars = rec
        .get("variables")
        .and_then(|v| v.as_str())
        .unwrap_or("");

    with_connection(cfg, |conn| {
        let sql = format!(
            "INSERT INTO {} (SerialNum, BatchID, ZPL_Payload, Status, Variables_JSON)
             OUTPUT INSERTED.ID VALUES ({},{},{},{},{})",
            TABLE,
            lit(serial),
            lit(batch),
            lit(zpl),
            lit(status),
            lit(vars),
        );
        let rows = query_json(conn, &sql)?;
        Ok(rows
            .first()
            .and_then(|r| r.get("ID"))
            .and_then(|v| v.as_i64()))
    })
}

/// Sincroniza todos los pendientes de todos los meses.
pub fn sync_all(db: &Db) -> Value {
    let cfg = db.config_all();
    if let Err(e) = test(&cfg).get("connected").and_then(|v| v.as_bool()).map(|b| {
        if b { Ok(()) } else { Err("sin conexión") }
    }).unwrap_or(Err("sin conexión")) {
        let _ = e;
        return json!({"ok": false, "pending": db.pending_count(), "sent": 0});
    }
    match ensure_table(&cfg) {
        Ok(_) => {}
        Err(e) => return json!({"ok": false, "pending": db.pending_count(), "sent": 0, "error": e}),
    }

    let mut sent = 0;
    // Límite defensivo para no bloquear la UI con miles de filas.
    for _ in 0..2000 {
        let Some((month, id, rec)) = db.next_pending() else { break };
        match insert(&cfg, &rec) {
            Ok(remote_id) => {
                let _ = db.mark_synced(&month, id, remote_id);
                sent += 1;
            }
            Err(e) => {
                return json!({"ok": false, "pending": db.pending_count(), "sent": sent, "error": e});
            }
        }
    }
    json!({"ok": true, "pending": db.pending_count(), "sent": sent})
}
