use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::now_unix_millis;

const SCHEMA_SQL: &str = r#"
CREATE TABLE IF NOT EXISTS schema_migrations (
    version INTEGER PRIMARY KEY,
    applied_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS tasks (
    id TEXT PRIMARY KEY,
    module_id TEXT NOT NULL,
    action_id TEXT NOT NULL,
    status TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    finished_at INTEGER,
    plan_ref TEXT,
    error TEXT
);

CREATE TABLE IF NOT EXISTS plans (
    plan_ref TEXT PRIMARY KEY,
    task_id TEXT NOT NULL,
    module_id TEXT NOT NULL,
    action_id TEXT NOT NULL,
    kind TEXT NOT NULL,
    scope_root TEXT NOT NULL,
    summary TEXT NOT NULL,
    payload_json TEXT NOT NULL,
    created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS audit_events (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    at INTEGER NOT NULL,
    event_type TEXT NOT NULL,
    module_id TEXT,
    action_id TEXT,
    task_id TEXT,
    plan_ref TEXT,
    outcome TEXT NOT NULL,
    details_json TEXT NOT NULL
);
"#;

#[derive(Debug)]
pub enum StorageError {
    Sqlite(rusqlite::Error),
    Io(std::io::Error),
    WalUnavailable(String),
    LockPoisoned,
    TaskNotFound(String),
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sqlite(error) => write!(f, "SQLite : {error}"),
            Self::Io(error) => write!(f, "entrée/sortie : {error}"),
            Self::WalUnavailable(mode) => {
                write!(f, "mode WAL indisponible (mode obtenu : {mode})")
            }
            Self::LockPoisoned => write!(f, "verrou de stockage empoisonné"),
            Self::TaskNotFound(id) => write!(f, "tâche inconnue : {id}"),
        }
    }
}

impl std::error::Error for StorageError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sqlite(error) => Some(error),
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<rusqlite::Error> for StorageError {
    fn from(value: rusqlite::Error) -> Self {
        Self::Sqlite(value)
    }
}

