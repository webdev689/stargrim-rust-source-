---
type: handoff
---
# Hand-off

Where the work stands now, for the next session. Each session rewrites this note at its end: a merged pull request
leaves it, its questions for the owner going to [[Open Questions]] and its work left to Next. How each part works is
in its system note ([[Systems]]); history stays in git and the pull requests.

## Open pull requests

## Built

- The repository's structure, carried over from No Shores
  ([[The Repo Is Public and Carries No Shores' Tooling and Structure]]): the Cargo workspace with `cargo xtask` and
  its checks ([[Checks]]), CI, the Claude Code kit ([[Toolkit]]) and this vault.

## Next

- **The forge** ([[The Forge Comes to This Repo, Stays Python and Makes 3D Models]]): No Shores' forge modules the
  prototype loads, its data files, and the prototype that renders the armour set and the carbine with No Shores'
  first-person hands ([[The Hands Are No Shores' Own First-Person Hands]]). 24 of its modules pass 600 lines: it
  needs the owner's yes to be kept as shipped, as No Shores keeps it, or it is split first.
- **The game's first crate** on Bevy ([[Stargrim Is Completely Rust, on Bevy]]).
- The prototype's rough spots: the chest plate follows the body's muscles and the suit shows through it in places;
  the pauldrons are open underneath.
