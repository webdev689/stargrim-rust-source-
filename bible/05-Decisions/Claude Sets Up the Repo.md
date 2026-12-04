---
type: decision
date: 2026-12-04
status: in force
---
# Claude Sets Up the Repo

Asked whether the forge's 24 modules over 600 lines may be kept as No Shores ships them rather than split, and
whether the forge's pull request may merge:

> "This is all you. Be as detailed as possible setting this repo up"

## What it settles

- Setting the repository up is Claude's to do, in full. Each choice Claude makes in it is listed below, and each is
  the owner's to change.

## Claude's calls

- **The forge is kept as No Shores ships it** ([[Forge]]): its modules are not split, and the size and comments checks
  skip `tools/forge/` as they skip the Claude Code kit ([[Checks]]).
- **The forge writes glTF binaries** to `generated/models/`, outside git ([[Generated Files Stay Out of Git]]): the
  Vanguard set at low ready in each colour scheme, and first person's arms and carbine at the hip with the sight's
  place beside them. No skeleton or animation yet.
- **The game is one crate, `game`, whose program is `stargrim`** ([[Game]]), on Bevy 0.20 with its 3D parts only: no
  sound, gamepads or on-screen text yet, since each brings system libraries to build and nothing uses them. Rust is
  pinned at 1.97.1, which Bevy 0.20 needs.
- **The first stage is the forge's prototype in the engine**: its deck, crates and lights, the three schemes' figures
  standing ahead, and first person walking among them.
- **First person sees through the forge's lens** (No Shores' focal length on its 320 by 200 screen), the world and the
  arms alike, so the arms sit on screen where the forge drew them; the arms and carbine are drawn by a camera of their
  own, so they never sink into a wall.
- **The test stage's controls**: a click takes the mouse, Escape gives it back; W, A, S and D walk, the mouse looks;
  holding the right button brings the sight to the eye in a fifth of a second. The pace, 3 metres a second, stands
  in until the owner sets it ([[Open Questions]]).
- **First person wears the navy scheme**, the first the owner saw, until the owner picks ([[Open Questions]]).
