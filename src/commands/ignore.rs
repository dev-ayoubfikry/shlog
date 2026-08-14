use crate::db::{connection, ignore};

pub fn execute_add(patterns: Vec<String>) {
    let conn = match connection::init_db() {
        Ok(c) => c,
        Err(e) => return eprintln!("DB Error: {}", e),
    };

    for pattern in patterns {
        match ignore::add_pattern(&conn, &pattern) {
            Ok(_) => println!("Added '{}' to ignore list.", pattern),
            Err(e) => eprintln!("Error adding '{}': {}", pattern, e),
        }
    }
}

pub fn execute_delete(patterns: Vec<String>) {
    let conn = match connection::init_db() {
        Ok(c) => c,
        Err(e) => return eprintln!("DB Error: {}", e),
    };

    for pattern in patterns {
        match ignore::remove_pattern(&conn, &pattern) {
            Ok(rows) => {
                if rows > 0 {
                    println!("Removed '{}' from ignore list.", pattern);
                } else {
                    println!("Pattern '{}' not found in ignore list.", pattern);
                }
            },
            Err(e) => eprintln!("Error removing '{}': {}", pattern, e),
        }
    }
}

pub fn execute_list() {
    let conn = match connection::init_db() {
        Ok(c) => c,
        Err(e) => return eprintln!("DB Error: {}", e),
    };

    match ignore::get_all_patterns(&conn) {
        Ok(patterns) => {
            if patterns.is_empty() {
                println!("Ignore list is empty.");
            } else {
                println!("Ignored commands:");
                for p in patterns {
                    println!("- {}", p);
                }
            }
        },
        Err(e) => eprintln!("Error: {}", e),
    }
}
