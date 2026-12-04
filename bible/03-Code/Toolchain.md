---
type: reference
---
# Toolchain

- **Rust**, pinned in `rust-toolchain.toml` with rustfmt and clippy; `rustup` installs it on first use. One Cargo
  workspace, its crates under `crates/`, edition 2024. Lints are set once in the workspace's `Cargo.toml`: unsafe code
  denied, clippy's `all` group warned and denied in CI, and the names rule ([[Names Say What They Are]]).
- **Bevy** is the engine ([[Stargrim Is Completely Rust, on Bevy]]), one version for the workspace in its
  `Cargo.toml`, with only the 3D parts the game uses ([[Game]]). On Linux it builds against the Wayland and keyboard
  libraries: `apt-get install pkg-config libwayland-dev libxkbcommon-dev`; running it under X11 also needs
  `libxkbcommon-x11-0`, which desktops have. Dependencies build optimised even in a
  debug build (`[profile.dev.package."*"]`), so the game runs at a usable frame rate while its own code stays quick
  to rebuild.
- **Formatting**: `rustfmt.toml`, lines up to 120 characters.
- **Checks**: `cargo xtask check` runs everything CI runs ([[Checks]]).
- **The forge** is Python run in Blender's Python, bpy 5.2 as a module on Python 3.13;
  `tools/prototype/requirements.txt` pins it and every package under it by hash ([[Forge]]):
  `pip install --require-hashes --only-binary=:all: -r tools/prototype/requirements.txt`.
