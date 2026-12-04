---
type: reference
code:
  - tools/claude-toolkit/install-all.sh
  - tools/claude-toolkit/check-tools.sh
  - tools/claude-toolkit/hooks/kit-check.sh
  - tools/claude-toolkit/workers/run-worker.sh
  - tools/claude-toolkit/workers/brief-common-template.md
  - tools/claude-toolkit/toolkit-data.sh
---
# Toolkit

How Claude uses the Claude Code kit in `tools/claude-toolkit/`, carried over from No Shores
([[The Repo Is Public and Carries No Shores' Tooling and Structure]]). `CLAUDE.md` says when to install it and what
each session does at its start and end; this note says how to use each tool.

## Running the kit

- Call its scripts as `bash x.sh` or `python3 x.py`. Start a long background job (a render, a build) with
  `timeout: 7200000`: the default limit kills it.
- The kit runs only in cloud sessions, where `CLAUDE_CODE_REMOTE` is `true`: it is built for their Linux containers.
  A cloud session that starts, resumes or comes back from a compaction without the kit is told so before any work:
  the repository's `.claude/settings.json` runs `hooks/kit-check.sh` at each start of one. A session on the owner's
  own computer is told nothing.
- After any change to the kit, run `bash tools/claude-toolkit/check-tools.sh --worker` and expect no FAIL line. It
  checks the repository it sits in (its main checkout), unless `REPO_DIR` names another.
- A session or worker runs before a push what [[Making a Change]] (step 5) says, never the whole `cargo xtask check`:
  CI runs that on the pull request, and that is what says a change is done.
- After each push, and before rewriting the hand-off, run `bash tools/claude-toolkit/pr-state.sh`. For each local
  branch with commits not on `origin/main` it prints them, whether the branch merges cleanly (a pull request that
  conflicts starts no CI run, and the script fails) and whether origin holds its head.
- Everything the install fetches is pinned: a commit's full hash, a version, or rtk's archive by its SHA-256. Bump a
  pin on purpose, after reading what changed. Git trusts only `REPO_DIR` when another user owns it.
- Plugins and MCP servers the install adds load in the next session. In the session that ran the install, use a
  skill by reading its `SKILL.md` (`find ~/.claude/plugins/cache -path '*skills/<name>/SKILL.md'`), and hand Serena
  and claude-mem work to a worker.
- `SHARED_DIR` defaults to `~/toolkit-data`, which a cloud container loses at its end. The task-observer log carries
  over on the repository's orphan branch `toolkit-data`: the install restores it once a container
  (`toolkit-data.sh restore`), and `toolkit-data.sh save`, last at a session's end, commits it there, keeping a
  parallel session's save. `toolkit-data-test.sh`, run by check-tools, holds that.
- The network the kit needs: github.com, raw.githubusercontent.com, registry.npmjs.org (the Claude CLI and
  claude-mem), pypi.org, files.pythonhosted.org, mcp.context7.com, skillsmp.com, and the AI provider's host for
  `headroom learn`. The SkillsMP and Context7 keys are network secrets the proxy adds; their variables hold only the
  placeholder `proxy-injected`.

## Tools

| Tool | How to use it |
|---|---|
| graphify | The code map. `graphify explain <symbol or file>` or `graphify path <A> <B>`; `graphify query` only with a pointed question. Ask it before grepping big files; update it after every merge or commit. |
| Serena | MCP: `find_symbol`, `find_referencing_symbols`, `get_symbols_overview`, `replace_symbol_body`, for Rust. After `replace_symbol_body` re-read the lines above the symbol: its range takes in its doc comment and attributes. |
| claude-mem | Search it before re-investigating anything. Not for code: use Serena. |
| Headroom | `headroom_compress` and `headroom_retrieve` for big outputs. `headroom learn` only suggests: a lesson goes into `CLAUDE.local.md` by hand once checked against CLAUDE.md. |
| Context7 | MCP: a library's current docs (Bevy's among them) before guessing its API. |
| superpowers | brainstorming, writing-plans, test-driven-development, verification-before-completion, systematic-debugging; requesting-code-review for the final review. |
| ponytail | The smallest complete change; a ponytail review before each merge and on the final diff. |
| Caveman | Through the kit's SubagentStart hook only: sub-agents and workers are terse; replies to the owner stay in full sentences. |
| rtk | Compacts `git status`, `git log` and `ls`; reads, greps, diffs, cargo's builds and tests, and `git push` stay exact. If an output looks cut, run it again as `rtk bypass <command>`. |
| MarkItDown | `markitdown <file>` turns an uploaded PDF, Word, Excel or PowerPoint file into Markdown. |
| SkillsMP | Find a skill for a new kind of job. |
| Web research | WebSearch, then WebFetch on the pages that hold the answer. A page that answers 200 with almost no text was built by JavaScript, not refused: read it with the preinstalled Chromium (`page.goto(url, { waitUntil: 'networkidle' })`, then `document.body.innerText`). reddit is closed to WebSearch; GameSpot, GameFAQs, Tom's Hardware and dotesports refuse WebFetch, and fandom answers 402, so spend no calls on them. A research worker tags each fact as read on the page or taken from a search summary, and says up front which fetches failed. A DNS failure is the environment's allowlist, which the owner can widen, not a refusal. A PDF comes back as binary: run `pdftotext -layout` on the file WebFetch saved. |
| claude-code-setup | "recommend Claude Code automations for this project" when the setup is reviewed or a new stack arrives. |
| task-observer | Log each correction, tool clash or slow rule with its `new-observation.sh` into `$SHARED_DIR/task-observer`, never the repo. Workers never log; they end with an "OBSERVATIONS:" line and the controller logs it. The owner approves every rule change at a review. |
| Syntax hook | "syntax check failed" after an Edit or Write means fix it now. |
| Commit guard | The pre-commit hook refuses `.zip` archives, C2PA-stamped PNGs, line-ending flips and symbolic links; the commit-msg hook refuses a first line over 100 characters or holding a trailer, and in a cloud session a commit without its `Claude-Session:` trailer. Never bypass a hook with `--no-verify`. |
| Push guard | The pre-push hook runs `cargo xtask repo`, and `cargo check --workspace --all-targets` when Rust changed, on the worktree pushed, and refuses the push at the first that fails, naming it. It refuses to push a commit that is not the worktree's `HEAD`, and a push from a branch other than `main` that would start a publishing workflow; `ALLOW_PUBLISH=1 git push ...` only with the owner's yes. |
| Hook refresh | The post-merge and post-checkout hooks lay the kit's hooks again from `origin/main` wherever they differ, so merging `main` brings its newer guards into the session. |
| Bash guard | `hooks/rtk-guard.py` refuses `pkill -f` (stop a process by its pid), polling CI with `gh` in a loop (subscribe to the pull request's activity instead) and `git stash` during a merge. |
| Question guard | `hooks/ask-guard.py` refuses an AskUserQuestion until a read-only check has passed it. Hand the pending file to a read-only sub-agent that checks every fact the question states against the code and the notes, then `python3 ~/.claude/hooks/ask-guard.py --pass <hash>` and ask it again unchanged. |

## Audits

- After a feature of more than a few days, and before a pull request from several workers leaves draft, read-only
  reviewers go over the integrated diff (`origin/main...HEAD`), beside the reviewer each worker ends with: one, or for
  a change over about 20 files one for each area it touches, with that area's files, notes and spec sections. Each
  brief gives what is already fixed and a findings format (file and line, the failing case, confidence), and none of
  the controller's conclusions; they run no builds, so the CPU stays free.
- A brief is built from records, not memory: the owner quoted from the transcript, with the text they saw just before;
  the "known, left" list from a grep of `bible/Hand-off.md` and the open pull requests' text; for a catch-up, main's
  new decisions and checks since the base (`git diff <base> origin/main -- bible/05-Decisions crates/xtask`).
- Before the brief, `git fetch origin main`, commit the work and pin the auditor to a commit (a worktree at it, or
  `git show <sha>:<path>`). Name the range by commits, `<merge-base>..<sha>`, or `HEAD^2..HEAD` when the head merged
  main; `git merge-tree --write-tree --name-only HEAD origin/main` makes a conflict with main a finding. Make
  no edit in the pinned tree until the auditor reports.
- Time a slow test alone, after a build: `time cargo test -q -p <crate> <test> -- --exact`. A new test stays under
  about 1 s on one core.
- Each finding is measured before it is fixed: write the test that would catch it, with fixture values where the buggy
  output differs from the expected, run it, and size the fix to what fails, not to the finding's wording.
- The fixes are done when reverting each one's own lines alone (never the whole file or a stash) fails its new
  assertion with that assertion's message, a side-effect review of the merged diff finds nothing beyond each fix's
  stated change, and each finding is checked off against the pull request's text.

## Workers

Work that fans out goes to headless workers, each in its own git worktree. Workers run only targeted checks; CI runs
the one full check on the pull request.

- Start one detached, `setsid nohup bash tools/claude-toolkit/workers/run-worker.sh <worktree> <brief> >/dev/null 2>&1
  </dev/null &`, and wait on it with `tools/claude-toolkit/workers/wait-worker.sh <name>` (Bash, in the background,
  timeout 7200000). Each gets Serena pinned to its worktree, Context7, Headroom, claude-mem and SkillsMP, and builds
  into its own `target/` (`CARGO_TARGET_DIR` unset).
- run-worker.sh refuses a start while 2 workers run (`WORKERS_MAX`) or with under 15 GB free. As a worker exits it is
  audited, resumed once if its reply lacks the INBOX or OBSERVATIONS line, and what it left running is stopped.
- After a merge, `bash tools/claude-toolkit/workers/clear-target.sh <name>` deletes that worktree's `target/`.
- Every brief starts from `tools/claude-toolkit/workers/brief-common-template.md`.
- A late change goes in the worker's inbox (`~/wt/reports/inbox-<name>.md`, under a `## <short heading>` line).
- Every worker ends with superpowers:verification-before-completion, one reviewer sub-agent, then
  ponytail:ponytail-review on its diff.
- Before merging a worker's branch: `python3 tools/claude-toolkit/workers/audit.py <worktree>` (its MISSING line must
  say none; UNCOMMITTED names edits left out of the worker's commits) and a ponytail review of its diff.
