use std::path::PathBuf;

use rusqlite::Connection;
use serde_json::Value;

use super::cache::{self, CachedFile, ScanStats};
use super::{json_u64, local_ymd_millis, RawUse};
use crate::types::{Source, TokenBucket};

pub fn scan(stats: &ScanStats) -> Vec<RawUse> {
    let Some(db) = db_path() else {
        return Vec::new();
    };
    cache::map_file(
        &db,
        Source::Opencode,
        stats,
        |p| {
            let conn = Connection::open_with_flags(
                p,
                rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY
                    | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
            )
            .ok()?;
            let mut out = Vec::new();
            pull_table(&conn, "SELECT data FROM message", &mut out);
            pull_table(
                &conn,
                "SELECT data FROM session_message WHERE type = 'assistant'",
                &mut out,
            );
            Some(CachedFile::from_events(out))
        },
        |blob| blob.events,
    )
    .unwrap_or_default()
}

fn db_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from)?;
    let dir = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".local/share"))
        .join("opencode");
    let default = dir.join("opencode.db");
    if default.is_file() {
        return Some(default);
    }
    None
}

fn pull_table(conn: &Connection, sql: &str, out: &mut Vec<RawUse>) {
    let Ok(mut stmt) = conn.prepare(sql) else {
        return;
    };
    let Ok(rows) = stmt.query_map([], |row| row.get::<_, String>(0)) else {
        return;
    };
    for data in rows.flatten() {
        if let Some(ev) = parse_message(&data) {
            out.push(ev);
        }
    }
}

fn parse_message(data: &str) -> Option<RawUse> {
    let v: Value = serde_json::from_str(data).ok()?;
    if v.get("role").and_then(|r| r.as_str()) == Some("user") {
        return None;
    }
    let tokens = v.get("tokens")?;
    let cache = tokens.get("cache");
    let bucket = TokenBucket::new(
        json_u64(tokens, "input"),
        json_u64(tokens, "output"),
        cache.map(|c| json_u64(c, "read")).unwrap_or(0),
        cache.map(|c| json_u64(c, "write")).unwrap_or(0),
    );
    if bucket.input == 0 && bucket.output == 0 && bucket.cache_read == 0 && bucket.cache_write == 0
    {
        return None;
    }
    let model = v
        .get("modelID")
        .or_else(|| v.pointer("/model/id"))
        .and_then(|m| m.as_str())?
        .to_string();
    let created = v
        .pointer("/time/created")
        .and_then(|t| t.as_i64())
        .or_else(|| v.get("time_created").and_then(|t| t.as_i64()))?;
    let date = local_ymd_millis(created)?;
    Some(RawUse {
        date,
        source: Source::Opencode,
        model,
        tokens: bucket,
        id: v.get("id").and_then(|x| x.as_str()).map(str::to_string),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_tokens_once_and_skips_user() {
        let assistant = r#"{"id":"m1","role":"assistant","modelID":"kimi-k3","tokens":{"input":100,"output":20,"cache":{"read":40,"write":5}},"time":{"created":1785630021437}}"#;
        let user = r#"{"id":"m0","role":"user","modelID":"kimi-k3","tokens":{"input":100,"output":20},"time":{"created":1785630021437}}"#;
        let ev = parse_message(assistant).unwrap();
        assert_eq!(ev.tokens.input, 100);
        assert_eq!(ev.tokens.output, 20);
        assert_eq!(ev.tokens.cache_read, 40);
        assert_eq!(ev.tokens.cache_write, 5);
        assert!(parse_message(user).is_none());
    }
}
