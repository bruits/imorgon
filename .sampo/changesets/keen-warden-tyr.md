---
cargo/imorgon-mcp: patch
---

Fixed MCP clients failing to load the tool list. `list_projects`, `list_tags` and `sync` declared an output schema that strict clients reject, which made the whole server unusable.
