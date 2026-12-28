# imorgon

## 0.5.1 — 2026-12-28

### Patch changes

- [921a221](https://github.com/bruits/imorgon/commit/921a2219b7f4df17686740b026a95fdb9e97090f) Fixes `imorgon git` failing on every command. — Thanks @Princesseuh!
- [337d8e5](https://github.com/bruits/imorgon/commit/337d8e56f321b8333925f8d009a5d9fff2ae0ead) Fixes tasks not being found by the start of their UUID when it only contains digits. — Thanks @Princesseuh!
- [c197e4b](https://github.com/bruits/imorgon/commit/c197e4b3f70c7b181a8c328b8263a8e638e42c7d) Fixes `imorgon git` rejecting arguments that look like due dates. — Thanks @Princesseuh!
- Updated dependencies: imorgon-core@0.5.1

## 0.5.0 — 2026-08-13

### Minor changes

- [b72d7cb](https://github.com/bruits/imorgon/commit/b72d7cb731cd7ceb31561b72d9b0e4527e1f51c8) Commands that record a change now fail up front when git has no configured identity, instead of writing the task and then reporting failure. — Thanks @Princesseuh!
- [b72d7cb](https://github.com/bruits/imorgon/commit/b72d7cb731cd7ceb31561b72d9b0e4527e1f51c8) Replaced `--format <json|table>` with the `--json` and `--table` flags. The old flag's value was absorbed into the task text when it followed a subcommand, so `imorgon add Buy milk --format table` created a task called "Buy milk table". — Thanks @Princesseuh!

### Patch changes

- Updated dependencies: imorgon-core@0.5.0

## 0.4.0 — 2026-08-13

### Minor changes

- [92b7b5b](https://github.com/bruits/imorgon/commit/92b7b5b41602d35c2e6b383acd9fd72354764d10) Running `imorgon` with no arguments now opens the TUI instead of printing the task list. Set `default_command next` in the config to keep the old behaviour. — Thanks @Princesseuh!
- [92b7b5b](https://github.com/bruits/imorgon/commit/92b7b5b41602d35c2e6b383acd9fd72354764d10) Adds the ability to refer to a task by its UUID, or by a UUID prefix of at least 8 characters, anywhere a numeric id is accepted. — Thanks @Princesseuh!
- [92b7b5b](https://github.com/bruits/imorgon/commit/92b7b5b41602d35c2e6b383acd9fd72354764d10) Adds a `--json` flag, available on every command including `show` and commands that change tasks, which now return the task they affected. — Thanks @Princesseuh!

### Patch changes

- [92b7b5b](https://github.com/bruits/imorgon/commit/92b7b5b41602d35c2e6b383acd9fd72354764d10) The task table no longer paints its own background colours, so it reads correctly on light and dark terminals. `NO_COLOR` is honoured. — Thanks @Princesseuh!
- [92b7b5b](https://github.com/bruits/imorgon/commit/92b7b5b41602d35c2e6b383acd9fd72354764d10) Fixed commands crashing with a Rust panic on an unknown task id; they now report a readable error and a meaningful exit code. — Thanks @Princesseuh!
- Updated dependencies: imorgon-core@0.4.0
