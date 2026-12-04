---
type: reference
code:
  - crates/xtask/src/checks/layout.rs#TOP_LEVEL
  - crates/xtask/src/checks/crates.rs#CRATES
---
# Code Map

Where things are. Each system's note links its own code ([[Systems]]).

| Path | What it holds |
|---|---|
| `crates/game` | The game on Bevy; its program is `stargrim` ([[Game]]) |
| `crates/launcher` | The Windows launcher, `Stargrim.exe`: brings the game up to the newest release, then starts it ([[Client]]) |
| `crates/xtask` | The repository's own checks and chores, run as `cargo xtask <command>` ([[Checks]]) |
| `tools/claude-toolkit` | The Claude Code kit: plugins, hooks, workers ([[Toolkit]]) |
| `tools/forge` | No Shores' forge, kept as shipped ([[Forge]]) |
| `tools/prototype` | The prototype the forge renders and exports: the armour set, the carbine and the hands ([[Forge]]) |
| `generated/` | What tools make, outside git: the forge's models the game loads ([[Generated Files Stay Out of Git]]) |
| `bible/` | This vault |
| `.github/workflows/ci.yml` | CI: `cargo xtask check`'s two parts side by side, on every pull request and on `main` |

The layout check refuses a top-level entry not in this list (`TOP_LEVEL`, [[Checks]]).

## The Rust crates

Each crate is declared in the crates check's table, which says which other crates and outside crates it may use
(`CRATES`, [[Checks]]):

- `game` may use only `bevy`.
- `xtask`, the repository's tooling, may use anything.

