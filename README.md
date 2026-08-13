# imorgon

imorgon is a personal task tracker designed to help you focus. Tasks live as Markdown files in a git repository, so your task list syncs the way your code does and every change is a commit you can inspect or undo.

It started life as [rstask](https://github.com/Princesseuh/rstask), a Rust port of [dstask](https://github.com/naggie/dstask).

## Install

```sh
cargo install imorgon
```

## Usage

Running `imorgon` with no arguments opens the interactive TUI:

```sh
imorgon
```

Everything is also available as plain commands:

```sh
imorgon add Fix the login page +frontend P1 project:website due:friday
imorgon start 3
imorgon note 3 The 500 only happens when the email contains a +
imorgon done 3
imorgon sync
```

See [the docs](./docs) for the full command list, the filtering language, and how context works.

## For scripts and agents

imorgon is built to be driven by other programs, not just typed at.

**Structured output.** Every command speaks JSON with `--json` (or `--format json`). Without the flag, imorgon prints a table on a terminal and JSON when piped, so `imorgon | jq` works with no ceremony. Mutating commands return the resulting task, so you get the new task's UUID back from `imorgon add` rather than having to go looking for it.

**Stable exit codes.** `0` success, `1` usage error, `2` not found, `3` conflict, `4` git failure, `5` I/O, `6` aborted, `70` internal. Errors in JSON mode go to stderr as `{"error": {"code": "task_not_found", "message": "..."}}` with a machine-readable `code`, and stdout stays a single parseable document.

**Address tasks by UUID.** The short numeric ids are convenient but they get recycled as tasks resolve and they differ between machines, so they are a poor thing for a long-running process to remember. Anywhere an id is accepted you can pass a full UUID or an unambiguous prefix of at least 8 characters:

```sh
imorgon show 4f2a1c8e
imorgon done 4f2a1c8e-51f3-4a2b-9c7e-2b1d6f0a8e33
```

### MCP server

`imorgon-mcp` is a [Model Context Protocol](https://modelcontextprotocol.io) server that exposes your tasks to an AI assistant. It speaks stdio, so point any MCP client at the binary:

```json
{
  "mcpServers": {
    "imorgon": {
      "command": "imorgon-mcp"
    }
  }
}
```

For Claude Code, `claude mcp add imorgon -- imorgon-mcp`.

It provides `list_tasks`, `get_task`, `add_task`, `modify_task`, `resolve_task`, `start_task`, `stop_task`, `add_note`, `list_projects`, `list_tags` and `sync`. Writes are committed to git with a `[via mcp]` marker, so you can see exactly what an assistant changed with `imorgon git log` and undo it with `imorgon undo`.

## Configuration

Optional, at `~/.config/imorgon/config.styx`:

```styx
default_command tui              # or `next` to get the task list instead
sync_frequency never             # or `after_every_modification`
bulk_commit_strategy single      # or `per_task`
```

Relevant environment variables: `IMORGON_GIT_REPO` (defaults to `~/.imorgon`), `IMORGON_CONTEXT` to override the saved context, and `IMORGON_NO_TUI` to keep a bare `imorgon` from opening the TUI. `NO_COLOR` is honoured.

## Coming from rstask

Rename `~/.rstask` to `~/.imorgon` and `~/.config/rstask/` to `~/.config/imorgon/`, and swap any `RSTASK_*` environment variables for their `IMORGON_*` equivalents. The task files themselves are unchanged.

The `rstask` and `rstask-core` crates are no longer published under those names.

## Compatibility with dstask

imorgon implements all of dstask apart from importing from GitHub or taskwarrior. Renaming your `.dstask` folder to `.imorgon` generally works, though you will lose the current context.

Compatibility is not a goal going forward, and will likely degrade as features are added.

## Why the fork

I think dstask has some absolute incredible ideas, taking honestly to me the best out of taskwarrior and adding the Git sync. However in other areas, I think there's several improvements possible: The UI is a bit wonky, it doesn't have the ecosystem support that taskwarrior has so it's lacking in integrations, and I think in today's era of AI and what not, it's possible to turn it into a more convivial experience.

I do not like Go at all, and maintenance of dstask has been a bit spotty at time (which is understandable after so many years!), so I figured I'd just fork and make it my own.

## License

[MIT](./LICENSE). Most of the code is severely inspired from dstask, which is [also under MIT](https://github.com/naggie/dstask/blob/master/LICENSE).
