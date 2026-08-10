use crate::db::{connection, create};
use crate::models::CommandPayload;

pub fn execute(cmd: String, cwd: String, exit: i32, host: String, shell: String) {
    let payload = CommandPayload {
        command: cmd,
        cwd,
        exit_code: exit,
        host,
        shell,
    };

    match connection::init_db() {
        Ok(conn) => {
            // The create module will automatically check the ignore list
            if let Err(e) = create::insert_command(&conn, &payload) {
                eprintln!("Logger Error: {}", e);
            }
        }
        Err(e) => eprintln!("Logger DB Init Error: {}", e),
    }
}
