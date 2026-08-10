use clap::{Parser, Subcommand};
use shell_logger::commands;

#[derive(Parser)]
#[command(name = "shlog")]
#[command(about = "Shell command logger", long_about = None)]

struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Log {
        #[arg(long)]
        cmd: String,
        #[arg(long)]
        cwd: String,
        #[arg(long)]
        exit: i32,
        #[arg(long)]
        host: String,
        #[arg(long)]
        shell: String,
    },

    Init {
        shell: String,
    },

    List {
        #[arg(long)]
        today: bool,
        #[arg(long)]
        yesterday: bool,
        #[arg(long, value_name = "REGEX")]
        search: Option<String>,
        #[arg(long, default_value_t = 20)]
        limit: u32,
    },

    Delete {
        #[arg(long, value_name = "DURATION")]
        older_than: Option<String>,
        #[arg(long)]
        all: bool,
    },

    Ignore {
        #[command(subcommand)]
        action: IgnoreAction,
    },

}

// --- ADD THIS ENUM ---
#[derive(Subcommand)]
enum IgnoreAction {

    Add {
        pattern: String,
    },

    Remove {
        pattern: String,
    },

    List,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Log { cmd, cwd, exit, host, shell } => {
            commands::log::execute(cmd, cwd, exit, host, shell);
        }
        Commands::Init { shell } => {
            commands::init::execute(shell);
        }
        Commands::List { today, yesterday, search, limit } => {
            commands::list::execute(today, yesterday, search, limit);
        }
        Commands::Delete { older_than, all } => {
            commands::delete::execute(older_than, all);
        }
        Commands::Ignore { action } => {
            match action {
                IgnoreAction::Add { pattern } => commands::ignore::execute_add(pattern),
                IgnoreAction::Remove { pattern } => commands::ignore::execute_remove(pattern),
                IgnoreAction::List => commands::ignore::execute_list(),
            }
        }
    }
}
