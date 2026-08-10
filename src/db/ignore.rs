use rusqlite::Connection;

pub fn add_pattern(conn: &Connection, pattern: &str) -> Result<(), String> {
    conn.execute(
        "INSERT OR IGNORE INTO ignored_commands (pattern) VALUES (?1)",
        [pattern]
    ).map_err(|e| format!("Insert ignore error: {}", e))?;
    Ok(())
}

pub fn remove_pattern(conn: &Connection, pattern: &str) -> Result<usize, String> {
    conn.execute(
        "DELETE FROM ignored_commands WHERE pattern = ?1",
        [pattern]
    ).map_err(|e| format!("Delete ignore error: {}", e))
}

pub fn get_all_patterns(conn: &Connection) -> Result<Vec<String>, String> {
    let mut stmt = conn.prepare("SELECT pattern FROM ignored_commands")
        .map_err(|e| e.to_string())?;

    let rows = stmt.query_map([], |row| row.get(0))
        .map_err(|e| e.to_string())?;

    let mut patterns = Vec::new();
    for row in rows {
        if let Ok(p) = row {
            patterns.push(p);
        }
    }
    Ok(patterns)
}

// --- ADD THIS NEW FUNCTION ---
/// Checks if a given command matches any of the ignored patterns in the database.
pub fn is_ignored(conn: &Connection, command: &str) -> Result<bool, String> {
    let patterns = get_all_patterns(conn)?;
    let cmd_lower = command.to_lowercase();

    for pattern in patterns {
        let p_lower = pattern.to_lowercase();
        if cmd_lower.starts_with(&p_lower) || cmd_lower.contains(&p_lower) {

            return Ok(true);
        }
    }

    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    fn setup_test_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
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
        ).unwrap();

        conn.execute (
            "CREATE TABLE IF NOT EXISTS ignored_commands (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                pattern TEXT NOT NULL UNIQUE
            )",
            [],
        ).unwrap();
        conn
    }

    #[test]
    fn test_ignore_matching() {
        let conn = setup_test_db();
        add_pattern(&conn, "cargo").unwrap();
        add_pattern(&conn, "git commit").unwrap();

        assert!(is_ignored(&conn, "cargo build").unwrap());
        assert!(is_ignored(&conn, "cargo").unwrap());
        assert!(is_ignored(&conn, "git commit -m 'test'").unwrap());
        assert!(!is_ignored(&conn, "git status").unwrap());
    }
}
