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

    /// List recent commands
    List {
        /// Show all commands (ignore limit)
        #[arg(long, conflicts_with = "limit")] // <--- ADD THIS
        all: bool,

        /// Limit the number of results (default: 20)
        #[arg(long, default_value_t = 20)]
        limit: u32,

        /// Filter by time (e.g., "5h", "30m", "2d")
        #[arg(long)]
        time: Option<String>,
    },

    /// Search commands using a regular expression
    Search {
        /// The regex pattern to search for
        pattern: String,

        /// Show all matching commands (ignore limit)
        #[arg(long, conflicts_with = "limit")] // <--- ADD THIS
        all: bool,

        /// Limit the number of results (default: 20)
        #[arg(long, default_value_t = 20)]
        limit: u32,

        /// Filter by time (e.g., "5h", "30m", "2d")
        #[arg(long)]
        time: Option<String>,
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

#[derive(Subcommand)]
enum IgnoreAction {
    Add { pattern: String },
    Remove { pattern: String },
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
        Commands::List { all, limit, time } => {
            commands::list::execute(all, limit, time);
        }
        Commands::Search { pattern, all, limit, time } => {
            commands::search::execute(pattern, all, limit, time);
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
