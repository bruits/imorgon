---
cargo/imorgon: minor
---

Replaced `--format <json|table>` with the `--json` and `--table` flags. The old flag's value was absorbed into the task text when it followed a subcommand, so `imorgon add Buy milk --format table` created a task called "Buy milk table".
