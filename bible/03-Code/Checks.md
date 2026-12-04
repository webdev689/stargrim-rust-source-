---
type: reference
code:
  - crates/xtask/src/checks/mod.rs#run_all
  - crates/xtask/src/toolchain.rs#STEPS
---
# Checks

`cargo xtask check` runs everything CI runs, and its last line names the commit it checked and the verdict. It runs
the repo checks, then `cargo fmt --check`, then clippy with warnings denied, then every test (with cargo-nextest where
it is installed, else `cargo test --workspace`). `cargo xtask repo` runs only the repo checks.

The parts: `cargo xtask check rest` (the repo checks, formatting and lints) and `cargo xtask check rust` (the tests);
`check rust 1/2` runs that share of the tests with cargo-nextest, and `check rust archive <file>` builds them all into
a nextest archive a share can run from. CI runs `rest` and `rust` side by side, each on a runner of its own, and a
last job, `check`, passes only when both did ([[Performance]]).

## The repo checks

| Check | What it refuses |
|---|---|
| layout | A top-level entry not in the repo's layout, and a crate folder named unlike its crate |
| size | A source file past 600 lines, a test file past 800 ([[Small Files]]) |
| comments | A comment past eight lines, history or a note named in one, a long line ([[Comments Say Why]]) |
| versions | A migration not named by its UTC timestamp ([[Versions Are Not Counters]]) |
| crates | A crate depending on what it may not, and any attribute that lets in unsafe code |
| vault | A wikilink to no note, a link broken across lines, a missing `code:` path or symbol, a long line ([[Notes Say How It Works Now]]) |
| python | Python under `tools/` that does not compile or reads an undefined name ([[Short Branches, Green Main]]) |

The Claude Code kit (`tools/claude-toolkit/`) and No Shores' forge (`tools/forge/`) are kept as they are shipped: the
size, comments and python checks skip them ([[Toolkit]], [[Forge]]).

`cargo xtask decisions [base]` maps the files changed against `base` (by default `origin/main`) through each system
note's `code:` to the decisions that note links, and prints them ([[Recording a Decision]]).

## Adding a check

A check earns its place by catching something review keeps missing. It needs the owner's agreement, a test on
made-up input, and must hold everywhere the day it lands: if the code does not pass it yet, fix the code in the same
change. No baselines. Before it is added or tightened, prototype it over the whole repo: count its false alarms on
real cases and its misses on a generated bad set, then prove the xtask version by planting one bad case for each new
rule.
