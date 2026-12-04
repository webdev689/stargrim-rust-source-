---
type: reference
---
# Toolchain

- **Rust**, pinned in `rust-toolchain.toml` with rustfmt and clippy; `rustup` installs it on first use. One Cargo
  workspace, its crates under `crates/`, edition 2024. Lints are set once in the workspace's `Cargo.toml`: unsafe code
  denied, clippy's `all` group warned and denied in CI, and the names rule ([[Names Say What They Are]]).
- **Formatting**: `rustfmt.toml`, lines up to 120 characters.
- **Checks**: `cargo xtask check` runs everything CI runs ([[Checks]]).
- **The forge** will be Python run in Blender, under `tools/forge/`
  ([[The Forge Comes to This Repo, Stays Python and Makes 3D Models]]).
