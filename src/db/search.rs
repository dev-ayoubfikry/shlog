use rusqlite::Connection;
use crate::models::CommandRecord;

// Helper function to parse "5h", "30m", "2d" into SQLite modifiers
fn parse_time_modifier(time_str: &str) -> Option<String> {
    if time_str.is_empty() {
        return None;
    }

    let (num_str, unit) = time_str.split_at(time_str.len() - 1);
    let num: i64 = num_str.parse().ok()?;

    match unit {
        "m" => Some(format!("-{} minutes", num)),
        "h" => Some(format!("-{} hours", num)),
        "d" => Some(format!("-{} days", num)),
        _ => None,
    }
}

pub fn list_commands(
    conn: &Connection,
    limit: u32,
    time_filter: Option<&str>,
    regex_pattern: Option<&str>
) -> Result<Vec<CommandRecord>, String> {
    let mut query = String::from("SELECT id, timestamp, command, cwd, exit_code, host, shell FROM commands");
    let mut conditions = Vec::new();
    let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

    // 1. Handle Time filter (Put this first for SQL optimization)
    if let Some(t) = time_filter {
        if let Some(modifier) = parse_time_modifier(t) {
            conditions.push("timestamp >= DATETIME('now', ?)");
            params.push(Box::new(modifier));
        } else {
            return Err(format!("Invalid time format: {}. Use e.g., 5h, 30m, 2d", t));
        }
    }

    // 2. Handle Regex filter
    if let Some(p) = regex_pattern {
        conditions.push("command REGEXP ?");
        params.push(Box::new(p.to_string()));
    }

    if !conditions.is_empty() {
        query.push_str(" WHERE ");
        query.push_str(&conditions.join(" AND "));
    }

    // 3. Handle Limit directly in SQL!
    if limit > 0 {
        query.push_str(" ORDER BY id DESC LIMIT ?");
        params.push(Box::new(limit));
    } else {
        query.push_str(" ORDER BY id DESC");
    }

    let mut stmt = conn.prepare(&query).map_err(|e| e.to_string())?;

    // Execute query with params (rusqlite handles the ? placeholders automatically)
    let params_ref: Vec<&dyn rusqlite::ToSql> =
        params.iter().map(|p| p.as_ref()).collect();

    let rows = stmt
        .query_map(params_ref.as_slice(), |row| {
            Ok(CommandRecord {
                id: row.get(0)?,
                timestamp: row.get(1)?,
                command: row.get(2)?,
                cwd: row.get(3)?,
                exit_code: row.get(4)?,
                host: row.get(5)?,
                shell: row.get(6)?,
            })
        })
    .map_err(|e| e.to_string())?;

    let mut records = Vec::new();
    for row in rows {
        records.push(row.map_err(|e| e.to_string())?);
    }

    Ok(records)
}
