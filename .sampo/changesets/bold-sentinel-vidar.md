---
cargo/imorgon: minor
cargo/imorgon-core: patch
cargo/imorgon-mcp: patch
---

Commands that record a change now fail up front when git has no configured identity, instead of writing the task and then reporting failure.
