# imorgon

imorgon is a personal task tracker written in Rust, designed to help you focus on what matters. It is a Rust port of [dstask](https://github.com/naggie/dstask).

## How It Works

Tasks are stored as individual Markdown files with YAML frontmatter inside a git repository at `~/.imorgon`. Every change you make: adding, modifying, or resolving a task, is automatically committed. This gives you a full history of your task management and makes syncing between machines as simple as `git push` and `git pull`.

## Key Concepts

- **Tasks** have a summary, optional notes (Markdown), tags, a project, a priority, and a due date.
- **Statuses** control the lifecycle of a task: `pending`, `active`, `paused`, `resolved`, `template`, `delegated`, `deferred`, and `recurring`.
- **Priority** ranges from `P0` (critical) to `P3` (low). The default is `P2` (normal).
- **Context** is a persistent filter you can set so that commands only show tasks relevant to what you're currently working on. For example, you could start your day by setting your context to `work` and only see work-related tasks until you change it again.
- **Templates** let you define reusable task blueprints for repeated workflows.

## Task Lifecycle

A typical task moves through these statuses:

```
pending  -->  active  -->  resolved
                |
                v
             paused   -->  resolved
```

A `pending` task can also be converted into a `template` or directly marked as `resolved`.

## File Format

Each task is a `.md` file named by its UUID. The frontmatter holds structured metadata and the body holds freeform Markdown notes:

```yaml
---
summary: Fix the login page
tags: [frontend, urgent]
project: website
priority: P1
status: pending
created: 2025-11-05T10:00:00Z
due: 2025-11-12T00:00:00Z
---
The login form throws a 500 when the email contains a `+` character.
```

## Output Format

By default imorgon prints a table when stdout is a terminal and JSON when it is not, so piping to another tool just works. Pass `--json` (or `--format json`/`--format table`) to choose explicitly rather than relying on detection.

In JSON mode stdout carries only the JSON document; human-facing messages and warnings go to stderr. Mutating commands emit the affected task, so `imorgon add --json` returns the new task including its UUID.

## Exit Codes

| Code | Meaning |
| ---- | ------- |
| 0 | Success |
| 1 | Usage or parse error |
| 2 | Task or repository not found |
| 3 | Conflict, such as an invalid status transition or an ambiguous reference |
| 4 | Git or sync failure |
| 5 | I/O error |
| 6 | Aborted at a confirmation prompt |
| 70 | Internal error |

In JSON mode, errors are written to stderr as `{"error": {"code": "...", "message": "..."}}`. The `code` is stable; the `message` is not.

## Referring to Tasks

Commands that take a task accept a short numeric id, a full UUID, or a UUID prefix of at least 8 characters. Numeric ids are recycled once tasks resolve and differ between synced machines, so prefer the UUID when storing a reference for later.

## AI Assistants

The `imorgon-mcp` binary is a Model Context Protocol server that gives an AI assistant read and write access to your tasks over stdio. See the [README](../README.md#mcp-server) for setup.
