use std::path::PathBuf;

/// Returns the path to the SQLite database file.
/// Defaults to ~/.local/share/shell-logger/commands.db on Linux.
pub fn get_db_path() -> PathBuf {
    let mut path = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
    path.push("shell-logger");
    std::fs::create_dir_all(&path).ok();
    path.push("commands.db");
    path
}
