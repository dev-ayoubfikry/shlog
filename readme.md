# shlog

A lightweight command-line tool for logging and managing shell commands.

`shlog` integrates with **Zsh** and **Bash** to automatically record executed commands in a local SQLite database. It provides a simple CLI for browsing, searching, ignoring, and deleting command history.

The goal is simple: **keep a searchable history of the commands you actually use, without relying only on the shell's history.**

## Features

* 📝 Automatically log shell commands
* 📋 List recent commands
* 🔍 Search commands using regular expressions
* 📅 Filter commands by date
* 🚫 Ignore unwanted commands or patterns
* 🗑️ Delete old commands
* 💥 Wipe the entire command database
* 💾 Local SQLite storage
* 🐚 Zsh and Bash integration
* ⚡ Lightweight Rust CLI
* 🔒 No external service or account required

## Dependencies

### Runtime

* Linux
* SQLite
* Zsh or Bash

### Build

* Rust
* Cargo
* SQLite development libraries

### Built with

* **Rust** — CLI and application logic
* **rusqlite** — SQLite database access
* **SQLite** — local command storage
* **Bash** — installation script

## Installation

The easiest way to install `shlog` is with the included installation script.

<details>
    <summary>
        <strong>Quick installation</strong>
    </summary>
    Clone the repository:

```bash
git clone https://github.com/dev-ayoubfikry/shlog.git
cd shlog
```

Run the installer:

```bash
./install.sh
```

If the script isn't executable:

```bash
chmod +x install.sh
./install.sh
```

The installer will:

1. Build `shlog` in release mode.
2. Install the binary to `/usr/local/bin/shlog`.
3. Detect your current shell.
4. Add the appropriate shell integration to `~/.zshrc` or `~/.bashrc`.
5. Prevent duplicate hooks from being added.

After installation, restart your terminal or reload your shell:

```bash
source ~/.zshrc
```

or:

```bash
source ~/.bashrc
```

Verify the installation:

```bash
shlog --help
```

</details>

<details>
<summary><strong>Manual installation</strong></summary>

Build `shlog` from source:

```bash
cargo build --release
```

Install the binary:

```bash
sudo install -m 755 target/release/shlog /usr/local/bin/shlog
```

Then add the shell integration manually.

### Zsh

Add this to `~/.zshrc`:

```zsh
eval "$(shlog init zsh)"
```

Then reload Zsh:

```bash
source ~/.zshrc
```

### Bash

Add this to `~/.bashrc`:

```bash
eval "$(shlog init bash)"
```

Then reload Bash:

```bash
source ~/.bashrc
```

Verify the installation:

```bash
shlog --help
```

</details>


## Shell Integration

Once installed, `shlog` automatically hooks into your shell.

For Zsh, `shlog` uses shell hooks to capture commands before and after execution.

For Bash, `shlog` uses `PROMPT_COMMAND` to capture executed commands.

The shell integration collects information such as:

```text
command
working directory
exit code
hostname
shell
timestamp
```

The command is then stored locally in SQLite unless it matches an ignored pattern.

## Commands

### List commands

Show all logged commands:

shlog list --all

Limit results

Use --limit to specify how many commands to display (default: 20):

shlog list --limit 50
Show all commands


Filter by time

Use --time to show commands logged within a specific period.

Supported units:

m — minutes
h — hours
d — days

For example:

shlog list --time 30m
shlog list --time 6h
shlog list --time 3d

You can combine --time with --limit:

shlog list --time 3d --limit 50

Or with --all:

shlog list --time 3d --all
Search commands

Search logged commands using a regular expression:

shlog search "docker.*build"

For example, this can match:

docker build .
docker compose build
docker build -t my-app .

Search results can also be filtered using --limit, --all, and --time.

Limit search results
shlog search "docker" --limit 50
Search all commands
shlog search "docker" --all
Search within a time period
shlog search "docker" --time 3d

Options can be combined:

shlog search "docker.*build" --time 7d --limit 50

Or:

shlog search "docker.*build" --time 7d --all
Ignore Commands

Some commands aren't useful to keep in your command history.

You can add patterns to the ignore list.

Add an ignored pattern
shlog ignore add "ls"

You can also ignore commands starting with a specific pattern:

shlog ignore add "export "

Once a pattern is added, matching commands won't be stored.

List ignored patterns
shlog ignore list
Remove an ignored pattern
shlog ignore remove "ls"
Delete Commands
Delete all commands

Use --all to permanently remove all logged commands:

shlog delete --all

This removes all logged commands and reclaims the database storage.

Warning: --all permanently deletes all logged commands.

Example Workflow
# View recent commands
shlog list

# View the last 50 commands
shlog list --limit 50

# View all commands
shlog list --all

# View commands from the last 3 days
shlog list --time 3d

# View the last 50 commands from the last 3 days
shlog list --time 3d --limit 50

# Search command history
shlog search "docker.*build"

# Search the last 50 matching commands
shlog search "docker" --limit 50

# Search all matching commands
shlog search "docker" --all

--all

## Database

`shlog` stores command history locally using SQLite.

Each command record contains:

| Field       | Description                       |
| ----------- | --------------------------------- |
| `id`        | Unique command ID                 |
| `timestamp` | Time the command was logged       |
| `command`   | Executed command                  |
| `cwd`       | Working directory                 |
| `exit_code` | Command exit status               |
| `host`      | Hostname                          |
| `shell`     | Shell used to execute the command |

Ignored patterns are stored separately and checked before a command is inserted.

## Architecture

The v1 architecture is intentionally simple:

```text
                ┌──────────────┐
                │     Zsh      │
                │    / Bash    │
                └──────┬───────┘
                       │
                       ▼
                Shell Integration
                       │
                       ▼
                    shlog
                       │
                       ▼
                 Ignore Check
                  /         \
             ignored       allowed
                │             │
                ▼             ▼
             discard       SQLite
                              │
                    ┌─────────┼─────────┐
                    ▼         ▼         ▼
                   list     ignore    delete
```

## Project Structure

The project roughly follows this structure:

```text
shlog/
├── src/
│   ├── main.rs
│   ├── ...
│   └── ...
├── Cargo.toml
├── Cargo.lock
├── install.sh
└── README.md
```

`install.sh` provides a convenient way to build and install the application without manually configuring the shell integration.

## Project Status

`shlog` v1 focuses on four core operations:

```text
Log → List/Search → Ignore → Delete
```

The project is intentionally small and local. Commands are stored on the user's machine using SQLite, with no external service required.

Future versions may expand the command-management functionality, but the current version focuses on keeping the core workflow simple and reliable.

## License

MIT License
