---
type: reference
---
# Code Map

Where things are. Each system's note links its own code ([[Systems]]).

| Path | What it holds |
|---|---|
| `crates/xtask` | The repository's own checks and chores, run as `cargo xtask <command>` ([[Checks]]) |
| `tools/claude-toolkit` | The Claude Code kit: plugins, hooks, workers ([[Toolkit]]) |
| `tools/forge` | No Shores' forge, kept as shipped ([[Forge]]) |
| `tools/prototype` | The prototype the forge renders: the armour set, the carbine and the hands ([[Forge]]) |
| `bible/` | This vault |
| `.github/workflows/ci.yml` | CI: `cargo xtask check` on every pull request and on `main` |

The game's crates (Bevy, [[Stargrim Is Completely Rust, on Bevy]]) come in their own pull request.
