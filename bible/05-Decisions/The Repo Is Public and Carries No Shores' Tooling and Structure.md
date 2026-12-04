---
type: decision
date: 2026-12-04
status: in force
---
# The Repo Is Public and Carries No Shores' Tooling and Structure

> "2. Public, name it stargrim-rust-source"

> "7. I want pur tooling and structure to carry over to this new repo."

Asked whether the first commit may go straight to `main`, with pull requests after that:

> "1. Yes"

## What it settles

- The repository is public, `webdev689/stargrim-rust-source-` (the trailing hyphen is the name it was made with).
- No Shores' tooling and structure come over: the bible's layout, the [[Rules]], the procedures, `cargo xtask` and
  its checks, CI, and the Claude Code kit ([[Toolkit]]). What serves only No Shores (its TypeScript client, its
  web, Reddit and Discord deploys, its game's content) stays there.
- The first commit, this structure, went straight to `main`. Every change after it is a pull request, merged only
  on the owner's yes ([[Making a Change]]).
