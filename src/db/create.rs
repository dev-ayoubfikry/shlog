use rusqlite::Connection;
use crate::models::CommandPayload;
use crate::db::ignore;

pub fn insert_command(conn: &Connection, payload: &CommandPayload) -> Result<(), String> {
    // 1. Check if ignored. If true, return early. If error, propagate it.
    if ignore::is_ignored(conn, &payload.command)? {
        return Ok(());
    }

    // 2. If not ignored, proceed to insert
    conn.execute(
        "INSERT INTO commands (command, cwd, exit_code, host, shell) VALUES (?, ?, ?, ?, ?)",
        rusqlite::params![
            payload.command,
            payload.cwd,
            payload.exit_code,
            payload.host,
            payload.shell
        ],
    ).map_err(|e| format!("Insert error: {}", e))?;

    Ok(())
}
