use anyhow::Result;
use chrono::{DateTime, Utc};
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use std::path::PathBuf;

// ── Network types ─────────────────────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NetworkEvent {
    pub id: String,
    pub provider: String,       // "Anthropic", "OpenAI", etc.
    pub tool: String,           // "Claude", "Cursor", etc.
    pub host: String,           // e.g. "api.anthropic.com"
    pub method: String,         // HTTP method
    pub path: String,           // URL path
    pub status_code: Option<i64>,
    pub request_bytes: Option<i64>,
    pub response_bytes: Option<i64>,
    pub duration_ms: Option<i64>,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NetworkStats {
    pub total_calls: i64,
    pub total_request_bytes: i64,
    pub total_response_bytes: i64,
    pub by_provider: Vec<ProviderCount>,
    pub recent_count_1h: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProviderCount {
    pub provider: String,
    pub count: i64,
    pub request_bytes: i64,
    pub response_bytes: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FileEvent {
    pub id: String,
    pub path: String,
    pub tool: String,
    pub event_type: String,
    pub timestamp: DateTime<Utc>,
    pub size_bytes: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EventStats {
    pub total: i64,
    pub by_tool: Vec<ToolCount>,
    pub by_event_type: Vec<EventTypeCount>,
    pub recent_count_1h: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ToolCount {
    pub tool: String,
    pub count: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EventTypeCount {
    pub event_type: String,
    pub count: i64,
}

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn new(app: &AppHandle) -> Result<Self> {
        let path = db_path(app);
        std::fs::create_dir_all(path.parent().unwrap())?;
        let conn = Connection::open(&path)?;
        let db = Self { conn };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&self) -> Result<()> {
        self.conn.execute_batch("
            PRAGMA journal_mode=WAL;

            CREATE TABLE IF NOT EXISTS events (
                id          TEXT PRIMARY KEY,
                path        TEXT NOT NULL,
                tool        TEXT NOT NULL,
                event_type  TEXT NOT NULL,
                timestamp   TEXT NOT NULL,
                size_bytes  INTEGER
            );

            CREATE INDEX IF NOT EXISTS idx_events_tool      ON events(tool);
            CREATE INDEX IF NOT EXISTS idx_events_timestamp ON events(timestamp);
            CREATE INDEX IF NOT EXISTS idx_events_type      ON events(event_type);

            CREATE TABLE IF NOT EXISTS watch_paths (
                id      INTEGER PRIMARY KEY AUTOINCREMENT,
                path    TEXT NOT NULL UNIQUE,
                label   TEXT,
                enabled INTEGER NOT NULL DEFAULT 1
            );

            CREATE TABLE IF NOT EXISTS network_events (
                id              TEXT PRIMARY KEY,
                provider        TEXT NOT NULL,
                tool            TEXT NOT NULL,
                host            TEXT NOT NULL,
                method          TEXT NOT NULL,
                path            TEXT NOT NULL,
                status_code     INTEGER,
                request_bytes   INTEGER,
                response_bytes  INTEGER,
                duration_ms     INTEGER,
                timestamp       TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_net_provider  ON network_events(provider);
            CREATE INDEX IF NOT EXISTS idx_net_timestamp ON network_events(timestamp);
            CREATE INDEX IF NOT EXISTS idx_net_tool      ON network_events(tool);
        ")?;
        Ok(())
    }

    pub fn insert_event(&self, event: &FileEvent) -> Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO events (id, path, tool, event_type, timestamp, size_bytes)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                event.id,
                event.path,
                event.tool,
                event.event_type,
                event.timestamp.to_rfc3339(),
                event.size_bytes,
            ],
        )?;
        Ok(())
    }

    pub fn get_events(&self, limit: i64, offset: i64) -> Result<Vec<FileEvent>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, path, tool, event_type, timestamp, size_bytes
             FROM events ORDER BY timestamp DESC LIMIT ?1 OFFSET ?2"
        )?;
        let events = stmt.query_map(params![limit, offset], row_to_event)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(events)
    }

    pub fn get_events_by_tool(&self, tool: &str, limit: i64, offset: i64) -> Result<Vec<FileEvent>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, path, tool, event_type, timestamp, size_bytes
             FROM events WHERE tool = ?1 ORDER BY timestamp DESC LIMIT ?2 OFFSET ?3"
        )?;
        let events = stmt.query_map(params![tool, limit, offset], row_to_event)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(events)
    }

    pub fn get_stats(&self) -> Result<EventStats> {
        let total: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM events", [], |r| r.get(0)
        )?;

        let one_hour_ago = Utc::now() - chrono::Duration::hours(1);
        let recent_count_1h: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM events WHERE timestamp > ?1",
            params![one_hour_ago.to_rfc3339()],
            |r| r.get(0),
        )?;

        let mut stmt = self.conn.prepare(
            "SELECT tool, COUNT(*) as cnt FROM events GROUP BY tool ORDER BY cnt DESC"
        )?;
        let by_tool = stmt.query_map([], |r| {
            Ok(ToolCount { tool: r.get(0)?, count: r.get(1)? })
        })?.collect::<Result<Vec<_>, _>>()?;

        let mut stmt2 = self.conn.prepare(
            "SELECT event_type, COUNT(*) as cnt FROM events GROUP BY event_type ORDER BY cnt DESC"
        )?;
        let by_event_type = stmt2.query_map([], |r| {
            Ok(EventTypeCount { event_type: r.get(0)?, count: r.get(1)? })
        })?.collect::<Result<Vec<_>, _>>()?;

        Ok(EventStats { total, by_tool, by_event_type, recent_count_1h })
    }

    pub fn get_watch_paths(&self) -> Result<Vec<WatchPath>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, path, label, enabled FROM watch_paths ORDER BY path"
        )?;
        let paths = stmt.query_map([], |r| {
            Ok(WatchPath {
                id: r.get(0)?,
                path: r.get(1)?,
                label: r.get(2)?,
                enabled: r.get::<_, i32>(3)? != 0,
            })
        })?.collect::<Result<Vec<_>, _>>()?;
        Ok(paths)
    }

    pub fn add_watch_path(&self, path: &str, label: Option<&str>) -> Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO watch_paths (path, label) VALUES (?1, ?2)",
            params![path, label],
        )?;
        Ok(())
    }

    pub fn remove_watch_path(&self, path: &str) -> Result<()> {
        self.conn.execute("DELETE FROM watch_paths WHERE path = ?1", params![path])?;
        Ok(())
    }

    pub fn clear_events(&self) -> Result<i64> {
        let count: i64 = self.conn.query_row("SELECT COUNT(*) FROM events", [], |r| r.get(0))?;
        self.conn.execute("DELETE FROM events", [])?;
        Ok(count)
    }

    pub fn get_tools(&self) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT DISTINCT tool FROM events ORDER BY tool"
        )?;
        let tools = stmt.query_map([], |r| r.get(0))?
            .collect::<Result<Vec<String>, _>>()?;
        Ok(tools)
    }

    // ── Network events ────────────────────────────────────────────────────────

    pub fn insert_network_event(&self, ev: &NetworkEvent) -> Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO network_events
             (id, provider, tool, host, method, path, status_code, request_bytes, response_bytes, duration_ms, timestamp)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
            params![
                ev.id, ev.provider, ev.tool, ev.host, ev.method, ev.path,
                ev.status_code, ev.request_bytes, ev.response_bytes,
                ev.duration_ms, ev.timestamp.to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    pub fn get_network_events(&self, limit: i64, offset: i64) -> Result<Vec<NetworkEvent>> {
        let mut stmt = self.conn.prepare(
            "SELECT id,provider,tool,host,method,path,status_code,request_bytes,response_bytes,duration_ms,timestamp
             FROM network_events ORDER BY timestamp DESC LIMIT ?1 OFFSET ?2"
        )?;
        let evs = stmt.query_map(params![limit, offset], row_to_net)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(evs)
    }

    pub fn get_network_events_by_provider(&self, provider: &str, limit: i64, offset: i64) -> Result<Vec<NetworkEvent>> {
        let mut stmt = self.conn.prepare(
            "SELECT id,provider,tool,host,method,path,status_code,request_bytes,response_bytes,duration_ms,timestamp
             FROM network_events WHERE provider = ?1 ORDER BY timestamp DESC LIMIT ?2 OFFSET ?3"
        )?;
        let evs = stmt.query_map(params![provider, limit, offset], row_to_net)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(evs)
    }

    pub fn get_network_stats(&self) -> Result<NetworkStats> {
        let total_calls: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM network_events", [], |r| r.get(0)
        )?;
        let total_request_bytes: i64 = self.conn.query_row(
            "SELECT COALESCE(SUM(request_bytes),0) FROM network_events", [], |r| r.get(0)
        )?;
        let total_response_bytes: i64 = self.conn.query_row(
            "SELECT COALESCE(SUM(response_bytes),0) FROM network_events", [], |r| r.get(0)
        )?;

        let one_hour_ago = Utc::now() - chrono::Duration::hours(1);
        let recent_count_1h: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM network_events WHERE timestamp > ?1",
            params![one_hour_ago.to_rfc3339()], |r| r.get(0),
        )?;

        let mut stmt = self.conn.prepare(
            "SELECT provider, COUNT(*) as cnt,
                    COALESCE(SUM(request_bytes),0), COALESCE(SUM(response_bytes),0)
             FROM network_events GROUP BY provider ORDER BY cnt DESC"
        )?;
        let by_provider = stmt.query_map([], |r| {
            Ok(ProviderCount {
                provider: r.get(0)?,
                count: r.get(1)?,
                request_bytes: r.get(2)?,
                response_bytes: r.get(3)?,
            })
        })?.collect::<Result<Vec<_>, _>>()?;

        Ok(NetworkStats { total_calls, total_request_bytes, total_response_bytes, by_provider, recent_count_1h })
    }

    pub fn clear_network_events(&self) -> Result<i64> {
        let count: i64 = self.conn.query_row("SELECT COUNT(*) FROM network_events", [], |r| r.get(0))?;
        self.conn.execute("DELETE FROM network_events", [])?;
        Ok(count)
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WatchPath {
    pub id: i64,
    pub path: String,
    pub label: Option<String>,
    pub enabled: bool,
}

fn row_to_event(r: &rusqlite::Row) -> rusqlite::Result<FileEvent> {
    let ts_str: String = r.get(4)?;
    let timestamp = DateTime::parse_from_rfc3339(&ts_str)
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now());
    Ok(FileEvent {
        id: r.get(0)?,
        path: r.get(1)?,
        tool: r.get(2)?,
        event_type: r.get(3)?,
        timestamp,
        size_bytes: r.get(5)?,
    })
}

fn row_to_net(r: &rusqlite::Row) -> rusqlite::Result<NetworkEvent> {
    let ts_str: String = r.get(10)?;
    let timestamp = DateTime::parse_from_rfc3339(&ts_str)
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now());
    Ok(NetworkEvent {
        id: r.get(0)?,
        provider: r.get(1)?,
        tool: r.get(2)?,
        host: r.get(3)?,
        method: r.get(4)?,
        path: r.get(5)?,
        status_code: r.get(6)?,
        request_bytes: r.get(7)?,
        response_bytes: r.get(8)?,
        duration_ms: r.get(9)?,
        timestamp,
    })
}

fn db_path(app: &AppHandle) -> PathBuf {
    use tauri::Manager;
    app.path().app_data_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("events.db")
}
