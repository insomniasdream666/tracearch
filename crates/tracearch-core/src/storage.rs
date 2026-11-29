//! tracearch-core -- storage layer.
//!
//! SQLite persistence for designs, runs, and copilot logs.
//! Used by both the CLI and the Tauri app via a thin wrapper.

use std::fs;
use std::path::PathBuf;

use rusqlite::{params, Connection};

pub struct Storage {
    conn: Connection,
}

impl Storage {
    pub fn open(path: PathBuf) -> Result<Self, StorageError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| StorageError::Io {
                path: parent.to_string_lossy().to_string(),
                source: e,
            })?;
        }

        let conn = Connection::open(path).map_err(|e| StorageError::Db(e.to_string()))?;
        conn.pragma_update(None, "journal_mode", "WAL").ok();
        conn.pragma_update(None, "foreign_keys", "ON").ok();

        Self::migrate(&conn)?;

        Ok(Self { conn })
    }

    fn migrate(conn: &Connection) -> Result<(), StorageError> {
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS designs (
                id        TEXT PRIMARY KEY,
                name      TEXT NOT NULL,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS design_files (
                design_id TEXT NOT NULL,
                path      TEXT NOT NULL,
                data      BLOB,
                PRIMARY KEY (design_id, path),
                FOREIGN KEY (design_id) REFERENCES designs(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS verification_runs (
                id         TEXT PRIMARY KEY,
                design_id  TEXT NOT NULL,
                rc         INTEGER NOT NULL,
                passed     INTEGER NOT NULL,
                summary    TEXT,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                FOREIGN KEY (design_id) REFERENCES designs(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS copilot_logs (
                id         TEXT PRIMARY KEY,
                design_id  TEXT NOT NULL,
                role       TEXT NOT NULL,
                content    TEXT NOT NULL,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                FOREIGN KEY (design_id) REFERENCES designs(id) ON DELETE CASCADE
            );
            "#,
        )
        .map_err(|e| StorageError::Db(e.to_string()))?;

        Ok(())
    }

    pub fn save_design(&self, name: &str, id: &str) -> Result<(), StorageError> {
        self.conn
            .execute(
                "INSERT OR REPLACE INTO designs (id, name) VALUES (?1, ?2)",
                params![id, name],
            )
            .map_err(|e| StorageError::Db(e.to_string()))?;
        self.update_timestamp(id)?;
        Ok(())
    }

    pub fn set_file(&self, design_id: &str, path: &str, data: &[u8]) -> Result<(), StorageError> {
        self.conn
            .execute(
                "INSERT OR REPLACE INTO design_files (design_id, path, data) VALUES (?1, ?2, ?3)",
                params![design_id, path, data],
            )
            .map_err(|e| StorageError::Db(e.to_string()))?;
        self.update_timestamp(design_id)?;
        Ok(())
    }

    pub fn get_files(&self, design_id: &str) -> Result<Vec<(String, usize)>, StorageError> {
        let mut stmt = self
            .conn
            .prepare("SELECT path, length(data) FROM design_files WHERE design_id = ?1")
            .map_err(|e| StorageError::Db(e.to_string()))?;

        let rows = stmt.query_map(params![design_id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)? as usize))
        })
        .map_err(|e| StorageError::Db(e.to_string()))?;

        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| StorageError::Db(e.to_string()))?);
        }
        Ok(out)
    }

    pub fn delete_design(&self, id: &str) -> Result<(), StorageError> {
        self.conn
            .execute("DELETE FROM designs WHERE id = ?1", params![id])
            .map_err(|e| StorageError::Db(e.to_string()))?;
        self.update_timestamp(id)?;
        Ok(())
    }

    pub fn save_run(
        &self,
        id: &str,
        design_id: &str,
        rc: i32,
        passed: bool,
        summary: &str,
    ) -> Result<(), StorageError> {
        self.conn
            .execute(
                "INSERT OR REPLACE INTO verification_runs (id, design_id, rc, passed, summary) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![id, design_id, rc, passed as i32, summary],
            )
            .map_err(|e| StorageError::Db(e.to_string()))?;
        self.update_timestamp(design_id)?;
        Ok(())
    }

    pub fn save_copilot_log(&self, id: &str, design_id: &str, role: &str, content: &str) -> Result<(), StorageError> {
        self.conn
            .execute(
                "INSERT OR REPLACE INTO copilot_logs (id, design_id, role, content) VALUES (?1, ?2, ?3, ?4)",
                params![id, design_id, role, content],
            )
            .map_err(|e| StorageError::Db(e.to_string()))?;
        self.update_timestamp(design_id)?;
        Ok(())
    }

    fn update_timestamp(&self, id: &str) -> Result<(), StorageError> {
        self.conn
            .execute("UPDATE designs SET updated_at = datetime('now') WHERE id = ?1", params![id])
            .map_err(|e| StorageError::Db(e.to_string()))?;
        Ok(())
    }

    pub fn list_designs(&self) -> Result<Vec<(String, String)>, StorageError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name FROM designs ORDER BY updated_at DESC")
            .map_err(|e| StorageError::Db(e.to_string()))?;

        let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))).map_err(|e| StorageError::Db(e.to_string()))?;

        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(|e| StorageError::Db(e.to_string()))?);
        }
        Ok(out)
    }
}

#[derive(thiserror::Error, Debug)]
pub enum StorageError {
    #[error("io: {path}: {source}")]
    Io { path: String, source: std::io::Error },
    #[error("db: {0}")]
    Db(String),
}
