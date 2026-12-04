# Stargrim

> "I'm envisioning a sort of science fiction space oriented game based off of Battlefront 2's galactic conquest
> mode."

A first-person science fiction game, single player with online co-op. Everything is Rust; the forge that makes its
models is Python in Blender.

## Start

```sh
cargo xtask check   # everything CI runs
cargo xtask repo    # only the repo checks
```

Rust is pinned in `rust-toolchain.toml`; `rustup` installs it on first use.

## The bible

`bible/` is an Obsidian vault: open the folder as a vault. Start at `bible/Home.md`. It holds how things work now,
the rules every change follows, the procedures, and the owner's decisions.
