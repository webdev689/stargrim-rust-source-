---
type: system
status: live
code:
  - crates/launcher/src/main.rs#LATEST
  - crates/launcher/src/main.rs#home
  - crates/launcher/src/lib.rs#release_of
  - crates/launcher/src/lib.rs#update
  - crates/launcher/src/lib.rs#current
  - crates/launcher/src/lib.rs#tar
  - crates/game/src/lib.rs#generated
  - .github/workflows/ci.yml
---
# Client

The game as a player installs it on Windows: one download, `Stargrim.exe`, that brings the game up to the newest
build each time it opens ([[Stargrim Has a Windows Client That Updates Itself on Each Merge]]).

## How it works

- **A build** is the [[Game]]'s program, `stargrim.exe`, beside the forge's models in `generated/models/`
  ([[Forge]]), packed as `stargrim-windows.tar.gz`. The game finds its models from its own folder; run through
  `cargo`, it finds them in the checkout instead.
- **CI builds it on every run** (`.github/workflows/ci.yml`): `models` makes the models in Blender's Python, and
  `windows` builds the game and the launcher on Windows, runs the launcher's tests there and packs the build. `check`
  passes only when the build did, so a pull request cannot break it.
- **Each merge into `main` releases it**: `release` makes a GitHub release named for the commit, `build-<sha7>`
  ([[Versions Are Not Counters]]), carrying the build and the launcher. A pull request's run releases nothing.
- **The launcher** is `Stargrim.exe`. Each time it opens:
  1. it asks GitHub's API for the newest release, and goes straight to the game when it already has that build;
  2. otherwise it downloads the build and checks it against the digest GitHub keeps for it, refusing one that
     differs;
  3. it unpacks the build into a folder of its own, under `%LOCALAPPDATA%\Stargrim\builds\`, with Windows' own
     `tar`. The file `current` names the build to play, and changes only once the new build is whole;
  4. it removes the older builds; one a game is still running from goes at a later update;
  5. it starts the game.
- **Offline**, or when GitHub fails, the launcher says why and plays the build it already has.

## Running it

- **To play**: download `Stargrim.exe` from the newest release,
  `https://github.com/webdev689/stargrim-rust-source-/releases/latest/download/Stargrim.exe`, and open it.
- **To try the launcher from source**: `cargo run -p launcher` fetches the newest release for this system. Only
  Windows has builds, so elsewhere it says the release has none.

## Limits

- Unsigned: Windows SmartScreen warns on the first open ("Windows protected your PC", then "More info" and "Run
  anyway"). Signing needs a certificate, a key the owner names ([[Rules]]).
- The launcher updates the game, not itself: a new launcher means downloading `Stargrim.exe` again.
- Windows only, and the game's log goes nowhere in a released build: it opens without a console.
- GitHub's API answers 60 questions an hour from one address without signing in, so a launcher opened more often
  than that plays the build already here.
- A release job run again for the same commit fails, because its release already exists.
