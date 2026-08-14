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
        #[arg(long, conflicts_with = "limit")]
        all: bool,
        #[arg(long, default_value_t = 50)]
        limit: u32,
        #[arg(long, value_name = "TIME")]
        time: Option<String>,
    },

    /// Search commands using a regular expression
    Search {
        #[arg(value_name = "PATTERN")]
        pattern: String,
        #[arg(long, conflicts_with = "limit")]
        all: bool,
        #[arg(long, default_value_t = 50)]
        limit: u32,
        #[arg(long, value_name = "TIME")]
        time: Option<String>,
    },

    /// Delete logged commands
    Delete {
        #[arg(value_name = "PATTERN")]
        pattern: Option<String>,
        #[arg(long, conflicts_with_all = ["pattern", "last", "time"])]
        all: bool,
        #[arg(long, value_name = "N", conflicts_with_all = ["all", "time"])]
        last: Option<u32>,
        #[arg(long, value_name = "TIME", conflicts_with_all = ["all", "last"])]
        time: Option<String>,
    },

    /// Manage ignored commands
    Ignore {
        #[command(subcommand)]
        action: IgnoreAction,
    },
}

// --- ADD THIS ENUM ---
#[derive(Subcommand)]
enum IgnoreAction {
    /// Add one or more patterns to the ignore list
    Add {
        /// Patterns to add (e.g., "ls" "cd" "pwd")
        patterns: Vec<String>,
    },
    /// Delete one or more patterns from the ignore list
    Delete {
        /// Patterns to remove
        patterns: Vec<String>,
    },
    /// List all ignored patterns
    List,
}
// ---------------------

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
        Commands::Delete { pattern, all, last, time } => {
            commands::delete::execute(pattern, all, last, time);
        }
        // --- UPDATE THIS MATCH ARM ---
        Commands::Ignore { action } => {
            match action {
                IgnoreAction::Add { patterns } => commands::ignore::execute_add(patterns),
                IgnoreAction::Delete { patterns } => commands::ignore::execute_delete(patterns),
                IgnoreAction::List => commands::ignore::execute_list(),
            }
        }
        // -----------------------------
    }
}
