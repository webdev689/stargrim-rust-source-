---
type: handoff
---
# Hand-off

Where the work stands now, for the next session. Each session rewrites this note at its end: a merged pull request
leaves it, its questions for the owner going to [[Open Questions]] and its work left to Next. How each part works is
in its system note ([[Systems]]); history stays in git and the pull requests.

## Open pull requests

- #1 The forge, kept as No Shores ships it, and the prototype on it
- #2 The game opens on Bevy, walking the forge's prototype in first person
- #3 The bible set up, the code audited, and No Shores' performance lessons brought over

## Built

- The repository's structure, carried over from No Shores
  ([[The Repo Is Public and Carries No Shores' Tooling and Structure]]): the Cargo workspace with `cargo xtask` and
  its checks ([[Checks]]), CI, the Claude Code kit ([[Toolkit]]) and this vault.

## Not yet seen, heard or played

Sessions test offline and picture headless, on a software renderer, so these wait on a real GPU and a hand:

- **The game (#2)**: seen only in headless pictures. Walking, looking and the sight are unplayed by hand, and its
  frame rate on a real GPU is unmeasured (`STARGRIM_PERF=1`, [[Performance]]).

## Next

- **Merging**: #1, then #2, then #3. A Claude session's merge was refused by its permission check, so the owner
  merges them or allows the session to.
- **The repository's own tools**: the session log, three checks, a rule and the licence wait on the owner
  ([[Open Questions]]).
- **Playing together** waits on the owner ([[Open Questions]]): whether a friend's computer hosts or our server does
  decides how the game's rules and the network are built.
- **The forge's skeletons and animations** in glTF, so the figures move and first person's arms can.
- The forge's makers load one another at start; trimming that to what Stargrim uses, and the prototype's rough spots,
  are in the forge note's limits ([[Forge]]).
