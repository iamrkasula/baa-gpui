//! Where the data lives, in the platform's app data folder:
//! macOS   ~/Library/Application Support/__APP_NAME__/__APP_NAME__.sqlite
//! Windows %APPDATA%\__APP_NAME__\__APP_NAME__.sqlite
//! Linux   $XDG_DATA_HOME/__APP_NAME__/__APP_NAME__.sqlite (~/.local/share)
//! APP_STORE=<file> points it somewhere else (tests, snapshots, seed data).
use crate::core::{Item, clean_title};
use anyhow::{Context as _, Result};
use rusqlite::{Connection, params};
use std::path::PathBuf;

pub const APP_NAME: &str = "__APP_NAME__";

/// True when APP_STORE points somewhere else (tests, snapshots, seed data).
pub fn is_overridden() -> bool {
    std::env::var("APP_STORE").is_ok_and(|path| !path.is_empty())
}

/// The app's data folder, created on first use.
pub fn support_dir() -> PathBuf {
    let base = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join(APP_NAME);
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn path() -> PathBuf {
    match std::env::var("APP_STORE") {
        Ok(path) if !path.is_empty() => PathBuf::from(path),
        _ => support_dir().join(format!("{APP_NAME}.sqlite")),
    }
}

/// The database. One writer: the app. Agents go through the app (agent-cli).
pub struct Store {
    conn: Connection,
}

impl Store {
    pub fn open(path: &std::path::Path) -> Result<Self> {
        let conn = Connection::open(path).with_context(|| format!("open the database at {}", path.display()))?;
        Self::migrate(conn)
    }

    /// For tests: nothing touches the disk.
    pub fn in_memory() -> Self {
        Self::migrate(Connection::open_in_memory().expect("in-memory database")).expect("migrate")
    }

    /// Schema changes go here, one `user_version` step at a time. Never edit
    /// a step that shipped: add the next one.
    fn migrate(conn: Connection) -> Result<Self> {
        conn.pragma_update(None, "journal_mode", "WAL")?;
        let version: i64 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if version < 1 {
            conn.execute_batch(
                "CREATE TABLE item (
                    id INTEGER PRIMARY KEY,
                    title TEXT NOT NULL,
                    notes TEXT NOT NULL DEFAULT '',
                    starred INTEGER NOT NULL DEFAULT 0,
                    created_at INTEGER NOT NULL
                );
                PRAGMA user_version = 1;",
            )?;
        }
        Ok(Self { conn })
    }

    /// Newest first.
    pub fn items(&self) -> Result<Vec<Item>> {
        let mut statement = self
            .conn
            .prepare("SELECT id, title, notes, starred, created_at FROM item ORDER BY created_at DESC, id DESC")?;
        let rows = statement.query_map([], |row| {
            Ok(Item {
                id: row.get(0)?,
                title: row.get(1)?,
                notes: row.get(2)?,
                starred: row.get(3)?,
                created_at: row.get(4)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn count(&self) -> Result<i64> {
        Ok(self.conn.query_row("SELECT count(*) FROM item", [], |row| row.get(0))?)
    }

    pub fn insert(&self, title: &str, starred: bool, created_at: i64) -> Result<Item> {
        let title = clean_title(title);
        self.conn.execute(
            "INSERT INTO item (title, starred, created_at) VALUES (?1, ?2, ?3)",
            params![title, starred, created_at],
        )?;
        Ok(Item { id: self.conn.last_insert_rowid(), title, notes: String::new(), starred, created_at })
    }

    pub fn update(&self, item: &Item) -> Result<()> {
        self.conn.execute(
            "UPDATE item SET title = ?2, notes = ?3, starred = ?4 WHERE id = ?1",
            params![item.id, item.title, item.notes, item.starred],
        )?;
        Ok(())
    }

    pub fn delete(&self, id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM item WHERE id = ?1", params![id])?;
        Ok(())
    }
}

pub fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs() as i64)
        .unwrap_or(0)
}
