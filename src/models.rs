use serde::{Serialize, Deserialize};
use chrono::NaiveDateTime;

// What the 'log' command receives from the shell hook and inserts into the DB
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandPayload {
    pub command: String,
    pub cwd: String,
    pub exit_code: i32,
    pub host: String,
    pub shell: String,
}

// How a row looks when we read it back from the DB (used by 'list')
#[derive(Debug, Serialize, Deserialize)]
pub struct CommandRecord {
    pub id: i32,
    pub timestamp: NaiveDateTime,
    pub command: String,
    pub cwd: String,
    pub exit_code: i32,
    pub host: String,
    pub shell: String,
}
