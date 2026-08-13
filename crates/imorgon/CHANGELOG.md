# imorgon

## 0.4.0 — 2026-08-13

### Minor changes

- [92b7b5b](https://github.com/bruits/imorgon/commit/92b7b5b41602d35c2e6b383acd9fd72354764d10) Running `imorgon` with no arguments now opens the TUI instead of printing the task list. Set `default_command next` in the config to keep the old behaviour. — Thanks @Princesseuh!
- [92b7b5b](https://github.com/bruits/imorgon/commit/92b7b5b41602d35c2e6b383acd9fd72354764d10) Adds the ability to refer to a task by its UUID, or by a UUID prefix of at least 8 characters, anywhere a numeric id is accepted. — Thanks @Princesseuh!
- [92b7b5b](https://github.com/bruits/imorgon/commit/92b7b5b41602d35c2e6b383acd9fd72354764d10) Adds a `--json` flag, available on every command including `show` and commands that change tasks, which now return the task they affected. — Thanks @Princesseuh!

### Patch changes

- [92b7b5b](https://github.com/bruits/imorgon/commit/92b7b5b41602d35c2e6b383acd9fd72354764d10) The task table no longer paints its own background colours, so it reads correctly on light and dark terminals. `NO_COLOR` is honoured. — Thanks @Princesseuh!
- [92b7b5b](https://github.com/bruits/imorgon/commit/92b7b5b41602d35c2e6b383acd9fd72354764d10) Fixed commands crashing with a Rust panic on an unknown task id; they now report a readable error and a meaningful exit code. — Thanks @Princesseuh!
- Updated dependencies: imorgon-core@0.4.0
