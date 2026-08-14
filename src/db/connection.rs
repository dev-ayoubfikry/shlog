use rusqlite::Connection;
use rusqlite::functions::FunctionFlags;
use crate::config::get_db_path;

// Embed the SQL file at compile time
const SCHEMA_SQL: &str = include_str!("../sql/schema.sql");

pub fn init_db() -> Result<Connection, String> {
    let db_path = get_db_path();
    let conn = Connection::open(db_path)
        .map_err(|e| format!("Failed to open DB: {}", e))?;

    conn.pragma_update(None, "journal_mode", "WAL")
        .map_err(|e| format!("Pragma error: {}", e))?;
    conn.pragma_update(None, "busy_timeout", 2000)
        .map_err(|e| format!("Pragma error: {}", e))?;

    // Register custom REGEXP function
    conn.create_scalar_function(
        "regexp",
        2,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC,
        |ctx| {
            let pattern = ctx.get::<String>(0)?;
            let text = ctx.get::<String>(1)?;

            let re = regex::Regex::new(&pattern)
                .map_err(|e| {
                    rusqlite::Error::UserFunctionError(format!("Invalid regex '{}': {}", pattern, e).into())
                })?;

            Ok(re.is_match(&text))
        },
    )
    .map_err(|e| format!("Failed to register regexp function: {}", e))?;

    // Execute the entire schema file at once
    conn.execute_batch(SCHEMA_SQL)
        .map_err(|e| format!("Schema initialization error: {}", e))?;

    Ok(conn)
}
