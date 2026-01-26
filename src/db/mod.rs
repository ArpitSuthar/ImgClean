use crate::models::asset::Asset;
use anyhow::Result;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;
use std::sync::{Arc, Mutex};

/// Thread-safe database wrapper
#[derive(Clone)]
pub struct Database {
    // For a CLI tool, a simple Mutex<Connection> is often sufficient if high write concurrency isn't the bottleneck.
    // Given SQLite's single-writer limit, serializing access is safe.
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    pub fn connect<P: AsRef<Path>>(path: P) -> Result<Self> {
        let conn = Connection::open(path)?;

        // Performance pragmas
        conn.execute_batch(
            "PRAGMA foreign_keys = ON;
             PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;",
        )?;

        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    pub fn migrate(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap();

        conn.execute_batch(
            r#"
            -- Assets
            CREATE TABLE IF NOT EXISTS assets (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                path TEXT UNIQUE NOT NULL,
                file_hash TEXT NOT NULL,
                sampling_hash TEXT,
                mtime INTEGER NOT NULL,
                size_bytes INTEGER NOT NULL,
                width INTEGER,
                height INTEGER,
                format TEXT,
                scan_timestamp INTEGER NOT NULL,
                dirty BOOLEAN DEFAULT true,
                CONSTRAINT valid_dims CHECK (width > 0 AND height > 0)
            );

            -- Signatures
            CREATE TABLE IF NOT EXISTS signatures (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                asset_id INTEGER NOT NULL,
                algorithm_id TEXT NOT NULL,
                algorithm_version TEXT NOT NULL,
                vector BLOB NOT NULL,
                vector_dimension INTEGER NOT NULL,
                metadata TEXT,
                FOREIGN KEY(asset_id) REFERENCES assets(id) ON DELETE CASCADE,
                UNIQUE(asset_id, algorithm_id, algorithm_version)
            );

            -- Candidate Groups
            CREATE TABLE IF NOT EXISTS candidate_groups (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                session_id TEXT NOT NULL,
                created_at INTEGER NOT NULL
            );

            -- Candidate Members
            CREATE TABLE IF NOT EXISTS candidate_members (
                group_id INTEGER NOT NULL,
                asset_id INTEGER NOT NULL,
                confidence_score REAL NOT NULL,
                is_keeper BOOLEAN DEFAULT false,
                FOREIGN KEY(group_id) REFERENCES candidate_groups(id) ON DELETE CASCADE,
                FOREIGN KEY(asset_id) REFERENCES assets(id) ON DELETE CASCADE
            );

            -- Quality Metrics
            CREATE TABLE IF NOT EXISTS quality_metrics (
                asset_id INTEGER NOT NULL,
                metric_name TEXT NOT NULL,
                metric_version TEXT NOT NULL,
                score REAL NOT NULL,
                computed_at INTEGER NOT NULL,
                FOREIGN KEY(asset_id) REFERENCES assets(id) ON DELETE CASCADE,
                UNIQUE(asset_id, metric_name, metric_version)
            );

            -- Indexes
            CREATE INDEX IF NOT EXISTS idx_assets_file_hash ON assets(file_hash);
            CREATE INDEX IF NOT EXISTS idx_assets_sampling_hash ON assets(sampling_hash);
            CREATE INDEX IF NOT EXISTS idx_assets_dirty ON assets(dirty);
            CREATE INDEX IF NOT EXISTS idx_signatures_asset ON signatures(asset_id);
            CREATE INDEX IF NOT EXISTS idx_candidate_members_group ON candidate_members(group_id);
            "#,
        )?;

        Ok(())
    }

    // Helper to get access to the connection
    pub fn get_conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().unwrap()
    }

    // Asset Operations
    pub fn get_asset_by_path(&self, path: &str) -> Result<Option<Asset>> {
        let conn = self.get_conn();
        let mut stmt = conn.prepare("SELECT id, path, file_hash, sampling_hash, mtime, size_bytes, width, height, format, scan_timestamp, dirty FROM assets WHERE path = ?1")?;

        let asset = stmt
            .query_row([path], |row| {
                Ok(Asset {
                    id: row.get(0)?,
                    path: row.get(1)?,
                    file_hash: row.get(2)?,
                    sampling_hash: row.get(3)?,
                    mtime: row.get(4)?,
                    size_bytes: row.get(5)?,
                    width: row.get(6)?,
                    height: row.get(7)?,
                    format: row.get(8)?,
                    scan_timestamp: row.get(9)?,
                    dirty: row.get(10)?,
                })
            })
            .optional()?;

        Ok(asset)
    }

    pub fn insert_asset(&self, asset: &Asset) -> Result<i64> {
        let conn = self.get_conn();
        conn.execute(
            "INSERT INTO assets (path, file_hash, sampling_hash, mtime, size_bytes, width, height, format, scan_timestamp, dirty) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                asset.path,
                asset.file_hash,
                asset.sampling_hash,
                asset.mtime,
                asset.size_bytes,
                asset.width,
                asset.height,
                asset.format,
                asset.scan_timestamp,
                asset.dirty
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn update_asset(&self, asset: &Asset) -> Result<()> {
        let conn = self.get_conn();
        conn.execute(
            "UPDATE assets SET file_hash = ?1, sampling_hash = ?2, mtime = ?3, size_bytes = ?4, width = ?5, height = ?6, format = ?7, scan_timestamp = ?8, dirty = ?9 WHERE id = ?10",
            params![
                asset.file_hash,
                asset.sampling_hash,
                asset.mtime,
                asset.size_bytes,
                asset.width,
                asset.height,
                asset.format,
                asset.scan_timestamp,
                asset.dirty,
                asset.id
            ],
        )?;
        Ok(())
    }

    pub fn touch_asset(&self, id: i64, timestamp: i64) -> Result<()> {
        let conn = self.get_conn();
        conn.execute(
            "UPDATE assets SET scan_timestamp = ?1 WHERE id = ?2",
            params![timestamp, id],
        )?;
        Ok(())
    }

    pub fn prune_unseen_assets(&self, timestamp: i64) -> Result<usize> {
        let conn = self.get_conn();
        // Remove assets not seen in this scan (scan_timestamp < timestamp)
        // NOTE: This assumes timestamp is the start of the current scan.
        let count = conn.execute(
            "DELETE FROM assets WHERE scan_timestamp < ?1",
            params![timestamp],
        )?;
        Ok(count)
    }
}
