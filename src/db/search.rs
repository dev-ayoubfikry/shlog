use rusqlite::Connection;
use crate::models::CommandRecord;

fn parse_time_modifier(time_str: &str) -> Option<String> {
    if time_str.is_empty() {
        return None;
    }

    let (num_str, unit) = time_str.split_at(time_str.len() - 1);

    let num: u64 = num_str.parse().ok()?;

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
) -> Result<Vec<CommandRecord>, String> {
    let mut query = String::from(
        "SELECT id, timestamp, command, cwd, exit_code, host, shell
         FROM commands"
    );

    let modifier = if let Some(filter) = time_filter {
        let modifier = parse_time_modifier(filter)
            .ok_or_else(|| {
                format!(
                    "Invalid time format: {}. Use e.g., 5h, 30m, 2d",
                    filter
                )
            })?;

        query.push_str(" WHERE timestamp >= DATETIME('now', ?1)");

        Some(modifier)
    } else {
        None
    };

    query.push_str(" ORDER BY id DESC");

    if limit > 0 {
        query.push_str(&format!(" LIMIT {}", limit));
    }

    let mut stmt = conn
        .prepare(&query)
        .map_err(|e| e.to_string())?;

    let mut records = Vec::new();

    if let Some(modifier) = modifier {
        let rows = stmt
            .query_map(rusqlite::params![modifier], map_row)
            .map_err(|e| e.to_string())?;

        for row in rows {
            records.push(row.map_err(|e| e.to_string())?);
        }
    } else {
        let rows = stmt
            .query_map([], map_row)
            .map_err(|e| e.to_string())?;

        for row in rows {
            records.push(row.map_err(|e| e.to_string())?);
        }
    }

    Ok(records)
}

fn map_row(row: &rusqlite::Row) -> rusqlite::Result<CommandRecord> {
    Ok(CommandRecord {
        id: row.get(0)?,
        timestamp: row.get(1)?,
        command: row.get(2)?,
        cwd: row.get(3)?,
        exit_code: row.get(4)?,
        host: row.get(5)?,
        shell: row.get(6)?,
    })
}
