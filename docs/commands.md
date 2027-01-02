# Commands

imorgon uses a subcommand-based CLI.

```sh
imorgon [OPTIONS] <command> [args...]
```

Global options:

| Option | Description |
|---|---|
| `--no-context`, `-n` | Bypass the current context filter |
| `--json` | Emit JSON, even on a terminal |
| `--table` | Emit a table, even when piped |

You can also use `--` anywhere in the arguments to ignore context.

Commands that take a task accept a numeric id, a full UUID, or a UUID prefix of at least 8 characters.

---

## next (default)

Alias: `show-next`

Shows the most important tasks, sorted by priority then creation date. The output is truncated to fit your terminal height.

Running `imorgon` with no subcommand opens the TUI on an interactive terminal, and runs `next` otherwise. Set `default_command next` in the config to always get this command instead.

```sh
imorgon next
imorgon next +work
imorgon next project:website P1
imorgon -n next
```

---

## add

Creates a new task. Tags, project, priority, and due date can be specified inline. Everything after `/` becomes the task's notes. The current context is merged into the new task automatically.

```sh
imorgon add Fix login page
imorgon add Fix bug +urgent P1 project:web
imorgon add Buy milk +groceries due:tomorrow
imorgon add Deploy release / remember to notify the team
imorgon add template:5 Weekly standup notes
```

---

## done

Alias: `resolve`

Marks one or more tasks as resolved. Sets the resolved timestamp. A task with incomplete checklist items (`- [ ]`) cannot be resolved. You can append a closing note.

```sh
imorgon done 15
imorgon done 3 7 12
imorgon done 15 Fixed by restarting the service
```

---

## start

Transitions a task from `pending` or `paused` to `active`, and runs its [setup](setups.md) if it has one.

```sh
imorgon start 15
imorgon start 3 7
```

---

## stop

Transitions a task from `active` to `paused`.

```sh
imorgon stop 15
```

---

## claim

Claims one or more tasks under a name, so that others working through the same list leave them alone. Fails with exit code `3` if a task is already claimed, whoever holds it. Claiming does not change the status, and resolving a task ends its claim.

```sh
imorgon claim 15 Claude in website
```

---

## release

Gives up the claim on one or more tasks. You can append a note.

```sh
imorgon release 15
imorgon release 15 blocked on the new API
```

---

## modify

Modifies attributes of one or more tasks. You can change tags, project, priority, and due date. If no task IDs are given, it modifies all tasks matching the current context (with a confirmation prompt).

```sh
imorgon modify 15 +urgent -later P1
imorgon modify 15 project:website
imorgon modify 15 due:next-friday
imorgon modify 3 7 +blocked
imorgon modify +newtag               # applies to all tasks in context
```

---

## edit

Opens a task in your `$EDITOR` for direct editing of the full Markdown frontmatter representation. Accepts exactly one task ID.

```sh
imorgon edit 15
```

---

## note

Alias: `notes`

Adds or edits Markdown notes on a task. With no text argument, opens `$EDITOR`. With text, appends it to the existing notes.

```sh
imorgon note 15
imorgon note 15 Waiting on response from upstream
```

---

## show

Displays a single task with full details and rendered Markdown notes.

```sh
imorgon show 15
```

---

## open

Opens all URLs found in a task's summary and notes in your default browser.

```sh
imorgon open 15
```

---

## remove

Alias: `rm`

Deletes a task from the repository. Prompts for confirmation in interactive terminals.

```sh
imorgon remove 15
imorgon rm 15
```

---

## log

Creates a task and immediately marks it as resolved. Useful for recording work that's already been completed.

```sh
imorgon log Fixed the CI pipeline +ops project:infra
```

---

## template

Creates or converts a task into a template. If given an ID, the existing task becomes a template. If given text, a new template is created. Templates are hidden from `next` and `show-open`.

```sh
imorgon template Weekly review checklist
imorgon template 34
```

---

## context

Sets, views, or clears the persistent context filter. Context filters are applied to most commands automatically. Use `none` to clear. Context accepts tags, anti-tags, project, and priority -- but not IDs or free text.

```sh
imorgon context
imorgon context +work
imorgon context project:website -personal
imorgon context none
```

---

## sync

Synchronizes the task repository with its remote by pulling then pushing. Handles upstream branch setup automatically on first sync.

```sh
imorgon sync
```

---

## undo

Reverts the last n git commits in the task repository (default: 1).

```sh
imorgon undo
imorgon undo 3
```

---

## git

Runs an arbitrary git command inside the task repository.

```sh
imorgon git status
imorgon git log --oneline
imorgon git remote add origin git@github.com:user/tasks.git
```

---

## Show Commands

These commands display filtered views of your tasks. They all accept the same filter arguments as `next`.

| Command | Description |
|---|---|
| `show-open` | All non-resolved tasks (pending, active, paused, delegated, deferred). No truncation. |
| `show-active` | Only active tasks. |
| `show-paused` | Only paused tasks. |
| `show-resolved` | Resolved tasks, grouped by the week they were resolved. |
| `show-templates` | Task templates. |
| `show-unorganised` | Tasks with no tags and no project. Ignores context. |
| `show-projects` | All projects with completion progress (resolved/total). |
| `show-tags` | All unique tags currently in use. |

```sh
imorgon show-open +work
imorgon show-active project:website
imorgon show-resolved
imorgon show-projects
imorgon show-tags
imorgon show-unorganised
```

---

## tui

Opens the interactive terminal interface for browsing, filtering and acting on tasks. This is what a bare `imorgon` runs on an interactive terminal, so the subcommand is only needed when you have set `default_command next`.

```sh
imorgon tui
```

---

## completions

Generates shell completion scripts.

```sh
imorgon completions bash
imorgon completions zsh
imorgon completions fish
imorgon completions elvish
imorgon completions powershell
```
