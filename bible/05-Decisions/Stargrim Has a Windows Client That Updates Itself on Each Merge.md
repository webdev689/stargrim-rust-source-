---
type: decision
date: 2026-12-04
status: in force
---
# Stargrim Has a Windows Client That Updates Itself on Each Merge

> "What about an install I can download and update whenever we make a push? A proper client?"

Asked which computer it is for, whether the launcher updates by itself or asks first, and whether each merge to
`main` makes a new build while a pull request's pushes only run the checks:

> "1. Windows
> 2. Auto
> 3. Yes"

## What it settles

- Stargrim has a client for Windows, installed once ([[Client]]).
- It updates itself: each time it opens, it takes the newest build before the game starts, without asking.
- Each merge to `main` makes a new build once its checks pass; a pull request's pushes only run the checks. The
  owner's yes to a merge is the yes to its build ([[Making a Change]]).

## Claude's calls

- **A launcher and the game**: the launcher, downloaded once, fetches each build from the repository's GitHub
  releases into the player's own folder (`%LOCALAPPDATA%\Stargrim`) and starts the game; it keeps going with the
  build it has when it cannot reach GitHub.
- **Unsigned for now**: Windows warns of an unknown publisher the first time; signing it needs a certificate, a key
  the owner names.
- **A build is named for its commit**, never numbered ([[Versions Are Not Counters]]).
