---
type: reference
---
# Code Map

Where things are. Each system's note links its own code ([[Systems]]).

| Path | What it holds |
|---|---|
| `crates/game` | The game on Bevy; its program is `stargrim` ([[Game]]) |
| `crates/xtask` | The repository's own checks and chores, run as `cargo xtask <command>` ([[Checks]]) |
| `tools/claude-toolkit` | The Claude Code kit: plugins, hooks, workers ([[Toolkit]]) |
| `tools/forge` | No Shores' forge, kept as shipped ([[Forge]]) |
| `tools/prototype` | The prototype the forge renders and exports: the armour set, the carbine and the hands ([[Forge]]) |
| `generated/` | What tools make, outside git: the forge's models the game loads ([[Generated Files Stay Out of Git]]) |
| `bible/` | This vault |
| `.github/workflows/ci.yml` | CI: `cargo xtask check` on every pull request and on `main` |

