---
type: index
---
# Rules

Ten rules, carried over from No Shores with its structure
([[The Repo Is Public and Carries No Shores' Tooling and Structure]]); each rule's Why gives what DFO Online, the
game before No Shores, taught. Each is in force everywhere from the first commit: no baselines, no ratchets, no list
of exceptions waiting to shrink. Most are checked by `cargo xtask check` ([[Checks]]); the rest are held in review.
A new rule needs the owner's agreement.

| Rule | In short | Checked by |
|---|---|---|
| [[Own Work]] | Everything in the repo is made by us or by our tools | review |
| [[Small Files]] | A source file holds 600 lines at most, a test file 800 | size check |
| [[Names Say What They Are]] | Names are spelled out | clippy |
| [[Comments Say Why]] | Eight lines at most, and no history | comments check |
| [[Notes Say How It Works Now]] | Each system has a note, updated in the same change | vault check, review |
| [[Tests Check Behaviour]] | Tests pin what the code does, never where its lines sit | review |
| [[Short Branches, Green Main]] | Small changes, merged within days; main always passes | CI, python check, review |
| [[Generated Files Stay Out of Git]] | Models, renders and builds live outside git | review |
| [[Versions Are Not Counters]] | Migrations by timestamp, protocol versions by hash | versions check, review |
| [[Plain Text]] | Text is easily explained, never AI text, never bloat | review |