impl From<std::io::Error> for StorageError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskRecord {
    pub id: String,
    pub module_id: String,
    pub action_id: String,
    pub status: String,
    pub created_at: u64,
    pub finished_at: Option<u64>,
    pub plan_ref: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewPlan {
    pub plan_ref: String,
    pub task_id: String,
    pub module_id: String,
    pub action_id: String,
    pub kind: String,
    pub scope_root: String,
    pub summary: String,
    pub payload_json: String,
    pub created_at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredPlan {
    pub plan_ref: String,
    pub task_id: String,
    pub module_id: String,
    pub action_id: String,
    pub kind: String,
    pub scope_root: String,
    pub summary: String,
    pub payload_json: String,
    pub created_at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewAuditEvent {
    pub event_type: String,
    pub module_id: Option<String>,
    pub action_id: Option<String>,
    pub task_id: Option<String>,
    pub plan_ref: Option<String>,
    pub outcome: String,
    pub details_json: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditEventRecord {
    pub id: i64,
    pub at: u64,
    pub event_type: String,
    pub module_id: Option<String>,
    pub action_id: Option<String>,
    pub task_id: Option<String>,
    pub plan_ref: Option<String>,
    pub outcome: String,
    pub details_json: String,
}

pub struct Storage {
    conn: Mutex<Connection>,
    path: PathBuf,
}

impl Storage {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StorageError> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let mut conn = Connection::open(&path)?;
        let mode: String = conn.query_row("PRAGMA journal_mode = WAL", [], |row| row.get(0))?;
        if !mode.eq_ignore_ascii_case("wal") {
            return Err(StorageError::WalUnavailable(mode));
        }
        conn.execute_batch(
            "PRAGMA synchronous = NORMAL; PRAGMA foreign_keys = ON; PRAGMA busy_timeout = 5000;",
        )?;
        {
            let tx = conn.transaction()?;
            tx.execute_batch(SCHEMA_SQL)?;
            tx.execute(
                "INSERT OR IGNORE INTO schema_migrations (version, applied_at) VALUES (1, ?1)",
                params![now_unix_millis() as i64],
            )?;
            tx.commit()?;
        }
        Ok(Self {
            conn: Mutex::new(conn),
            path,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    fn lock(&self) -> Result<MutexGuard<'_, Connection>, StorageError> {
        self.conn.lock().map_err(|_| StorageError::LockPoisoned)
    }

    pub fn journal_mode(&self) -> Result<String, StorageError> {
        let conn = self.lock()?;
        let mode: String = conn.query_row("PRAGMA journal_mode", [], |row| row.get(0))?;
        Ok(mode)
    }

    pub fn insert_task(
        &self,
        task_id: &str,
        module_id: &str,
        action_id: &str,
    ) -> Result<(), StorageError> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO tasks (id, module_id, action_id, status, created_at) VALUES (?1, ?2, ?3, 'running', ?4)",
            params![task_id, module_id, action_id, now_unix_millis() as i64],
        )?;
        Ok(())
    }

    pub fn finish_task(
        &self,
        task_id: &str,
        status: &str,
        plan_ref: Option<&str>,
        error: Option<&str>,
    ) -> Result<(), StorageError> {
        let conn = self.lock()?;
        let changed = conn.execute(
            "UPDATE tasks SET status = ?2, finished_at = ?3, plan_ref = ?4, error = ?5 WHERE id = ?1",
            params![
                task_id,
                status,
                now_unix_millis() as i64,
                plan_ref,
                error
            ],
        )?;
        if changed == 0 {
            return Err(StorageError::TaskNotFound(task_id.to_string()));
        }
        Ok(())
    }

    pub fn get_task(&self, task_id: &str) -> Result<Option<TaskRecord>, StorageError> {
        let conn = self.lock()?;
        let task = conn
            .query_row(
                "SELECT id, module_id, action_id, status, created_at, finished_at, plan_ref, error
                 FROM tasks WHERE id = ?1",
                params![task_id],
                |row| {
                    Ok(TaskRecord {
                        id: row.get(0)?,
                        module_id: row.get(1)?,
                        action_id: row.get(2)?,
                        status: row.get(3)?,
                        created_at: row.get::<_, i64>(4)? as u64,
                        finished_at: row.get::<_, Option<i64>>(5)?.map(|value| value as u64),
                        plan_ref: row.get(6)?,
                        error: row.get(7)?,
                    })
                },
            )
            .optional()?;
        Ok(task)
    }

    pub fn insert_plan(&self, plan: &NewPlan) -> Result<(), StorageError> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO plans (plan_ref, task_id, module_id, action_id, kind, scope_root, summary, payload_json, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                plan.plan_ref,
                plan.task_id,
                plan.module_id,
                plan.action_id,
                plan.kind,
                plan.scope_root,
                plan.summary,
                plan.payload_json,
                plan.created_at as i64
            ],
        )?;
        Ok(())
    }

    pub fn get_plan(&self, plan_ref: &str) -> Result<Option<StoredPlan>, StorageError> {
        let conn = self.lock()?;
        let plan = conn
            .query_row(
                "SELECT plan_ref, task_id, module_id, action_id, kind, scope_root, summary, payload_json, created_at
                 FROM plans WHERE plan_ref = ?1",
                params![plan_ref],
                |row| {
                    Ok(StoredPlan {
                        plan_ref: row.get(0)?,
                        task_id: row.get(1)?,
                        module_id: row.get(2)?,
                        action_id: row.get(3)?,
                        kind: row.get(4)?,
                        scope_root: row.get(5)?,
                        summary: row.get(6)?,
                        payload_json: row.get(7)?,
                        created_at: row.get::<_, i64>(8)? as u64,
                    })
                },
            )
            .optional()?;
        Ok(plan)
    }

    pub fn append_audit(&self, event: &NewAuditEvent) -> Result<i64, StorageError> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO audit_events (at, event_type, module_id, action_id, task_id, plan_ref, outcome, details_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                now_unix_millis() as i64,
                event.event_type,
                event.module_id,
                event.action_id,
                event.task_id,
                event.plan_ref,
                event.outcome,
                event.details_json
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn recent_audit(&self, limit: u32) -> Result<Vec<AuditEventRecord>, StorageError> {
        let conn = self.lock()?;
        let capped = limit.min(500) as i64;
        let mut statement = conn.prepare(
            "SELECT id, at, event_type, module_id, action_id, task_id, plan_ref, outcome, details_json
             FROM audit_events ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = statement.query_map(params![capped], |row| {
            Ok(AuditEventRecord {
                id: row.get(0)?,
                at: row.get::<_, i64>(1)? as u64,
                event_type: row.get(2)?,
                module_id: row.get(3)?,
                action_id: row.get(4)?,
                task_id: row.get(5)?,
                plan_ref: row.get(6)?,
                outcome: row.get(7)?,
                details_json: row.get(8)?,
            })
        })?;
        let mut events = Vec::new();
        for row in rows {
            events.push(row?);
        }
        Ok(events)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_in_wal_mode_and_persists_plan_and_audit() {
        let temp = tempfile::tempdir().unwrap();
        let db_path = temp.path().join("commander.db");

        {
            let storage = Storage::open(&db_path).unwrap();
            assert_eq!(storage.journal_mode().unwrap().to_ascii_lowercase(), "wal");

            storage
                .insert_task("task-1", "disk-space", "find_duplicates")
                .unwrap();
            storage
                .insert_plan(&NewPlan {
                    plan_ref: "plan-1".to_string(),
                    task_id: "task-1".to_string(),
                    module_id: "disk-space".to_string(),
                    action_id: "find_duplicates".to_string(),
                    kind: "preview".to_string(),
                    scope_root: "C:/data".to_string(),
                    summary: "1 groupe".to_string(),
                    payload_json: r#"{"groups":[{"size_bytes":3}]}"#.to_string(),
                    created_at: 42,
                })
                .unwrap();
            storage
                .finish_task("task-1", "completed", Some("plan-1"), None)
                .unwrap();
            storage
                .append_audit(&NewAuditEvent {
                    event_type: "task_completed".to_string(),
                    module_id: Some("disk-space".to_string()),
                    action_id: Some("find_duplicates".to_string()),
                    task_id: Some("task-1".to_string()),
                    plan_ref: Some("plan-1".to_string()),
                    outcome: "completed".to_string(),
                    details_json: r#"{"groups":1}"#.to_string(),
                })
                .unwrap();
        }

        let storage = Storage::open(&db_path).unwrap();
        let plan = storage.get_plan("plan-1").unwrap().unwrap();
        assert_eq!(plan.task_id, "task-1");
        assert_eq!(plan.kind, "preview");
        assert_eq!(
            plan.payload_json,
            r#"{"groups":[{"size_bytes":3}]}"#
        );
        let audit = storage.recent_audit(10).unwrap();
        assert_eq!(audit.len(), 1);
        assert_eq!(audit[0].outcome, "completed");
        assert_eq!(audit[0].plan_ref.as_deref(), Some("plan-1"));
    }
}
