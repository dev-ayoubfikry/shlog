use crate::db::{connection, ignore};

pub fn execute_add(pattern: String) {
    match connection::init_db() {
        Ok(conn) => {
            match ignore::add_pattern(&conn, &pattern) {
                Ok(_) => println!("Added '{}' to ignore list.", pattern),
                Err(e) => eprintln!("Error: {}", e),
            }
        }
        Err(e) => eprintln!("DB Error: {}", e),
    }
}

pub fn execute_remove(pattern: String) {
    match connection::init_db() {
        Ok(conn) => {
            match ignore::remove_pattern(&conn, &pattern) {
                Ok(rows) => {
                    if rows > 0 {
                        println!("Removed '{}' from ignore list.", pattern);
                    } else {
                        println!("Pattern '{}' not found in ignore list.", pattern);
                    }
                },
                Err(e) => eprintln!("Error: {}", e),
            }
        }
        Err(e) => eprintln!("DB Error: {}", e),
    }
}

pub fn execute_list() {
    match connection::init_db() {
        Ok(conn) => {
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
        Err(e) => eprintln!("DB Error: {}", e),
    }
}
