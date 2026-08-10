use rusqlite::Connection;
use crate::config::get_db_path;
use super::tables::{commands, ignored_commands};

pub fn init_db() -> Result<Connection, String> {
    let db_path = get_db_path();

    let conn = Connection::open(db_path)
        .map_err(|e| format!("Failed to open DB: {}", e))?;

    conn.pragma_update(None, "journal_mode", "WAL")
        .map_err(|e| format!("Pragma error: {}", e))?;
    conn.pragma_update(None, "busy_timeout", 2000)
        .map_err(|e| format!("Pragma error: {}", e))?;

    // Initialize tables using the separated modules
    commands::create_table(&conn)?;
    ignored_commands::create_table(&conn)?;

    Ok(conn)
}
