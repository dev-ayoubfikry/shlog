use rusqlite::Connection;

pub fn delete_older_than_days(conn: &Connection, days: u32) -> Result<usize, String> {
    // SQLite uses modifiers like '-30 days'
    let modifier = format!("-{} days", days);
    let rows = conn.execute(
        "DELETE FROM commands WHERE timestamp < DATETIME('now', ?1)",
        [&modifier]
    ).map_err(|e| format!("Delete error: {}", e))?;

    // Reclaim disk space after deleting
    conn.execute("VACUUM", []).map_err(|e| format!("Vacuum error: {}", e))?;

    Ok(rows)
}

pub fn delete_all(conn: &Connection) -> Result<usize, String> {
    let rows = conn.execute("DELETE FROM commands", [])
        .map_err(|e| format!("Delete error: {}", e))?;

    // Reclaim disk space after deleting
    conn.execute("VACUUM", []).map_err(|e| format!("Vacuum error: {}", e))?;

    Ok(rows)
}
