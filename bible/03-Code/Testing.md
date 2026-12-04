---
type: reference
---
# Testing

Tests say what the code does ([[Tests Check Behaviour]]). They run in `cargo xtask check`, which CI runs on every pull
request's head; before a push, what [[Making a Change]] (step 5) names runs. `cargo test -p <crate>` runs one crate's.

## Where tests live

- **Rust unit tests** sit with the code: a `mod tests` at the foot of the file, or a sibling `<name>_tests.rs`
  included with `#[path]` when the cases are long ([[Small Files]]).
- **Integration tests** for a crate's public behaviour go in its `tests/` folder.
- **A Bevy system** is tested in a headless `App`: `MinimalPlugins`, the resources the system reads inserted by hand,
  and `TimeUpdateStrategy::ManualDuration` so each `update` is a frame of a known length
  (`crates/game/src/player.rs` holds one).
- **What the game reads from the forge** is held to the forge's own text: a Rust test reads `tools/prototype/export.py`
  with `include_str!` and checks the file names and empties the game loads are the ones it writes, so the two cannot
  drift apart unseen.
- **Drawing** is checked by running the game; the pure parts around it (places, angles, units, easing) are
  unit-tested.

## What a good test looks like

- Named for the behaviour: `w_walks_ahead_and_a_diagonal_is_no_faster`, not `test_3`.
- Made-up inputs a reader can follow, built in the test, with the game's own constants. A precondition is set directly
  with a helper, not through a lucky seed, and a fixture fails loudly past its cap.
- Its expected answer comes from what the player sees or from running the simulation, never from restating the code's
  formula or importing the tolerance under test.
- It covers the input's whole range, bounds both sides, and reads explicit state (an action, a flag), never a rounded
  or packed number compared with zero.
- One behaviour per test; the assertion says what was expected.
- A property run that checks something is conserved (totals, rows) also asserts that the run did something: a run
  that did nothing conserves everything.
- Checks results through public functions, not private state.
- Covers every place the behaviour runs: when a feature is switched on in more places, its tests widen to all of them
  in the same change.

## Measuring

- A long run measures whatever surrounds it. Run timings on an idle machine, with no cargo build or render beside
  them, and rerun a timing failure idle before reading it as a regression. A baseline runs before the first edit or in
  a worktree of its own. `cargo test --workspace --no-fail-fast` shows every failure, not the first.
- Give an `#[ignore]` measurement a reason that says how it runs and what it needs; `grep -rn '#\[ignore' crates` lists
  them. Give it one cheap test that is not ignored, building its scenario and asserting it happened, so CI breaks when
  the code moves. A number the bible quotes names its command and is rerun when the code under it moves.
- To compare an older commit's speed with the current one, build it in a worktree, into that worktree's own
  `target/`. Never point two checkouts at one `CARGO_TARGET_DIR`: each overwrites the other's binaries, and
  `cargo xtask check` refuses one outside the checkout. Frame time is read with the game's own readout
  ([[Performance]]).

## What we do not do

- Pin line numbers, line text or file layout.
- Keep records tied to where code sits.
- Snapshot large outputs that change with every tuning pass. Tuning numbers live in data, and a test checks the
  property that matters, not the number.
- Keep a test whose behaviour is gone.
