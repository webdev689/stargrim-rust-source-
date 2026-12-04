---
type: reference
code:
  - rust-toolchain.toml
  - Cargo.toml
  - clippy.toml
  - rustfmt.toml
  - tools/prototype/requirements.txt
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

## Commands

| Command | What it does |
|---|---|
| `cargo xtask check` | Everything CI runs; `cargo xtask check rest` or `rust`, one of its two parts ([[Checks]]) |
| `cargo xtask repo` | Only the repo checks, in about a second |
| `cargo test -p <crate>` | One crate's tests; `cargo nextest run --workspace` runs every crate's at once, once installed |
| `cargo run -p game` | The game ([[Game]]) |
| `cargo run -p launcher` | The launcher: fetches the newest released build for this system, then starts it ([[Client]]) |
| `python tools/prototype/export.py` | The forge's models for the game, into `generated/models/`, in Blender's Python ([[Forge]]) |
| `python tools/prototype/render.py --out <folder>` | The forge's pictures of the prototype; `sheet.py` lays them out ([[Forge]]) |
