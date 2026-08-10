use rusqlite::Connection;

pub fn create_table(conn: &Connection) -> Result<(), String> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS commands (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            timestamp DATETIME DEFAULT CURRENT_TIMESTAMP,
            command TEXT NOT NULL,
            cwd TEXT NOT NULL,
            exit_code INTEGER NOT NULL,
            host TEXT NOT NULL,
            shell TEXT NOT NULL
        )",
        [],
    ).map_err(|e| format!("Create commands table error: {}", e))?;

    Ok(())
}
