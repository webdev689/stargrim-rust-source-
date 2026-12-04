---
type: decision
date: 2026-12-04
status: in force
---
# Stargrim Is Completely Rust, on Bevy

> "5. Completely rust"

Asked whether the game should run on the Bevy engine or on a renderer of our own:

> "Whatever is best"

## What it settles

- The game, its client and anything it runs online are written in Rust.
- The forge is a tool, not the game: it stays Python in Blender
  ([[The Forge Comes to This Repo, Stays Python and Makes 3D Models]]).

## Claude's calls

- **The game runs on Bevy.** A first-person 3D game needs a renderer, scenes, input, audio, animation and asset
  loading. Bevy gives all of them in Rust; a wgpu renderer of our own would mean writing each one first.
