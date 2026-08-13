# Getting Started

## Installation

Build from source using Cargo:

```sh
cargo install --path crates/imorgon
```

## Initial Setup

On first run, imorgon initializes a git repository at `~/.imorgon`. This is where all your tasks are stored. You can override this path with the `IMORGON_GIT_REPO` environment variable:

```sh
export IMORGON_GIT_REPO=~/my-tasks
```

## Configuration

User preferences are stored in `$XDG_CONFIG_DIR/imorgon/config.styx`. Available settings:

| Setting | Values | Default | Description |
|---|---|---|---|
| `default_command` | `tui`, `next` | `tui` | What a bare `imorgon` does on a terminal |
| `sync_frequency` | `never`, `after_every_modification` | `never` | When to auto-sync with the remote |
| `bulk_commit_strategy` | `single`, `per_task` | `per_task` | How to commit bulk modifications |

## Shell Completions

imorgon can generate shell completions with dynamic project, tag, and ID suggestions:

```sh
# Bash
imorgon completions bash > ~/.local/share/bash-completion/completions/imorgon

# Zsh
imorgon completions zsh > ~/.zfunc/_imorgon

# Fish
imorgon completions fish > ~/.config/fish/completions/imorgon.fish
```

## Quick Start

Add your first task:

```sh
imorgon add Buy groceries +personal
```

Browse your tasks in the interactive TUI:

```sh
imorgon
```

Or print them as a table:

```sh
imorgon next
```

Start working on one:

```sh
imorgon start 1
```

Mark it done:

```sh
imorgon done 1
```

## Environment Variables

| Variable | Description |
|---|---|
| `IMORGON_GIT_REPO` | Override the task repository path (default: `~/.imorgon`) |
| `IMORGON_CONTEXT` | Override the context filter (bypasses the on-disk context) |
| `IMORGON_NO_TUI` | Keep a bare `imorgon` from opening the TUI |
| `EDITOR` | Text editor used by `edit` and `note` commands (default: `vim`) |
| `NO_COLOR` | Disable all colour output |

## Migrating from dstask

If you have an existing `.dstask` repository, rename it to `.imorgon`. imorgon reads the legacy `.yml` format and will save tasks in the new `.md` format going forward.
