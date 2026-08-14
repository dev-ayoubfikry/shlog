# shlog

A lightweight, fast, and local command history manager for Linux.

`shlog` records the shell commands you actually execute and provides a simple CLI to **list, search, delete, and ignore** commands.

Unlike traditional shell history, `shlog` stores useful metadata alongside each command and gives you flexible ways to search and manage your command history.

> Built with Rust and SQLite. No account, cloud service, or external database required.

## ✨ Features

* 📝 Automatically log executed shell commands
* 📋 List recent commands
* 🔍 Search commands using regular expressions
* ⏱️ Filter commands by time
* 🔢 Limit the number of results
* 🗑️ Delete commands by pattern
* ⏪ Delete the last N matching commands
* 🚫 Ignore commands using patterns
* 💾 Local SQLite database
* 🐚 Zsh and Bash integration
* ⚡ Lightweight Rust CLI
* 🔒 Fully local — your command history stays on your machine

---

## 📦 Requirements

### Runtime

* Linux
* Zsh or Bash
* SQLite

### Building from source

* Rust
* Cargo
* SQLite development libraries

### Built with

* **Rust** — CLI and application logic
* **rusqlite** — SQLite database access
* **SQLite** — local command storage
* **Bash / Zsh** — shell integration

---

# 🚀 Installation

<details>
<summary><strong>Quick Installation</strong></summary>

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

The installer:

1. Builds `shlog` in release mode.
2. Installs the binary to `/usr/local/bin/shlog`.
3. Detects your current shell.
4. Configures the appropriate shell integration.
5. Adds the integration to `~/.zshrc` or `~/.bashrc`.
6. Prevents duplicate shell hooks.

After installation, restart your terminal or reload your shell configuration.

For Zsh:

```bash
source ~/.zshrc
```

For Bash:

```bash
source ~/.bashrc
```

Verify the installation:

```bash
shlog --help
```


</details>

<details>
<summary><strong>Manual Installation</strong></summary>

Build the project:

```bash
cargo build --release
```

Install the binary:

```bash
sudo install -m 755 target/release/shlog /usr/local/bin/shlog
```

Then configure your shell integration.

### Zsh

Add the following to `~/.zshrc`:

```zsh
eval "$(shlog init zsh)"
```

Reload Zsh:

```bash
source ~/.zshrc
```

### Bash

Add the following to `~/.bashrc`:

```bash
eval "$(shlog init bash)"
```

Reload Bash:

```bash
source ~/.bashrc
```

</details>

---

# 🐚 Shell Integration

`shlog` integrates directly with your shell to automatically capture executed commands.

### Zsh

`shlog` uses Zsh shell hooks to capture commands before and after execution.

### Bash

`shlog` uses `PROMPT_COMMAND` to capture executed commands.

For each command, `shlog` can record:

```text
command
timestamp
working directory
exit code
hostname
shell
```

Commands matching an ignored pattern are skipped before they are stored.

---

# 📋 Commands

## List

Display the most recent commands.

### List recent commands

By default, `shlog list` displays the **last 50 commands**:

```bash
shlog list
```

### Filter by time

Use `--time` to show commands from a specific period.

Supported units:

| Unit | Meaning | Example |
| ---- | ------- | ------- |
| `m`  | Minutes | `3m`    |
| `h`  | Hours   | `5h`    |
| `d`  | Days    | `2d`    |

Examples:

```bash
shlog list --time 3m
```

```bash
shlog list --time 5h
```

```bash
shlog list --time 2d
```

### Limit results

Use `--limit` to control the number of commands displayed:

```bash
shlog list --limit 20
```

You can combine `--time` and `--limit`:

```bash
shlog list --time 2d --limit 20
```

---

# 🔍 Search

Search your command history using a regular expression.

### Search commands

```bash
shlog search "docker.*build"
```

This can match commands such as:

```text
docker build .
docker compose build
docker build -t my-app .
```

### Search within a time period

```bash
shlog search "docker" --time 2d
```

### Limit search results

```bash
shlog search "docker" --limit 20
```

### Combine options

```bash
shlog search "docker.*build" --time 7d --limit 20
```

Search options:

```text
shlog search "pattern"
shlog search "pattern" --time <duration>
shlog search "pattern" --limit <number>
shlog search "pattern" --time <duration> --limit <number>
```

