use rusqlite::Connection;

pub fn get_total_commands(conn: &Connection) -> Result<i64, String> {
    conn.query_row("SELECT COUNT(*) FROM commands", [], |row| row.get(0))
        .map_err(|e| format!("Stats error: {}", e))
}
