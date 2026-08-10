use rusqlite::Connection;
use crate::models::CommandRecord;

pub fn list_commands(conn: &Connection, today: bool, yesterday: bool, limit: u32) -> Result<Vec<CommandRecord>, String> {
    let mut query = String::from("SELECT id, timestamp, command, cwd, exit_code, host, shell FROM commands");
    let mut conditions = Vec::new();

    if today {
        conditions.push("DATE(timestamp) = DATE('now')");
    } else if yesterday {
        conditions.push("DATE(timestamp) = DATE('now', '-1 day')");
    }

    if !conditions.is_empty() {
        query.push_str(" WHERE ");
        query.push_str(&conditions.join(" AND "));
    }

    let db_limit = if limit < 1000 { 1000 } else { limit * 2 };
    query.push_str(&format!(" ORDER BY id DESC LIMIT {}", db_limit));

    let mut stmt = conn.prepare(&query).map_err(|e| e.to_string())?;
    let rows = stmt.query_map([], |row| {
        Ok(CommandRecord {
            id: row.get(0)?,
            timestamp: row.get(1)?,
            command: row.get(2)?,
            cwd: row.get(3)?,
            exit_code: row.get(4)?,
            host: row.get(5)?,
            shell: row.get(6)?,
        })
    }).map_err(|e| e.to_string())?;

    let mut records = Vec::new();
    for row in rows {
        if let Ok(r) = row {
            records.push(r);
        }
    }

    Ok(records)
}
