use regex::Regex;
use colored::*;
use crate::db::{connection, search};

pub fn execute(pattern: String, all: bool, limit: u32, time: Option<String>) {
    let conn = match connection::init_db() {
        Ok(c) => c,
        Err(e) => return eprintln!("DB Error: {}", e),
    };

    // Compile the regex pattern
    let re = match Regex::new(&pattern) {
        Ok(r) => r,
        Err(e) => return eprintln!("Invalid Regex: {}", e),
    };

    let db_limit = if all { 0 } else { limit };

    let records = match search::list_commands(&conn, db_limit, time.as_deref()) {
        Ok(r) => r,
        Err(e) => return eprintln!("Search Error: {}", e),
    };

    let home_dir = dirs::home_dir()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();

    let mut count = 0;

    for rec in records {
        // If the regex doesn't match, skip this record
        if !re.is_match(&rec.command) {
            continue;
        }

        let date_str = rec.timestamp.format("%b %d %H:%M").to_string();
        let cwd_display = rec.cwd.replace(&home_dir, "~");

        let exit_str = if rec.exit_code == 0 {
            "✔".green()
        } else {
            format!("✖ {}", rec.exit_code).red()
        };

        println!("{} {} {} {} {}",
            date_str.blue(),
            exit_str,
            format!("[{}]", cwd_display).yellow(),
            rec.shell.purple(),
            rec.command.white().bold()
        );

        count += 1;
    }

    if count == 0 {
        println!("{}", "No matching commands found.".italic());
    }
}
