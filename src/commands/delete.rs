use crate::db::{connection, delete};

pub fn execute(older_than: Option<String>, all: bool) {
    if all {
        match connection::init_db() {
            Ok(conn) => {
                match delete::delete_all(&conn) {
                    Ok(count) => println!("Deleted {} records.", count),
                    Err(e) => eprintln!("Error: {}", e),
                }
            }
            Err(e) => eprintln!("DB Error: {}", e),
        }
        return;
    }

    if let Some(duration) = older_than {
        // Parse strings like "30d" or "15d"
        if let Some(days_str) = duration.strip_suffix('d') {
            if let Ok(days) = days_str.parse::<u32>() {
                match connection::init_db() {
                    Ok(conn) => {
                        match delete::delete_older_than_days(&conn, days) {
                            Ok(count) => println!("Deleted {} records older than {} days.", count, days),
                            Err(e) => eprintln!("Error: {}", e),
                        }
                    }
                    Err(e) => eprintln!("DB Error: {}", e),
                }
            } else {
                eprintln!("Invalid duration format. Use a number followed by 'd' (e.g., 30d).");
            }
        } else {
            eprintln!("Invalid duration format. Use a number followed by 'd' (e.g., 30d).");
        }
    } else {
        eprintln!("Please specify what to delete. Use '--all' or '--older-than 30d'.");
    }
}
