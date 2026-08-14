use crate::db::{connection, delete};

pub fn execute(pattern: Option<String>, all: bool, last: Option<u32>, time: Option<String>) {
    let conn = match connection::init_db() {
        Ok(c) => c,
        Err(e) => return eprintln!("DB Error: {}", e),
    };

    // Because of Clap's conflicts_with, if `all` is true, `pattern` is guaranteed to be None.
    let result = if all {
        // shlog delete --all
        delete::delete_all(&conn)
    } else if let Some(p) = pattern {
        if let Some(n) = last {
            // shlog delete "pattern" --last 3
            delete::delete_last_matching(&conn, &p, n)
        } else if let Some(t) = time {
            // shlog delete "pattern" --time 5h
            delete::delete_by_pattern_and_time(&conn, &p, &t)
        } else {
            // shlog delete "pattern" (deletes all matching the pattern)
            delete::delete_by_pattern(&conn, &p)
        }
    } else {
        return eprintln!("Invalid arguments. Usage:\n  shlog delete --all\n  shlog delete \"pattern\"\n  shlog delete \"pattern\" --last 3\n  shlog delete \"pattern\" --time 5h");
    };

    match result {
        Ok(count) => println!("Deleted {} records.", count),
        Err(e) => eprintln!("Error: {}", e),
    }
}
