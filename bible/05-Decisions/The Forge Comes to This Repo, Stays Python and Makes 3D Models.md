---
type: decision
date: 2026-12-04
status: in force
---
# The Forge Comes to This Repo, Stays Python and Makes 3D Models

> "3. This seperate forge can go in this repo"

Asked whether the forge stays Python, and whether it should make 3D models rather than picture strips:

> "Whatever is best"

> "Whatever is best"

## What it settles

- Stargrim's forge lives in this repository, under `tools/forge/`.

## Claude's calls

- **The forge stays Python, run in Blender.** Blender is scripted only in Python, and the forge is No Shores' own
  forge carried over.
- **It makes 3D models**: meshes, skeletons and animations, written as glTF. A first-person 3D game draws models, not
  picture strips.
