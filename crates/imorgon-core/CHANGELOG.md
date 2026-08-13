# imorgon-core

## 0.4.0 — 2026-08-13

### Minor changes

- [92b7b5b](https://github.com/bruits/imorgon/commit/92b7b5b41602d35c2e6b383acd9fd72354764d10) Adds the ability to refer to a task by its UUID, or by a UUID prefix of at least 8 characters, anywhere a numeric id is accepted. — Thanks @Princesseuh!
- [92b7b5b](https://github.com/bruits/imorgon/commit/92b7b5b41602d35c2e6b383acd9fd72354764d10) Adds a `--json` flag, available on every command including `show` and commands that change tasks, which now return the task they affected. — Thanks @Princesseuh!

### Patch changes

- [92b7b5b](https://github.com/bruits/imorgon/commit/92b7b5b41602d35c2e6b383acd9fd72354764d10) The task table no longer paints its own background colours, so it reads correctly on light and dark terminals. `NO_COLOR` is honoured. — Thanks @Princesseuh!
- [92b7b5b](https://github.com/bruits/imorgon/commit/92b7b5b41602d35c2e6b383acd9fd72354764d10) Fixed commands crashing with a Rust panic on an unknown task id; they now report a readable error and a meaningful exit code. — Thanks @Princesseuh!
- [92b7b5b](https://github.com/bruits/imorgon/commit/92b7b5b41602d35c2e6b383acd9fd72354764d10) Fixed a failing auto-sync reporting the whole command as failed, even though the task had already been saved and committed locally. — Thanks @Princesseuh!
