---
cargo/imorgon: patch
cargo/imorgon-core: patch
---

Fixed commands crashing with a Rust panic on an unknown task id; they now report a readable error and a meaningful exit code.
