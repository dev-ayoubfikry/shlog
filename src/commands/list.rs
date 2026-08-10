use regex::Regex;
use colored::*;
use std::env;
use crate::db::{connection, search};

pub fn execute(today: bool, yesterday: bool, search_regex: Option<String>, limit: u32) {
    match connection::init_db() {
        Ok(conn) => {
            match search::list_commands(&conn, today, yesterday, limit) {
                Ok(records) => {
                    let regex_filter = match search_regex {
                        Some(s) => Regex::new(&s).ok(),
                        None => None,
                    };

                    let home_dir = env::var("HOME").unwrap_or_default();
                    let mut count = 0;

                    for rec in records {
                        if let Some(ref re) = regex_filter {
                            if !re.is_match(&rec.command) {
                                continue;
                            }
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
                        if count >= limit {
                            break;
                        }
                    }

                    if count == 0 {
                        println!("{}", "No matching commands found.".italic());
                    }
                }
                Err(e) => eprintln!("Search Error: {}", e),
            }
        }
        Err(e) => eprintln!("DB Error: {}", e),
    }
}
