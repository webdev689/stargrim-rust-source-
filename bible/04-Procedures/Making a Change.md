---
type: procedure
---
# Making a Change

1. **Branch** from an up-to-date `main` ([[Branches and Merging]]).
2. **Make one change.** If it grows past a few days of work, split it, or merge the finished part switched off.
3. **Test the behaviour** you added or changed ([[Testing]]).
4. **Update the note** of every system whose behaviour changed, or write one ([[Writing Notes]]).
5. **Run `cargo xtask repo` and the tests of what changed** until they pass, after the last edit: `cargo test -p` on
   each crate changed and `cargo clippy -q -p <crate> --all-targets -- -D warnings`. In a cloud session the kit's
   pre-push hook then runs the quick checks and refuses the push at the first that fails ([[Toolkit]]). CI runs the
   whole `cargo xtask check` on the pull request.
6. **Open a pull request.** Its description says what changed, why, and how it was tested. History goes here, not
   in the code or the bible. When the branch takes on more asks, or a design is reversed, rewrite the title and
   description against `git diff origin/main...HEAD`: every test, file and number they name exists on the head.
7. **Ask the owner**, then merge with a merge commit once CI is green on the branch's latest commit, and delete the
   branch ([[Branches and Merging]]). Every merge into `main` and every deploy waits for the owner's yes, every time.
   A merge into `main` also builds and releases the Windows client ([[Client]]).

## Done means

- `cargo xtask check` passes in CI on the branch's head.
- Every behaviour change has a test and an up-to-date note.
- Nothing in the change invents game design: design comes from the owner ([[Stargrim]]).
