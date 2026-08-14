use rusqlite::Connection;

// Helper function to parse "5h", "30m", "2d" into SQLite modifiers
fn parse_time_modifier(time_str: &str) -> Result<String, String> {
    if time_str.is_empty() {
        return Err("Time string is empty".to_string());
    }

    let (num_str, unit) = time_str.split_at(time_str.len() - 1);
    let num: i64 = num_str.parse().map_err(|_| format!("Invalid number in time: {}", num_str))?;

    match unit {
        "m" => Ok(format!("-{} minutes", num)),
        "h" => Ok(format!("-{} hours", num)),
        "d" => Ok(format!("-{} days", num)),
        _ => Err(format!("Invalid time unit: {}. Use m, h, or d", unit)),
    }
}

/// Delete ALL records
pub fn delete_all(conn: &Connection) -> Result<usize, String> {
    let rows = conn.execute("DELETE FROM commands", [])
        .map_err(|e| format!("Delete error: {}", e))?;
    conn.execute("VACUUM", []).map_err(|e| format!("Vacuum error: {}", e))?;
    Ok(rows)
}

/// Delete ALL records matching a regex pattern
pub fn delete_by_pattern(conn: &Connection, pattern: &str) -> Result<usize, String> {
    let rows = conn.execute("DELETE FROM commands WHERE command REGEXP ?1", [pattern])
        .map_err(|e| format!("Delete error: {}", e))?;
    conn.execute("VACUUM", []).map_err(|e| format!("Vacuum error: {}", e))?;
    Ok(rows)
}

/// Delete the last N records matching a regex pattern
pub fn delete_last_matching(conn: &Connection, pattern: &str, limit: u32) -> Result<usize, String> {
    // We use a subquery to find the IDs of the last N matches, then delete them
    let query = "DELETE FROM commands WHERE id IN (
        SELECT id FROM commands WHERE command REGEXP ?1 ORDER BY id DESC LIMIT ?2
    )";
    let rows = conn.execute(query, rusqlite::params![pattern, limit])
        .map_err(|e| format!("Delete error: {}", e))?;
    conn.execute("VACUUM", []).map_err(|e| format!("Vacuum error: {}", e))?;
    Ok(rows)
}

/// Delete records matching a regex pattern within a specific time frame
pub fn delete_by_pattern_and_time(conn: &Connection, pattern: &str, time_str: &str) -> Result<usize, String> {
    let modifier = parse_time_modifier(time_str)?;
    let query = "DELETE FROM commands WHERE command REGEXP ?1 AND timestamp >= DATETIME('now', ?2)";
    let rows = conn.execute(query, rusqlite::params![pattern, modifier])
        .map_err(|e| format!("Delete error: {}", e))?;
    conn.execute("VACUUM", []).map_err(|e| format!("Vacuum error: {}", e))?;
    Ok(rows)
}
