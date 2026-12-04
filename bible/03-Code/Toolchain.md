---
type: reference
---
# Toolchain

- **Rust**, pinned in `rust-toolchain.toml` with rustfmt and clippy; `rustup` installs it on first use. One Cargo
  workspace, its crates under `crates/`, edition 2024. Lints are set once in the workspace's `Cargo.toml`: unsafe code
  denied, clippy's `all` group warned and denied in CI, and the names rule ([[Names Say What They Are]]).
- **Formatting**: `rustfmt.toml`, lines up to 120 characters.
- **Checks**: `cargo xtask check` runs everything CI runs ([[Checks]]).
- **The forge** is Python run in Blender's Python, bpy 5.2 as a module on Python 3.13;
  `tools/prototype/requirements.txt` pins what it needs ([[Forge]]).
