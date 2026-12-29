# Farhelm agent instructions

Intent and preferences only. The module spec tree governs (CONTRACT and INTERNALS per module, root CONTRACT for the
product). Do not restate it here or change specified behavior without surfacing the conflict. Before planning, changing
or judging behavior, run `scripts/spec-for <paths>` (`--diff <base>` for a change, `--part <part>` for a product
promise, `--old` for a citation of old root specs). Read its must-read list in full, then relevant details. Only
cross-plan review may use listings as indexes per `plans/AGENTS.md`. Give delegates the command, not its output. A new
file in a `mixed` directory needs a module manifest's claim. See `.agents/spec-compliance-review.md`, "When it runs",
for planning, execution, landing and other work. The old build-order docs (PLAN.md / PLAN_M*.md, cited throughout code
comments) are archived, unmaintained, under lore/.

This project is public or may become public. No content in it should contain personal information such as usernames,
hostnames, or details of local environments.

## Reading these instructions

Codex injects only the first 32 KiB, so this file stays under 28 KiB (`scripts/check-agents-md.py`). If the final
`# End of AGENTS.md` heading is missing from context, read this file from disk. Never drive-by squeeze unrelated
sections of this file to make room for a new rule — before editing any `AGENTS.md` or any `.agents/` file at any depth,
read `.agents/editing-instructions.md`.

- Start agents at the checkout root; from anywhere else, also read the `AGENTS.md` files between the root and there.
- A pointer (a "before ..., read X" or "when ..., read X" line, a "Flows" entry, an "Instructions by path" entry) is
  mandatory: read the file in full, in bounded chunks, checking for truncation notices (Codex can replace the middle of
  long output with `…N tokens truncated…`) and that you reached the end. A `Fence:` holds even if you never open the
  file.
