//! Persistencia local: núcleo + un archivo SQLite por mes de auditoría.
//!
//! Distribución en disco (por defecto `%APPDATA%\EtiquetaUniBody`):
//!   etiqueta_unibody.db      -> configuración, tags y plantillas
//!   audit\YYYY-MM.db         -> auditoría del mes
//!   backups\                 -> copias y ZIP previos a importar
//!   app.log
//!
//! La carpeta de datos sobrevive a reinstalar/actualizar y se puede copiar a
//! otra PC. Si existe `data\` junto al ejecutable, se usa esa (modo portable).

use rusqlite::{params, Connection, OpenFlags, OptionalExtension};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

pub const CORE_SCHEMA_VERSION: i64 = 1;
pub const AUDIT_SCHEMA_VERSION: i64 = 1;

/// Respaldos que se conservan en `backups\` (los más recientes).
pub const MAX_BACKUPS: usize = 10;
/// Tamaño máximo de `app.log` antes de rotar.
pub const LOG_MAX_BYTES: u64 = 5 * 1024 * 1024;

// ---------------- rutas ----------------

pub fn data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("ETIQUETA_DATA_DIR") {
        if !dir.trim().is_empty() {
            return PathBuf::from(dir);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(base) = exe.parent() {
            let portable = base.join("data");
            if portable.is_dir() {
                return portable;
            }
        }
    }
    let appdata = std::env::var("APPDATA")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());
    PathBuf::from(appdata).join("EtiquetaUniBody")
}

pub fn core_path(dir: &Path) -> PathBuf {
    dir.join("etiqueta_unibody.db")
}

pub fn audit_dir(dir: &Path) -> PathBuf {
    dir.join("audit")
}

pub fn backups_dir(dir: &Path) -> PathBuf {
    dir.join("backups")
}

pub fn month_path(dir: &Path, month: &str) -> PathBuf {
    audit_dir(dir).join(format!("{}.db", month))
}

pub fn now_str() -> String {
    chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.6f").to_string()
}

pub fn current_month() -> String {
    chrono::Local::now().format("%Y-%m").to_string()
}

pub fn month_of(timestamp: &str) -> String {
    let t = timestamp.trim();
    if t.len() >= 7 {
        let m = &t[..7];
        let ok = m.as_bytes()[4] == b'-'
            && m[..4].chars().all(|c| c.is_ascii_digit())
            && m[5..7].chars().all(|c| c.is_ascii_digit());
        if ok {
            return m.to_string();
        }
    }
    current_month()
}

// ---------------- base de datos ----------------

pub struct Db {
    pub dir: PathBuf,
    pub core: Connection,
}

impl Db {
    pub fn open() -> Result<Self, String> {
        let dir = data_dir();
        fs::create_dir_all(&dir).map_err(|e| format!("No se pudo crear '{}': {}", dir.display(), e))?;
        fs::create_dir_all(audit_dir(&dir)).map_err(|e| e.to_string())?;
        fs::create_dir_all(backups_dir(&dir)).map_err(|e| e.to_string())?;

        let core = Connection::open(core_path(&dir)).map_err(|e| format!("No se pudo abrir la BD: {}", e))?;
        core.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL; PRAGMA busy_timeout=5000;")
            .map_err(|e| e.to_string())?;
        core.execute_batch(CORE_SCHEMA).map_err(|e| e.to_string())?;

        let mut db = Db { dir, core };
        db.seed()?;
        db.migrate_audit_from_core()?;
        db.ensure_month(&current_month())?;
        db.maintenance();
        Ok(db)
    }

    /// Limpieza al arrancar: backups viejos, restos de export/import y logs.
    fn maintenance(&self) {
        // Conservar solo los respaldos más recientes.
        if let Ok(entries) = fs::read_dir(backups_dir(&self.dir)) {
            let mut files: Vec<(std::time::SystemTime, PathBuf)> = entries
                .flatten()
                .filter(|e| e.path().is_file())
                .filter_map(|e| {
                    e.metadata()
                        .ok()
                        .and_then(|m| m.modified().ok())
                        .map(|t| (t, e.path()))
                })
                .collect();
            files.sort_by(|a, b| b.0.cmp(&a.0));
            for (_, path) in files.into_iter().skip(MAX_BACKUPS) {
                let _ = fs::remove_file(path);
            }
        }

        // Restos de exportaciones/importaciones interrumpidas.
        if let Ok(entries) = fs::read_dir(self.dir.join("tmp")) {
            for entry in entries.flatten() {
                let stale = entry
                    .metadata()
                    .ok()
                    .and_then(|m| m.modified().ok())
                    .and_then(|t| t.elapsed().ok())
                    .map(|d| d.as_secs() > 86_400)
                    .unwrap_or(false);
                if stale {
                    let _ = fs::remove_dir_all(entry.path());
                }
            }
        }
    }

