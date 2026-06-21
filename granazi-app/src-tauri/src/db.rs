use rusqlite::{Connection, params};
use std::path::PathBuf;
use std::sync::Mutex;
use crate::ai::{Correction, CorrectionCategory};

/// Database manager for history and analytics
pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    /// Open or create the database
    pub fn open() -> Result<Self, rusqlite::Error> {
        let path = Self::db_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }

        let conn = Connection::open(&path)?;
        let db = Self { conn: Mutex::new(conn) };
        db.migrate()?;
        Ok(db)
    }

    /// Run schema migrations
    fn migrate(&self) -> Result<(), rusqlite::Error> {
        let conn = self.conn.lock().unwrap();
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS corrections (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp TEXT NOT NULL DEFAULT (datetime('now')),
                app_name TEXT NOT NULL,
                original_text TEXT NOT NULL,
                suggestion TEXT NOT NULL,
                explanation TEXT,
                category TEXT NOT NULL,
                accepted INTEGER NOT NULL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS sessions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                start_time TEXT NOT NULL DEFAULT (datetime('now')),
                end_time TEXT,
                app_name TEXT NOT NULL,
                total_checks INTEGER NOT NULL DEFAULT 0,
                total_corrections INTEGER NOT NULL DEFAULT 0
            );

            CREATE INDEX IF NOT EXISTS idx_corrections_timestamp ON corrections(timestamp);
            CREATE INDEX IF NOT EXISTS idx_corrections_app ON corrections(app_name);
            CREATE INDEX IF NOT EXISTS idx_corrections_category ON corrections(category);"
        )?;
        Ok(())
    }

    /// Log a correction (offered to the user)
    pub fn log_correction(
        &self,
        app_name: &str,
        correction: &Correction,
        accepted: bool,
    ) -> Result<i64, rusqlite::Error> {
        let conn = self.conn.lock().unwrap();
        let category = match correction.category {
            CorrectionCategory::Grammar => "grammar",
            CorrectionCategory::Clarity => "clarity",
            CorrectionCategory::Tone => "tone",
        };
        conn.execute(
            "INSERT INTO corrections (app_name, original_text, suggestion, explanation, category, accepted) 
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                app_name,
                correction.original,
                correction.suggestion,
                correction.explanation,
                category,
                accepted as i32,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    /// Mark a correction as accepted
    pub fn mark_accepted(&self, id: i64) -> Result<(), rusqlite::Error> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE corrections SET accepted = 1 WHERE id = ?1",
            params![id],
        )?;
        Ok(())
    }

    /// Get correction history (most recent first)
    pub fn get_history(&self, limit: usize) -> Result<Vec<CorrectionRecord>, rusqlite::Error> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, timestamp, app_name, original_text, suggestion, explanation, category, accepted 
             FROM corrections ORDER BY timestamp DESC LIMIT ?1"
        )?;

        let records = stmt.query_map(params![limit as i64], |row| {
            Ok(CorrectionRecord {
                id: row.get(0)?,
                timestamp: row.get(1)?,
                app_name: row.get(2)?,
                original_text: row.get(3)?,
                suggestion: row.get(4)?,
                explanation: row.get(5)?,
                category: row.get(6)?,
                accepted: row.get::<_, i32>(7)? != 0,
            })
        })?.collect::<Result<Vec<_>, _>>()?;

        Ok(records)
    }

    /// Get analytics summary
    pub fn get_analytics(&self) -> Result<AnalyticsSummary, rusqlite::Error> {
        let conn = self.conn.lock().unwrap();

        let total: i64 = conn.query_row(
            "SELECT COUNT(*) FROM corrections", [], |row| row.get(0)
        )?;
        let accepted: i64 = conn.query_row(
            "SELECT COUNT(*) FROM corrections WHERE accepted = 1", [], |row| row.get(0)
        )?;
        let grammar: i64 = conn.query_row(
            "SELECT COUNT(*) FROM corrections WHERE category = 'grammar'", [], |row| row.get(0)
        )?;
        let clarity: i64 = conn.query_row(
            "SELECT COUNT(*) FROM corrections WHERE category = 'clarity'", [], |row| row.get(0)
        )?;
        let tone: i64 = conn.query_row(
            "SELECT COUNT(*) FROM corrections WHERE category = 'tone'", [], |row| row.get(0)
        )?;

        Ok(AnalyticsSummary {
            total_corrections: total as usize,
            accepted_corrections: accepted as usize,
            grammar_count: grammar as usize,
            clarity_count: clarity as usize,
            tone_count: tone as usize,
        })
    }

    fn db_path() -> PathBuf {
        let mut path = {
            #[cfg(target_os = "windows")]
            {
                std::env::var("APPDATA")
                    .map(PathBuf::from)
                    .unwrap_or_else(|_| PathBuf::from("."))
            }
            #[cfg(not(target_os = "windows"))]
            {
                let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
                PathBuf::from(home).join(".config")
            }
        };
        path.push("granazi");
        path.push("history.db");
        path
    }
}

/// A correction record from the database
#[derive(Debug, Clone, serde::Serialize)]
pub struct CorrectionRecord {
    pub id: i64,
    pub timestamp: String,
    pub app_name: String,
    pub original_text: String,
    pub suggestion: String,
    pub explanation: Option<String>,
    pub category: String,
    pub accepted: bool,
}

/// Analytics summary
#[derive(Debug, Clone, serde::Serialize)]
pub struct AnalyticsSummary {
    pub total_corrections: usize,
    pub accepted_corrections: usize,
    pub grammar_count: usize,
    pub clarity_count: usize,
    pub tone_count: usize,
}
