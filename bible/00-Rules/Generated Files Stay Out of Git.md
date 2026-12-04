---
type: rule
---
# Generated Files Stay Out of Git

Anything a tool makes (the forge's models and renders, game builds) is generated from sources in the repository and
kept outside git. Git holds the sources and the tools, never their output.

**Why.** DFO Online kept forge renders in 251 branches of their own, and its deploy needed size guards at 900 MB and
1.8 GB.

**Checked by.** Review, and `.gitignore` for the folders tools write to.
