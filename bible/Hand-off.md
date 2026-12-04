---
type: handoff
---
# Hand-off

Where the work stands now, for the next session. Each session rewrites this note at its end: a merged pull request
leaves it, its questions for the owner going to [[Open Questions]] and its work left to Next. How each part works is
in its system note ([[Systems]]); history stays in git and the pull requests.

## Open pull requests

- #1 The forge, kept as No Shores ships it, and the prototype on it

## Built

- The repository's structure, carried over from No Shores
  ([[The Repo Is Public and Carries No Shores' Tooling and Structure]]): the Cargo workspace with `cargo xtask` and
  its checks ([[Checks]]), CI, the Claude Code kit ([[Toolkit]]) and this vault.

## Next

- **The game's first crate** on Bevy ([[Stargrim Is Completely Rust, on Bevy]]).
- **The forge's models**: glTF out of the forge for the game to load ([[Forge]]).
- The forge's makers load one another at start; trimming that to what Stargrim uses, and the prototype's rough spots,
  are in the forge note's limits ([[Forge]]).
