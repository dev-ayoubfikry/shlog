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

Show the last 20 logged commands:

```bash
shlog list
```

### Show today's commands

```bash
shlog list --today
```

### Search commands

Search for commands matching a regular expression:

```bash
shlog list --search "docker.*build"
```

For example, this can match:

```text
docker build .
docker compose build
docker build -t my-app .
```

### Show yesterday's commands

```bash
shlog list --yesterday
```

You can combine it with `--limit`:

```bash
shlog list --yesterday --limit 50
```

## Ignore Commands

Some commands aren't useful to keep in your command history.

You can add patterns to the ignore list.

### Add an ignored pattern

```bash
shlog ignore add "ls"
```

You can also ignore commands starting with a specific pattern:

```bash
shlog ignore add "export "
```

Once a pattern is added, matching commands won't be stored.

### List ignored patterns

```bash
shlog ignore list
```

### Remove an ignored pattern

```bash
shlog ignore remove "ls"
```

## Delete Commands

### Delete commands older than 30 days

```bash
shlog delete --older-than 30d
```

This removes commands older than the specified period.

### Delete all commands

```bash
shlog delete --all
```

This wipes all logged commands and reclaims the database storage.

> **Warning:** `--all` permanently deletes all logged commands.

## Example Workflow

```bash
# View recent commands
shlog list

# Search command history
shlog list --search "docker.*build"

# Show today's commands
shlog list --today

# Show yesterday's commands
shlog list --yesterday --limit 50

# Ignore noisy commands
shlog ignore add "ls"
shlog ignore add "export "

# View ignored patterns
shlog ignore list

# Remove an ignored pattern
shlog ignore remove "ls"

# Clean up old history
shlog delete --older-than 30d

# Completely wipe command history
shlog delete --all
```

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