---

# 🗑️ Delete

Delete commands matching a pattern.

> **Warning:** Delete operations permanently remove matching commands from the database.

### Delete matching commands

```bash
shlog delete "docker"
```

This deletes commands matching the specified pattern.

### Delete matching commands within a time period

```bash
shlog delete "docker" --time 7d
```

### Limit the number of deletions

Use `--limit` to restrict how many matching commands are deleted:

```bash
shlog delete "docker" --limit 10
```

### Delete the last N matching commands

Use `--last` to delete only the most recent matching commands:

```bash
shlog delete "docker" --last 3
```

For example, if your history contains:

```text
docker build .
docker run app
docker build -t test .
docker ps
docker compose build
```

Then:

```bash
shlog delete "docker" --last 2
```

removes the two most recent commands matching `docker`.

### Delete matching commands within a time period

You can combine deletion filters:

```bash
shlog delete "docker" --time 2d
```

And limit the number of deleted commands:

```bash
shlog delete "docker" --time 2d --limit 10
```

---

# 🚫 Ignore

Ignore commands that you don't want `shlog` to store.

Ignored patterns are checked before a command is inserted into the database.

## Add patterns

You can add multiple patterns in a single command:

```bash
shlog ignore add "ls" "cd" "pwd"
```

You can also use patterns to ignore a group of commands:

```bash
shlog ignore add "export " "alias "
```

Once a command matches an ignored pattern, it won't be logged.

## Delete ignored patterns

Remove one or multiple patterns:

```bash
shlog ignore delete "ls"
```

Multiple patterns:

```bash
shlog ignore delete "ls" "pwd" "cd"
```

## List ignored patterns

Display all currently ignored patterns:

```bash
shlog ignore list
```

---

# 🗄️ Database

`shlog` stores command history locally using SQLite.

The database is stored in the user's local data directory:

```text
~/.local/share/commandsLog.db
```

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

Ignored patterns are stored separately and checked before commands are inserted.

No external database server is required.

---

# 🏗️ Architecture

The architecture is intentionally simple:

```text
                 ┌─────────────────┐
                 │    Zsh / Bash   │
                 └────────┬────────┘
                          │
                          ▼
                 ┌─────────────────┐
                 │Shell Integration│
                 └────────┬────────┘
                          │
                          ▼
                     ┌─────────┐
                     │  shlog  │
                     └────┬────┘
                          │
                          ▼
                  ┌───────────────┐
                  │ Ignore Check  │
                  └───────┬───────┘
                          │
                 ┌────────┴────────┐
                 │                 │
              ignored            allowed
                 │                 │
                 ▼                 ▼
              discard           SQLite
                                   │
                    ┌──────────────┼──────────────┐
                    ▼              ▼              ▼
                  list           search          delete
```

The application is split into a shell integration layer, CLI commands, database operations, and SQLite storage.

---

# 💡 Example Workflow

Start by viewing your recent commands:

```bash
shlog list
```

Search for a command you used recently:

```bash
shlog search "docker.*build"
```

Search within the last two days:

```bash
shlog search "docker" --time 2d
```

Limit the results:

```bash
shlog search "docker" --limit 10
```

Ignore noisy commands:

```bash
shlog ignore add "ls" "pwd"
```

Check your ignored patterns:

```bash
shlog ignore list
```

Remove an ignored pattern:

```bash
shlog ignore delete "pwd"
```

Clean up matching commands:

```bash
shlog delete "docker" --last 3
```

Or delete matching commands from the last week:

```bash
shlog delete "docker" --time 7d
```

---

# 🎯 Project Goals

`shlog` is designed around a simple idea:

> **Your shell history should be searchable, manageable, and actually useful.**

The first version intentionally focuses on the essentials:

```text
Log
 │
 ├── List
 ├── Search
 ├── Ignore
 └── Delete
```

The project keeps everything local and avoids unnecessary services, accounts, or dependencies.

---

# 🛣️ Future

The core functionality is intentionally kept small in the first version.

Possible future improvements include:

* Command sessions
* Tags
* Notes
* Favorites
* Statistics
* Configuration management
* Improved command discovery
* More shell integrations

These features are not required for the core workflow and can be introduced independently as the project evolves.

---

# 📄 License

MIT License
