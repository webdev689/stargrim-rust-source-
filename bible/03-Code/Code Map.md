---
type: reference
---
# Code Map

Where things are. Each system's note links its own code ([[Systems]]).

| Path | What it holds |
|---|---|
| `crates/xtask` | The repository's own checks and chores, run as `cargo xtask <command>` ([[Checks]]) |
| `tools/claude-toolkit` | The Claude Code kit: plugins, hooks, workers ([[Toolkit]]) |
| `bible/` | This vault |
| `.github/workflows/ci.yml` | CI: `cargo xtask check` on every pull request and on `main` |

The game's crates (Bevy, [[Stargrim Is Completely Rust, on Bevy]]) and the forge (`tools/forge/`,
[[The Forge Comes to This Repo, Stays Python and Makes 3D Models]]) come in their own pull requests.
