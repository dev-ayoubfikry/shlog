use rusqlite::Connection;

pub fn create_table(conn: &Connection) -> Result<(), String> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS ignored_commands (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            pattern TEXT NOT NULL UNIQUE
        )",
        [],
    ).map_err(|e| format!("Create ignored_commands table error: {}", e))?;

    Ok(())
}
