---
type: reference
---
# Testing

- Tests state what the code does, through its public functions ([[Tests Check Behaviour]]).
- Rust tests sit beside their code, or in a `_tests.rs` file of their own when a module's tests outgrow it
  ([[Small Files]]). `cargo test -p <crate>` runs one crate's; `cargo xtask check` runs them all.
- A change is tested by the tests of what it changed before a push, and by the whole check in CI on its pull request
  ([[Making a Change]]).
