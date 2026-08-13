# rstask

## 0.4.0 — 2026-08-13

### Minor changes

- [92b7b5b](https://github.com/bruits/rstask/commit/92b7b5b41602d35c2e6b383acd9fd72354764d10) Running `imorgon` with no arguments now opens the TUI instead of printing the task list. Set `default_command next` in the config to keep the old behaviour. — Thanks @Princesseuh!
- [92b7b5b](https://github.com/bruits/rstask/commit/92b7b5b41602d35c2e6b383acd9fd72354764d10) Adds the ability to refer to a task by its UUID, or by a UUID prefix of at least 8 characters, anywhere a numeric id is accepted. — Thanks @Princesseuh!
- [92b7b5b](https://github.com/bruits/rstask/commit/92b7b5b41602d35c2e6b383acd9fd72354764d10) Adds a `--json` flag, available on every command including `show` and commands that change tasks, which now return the task they affected. — Thanks @Princesseuh!
- [92b7b5b](https://github.com/bruits/rstask/commit/92b7b5b41602d35c2e6b383acd9fd72354764d10) Renamed the project to `imorgon`. Rename `~/.rstask` to `~/.imorgon` and `~/.config/rstask/` to `~/.config/imorgon/`, and use the `IMORGON_*` environment variables in place of `RSTASK_*`. — Thanks @Princesseuh!

### Patch changes

- [92b7b5b](https://github.com/bruits/rstask/commit/92b7b5b41602d35c2e6b383acd9fd72354764d10) The task table no longer paints its own background colours, so it reads correctly on light and dark terminals. `NO_COLOR` is honoured. — Thanks @Princesseuh!
- [92b7b5b](https://github.com/bruits/rstask/commit/92b7b5b41602d35c2e6b383acd9fd72354764d10) Fixed commands crashing with a Rust panic on an unknown task id; they now report a readable error and a meaningful exit code. — Thanks @Princesseuh!
- Updated dependencies: imorgon-core@0.4.0

## 0.3.0 — 2026-02-19

### Minor changes

- [12ab132](https://github.com/bruits/rstask/commit/12ab1327e10f71e1ecfcf4e2790cf461a8f33dd5) Rework CLI and convert yaml to Markdown.
  
  `rstask` now uses Markdown files instead of YAML for tasks. This allows you to use and edit tasks notes as actual Markdown instead of cramping it inside the `notes` property like in `dstask`. Additionally, `rstask show <id>` will nicely render the task's notes to the terminal. — Thanks @Princesseuh!

### Patch changes

- Updated dependencies: rstask-core@0.3.0

## 0.2.0 — 2026-01-22

### Minor changes

- [5cdc427](https://github.com/Princesseuh/rstask/commit/5cdc42774eb37efdee43f340faf5cc268bdb2187) Initial working version — Thanks @Princesseuh!

### Patch changes

- Updated dependencies: rstask-core@0.2.0