    fn seed(&mut self) -> Result<(), String> {
        let tx = self.core.transaction().map_err(|e| e.to_string())?;

        // Migraciones suaves del sistema anterior (paridad con database.py).
        let _ = tx.execute(
            "UPDATE configurations SET config_value='10' WHERE config_key='trigger_values' AND REPLACE(config_value,' ','')='10,20'",
            [],
        );
        for (key, old, new) in [
            ("plc_ip", "192.168.1.10", "10.96.32.12"),
            ("plc_slot", "1", "0"),
            ("sql_server", "192.168.1.200", "10.96.16.114"),
            ("sql_database", "Insight", "hussmann_Insight"),
            ("sql_user", "", "HInsightUser"),
            ("sql_password", "", "PatcONS3St3Nts1d"),
            ("printer_ip", "192.168.1.50", "10.96.18.108"),
            ("trigger_tag", "Espumado_TriggerPrint", "Line_data_pos_15[0].Data.Cycle_time"),
        ] {
            let _ = tx.execute(
                "UPDATE configurations SET config_value=?1 WHERE config_key=?2 AND config_value=?3",
                params![new, key, old],
            );
        }

        for (key, value) in DEFAULT_CONFIGS {
            tx.execute(
                "INSERT OR IGNORE INTO configurations (config_key, config_value) VALUES (?1, ?2)",
                params![key, value],
            )
            .map_err(|e| e.to_string())?;
        }

        let count: i64 = tx
            .query_row("SELECT COUNT(*) FROM plc_tags", [], |r| r.get(0))
            .unwrap_or(0);
        if count == 0 {
            for (name, tag, dtype, app_var, trigger) in DEFAULT_PLC_TAGS {
                tx.execute(
                    "INSERT INTO plc_tags (name, tag_name, data_type, app_variable, is_trigger) VALUES (?1,?2,?3,?4,?5)",
                    params![name, tag, dtype, app_var, if *trigger { 1 } else { 0 }],
                )
                .map_err(|e| e.to_string())?;
            }
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Reparte la tabla `local_audit` antigua (creada por SQLAlchemy en el
    /// núcleo) a los archivos mensuales. Idempotente: vacía la tabla al final.
    fn migrate_audit_from_core(&mut self) -> Result<(), String> {
        let exists: Option<String> = self
            .core
            .query_row(
                "SELECT name FROM sqlite_master WHERE type='table' AND name='local_audit'",
                [],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        if exists.is_none() {
            return Ok(());
        }

        // Columnas disponibles (esquemas antiguos pueden no tener variables_json).
        let mut cols: Vec<String> = Vec::new();
        {
            let mut stmt = self.core.prepare("PRAGMA table_info(local_audit)").map_err(|e| e.to_string())?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(1)).map_err(|e| e.to_string())?;
            for r in rows {
                cols.push(r.map_err(|e| e.to_string())?);
            }
        }
        let has_vars = cols.iter().any(|c| c == "variables_json");
        let has_synced = cols.iter().any(|c| c == "synced");
        let has_remote = cols.iter().any(|c| c == "remote_id");

        let sql = format!(
            "SELECT id, timestamp, serial_num, batch_id, zpl_payload, status, {} , {}, {} FROM local_audit ORDER BY id",
            if has_vars { "variables_json" } else { "NULL" },
            if has_synced { "synced" } else { "0" },
            if has_remote { "remote_id" } else { "NULL" },
        );

        let mut rows_data: Vec<(i64, String, Option<String>, Option<String>, Option<String>, Option<String>, Option<String>, i64, Option<i64>)> = Vec::new();
        {
            let mut stmt = self.core.prepare(&sql).map_err(|e| e.to_string())?;
            let rows = stmt
                .query_map([], |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, Option<String>>(1)?.unwrap_or_default(),
                        r.get::<_, Option<String>>(2)?,
                        r.get::<_, Option<String>>(3)?,
                        r.get::<_, Option<String>>(4)?,
                        r.get::<_, Option<String>>(5)?,
                        r.get::<_, Option<String>>(6)?,
                        r.get::<_, i64>(7).unwrap_or(0),
                        r.get::<_, Option<i64>>(8)?,
                    ))
                })
                .map_err(|e| e.to_string())?;
            for row in rows {
                rows_data.push(row.map_err(|e| e.to_string())?);
            }
        }

        if !rows_data.is_empty() {
            // Copia de seguridad antes de tocar nada (por si la migración se corta).
            let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
            let backup = backups_dir(&self.dir).join(format!("pre-migracion-{}.db", stamp));
            let _ = self.core.execute(
                &format!("VACUUM INTO '{}'", sql_str(&backup.to_string_lossy())),
                [],
            );

            for chunk in rows_data.chunks(500) {
                let month = month_of(&chunk[0].1);
                let conn = self.open_month(&month)?;
                let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
                for (_, ts, serial, batch, zpl, status, vars, synced, remote) in chunk {
                    let exists: i64 = tx
                        .query_row(
                            "SELECT COUNT(*) FROM local_audit WHERE timestamp IS ?1 AND serial_num IS ?2 AND status IS ?3",
                            params![ts, serial, status],
                            |r| r.get(0),
                        )
                        .unwrap_or(0);
                    if exists > 0 {
                        continue;
                    }
                    tx.execute(
                        "INSERT INTO local_audit (timestamp, serial_num, batch_id, zpl_payload, status, variables_json, synced, remote_id)
                         VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
                        params![ts, serial, batch, zpl, status, vars, synced, remote],
                    )
                    .map_err(|e| e.to_string())?;
                }
                tx.commit().map_err(|e| e.to_string())?;
            }
        }

        self.core
            .execute_batch("DROP TABLE local_audit")
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn open_month(&self, month: &str) -> Result<Connection, String> {
        let path = month_path(&self.dir, month);
        let conn = Connection::open(&path).map_err(|e| format!("No se pudo abrir {}: {}", path.display(), e))?;
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL; PRAGMA busy_timeout=5000;")
            .map_err(|e| e.to_string())?;
        conn.execute_batch(AUDIT_SCHEMA).map_err(|e| e.to_string())?;
        let _ = conn.pragma_update(None, "user_version", AUDIT_SCHEMA_VERSION);
        Ok(conn)
    }

    pub fn ensure_month(&self, month: &str) -> Result<(), String> {
        self.open_month(month).map(|_| ())
    }

    pub fn list_months(&self) -> Vec<String> {
        let mut out = Vec::new();
        if let Ok(entries) = fs::read_dir(audit_dir(&self.dir)) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if let Some(m) = name.strip_suffix(".db") {
                    if m.len() == 7 && m.as_bytes()[4] == b'-' {
                        out.push(m.to_string());
                    }
                }
            }
        }
        out.sort();
        out.reverse();
        out
    }

    // ---------- configuración ----------

    pub fn config_all(&self) -> HashMap<String, String> {
        let mut map = HashMap::new();
        if let Ok(mut stmt) = self.core.prepare("SELECT config_key, config_value FROM configurations") {
            if let Ok(rows) = stmt.query_map([], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?.unwrap_or_default()))
            }) {
                for row in rows.flatten() {
                    map.insert(row.0, row.1);
                }
            }
        }
        map
    }

    pub fn cfg_get(&self, key: &str, default: &str) -> String {
        self.core
            .query_row(
                "SELECT config_value FROM configurations WHERE config_key=?1",
                params![key],
                |r| r.get::<_, Option<String>>(0),
            )
            .optional()
            .ok()
            .flatten()
            .flatten()
            .unwrap_or_else(|| default.to_string())
    }

    pub fn cfg_int(&self, key: &str, default: i64) -> i64 {
        self.cfg_get(key, &default.to_string())
            .trim()
            .parse::<i64>()
            .unwrap_or(default)
    }

    pub fn cfg_set(&self, key: &str, value: &str) -> Result<(), String> {
        self.core
            .execute(
                "INSERT INTO configurations (config_key, config_value) VALUES (?1,?2)
                 ON CONFLICT(config_key) DO UPDATE SET config_value=excluded.config_value",
                params![key, value],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    // ---------- tags ----------

    pub fn tags_list(&self) -> Vec<Value> {
        let mut out = Vec::new();
        if let Ok(mut stmt) = self.core.prepare("SELECT id, name, tag_name, data_type, app_variable, is_trigger FROM plc_tags ORDER BY id") {
            if let Ok(rows) = stmt.query_map([], |r| {
                Ok(json!({
                    "id": r.get::<_, i64>(0)?,
                    "name": r.get::<_, Option<String>>(1)?.unwrap_or_default(),
                    "tag_name": r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                    "data_type": r.get::<_, Option<String>>(3)?.unwrap_or_default(),
                    "app_variable": r.get::<_, Option<String>>(4)?.unwrap_or_default(),
                    "is_trigger": r.get::<_, i64>(5).unwrap_or(0) != 0,
                }))
            }) {
                for row in rows.flatten() {
                    out.push(row);
                }
            }
        }
        out
    }

    pub fn tag_save(&self, tag: &Value) -> Result<i64, String> {
        let id = tag.get("id").and_then(|v| v.as_i64());
        let name = tag.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let tag_name = tag.get("tag_name").and_then(|v| v.as_str()).unwrap_or("");
        let dtype = tag.get("data_type").and_then(|v| v.as_str()).unwrap_or("DINT");
        let app_var = tag.get("app_variable").and_then(|v| v.as_str()).unwrap_or("CUSTOM");
        let trig = if tag.get("is_trigger").and_then(|v| v.as_bool()).unwrap_or(false) { 1 } else { 0 };
        if let Some(id) = id {
            self.core
                .execute(
                    "UPDATE plc_tags SET name=?1, tag_name=?2, data_type=?3, app_variable=?4, is_trigger=?5 WHERE id=?6",
                    params![name, tag_name, dtype, app_var, trig, id],
                )
                .map_err(|e| e.to_string())?;
            Ok(id)
        } else {
            self.core
                .execute(
                    "INSERT INTO plc_tags (name, tag_name, data_type, app_variable, is_trigger) VALUES (?1,?2,?3,?4,?5)",
                    params![name, tag_name, dtype, app_var, trig],
                )
                .map_err(|e| e.to_string())?;
            Ok(self.core.last_insert_rowid())
        }
    }

    pub fn tag_delete(&self, id: i64) -> Result<(), String> {
        self.core
            .execute("DELETE FROM plc_tags WHERE id=?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    // ---------- plantillas ----------

    pub fn templates_list(&self) -> Vec<Value> {
        let mut out = Vec::new();
        if let Ok(mut stmt) = self.core.prepare(
            "SELECT id, name, width_mm, height_mm, canvas_data, is_default FROM label_templates ORDER BY id",
        ) {
            if let Ok(rows) = stmt.query_map([], |r| {
                Ok(json!({
                    "id": r.get::<_, i64>(0)?,
                    "name": r.get::<_, Option<String>>(1)?.unwrap_or_default(),
                    "width_mm": r.get::<_, f64>(2).unwrap_or(100.0),
                    "height_mm": r.get::<_, f64>(3).unwrap_or(60.0),
                    "canvas_data": r.get::<_, Option<String>>(4)?.unwrap_or_else(|| "{}".to_string()),
                    "is_default": r.get::<_, i64>(5).unwrap_or(0) != 0,
                }))
            }) {
                for row in rows.flatten() {
                    out.push(row);
                }
            }
        }
        out
    }

    pub fn template_save(&self, t: &Value) -> Result<i64, String> {
        let id = t.get("id").and_then(|v| v.as_i64());
        let name = t.get("name").and_then(|v| v.as_str()).unwrap_or("Plantilla");
        let w = t.get("width_mm").and_then(|v| v.as_f64()).unwrap_or(100.0);
        let h = t.get("height_mm").and_then(|v| v.as_f64()).unwrap_or(60.0);
        let canvas = t.get("canvas_data").and_then(|v| v.as_str()).unwrap_or("{}");
        let def = t.get("is_default").and_then(|v| v.as_bool()).unwrap_or(false);

        let tx = self.core.unchecked_transaction().map_err(|e| e.to_string())?;
        let new_id = if let Some(id) = id {
            tx.execute(
                "UPDATE label_templates SET name=?1, width_mm=?2, height_mm=?3, canvas_data=?4, is_default=?5 WHERE id=?6",
                params![name, w, h, canvas, if def { 1 } else { 0 }, id],
            )
            .map_err(|e| e.to_string())?;
            id
        } else {
            tx.execute(
                "INSERT INTO label_templates (name, width_mm, height_mm, canvas_data, is_default, created_at) VALUES (?1,?2,?3,?4,?5,?6)",
                params![name, w, h, canvas, if def { 1 } else { 0 }, now_str()],
            )
            .map_err(|e| e.to_string())?;
            tx.last_insert_rowid()
        };
        if def {
            tx.execute("UPDATE label_templates SET is_default=0 WHERE id<>?1", params![new_id])
                .map_err(|e| e.to_string())?;
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(new_id)
    }

    pub fn template_delete(&self, id: i64) -> Result<(), String> {
        self.core
            .execute("DELETE FROM label_templates WHERE id=?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn template_get(&self, id: i64) -> Option<Value> {
        self.templates_list()
            .into_iter()
            .find(|t| t.get("id").and_then(|v| v.as_i64()) == Some(id))
    }

    // ---------- auditoría ----------

    pub fn insert_audit(
        &self,
        serial: Option<&str>,
        batch: Option<&str>,
        zpl: &str,
        status: &str,
        variables: Option<&Value>,
    ) -> Result<(String, i64), String> {
        let month = current_month();
        let conn = self.open_month(&month)?;
        let vars = variables.map(|v| v.to_string());
        conn.execute(
            "INSERT INTO local_audit (timestamp, serial_num, batch_id, zpl_payload, status, variables_json, synced)
             VALUES (?1,?2,?3,?4,?5,?6,0)",
            params![now_str(), serial, batch, zpl, status, vars],
        )
        .map_err(|e| e.to_string())?;
        Ok((month, conn.last_insert_rowid()))
    }

    pub fn audit_list(&self, limit: i64, month: &str) -> Vec<Value> {
        let limit = limit.max(1).min(1000);
        let mut out = Vec::new();
        let months: Vec<String> = if month.is_empty() || month == "all" {
            self.list_months()
        } else {
            vec![month.to_string()]
        };
        for m in months {
            if out.len() as i64 >= limit {
                break;
            }
            let Ok(conn) = self.open_month(&m) else { continue };
            let mut stmt = match conn.prepare(
                "SELECT id, timestamp, serial_num, batch_id, status, synced FROM local_audit ORDER BY id DESC LIMIT ?1",
            ) {
                Ok(s) => s,
                Err(_) => continue,
            };
            let rows = stmt.query_map(params![limit], |r| {
                Ok(json!({
                    "id": r.get::<_, i64>(0)?,
                    "timestamp": r.get::<_, Option<String>>(1)?.unwrap_or_default(),
                    "serial": r.get::<_, Option<String>>(2)?,
                    "batch": r.get::<_, Option<String>>(3)?,
                    "status": r.get::<_, Option<String>>(4)?.unwrap_or_default(),
                    "synced": r.get::<_, i64>(5).unwrap_or(0) != 0,
                    "month": m.clone(),
                }))
            });
            if let Ok(rows) = rows {
                for row in rows.flatten() {
                    if out.len() as i64 >= limit {
                        break;
                    }
                    out.push(row);
                }
            }
        }
        out
    }

    pub fn audit_get(&self, id: i64, month: &str) -> Option<Value> {
        let months: Vec<String> = if month.is_empty() || month == "all" {
            self.list_months()
        } else {
            vec![month.to_string()]
        };
        for m in months {
            let Ok(conn) = self.open_month(&m) else { continue };
            let row = conn
                .query_row(
                    "SELECT id, timestamp, serial_num, batch_id, zpl_payload, status, synced FROM local_audit WHERE id=?1",
                    params![id],
                    |r| {
                        Ok(json!({
                            "id": r.get::<_, i64>(0)?,
                            "timestamp": r.get::<_, Option<String>>(1)?.unwrap_or_default(),
                            "serial": r.get::<_, Option<String>>(2)?,
                            "batch": r.get::<_, Option<String>>(3)?,
                            "zpl": r.get::<_, Option<String>>(4)?,
                            "status": r.get::<_, Option<String>>(5)?.unwrap_or_default(),
                            "synced": r.get::<_, i64>(6).unwrap_or(0) != 0,
                            "month": m.clone(),
                        }))
                    },
                )
                .optional()
                .ok()
                .flatten();
            if row.is_some() {
                return row;
            }
        }
        None
    }

    /// Primer registro pendiente de sincronizar, en meses recientes.
    pub fn next_pending(&self) -> Option<(String, i64, Value)> {
        for m in self.list_months() {
            let Ok(conn) = self.open_month(&m) else { continue };
            let row = conn
                .query_row(
                    "SELECT id, serial_num, batch_id, zpl_payload, status, variables_json FROM local_audit WHERE synced=0 ORDER BY id LIMIT 1",
                    [],
                    |r| {
                        Ok((
                            r.get::<_, i64>(0)?,
                            r.get::<_, Option<String>>(1)?,
                            r.get::<_, Option<String>>(2)?,
                            r.get::<_, Option<String>>(3)?,
                            r.get::<_, Option<String>>(4)?,
                            r.get::<_, Option<String>>(5)?,
                        ))
                    },
                )
                .optional()
                .ok()
                .flatten();
            if let Some((id, serial, batch, zpl, status, vars)) = row {
                return Some((
                    m,
                    id,
                    json!({
                        "serial": serial,
                        "batch": batch,
                        "zpl": zpl,
                        "status": status,
                        "variables": vars,
                    }),
                ));
            }
        }
        None
    }

    pub fn mark_synced(&self, month: &str, id: i64, remote_id: Option<i64>) -> Result<(), String> {
        let conn = self.open_month(month)?;
        conn.execute(
            "UPDATE local_audit SET synced=1, remote_id=?1 WHERE id=?2",
            params![remote_id, id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn pending_count(&self) -> i64 {
        let mut total = 0;
        for m in self.list_months() {
            let Ok(conn) = self.open_month(&m) else { continue };
            total += conn
                .query_row("SELECT COUNT(*) FROM local_audit WHERE synced=0", [], |r| r.get::<_, i64>(0))
                .unwrap_or(0);
        }
        total
    }

    // ---------- respaldo ZIP ----------

    pub fn export_bundle(&self, target: &Path, from: Option<&str>, to: Option<&str>) -> Result<Value, String> {
        let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S").to_string();
        let tmp = self.dir.join("tmp").join(format!("export-{}", stamp));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(tmp.join("db").join("audit")).map_err(|e| e.to_string())?;

        // Copia consistente sin bloquear la app.
        let core_copy = tmp.join("db").join("core.db");
        self.core
            .execute(&format!("VACUUM INTO '{}'", sql_str(&core_copy.to_string_lossy())), [])
            .map_err(|e| format!("VACUUM core: {}", e))?;

        let mut months = Vec::new();
        for m in self.list_months() {
            if let Some(f) = from {
                if m.as_str() < f {
                    continue;
                }
            }
            if let Some(t) = to {
                if m.as_str() > t {
                    continue;
                }
            }
            let conn = self.open_month(&m)?;
            let dest = tmp.join("db").join("audit").join(format!("{}.db", m));
            conn.execute(&format!("VACUUM INTO '{}'", sql_str(&dest.to_string_lossy())), [])
                .map_err(|e| format!("VACUUM {}: {}", m, e))?;
            months.push(m);
        }

        let config_obj = json!({
            "config": self.config_all(),
            "plc_tags": self.tags_list(),
            "templates": self.templates_list(),
            "exported_at": chrono::Local::now().to_rfc3339(),
        });
        fs::write(
            tmp.join("config.json"),
            serde_json::to_string_pretty(&config_obj).unwrap_or_default(),
        )
        .map_err(|e| e.to_string())?;

        let manifest = json!({
            "app": "EtiquetaUniBody",
            "version": env!("CARGO_PKG_VERSION"),
            "schema_version": CORE_SCHEMA_VERSION,
            "created_at": chrono::Local::now().to_rfc3339(),
            "months": months,
            "counts": {
                "config": self.config_all().len(),
                "tags": self.tags_list().len(),
                "templates": self.templates_list().len(),
                "pending": self.pending_count(),
            }
        });
        fs::write(tmp.join("manifest.json"), serde_json::to_string_pretty(&manifest).unwrap_or_default())
            .map_err(|e| e.to_string())?;

        if let Some(parent) = target.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let file = fs::File::create(target).map_err(|e| format!("No se pudo crear el ZIP: {}", e))?;
        let mut zip = zip::ZipWriter::new(file);
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        add_dir_to_zip(&mut zip, &tmp, &tmp, options)?;
        zip.finish().map_err(|e| e.to_string())?;
        let _ = fs::remove_dir_all(&tmp);

        let size = fs::metadata(target).map(|m| m.len()).unwrap_or(0);
        Ok(json!({
            "ok": true,
            "path": target.to_string_lossy(),
            "size": size,
            "months": months.len(),
            "pending": manifest["counts"]["pending"],
        }))
    }

    pub fn import_bundle(&mut self, source: &Path) -> Result<Value, String> {
        let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S").to_string();
        let tmp = self.dir.join("tmp").join(format!("import-{}", stamp));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;

        extract_zip(source, &tmp)?;

        let manifest: Value = fs::read_to_string(tmp.join("manifest.json"))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .ok_or_else(|| "ZIP sin manifest.json válido".to_string())?;
        if manifest.get("app").and_then(|v| v.as_str()) != Some("EtiquetaUniBody") {
            let _ = fs::remove_dir_all(&tmp);
            return Err("El ZIP no pertenece a EtiquetaUniBody".to_string());
        }
        let schema = manifest.get("schema_version").and_then(|v| v.as_i64()).unwrap_or(0);
        if schema > CORE_SCHEMA_VERSION {
            let _ = fs::remove_dir_all(&tmp);
            return Err(format!(
                "El respaldo es de una versión más nueva (schema {}). Actualiza la app antes de importar.",
                schema
            ));
        }

        // Backup obligatorio antes de tocar nada.
        let backup_path = backups_dir(&self.dir).join(format!("pre-import-{}.zip", stamp));
        self.export_bundle(&backup_path, None, None)?;

        // Configuración: reemplazar.
        let imported_core = tmp.join("db").join("core.db");
        let mut cfg_count = 0;
        if imported_core.exists() {
            let src = Connection::open_with_flags(&imported_core, OpenFlags::SQLITE_OPEN_READ_ONLY)
                .map_err(|e| e.to_string())?;
            let tx = self.core.unchecked_transaction().map_err(|e| e.to_string())?;
            tx.execute("DELETE FROM configurations", []).map_err(|e| e.to_string())?;
            if let Ok(mut stmt) = src.prepare("SELECT config_key, config_value FROM configurations") {
                if let Ok(rows) = stmt.query_map([], |r| {
                    Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?.unwrap_or_default()))
                }) {
                    for row in rows.flatten() {
                        tx.execute(
                            "INSERT OR REPLACE INTO configurations (config_key, config_value) VALUES (?1,?2)",
                            params![row.0, row.1],
                        )
                        .map_err(|e| e.to_string())?;
                        cfg_count += 1;
                    }
                }
            }
            tx.execute("DELETE FROM plc_tags", []).map_err(|e| e.to_string())?;
            if let Ok(mut stmt) = src.prepare("SELECT name, tag_name, data_type, app_variable, is_trigger FROM plc_tags") {
                if let Ok(rows) = stmt.query_map([], |r| {
                    Ok((
                        r.get::<_, Option<String>>(0)?.unwrap_or_default(),
                        r.get::<_, Option<String>>(1)?.unwrap_or_default(),
                        r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                        r.get::<_, Option<String>>(3)?.unwrap_or_default(),
                        r.get::<_, i64>(4).unwrap_or(0),
                    ))
                }) {
                    for row in rows.flatten() {
                        tx.execute(
                            "INSERT INTO plc_tags (name, tag_name, data_type, app_variable, is_trigger) VALUES (?1,?2,?3,?4,?5)",
                            params![row.0, row.1, row.2, row.3, row.4],
                        )
                        .map_err(|e| e.to_string())?;
                    }
                }
            }
            tx.execute("DELETE FROM label_templates", []).map_err(|e| e.to_string())?;
            if let Ok(mut stmt) = src.prepare("SELECT name, width_mm, height_mm, canvas_data, is_default FROM label_templates") {
                if let Ok(rows) = stmt.query_map([], |r| {
                    Ok((
                        r.get::<_, Option<String>>(0)?.unwrap_or_default(),
                        r.get::<_, f64>(1).unwrap_or(100.0),
                        r.get::<_, f64>(2).unwrap_or(60.0),
                        r.get::<_, Option<String>>(3)?.unwrap_or_else(|| "{}".to_string()),
                        r.get::<_, i64>(4).unwrap_or(0),
                    ))
                }) {
                    for row in rows.flatten() {
                        tx.execute(
                            "INSERT INTO label_templates (name, width_mm, height_mm, canvas_data, is_default, created_at) VALUES (?1,?2,?3,?4,?5,?6)",
                            params![row.0, row.1, row.2, row.3, row.4, now_str()],
                        )
                        .map_err(|e| e.to_string())?;
                    }
                }
            }
            tx.commit().map_err(|e| e.to_string())?;
        }

        // Auditoría: fusionar sin borrar ni duplicar.
        let mut inserted = 0i64;
        let mut skipped = 0i64;
        let mut months = 0i64;
        let audit_src = tmp.join("db").join("audit");
        if let Ok(entries) = fs::read_dir(&audit_src) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                let Some(month) = name.strip_suffix(".db") else { continue };
                if month.len() != 7 {
                    continue;
                }
                let Ok(src) = Connection::open_with_flags(entry.path(), OpenFlags::SQLITE_OPEN_READ_ONLY) else {
                    continue;
                };
                let dest = self.open_month(month)?;
                let tx = dest.unchecked_transaction().map_err(|e| e.to_string())?;
                let mut rows_vec: Vec<(String, Option<String>, Option<String>, Option<String>, Option<String>, Option<String>, i64, Option<i64>)> = Vec::new();
                if let Ok(mut stmt) = src.prepare(
                    "SELECT timestamp, serial_num, batch_id, zpl_payload, status, variables_json, synced, remote_id FROM local_audit",
                ) {
                    if let Ok(rows) = stmt.query_map([], |r| {
                        Ok((
                            r.get::<_, Option<String>>(0)?.unwrap_or_default(),
                            r.get::<_, Option<String>>(1)?,
                            r.get::<_, Option<String>>(2)?,
                            r.get::<_, Option<String>>(3)?,
                            r.get::<_, Option<String>>(4)?,
                            r.get::<_, Option<String>>(5)?,
                            r.get::<_, i64>(6).unwrap_or(0),
                            r.get::<_, Option<i64>>(7)?,
                        ))
                    }) {
                        for row in rows.flatten() {
                            rows_vec.push(row);
                        }
                    }
                }
                for (ts, serial, batch, zpl, status, vars, synced, remote) in rows_vec {
                    let exists: i64 = tx
                        .query_row(
                            "SELECT COUNT(*) FROM local_audit WHERE timestamp IS ?1 AND serial_num IS ?2 AND status IS ?3",
                            params![ts, serial, status],
                            |r| r.get(0),
                        )
                        .unwrap_or(0);
                    if exists > 0 {
                        skipped += 1;
                        continue;
                    }
                    tx.execute(
                        "INSERT INTO local_audit (timestamp, serial_num, batch_id, zpl_payload, status, variables_json, synced, remote_id)
                         VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
                        params![ts, serial, batch, zpl, status, vars, synced, remote],
                    )
                    .map_err(|e| e.to_string())?;
                    inserted += 1;
                }
                tx.commit().map_err(|e| e.to_string())?;
                months += 1;
            }
        }

        let _ = fs::remove_dir_all(&tmp);
        Ok(json!({
            "ok": true,
            "config": cfg_count,
            "months": months,
            "inserted": inserted,
            "skipped": skipped,
            "backup": backup_path.to_string_lossy(),
        }))
    }
}

fn sql_str(s: &str) -> String {
    s.replace('\'', "''")
}

fn add_dir_to_zip(
    zip: &mut zip::ZipWriter<fs::File>,
    base: &Path,
    dir: &Path,
    options: zip::write::SimpleFileOptions,
) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())?.flatten() {
        let path = entry.path();
        if path.is_dir() {
            add_dir_to_zip(zip, base, &path, options)?;
        } else {
            let rel = path
                .strip_prefix(base)
                .map_err(|e| e.to_string())?
                .to_string_lossy()
                .replace('\\', "/");
            zip.start_file(rel, options).map_err(|e| e.to_string())?;
            let mut f = fs::File::open(&path).map_err(|e| e.to_string())?;
            let mut buf = Vec::new();
            f.read_to_end(&mut buf).map_err(|e| e.to_string())?;
            zip.write_all(&buf).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn extract_zip(source: &Path, dest: &Path) -> Result<(), String> {
    let file = fs::File::open(source).map_err(|e| format!("No se pudo abrir el ZIP: {}", e))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("ZIP inválido: {}", e))?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let Some(rel) = entry.enclosed_name() else { continue };
        let out = dest.join(rel);
        if entry.is_dir() {
            let _ = fs::create_dir_all(&out);
            continue;
        }
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut f = fs::File::create(&out).map_err(|e| e.to_string())?;
        std::io::copy(&mut entry, &mut f).map_err(|e| e.to_string())?;
    }
    Ok(())
}

const CORE_SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS configurations (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    config_key VARCHAR(100) UNIQUE NOT NULL,
    config_value TEXT DEFAULT ''
);
CREATE TABLE IF NOT EXISTS plc_tags (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name VARCHAR(100) NOT NULL,
    tag_name VARCHAR(200) NOT NULL,
    data_type VARCHAR(20) DEFAULT 'DINT',
    app_variable VARCHAR(50) DEFAULT 'CUSTOM',
    is_trigger BOOLEAN DEFAULT 0
);
CREATE TABLE IF NOT EXISTS label_templates (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name VARCHAR(100) NOT NULL,
    width_mm FLOAT DEFAULT 100.0,
    height_mm FLOAT DEFAULT 60.0,
    canvas_data TEXT DEFAULT '{}',
    is_default BOOLEAN DEFAULT 0,
    created_at DATETIME
);
PRAGMA user_version = 1;
"#;

const AUDIT_SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS local_audit (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    timestamp DATETIME,
    serial_num VARCHAR(100),
    batch_id VARCHAR(100),
    zpl_payload TEXT,
    status VARCHAR(50),
    variables_json TEXT,
    synced BOOLEAN DEFAULT 0,
    remote_id INTEGER
);
CREATE INDEX IF NOT EXISTS idx_local_audit_ts ON local_audit(timestamp);
CREATE INDEX IF NOT EXISTS idx_local_audit_serial ON local_audit(serial_num);
CREATE INDEX IF NOT EXISTS idx_local_audit_synced ON local_audit(synced);
PRAGMA user_version = 1;
"#;

pub const DEFAULT_CONFIGS: &[(&str, &str)] = &[
    ("plc_ip", "10.96.32.12"),
    ("plc_rack", "0"),
    ("plc_slot", "0"),
    ("printer_ip", "10.96.18.108"),
    ("printer_port", "9100"),
    ("printer_dpi", "203"),
    ("printer_mode", "network"),
    ("printer_name", "ZDesigner ZT421-203dpi ZPL"),
    ("sql_server", "10.96.16.114"),
    ("sql_database", "hussmann_Insight"),
    ("sql_user", "HInsightUser"),
    ("sql_password", "PatcONS3St3Nts1d"),
    ("trigger_tag", "Line_data_pos_15[0].Data.Cycle_time"),
    ("trigger_mode", "value"),
    ("trigger_values", "10"),
    ("labels_per_trigger", "2"),
    ("label_width_mm", "100"),
    ("label_height_mm", "60"),
];

pub const DEFAULT_PLC_TAGS: &[(&str, &str, &str, &str, bool)] = &[
    ("Nombre", "Line_data_pos_15[0].Data.Nomenclature", "CHAR_ARRAY", "NOMENCLATURE", false),
    ("Serie", "Line_data_pos_15[0].Data.SerialNr", "CHAR_ARRAY", "SERIAL", false),
    ("MalePlug", "Line_data_pos_15[0].Data.BugNr", "DINT", "MALEPLUG", false),
    ("Slot", "Line_data_pos_15[0].Data.Slot", "DINT", "SLOT", false),
    ("Trigger", "Line_data_pos_15[0].Data.Cycle_time", "DINT", "TRIGGER", true),
];

/// Objeto JSON del mapa de configuración (para la fachada).
pub fn config_value(db: &Db) -> Value {
    let mut map = Map::new();
    for (k, v) in db.config_all() {
        map.insert(k, Value::String(v));
    }
    Value::Object(map)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn db_roundtrip_and_bundle() {
        let dir = std::env::temp_dir().join(format!("etq-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        std::env::set_var("ETIQUETA_DATA_DIR", &dir);

        let mut db = Db::open().unwrap();
        assert_eq!(db.cfg_get("trigger_values", ""), "10");
        assert_eq!(db.cfg_int("labels_per_trigger", 0), 2);
        assert_eq!(db.tags_list().len(), 5);

        db.insert_audit(Some("S1"), Some("B1"), "^XA^XZ", "OK", Some(&json!({"SERIAL":"S1"})))
            .unwrap();
        assert_eq!(db.audit_list(10, "").len(), 1);
        assert_eq!(db.pending_count(), 1);
        assert_eq!(db.list_months().len(), 1);

        let zip = dir.join("bundle.zip");
        let export = db.export_bundle(&zip, None, None).unwrap();
        assert!(zip.exists());
        assert_eq!(export["months"].as_i64().unwrap(), 1);

        // Importar el mismo ZIP no duplica la auditoría.
        let imported = db.import_bundle(&zip).unwrap();
        assert_eq!(imported["inserted"].as_i64().unwrap(), 0);
        assert_eq!(imported["skipped"].as_i64().unwrap(), 1);
        assert_eq!(db.audit_list(10, "").len(), 1);

        // Importar restaura la configuración.
        db.cfg_set("trigger_values", "99").unwrap();
        db.import_bundle(&zip).unwrap();
        assert_eq!(db.cfg_get("trigger_values", ""), "10");

        let _ = fs::remove_dir_all(&dir);
    }
}