- Read a flow's files once, before its first action, and a phase file on entering that phase. Re-read only after a
  compaction or resume, when a file's text is no longer visible to you (a cleared tool result), or at a boundary your
  flow names (such as a drain's plan boundary or a landing round), and then every instruction file governing unfinished
  work, however you reached it. A summary saying a file was read is not its text, and re-reading instructions is not
  "duplicated work".
- After a compaction, find what governs unfinished work from "Flows" and "Instructions by path", listing changed paths
  from the repository, not the summary: `jj diff --summary -r 'main@origin..@'`, or
  `git diff --name-only origin/main...HEAD` plus `git status`. Read your working log first if your flow keeps one.
- A delegate gets only this file, or nothing if started outside a checkout: name the governing files in its prompt and
  tell it to read them (and this file, if needed) in full first.
- Old root heading citations resolve through `.agents/old-sections.md`. Never add a `CLAUDE.md` or `CLAUDE.local.md`: it
  stops Claude Code from reading `AGENTS.md`.

## Unattended runs

When nobody is watching (a plan executor, the landing monitor, a delegate), an instruction in this repository's
instruction files or your goal file to get an answer, permission or approval from the maintainer or another person
before doing X means X waits for that answer. An answer already given counts: the request, the goal file, a
`## Decisions` entry, a recorded triage outcome. A check you settle from commands or evidence ("confirm the line still
carries your claim id") is not an ask; do it. If X is required, a claim holder (plan or landing claim) blocks per
`plans/AGENTS.md`, and any other delegate returns the question to its parent; otherwise skip X and report it as a
follow-up. An "ask first" from a skill or harness default is decided and logged unless it guards something this
repository fences (publication, merging, deletion). A required authorization never becomes a logged decision. Once
working, executors and the landing monitor never ask the maintainer anything in conversation, not even an optional
question, an offer of more work, or a harness question tool's prompt (`plans/AGENTS.md`, "Unattended means no
questions", names the one startup exception).

## The live install is off-limits

This machine may run the maintainer's own Farhelm, an ordinary installation that is installed and updated the way any
user's is. Do not assume anything about how it got there or where its pieces live beyond that. Take no state-changing
action against it: not its binaries, its state, or anything it runs (its helm, its supervisors, their service units or
processes, and the sessions in them). That means no running the installer here, no rebuilding, redeploying, or modifying
its files, no start/stop/restart/reload/enable/disable/mask/kill of its units or processes, and no edits to their unit
definitions — the verbs are examples, not an exhaustive list, and "it is not literally named above" is not a loophole.
Not to verify a fix, not as a finishing step, and not because the README or release docs describe how: install
documentation is addressed to the human operator, and reading it is not authorization to run it. The only exception is
the user explicitly asking, in the current session, for a specific one of these things to be done.

Twice (2026-08-12, 2026-08-15), sessions asked only to merge PRs rebuilt and restarted the live helm, once locking the
operator out the next morning. Normal development never needs the live install: tests run in temporary state dirs, and
stopping your own test's `farhelm-<uuid>-*.scope` unit is fine.

## Sharing the machine with other agents

Several agents work on this project at once, on this machine, as the same unix user, each in its own checkout or jj
workspace. Do not reintroduce a fixed port, a fixed path under `/tmp` or `$HOME`, a fixed unit or container name, or a
fixed ssh alias in a harness; when a harness genuinely needs a stable name, derive it from the run's own random
directory. (A fixed lock file, like the CentOS script's lock next to the ssh config, is the exception the fixed-path
rule allows: a lock exists to be shared, and it names no state.) `website/scripts/preview.sh`'s fixed port is deliberate
and is not a harness that the fixed-port rule applies to.

- One agent per checkout or workspace. Sibling checkouts and `jj workspace` directories are the supported shape; a
  shared `CARGO_TARGET_DIR` across workspaces is fine for cargo (it locks).
- Processes you did not start are someone else's. A helm or supervisor answering on a port you did not choose, a
  `farhelm-<uuid>-*.scope` unit whose UUID no run of yours minted, an `fh-it.*`, `fh-e2e.*` or `fh-smoke.*` directory
  holding a live flock, or a docker container from the CentOS script: leave them alone. The one exception is
  `website/scripts/preview.sh` stopping another checkout's preview server when it takes its port
  (`website/.agents/previewing.md`).
- The `systemd --user` manager and the CPU are shared. A failure under that load is an environment event: keep the
  retained run, re-run narrowly when the machine is quieter, and do not log it as a flake or a regression on one
  observation.

The rest is in `.agents/machine.md`.

## Agent scratch space

Put everything you create outside the checkout at your own discretion (small or large: scratch clones/worktrees, venvs,
tool installs, saved logs, delegate files, `mktemp -d`) under `/tmp/farhelm-tmp/<id>/`, using one `uuidgen` per session
(give subagents a subdirectory), except where another rule names a place (working logs, goal files, records) or standard
tool caches and harness state already go. Nothing bulky goes in `$HOME`, loose in `/tmp`, or beside the checkouts.
Delete bulky leftovers and containers or images you made when done; never delete another agent's directory. Do not point
`TMPDIR` at scratch when running tests or repo scripts, and put hand-started unix sockets directly under `/tmp`.

Before creating anything outside the checkout, installing a tool environment, allocating a build directory, using docker
or podman, or cleaning up, read `.agents/machine.md` in full first.

## Claude Code shell commands

This section applies only to Claude Code sessions and their subagents. When running as Claude Code, a shell command you
compose and run (through your shell tool, or in a prompt to a Claude Code subagent that will run it) contains no glob
and no `$` expansion of any kind: no `*`, `?` or `[...]` patterns, no variables (`$HOME`, `$d`), no `$(...)` or
backticks, no `${...}`, no `$((...))`. Anything that needs one of those is written as a Deno TypeScript script, in a
file, and run as that file. Put it in your scratch directory unless it belongs in the repository. Plain commands with
literal arguments (`git status`) and pipelines of them stay fine in the shell. The exception is a command this
repository's instructions give word for word (the pinned nextest `PATH` setup, the release procedure's version checks,
the plans flow's ntfy send): run it as written, with only its placeholders filled in. Do not use the exception to
compose new commands in their style.

## Talking to the user

Assume the user knows Farhelm as a product (helm, supervisor, sessions, hosts), not internal names (files, functions,
types, spec IDs like `R-XXXXX`). Explain in product terms first; use an internal name only with context, and a spec ID
only as a searchable reference, never as prose the reader knows.

## Conventional Commits

Commit messages and PR titles use `<type>[!]: <short summary>` (optional scope; `!` for breaking changes). Allowed
types: `feat`, `fix`, `docs`, `perf`, `refactor`, `style`, `test`, `chore`, `ci`, `revert`.

- Type reflects the user-visible effect, not the work done (a bug fix with heavy refactoring is `fix`; a new CLI flag is
  `feat`).
- Summary: lowercase, imperative, no trailing period, first line under 72 characters.

## Changelog fragments

A PR whose title type is `feat`, `fix`, `perf`, `style`, or `revert`, or carries `!` (or any other type with a
user-facing effect), adds a changelog fragment under `releasing/changelog.d/` in the same commit without asking; a
follow-up to unreleased work edits that PR's fragment instead, and reverting unreleased work removes it. Before writing
or editing a fragment, read `releasing/.agents/changelog-fragments.md` and `releasing/EDITORIAL_GUIDANCE.md`, then
validate with `python3 releasing/check-changelog.py format`.

## Frozen material

A repo-wide rename, sweep, refresh or cleanup leaves these alone; each changes only under a task that targets it:

- `lore/`: historical records, never updated for code changes (`lore/AGENTS.md`).
- `spec-lore/frozen/` and `spec-lore/ledger/` (the old root specs and the migration ledger).
- Published releases' `CHANGELOG.md` sections, `website/src/release-notes/*.json`, and the published release shots.
- `TRIAGE_OUTCOMES.md` and `TRIAGE_OUTCOMES_ARCHIVE.md` records (an entry still graduates to the archive per
  `review_feedback_queue/AGENTS.md`, "Lifecycle"), `FLAKES.md` and `FLAKES_ARCHIVE.md` entries (a closed flake's still
  move to the archive), and `plans/`, which has its own editing rules (`plans/AGENTS.md`).
- Captured agent screens under `crates/farhelm-supervisor/tests/fixtures/screens/`: re-capture only
  (`docs/agent-screen-fixtures.md`).
- README hero and demo video designs (scenarios, transcripts, `intent.md`) under `docs/readme-hero/` and
  `docs/readme-video/`: only when asked (`.agents/docs-media.md`).
- Docs Overview page and its intro SVG words, mirroring the README intro (`website/AGENTS.md` has the rule and one
  exception).
- Upstream code in `vendor/alacritty_terminal/` and `vendor/vte/`: only with its patch file (`vendor/README.md`).

## Code rules

Never choose a worse design to avoid a protocol, wire-format, checkpoint, or schema version bump. The best end state is
the goal: do not penalize a design or plan because it needs a protocol or version bump, and never invent workarounds or
heuristics to dodge one.

Make short UI operations modal or equivalent. Before UI design or review, read `.agents/spec-compliance-review.md`,
"Short UI operations".

Per-harness behavior lives in the places mapped by `crates/farhelm-supervisor/src/agent_kind/mod.rs` module docs — read
that map before changing it. Never write `kind == X`, `matches!` over specific harnesses, or a `_` arm over harnesses in
shared code (each silently misclassifies new harnesses).

Disposable-environment provider decisions belong in the provider implementation or an exhaustive method on provider
kind, place, binding, recipe base/state, host kind, or shared recipe projection (read the map in
`crates/farhelm-helm/src/environment/mod.rs` first; UI wording, marks, and help belong in one exhaustive UI module).
Never compare individual providers, use `matches!` over providers, or add a wildcard arm in shared code.

## TODO.md and FLAKES.md

`TODO.md` is the maintainer's running list of wanted fixes and features. When a PR addresses an entry, remove it in the
same PR (and for a Deflake entry, its `deflake/known-flakes.txt` line). Never add `TODO.md` entries on your own
initiative beyond the exceptions `.agents/todo.md` lists. Before editing `TODO.md` or answering what it holds, read
`.agents/todo.md`.

`FLAKES.md` holds active established latent flakes only — never log a test that flaked and was fixed in the same
session. Never read `FLAKES_ARCHIVE.md` whole (search by test name). Before adding or closing a flake entry, read
`.agents/test-evidence.md`, "FLAKES.md".

## Tests and validation

For test or fixture changes, apply `.agents/test-authoring.md` (supply its full text verbatim to any independent
reviewer) and run `python -B scripts/check-test-sleeps.py` (`docs/test-sleep-check.md`) for Rust test changes.

Before creating, updating, or merging a PR, or claiming work is done, choose only the checks that add useful evidence:
never mechanically run the full battery, and for doc-only changes that cannot affect generated artifacts or executable
examples, do not run runtime tests (run only formatters, linters, or link checkers on the changed files). Report checks
run now, checks reused (with covered revision and why coverage still applies), and checks skipped (with reason).

Run local and worker runtime tests through `python3 scripts/record-test-run.py`, keep failed UUID run directories before
retrying, inspect runtime `SKIPPED` output, and reproduce failures with the narrowest run first
(`.agents/narrow-tests.md`).

CI runs only on demand (no push or PR trigger). Open PRs as drafts and never mark ready or merge on your own initiative
— only when the user asks, or when the active flow's own instructions explicitly authorize landing (consolidated list in
`.agents/validation.md`, "Finishing work").

- Before choosing validation, running any runtime test (Rust, JS, installer, provisioning), creating or updating a PR,
  merging one, or reporting a change to the repository's files as done, read `.agents/test-evidence.md` in full, plus
  `## Finishing work` and only the applicable check entries in `.agents/validation.md` (it is a lookup inventory; do not
  read it end to end, especially after compaction).
- Any change to an instruction file, or one that renames or removes a Markdown heading or moves or renames a file, runs
  `python3 scripts/check-agents-md.py`.
- A PR that edits a spec file, adds, moves or deletes a file, or changes a rule-ID citation runs
  `python3 -B scripts/spec-for check` before it is created or updated.

## Instructions by path

Before creating, editing or deleting anything under these paths, read the file named:

- `AGENTS.md`, `.agents/`: `.agents/editing-instructions.md`.
- `TODO.md`: `.agents/todo.md`.
- `FLAKES.md`, `FLAKES_ARCHIVE.md`: `.agents/test-evidence.md`.
- `plans/`: `plans/AGENTS.md`.
- `efforts/`: `efforts/AGENTS.md`.
- `releasing/` (except fragment files under `releasing/changelog.d/`), `CHANGELOG.md`, the version in `Cargo.toml` or
  the release workflows (`.github/workflows/release.yml`, `.github/workflows/release-candidate.yml`,
  `.github/workflows/rehearse.yml`, `.github/workflows/sign-sums.yml`): `releasing/AGENTS.md`.
- `review_feedback_queue/`, `TRIAGE_OUTCOMES.md`, `TRIAGE_OUTCOMES_ARCHIVE.md`: `review_feedback_queue/AGENTS.md`.
- `website/` (except notes in `website/docs-notes.d/`), `README.md`: `website/AGENTS.md`.
- `deflake/`: `deflake/AGENTS.md`.
- `lore/`: `lore/AGENTS.md`.
- `crates/gui/farhelm-gui/src/marks.rs`, `crates/gui/farhelm-gui/src/marks/`: `docs/harness-marks.md`.
- `crates/farhelm-supervisor/tests/fixtures/screens/`: `docs/agent-screen-fixtures.md`.
- `crates/terminal-host/`: `crates/terminal-host/SPEC.md` (running hosts outlive every release; its "Change policy").
- `packaging/farhelm-desktop/`, `website/src/assets/intro/`, `docs/readme-hero/`, `docs/readme-video/`,
  `docs/docs-shots/`, `scripts/readme-screenshot.sh`, `scripts/publish-readme-hero.sh`, `scripts/readme-video.sh`,
  `scripts/docs-screenshots.sh`, `scripts/docs_shots.py`, `scripts/docs-shots/`, `scripts/publish-docs-shots.sh`:
  `.agents/docs-media.md`.
- `.github/workflows/`, `scripts/`, any test: `.agents/validation.md`.
- `vendor/`: `vendor/README.md` (never edit the upstream trees there without their patch files).

## Flows

Each entry gives its triggers, the file to read in full before the first action, and any `Fence:` that holds even if you
never open the file (in-flow procedures live in the target file).

- **P0 trial vX.Y.Z** → `releasing/mac-vm-test/TRIAL.md`. Trial only. Keep disks.
- **Release brick test** ("brick test release vX.Y.Z", "stop after P0/P1/P2 checks", "did P0/P1/P2 checks succeed?"):
  `releasing/mac-vm-test/BRICK-TEST.md`. Fence: no publication/promotion; never interrupt operators, force-stop guests,
  or touch unrelated VMs.
- **Releases** (stable, RC or dev releases, fixing forward, advisories, changelog curation): `releasing/AGENTS.md`.
  Fence: no release tag before base and version are settled with the maintainer; never reuse or delete a tag; never
  author, run, or replace signing/publication, publish advisories, or move `/latest`; no release bump reaches main.
- **Careful rebase**: `.agents/careful-rebase.md`. Fence: a rebase that applies cleanly can still be wrong; a conflict
  that needs a design decision is the user's (unattended: a block).
- **Vercel** ("trigger vercel on main", "deploy the website", "trigger vercel on this PR"): `.agents/vercel.md`. Fence:
  deploy only when asked; the script builds from GitHub, not the working copy.
- **devbuild** ("devbuild <thing to test>", or any other request to try a PR or branch on the maintainer's Mac, or to
  run, test or see it there): `.agents/devbuild.md`. Fence: say so when the target changes a database schema or bumps
  the protocol.
- **TODOs and efforts** ("tldr todo", "what's in the todo", effort capture or review, "todo flow,"): `.agents/todo.md`.
  Fence: implied merge ONLY for "todo flow," sessions changing solely TODO.md or effort briefs. Otherwise commit or
  merge nothing automatically under that flow, say so and ask.
- **Deflake run** ("start a deflake run"): `deflake/AGENTS.md`. Fence: never poll; act only when
  `deflake/bin/deflake wait` returns.
- **Run all tests and fix** (and similar wording asking for every test to be run and the failures fixed):
  `.agents/run-all-tests.md`. Fence: an explicit request, never a finishing step.
- **Planning system** ("todo planning flow [for <bucket>]", "plan to implement ...", "use the planning system to
  schedule these", or any request to pick, execute, drain, monitor, land, review, release, hold, expedite, or check
  blocked plans, or "plan help"): `plans/AGENTS.md`. Fence: start on a clean working copy of latest `main` (abort on
  unrelated dirty state); see "Unattended runs" for executors and the monitor.
- **Review feedback** (recording it, commissioning a review that feeds the queue, "triage review feedback", "execute
  triage outcomes"): `review_feedback_queue/AGENTS.md`. Fence: triage is persistent; "fix this", "yes", "agreed" during
  it are decisions to record, not permission to edit; execution needs a separate command that names it. A fix of a
  queued item removes the item (or narrows it, if partial) in the same change.
- **Product council** ("ask the council", "review council decisions"): `product-council/AGENTS.md`. Fence: a missing
  model stops it.
- **Trailing code review** ("perform trailing code review"): `review_feedback_queue/AGENTS.md`, "Trailing code review".
  Fence: unattended; see `review_feedback_queue/.agents/trailing-review.md`.
- **Docs website** (explicit docs tasks, "refresh the docs"): `website/AGENTS.md`. Fence: regular code/spec PRs and
  plans never edit `website/src/content/docs/` (except `custom-agent-contract.md`) or `scripts/docs-shots/`; leave
  optional gotcha notes in `website/docs-notes.d/` instead.
- **User-facing text review** (any regular PR adding or changing user-visible in-app wording, and once at the end of a
  plan before delivery): `.agents/user-facing-text-review.md`. Fence: hard-coded to `gemini-4-neon` (`high`) via
  Antigravity (never substitute another model).
- **Screenshots, demo video, brand marks** ("refresh the README screenshot", "refresh the demo video", "refresh the docs
  screenshots", anything showing Farhelm's icon or name as a mark): `.agents/docs-media.md`. Fence: only the publish
  scripts push the screenshot refs; never commit captured media on main; never hand-edit the wordmark SVGs.
- **Agent screens** ("re-capture agent screens", checking a new claude or codex against status detection):
  `docs/agent-screen-fixtures.md`. Fence: it spends real vendor turns; only when asked or after an agent upgrade.
- **Real agent tests** ("run real harness tests", "run the drift tests"): `docs/harness-drift-tests.md`. Fence: opt-in
  only, spends vendor turns, upgrades the agents.
- **Agent fleet** ("fleet flow", agent records, tokens, backups): `.agents/fleet.md`. Fence: loading it changes nothing.
- **Agent TUI behavior** (before relying on a claim about how an installed agent behaves in a terminal):
  `.agents/real-agent-tui.md`.

# End of AGENTS.md
