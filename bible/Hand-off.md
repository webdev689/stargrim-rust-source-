---
type: handoff
---
# Hand-off

Where the work stands now, for the next session. Each session rewrites this note at its end: a merged pull request
leaves it, its questions for the owner going to [[Open Questions]] and its work left to Next. How each part works is
in its system note ([[Systems]]); history stays in git and the pull requests.

## Open pull requests

- #5 A Windows client that keeps itself up to date

## Built

- The repository's structure, carried over from No Shores
  ([[The Repo Is Public and Carries No Shores' Tooling and Structure]]): the Cargo workspace with `cargo xtask` and
  its checks ([[Checks]]), CI in two parts, the Claude Code kit ([[Toolkit]]) and this vault.
- The forge and its prototype, exported as models for the game ([[Forge]]).
- The game on Bevy: the prototype's stage walked in first person, the sight see-through ([[Game]]).
- The Windows client: `Stargrim.exe`, a launcher that fetches the newest build, one released for each merge into
  `main` ([[Client]]).
- What came over from No Shores' performance work, and what waits for the game to need it ([[Performance]]).

## Not yet seen, heard or played

Sessions test offline and picture headless, on a software renderer, so these wait on a real GPU and a hand:

- **The game**: seen only in headless pictures. Walking, looking and the sight are unplayed by hand, and its
  frame rate on a real GPU is unmeasured (`STARGRIM_PERF=1`, [[Performance]]).
- **The Windows client**: built and its launcher tested only on CI's Windows runner; never opened on a player's
  computer.

## Next

- **Merged branches**: `ccr-5b39922f-t2acme`, `game/bevy`, `setup/audit` and `handoff/after-merges` are merged but
  still on GitHub; a
  Claude session's delete of them was refused by its permission check, so the owner deletes them.
- **The repository's own tools**: the session log, three checks, a rule and the licence wait on the owner
  ([[Open Questions]]).
- **Playing together** waits on the owner ([[Open Questions]]): whether a friend's computer hosts or our server does
  decides how the game's rules and the network are built.
- **The forge's skeletons and animations** in glTF, so the figures move and first person's arms can.
- The forge's makers load one another at start; trimming that to what Stargrim uses, and the prototype's rough spots,
  are in the forge note's limits ([[Forge]]).
