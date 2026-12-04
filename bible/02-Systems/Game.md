---
type: system
status: live
code:
  - crates/game/src/lib.rs#app
  - crates/game/src/lib.rs#LONGEST_FRAME
  - crates/game/src/stage.rs#CRATES
  - crates/game/src/player.rs#EYE_HEIGHT
  - crates/game/src/player.rs#projection
  - crates/game/src/player.rs#turned
  - crates/game/src/player.rs#step
  - crates/game/src/viewmodel.rs#SCHEME
  - crates/game/src/viewmodel.rs#held
  - crates/game/src/figures.rs#SCHEMES
---
# Game

The game itself, in Rust on Bevy ([[Stargrim Is Completely Rust, on Bevy]]): one window, in first person
([[Stargrim Is First Person, Single Player With Online Co-op]]). What the game will be is undecided
([[The Game's Scope Is Undecided]]); for now it holds one test stage, the forge's prototype in the engine, to walk
and look around in ([[Claude Sets Up the Repo]]).

## How it works

- **The stage**: the deck, the four crates with their glowing bands, the key, rim and fill lights and the sky's
  light, as the forge's prototype is shot (`tools/prototype/scene.py`), Blender's light units turned into Bevy's at
  the exposure both share. The sky lights both cameras, so metal has something to reflect.
- **First person**: the body stands on the deck and turns left and right; its eye, a camera at the forge figure's
  eye height (1.62 m), looks up and down. A click takes the mouse, Escape gives it back; W, A, S and D walk.
- **The arms and carbine** are the forge's viewmodel ([[Forge]]), held before the eye where the forge drew them, and
  drawn by a second camera over the world's, so they never sink into a wall. Holding the right button brings the
  sight to the eye: the viewmodel moves to the export's `sight` place, easing in and out. The sight's pane is
  see-through ([[The Sight Is See-Through]]): the export marks it blended, so the world drawn first shows through.
- **The figures**: the Vanguard set in its three colour schemes, standing at low ready ahead of first person.
- Both cameras see through the forge's first-person lens and tone-map as Blender does (AgX).
- A frame counts for at most a tenth of a second, so a stall does not carry the player across the deck.

## Running it

1. Make the models once, and again whenever the forge changes: `python tools/prototype/export.py`, in Blender's
   Python ([[Forge]]). They go to `generated/models/`.
2. `cargo run -p game`. Without the models the stage still runs, and the log names each file it could not load.
   `STARGRIM_PERF=1 cargo run -p game` also logs the frame time each second ([[Performance]]).

Building it on Linux needs the Wayland and keyboard libraries (`libwayland-dev`, `libxkbcommon-dev`) and `pkg-config`
([[Toolchain]]).

## Limits

- One stage and no rules: nothing to shoot, no other player.
- The figures stand still: the forge does not write skeletons or animations yet.
- The deck is one flat colour; the forge's panel grid is a Blender pattern, not yet a texture.
- The stage reads darker than the forge's pictures. Its lamps are in the units Blender's glTF export and Bevy's import
  agree on, but they are small spheres shining all round, standing in for Blender's broad area lights, which shine
  only ahead; and there is no lamp by the eye as the forge's first-person shots have.
- The game finds the models from its own folder (`crates/game`), so it runs from a checkout, through `cargo run`.
