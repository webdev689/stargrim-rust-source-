# Stargrim

A first-person science fiction game, single player with online co-op; what it will be beyond that is not decided
yet. Everything is Rust; the forge that makes its models is Python in Blender.

## Start

```sh
cargo xtask check   # everything CI runs
cargo xtask repo    # only the repo checks
```

Rust is pinned in `rust-toolchain.toml`; `rustup` installs it on first use. On Linux the game builds against
`pkg-config`, `libwayland-dev` and `libxkbcommon-dev`.

## Play the prototype

```sh
pip install --require-hashes --only-binary=:all: -r tools/prototype/requirements.txt   # Blender, Python 3.13
python tools/prototype/export.py   # the forge's models, into generated/models
cargo run -p game                  # click to look, W A S D to walk, hold the right button to aim
```

## The bible

`bible/` is an Obsidian vault: open the folder as a vault. Start at `bible/Home.md`. It holds how things work now,
the rules every change follows, the procedures, and the owner's decisions.
