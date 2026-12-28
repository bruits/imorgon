# imorgon-mcp

## 0.5.1 — 2026-12-28

### Patch changes

- [337d8e5](https://github.com/bruits/imorgon/commit/337d8e56f321b8333925f8d009a5d9fff2ae0ead) Fixes tasks not being found by the start of their UUID when it only contains digits. — Thanks @Princesseuh!
- Updated dependencies: imorgon-core@0.5.1

## 0.5.0 — 2026-08-13

### Patch changes

- [b72d7cb](https://github.com/bruits/imorgon/commit/b72d7cb731cd7ceb31561b72d9b0e4527e1f51c8) Commands that record a change now fail up front when git has no configured identity, instead of writing the task and then reporting failure. — Thanks @Princesseuh!
- Updated dependencies: imorgon-core@0.5.0

## 0.4.1 — 2026-08-13

### Patch changes

- [e0324ea](https://github.com/bruits/imorgon/commit/e0324eaf38f6d4f9f36e6b8655e987ceda52f13d) Fixed MCP clients failing to load the tool list. `list_projects`, `list_tags` and `sync` declared an output schema that strict clients reject, which made the whole server unusable. — Thanks @Princesseuh!

## 0.4.0 — 2026-08-13

### Minor changes

- [92b7b5b](https://github.com/bruits/imorgon/commit/92b7b5b41602d35c2e6b383acd9fd72354764d10) Adds `imorgon-mcp`, a Model Context Protocol server that lets an AI assistant read and write your tasks. Its changes are committed to git marked `[via mcp]`, so they can be reviewed with `imorgon git log` and reverted with `imorgon undo`. — Thanks @Princesseuh!

### Patch changes

- Updated dependencies: imorgon-core@0.4.0

