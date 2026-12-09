# Plan: Update Claude Guarded permission-footer reader for new spelling

Slug: `claude-guarded-footer-spelling`

## Goal

Update Farhelm's Claude Code permission-footer reader so it recognizes Claude Code 2.1.332+'s Guarded footer spelling
(`⏵⏵ auto mode on (shift+tab to cycle)`) as a recognized non-YOLO mode (`Some(false)`) instead of unreadable (`None`),
capture a fresh trio of real Claude Code permission-footer fixtures under
`crates/farhelm-supervisor/tests/fixtures/status-lines/claude/<version>-<YYYY-MM-DD>/`, fix two manifest-honesty routing
omissions in `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md`, and verify the live `permission_modes/claude` drift
check passes again.

Acceptance criteria:

- `claude_permission_footer` in `crates/farhelm-supervisor/src/agent_kind/screen_reader.rs` recognizes
  `"⏵⏵ auto mode on"` as `Some(false)` (replacing `"⏸ auto mode on"` per `R-J5SR4`), keeps `"⏸ manual mode on"` and
  `"⏵⏵ accept edits on"` as `Some(false)`, preserves `"⏵⏵ bypass permissions on"` (`Some(true)`) precedence, and keeps
  plan mode and unrecognized lines returning `None`.
- A new versioned directory `crates/farhelm-supervisor/tests/fixtures/status-lines/claude/<version>-<YYYY-MM-DD>/`
  contains real zero-turn captures from the installed `claude` binary in a Farhelm terminal host for Guarded
  (`not-yolo-auto-mode.txt`), YOLO (`yolo-status.txt`), and an unreadable dialog (`unreadable-status.txt`), scrubbed of
  personal data, emails, usernames, hostnames, and `/home/`, `/Users/`, `/root/`, `/tmp/` paths. Existing
  `2.1.300-2026-10-15/` fixtures remain intact.
- `crates/farhelm-supervisor/src/agent_kind/status_line_fixtures.rs` passes
  `captured_permission_footers_match_and_ignore_transcript_mode_words` and
  `permission_footer_dispatch_declines_unsupported_and_arbitrary_text` against all fixtures, and its stale single-date
  module doc comment (`2026-10-15`) is updated to reflect multiple capture dates.
- `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md` front matter adds `"crates/farhelm-terminal-emulator"` to
  `depends` and `"notifications-notices"` to `implements`, and `python3 -B scripts/spec-for check` passes with 0 errors.
- Live `python3 -B scripts/run-harness-drift.py --no-upgrade --category permission_modes --harness claude` passes (or if
  the executing host lacks a usable Claude login, blocks per the unattended fallback rather than skipping verification).
- `TODO.md` no longer contains the `Update Claude Guarded permission-footer reader for new spelling.` entry.

## Decisions already made

Settled with the maintainer during planning; do not silently reverse:

- **Replace `"⏸ auto mode on"` with `"⏵⏵ auto mode on"`** (do not keep both). Honors maintainer-confirmed `R-J5SR4`
  (two-week harness support window; no existing fixture draws `"⏸ auto mode on"`).
- **Capture the full trio in the new version directory** (`not-yolo-auto-mode.txt`, `yolo-status.txt`,
  `unreadable-status.txt`, all zero model turns) so the new Claude version directory is complete and up to date.
- **Run the live `permission_modes/claude` drift check with `--no-upgrade`** (explicitly authorized by the maintainer;
  spends one short Claude text turn on the Custom mode case).
- **Review gate:** A single fresh-context Opus 5.5 agent at high effort with the general review charter below (plus
  `.agents/test-authoring.md` verbatim, since this plan touches tests/fixtures).
- **Execution mode:** Explicit no-workhorse mode.
- **Release note:** `No release note needed.`

## Checkout and resume protocol

This goal runs inside a checkout of GitHub repository `scode/farhelm` — specifically the nearest Git worktree or jj
workspace containing the executing session's working directory (never an enclosing checkout). Before touching anything
else, confirm that at least one remote of that checkout points to `scode/farhelm`; if not, stop immediately without
creating or writing any log. Every project path in this file is relative to the root of the checkout the executing
session runs in.

Immediately after confirming the checkout, resolve the plan's working log path via
`cargo xtask records path plan/claude-guarded-footer-spelling` (`plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill on `log.md` in that directory. If `log.md` already exists, read it
in full and cross-check it against GitHub PRs and local jj state (`plans/.agents/executing.md`, "Executing one plan",
step 7) before resuming; if it does not exist, this is a fresh start.

## Execution mode

Explicit no-workhorse mode: do not delegate any unit of your own decomposition to a weaker model or lower effort than
your own, and do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point (if
`scode-galaxy-brain` is active when the run starts, treat this explicit no-workhorse choice as the instruction to stop
it). Same-model sub-agents at your own model and effort are allowed at your judgment (in separate worktrees or jj
workspaces if concurrent edits could conflict, with the executing session owning the `jjstack` stack and every PR).

The sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold read of a Blocked
question or report, and the spec-compliance review), plus the per-PR review gate demanded below and any scope
reassessment review, are exempt from any no-delegation restriction. Launch any sub-agent whose demanded model is not
available natively through `$scode-harness-shellout`.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog: locate
`scripts/watchdog` next to the `scode-build-goal` skill's `SKILL.md` with symlinks resolved (`realpath`). Put its status
file at `farhelm-plan-claude-guarded-footer-spelling-watchdog.json` in the parent directory of the executing checkout
(never inside the `plan/claude-guarded-footer-spelling` record directory). Pass `--path` for the executing checkout
root, `$HOME`, `/tmp`, the directory holding the status file, your session scratch directory, and any worktree/build
directory later created on another filesystem, at a 60-second interval with default alert thresholds.

Follow `scode-build-goal`, "Resource watchdog", for harness-specific setup (Claude Code Monitor pairs, Codex
`skillette-codex-wake-on-exit`, or plain background fallback if neither exists or verification fails), throwaway
pre-flight verification (`--interval 5`, `--synthetic-alert`, kill-exit check, `--stall-after 2` `STALE` check),
`watchdog check --status <file>` before workload launches and at natural boundaries, acting on alerts/monitoring
failures, recording handles in `log.md`, reconciling fresh existing heartbeats on resume, and stopping owned monitors on
close.

## Implementation outline and requirement sources

### Requirement sources

- **Original request (`TODO.md` verbatim):**
  > **Update Claude Guarded permission-footer reader for new spelling.** The `permission_modes` drift check (#5169)
  > caught Claude Code 2.1.332 drawing `⏵⏵ auto mode on (shift+tab to cycle)` in Guarded mode
  > (`--permission-mode auto`), whereas Farhelm's supervisor screen reader still expects `⏸ auto mode on` and reports
  > the footer as unreadable (YOLO detection is unaffected). Update the reader in
  > `crates/farhelm-supervisor/src/agent_kind/screen_reader.rs` to recognize the new spelling and capture a fresh Claude
  > footer screen fixture so `permission_modes/claude` passes again.
- **Maintainer planning decisions:** Recorded under "Decisions already made" above.
- **Binding repository constraints:**
  - `AGENTS.md`, "Code rules" / `crates/farhelm-supervisor/src/agent_kind/mod.rs`: per-harness screen reading lives in
    `crates/farhelm-supervisor/src/agent_kind/screen_reader.rs`.
  - `AGENTS.md`, "Frozen material": do not touch `crates/farhelm-supervisor/tests/fixtures/screens/`; permission-footer
    grids live under `crates/farhelm-supervisor/tests/fixtures/status-lines/` (`R-4RG51`).
  - `.agents/real-agent-tui.md`: reuse `scripts/agent-tui.py` for zero-turn real-agent terminal captures.
  - `docs/harness-drift-tests.md`: run the live drift check through `scripts/run-harness-drift.py`.
  - `.agents/test-authoring.md` and `docs/test-sleep-check.md`: apply to all test/fixture changes and supply
    `.agents/test-authoring.md` verbatim to the PR reviewer; run `python -B scripts/check-test-sleeps.py` if Rust test
    code changes.
  - `AGENTS.md`, "Conventional Commits", "Changelog fragments", "TODO.md and FLAKES.md", and "Tests and validation"
    (plus `.agents/validation.md` and `.agents/test-evidence.md`).
  - `plans/.agents/executing.md`, "Executing one plan": never edit `plans/`, and run the execution-time spec-compliance
    reviews (steps 8 and 11).

### Outline

Single PR (`plan/claude-guarded-footer-spelling/01-claude-guarded-footer`):

1. **Reader update (`crates/farhelm-supervisor/src/agent_kind/screen_reader.rs`):**
   - In `claude_permission_footer`, replace `"⏸ auto mode on"` with `"⏵⏵ auto mode on"` in the non-bypass prefix slice
     (`["⏸ manual mode on", "⏵⏵ auto mode on", "⏵⏵ accept edits on"]`).
   - Keep last-non-empty-line anchoring, `"⏵⏵ bypass permissions on"` (`Some(true)`) precedence, and plan-mode /
     unrecognized (`None`) behavior unchanged.
2. **Zero-turn fixture capture
   (`crates/farhelm-supervisor/tests/fixtures/status-lines/claude/<version>-<YYYY-MM-DD>/`):**
   - Reuse `scripts/agent-tui.py` as-is (default 133x42, matching `2.1.300-2026-10-15/*.txt`; do not generalize
     `scripts/capture-agent-screens.py`, per `R-4RG51`).
   - Probe `claude --version` and capture three real zero-turn grids from the installed `claude` binary under a fresh
     `<version>-<YYYY-MM-DD>/` directory (keeping `2.1.300-2026-10-15/` intact):
     - `not-yolo-auto-mode.txt`: launched with `--permission-mode auto`, captured at the idle composer showing
       `⏵⏵ auto mode on (shift+tab to cycle)`.
     - `yolo-status.txt`: launched with `--dangerously-skip-permissions`, captured at the idle composer showing
       `⏵⏵ bypass permissions on`.
     - `unreadable-status.txt`: an obscuring Claude dialog/menu (such as `/permissions` or another modal dialog hiding
       the permission footer) matching the role of `2.1.300-2026-10-15/unreadable-status.txt`.
   - Scrub every captured file of personal data: replace any home directory, username, hostname, email, or `/tmp/` path
     with neutral text (matching `/work/claude-mode` in `2.1.300-2026-10-15/`), and inspect every line before
     committing.
3. **Fixture test verification and header update (`crates/farhelm-supervisor/src/agent_kind/status_line_fixtures.rs`):**
   - Reuse `captured_permission_footers_match_and_ignore_transcript_mode_words` as-is (it automatically discovers every
     version directory and file, checks personal-data hygiene, and tests bypass-phrase injection 1–4 lines above the
     footer). Do not duplicate its loop.
   - Update the stale single-date module doc comment on line 1 (`2026-10-15`) so it accurately describes multi-date
     permission-footer captures (citing `R-4RG51` rather than restating it).
4. **Manifest-honesty front-matter fix (`crates/farhelm-supervisor/src/agent_kind/CONTRACT.md`):**
   - Add `"crates/farhelm-terminal-emulator"` to `depends` (routing `R-DRWQE` for `screen_reader.rs`,
     `status_line_fixtures.rs`, and `screen_fixtures.rs`).
   - Add `"notifications-notices"` to `implements` (for `mod.rs::hook_skip_notifies` implementing `R-MN1BR`).
   - Edit TOML front matter only; change no rule text. Because this touches a spec file, run the step-8 spec-compliance
     review before pushing and run `python3 -B scripts/spec-for check`.
5. **Changelog fragment and `TODO.md`:**
   - Add a `releasing/changelog.d/<slug>.md` fragment with `kind: none` (because `observe_permission` in `ticker.rs`
     only latches `Some(true)`, so changing Guarded from `None` to `Some(false)` has no user-visible UI effect;
     `python3 releasing/check-changelog.py format` must pass).
   - Remove the `Update Claude Guarded permission-footer reader for new spelling.` entry from `TODO.md`.
6. **Validation:**
   - Run targeted supervisor unit tests via `python3 scripts/record-test-run.py` (including
     `captured_permission_footers_match_and_ignore_transcript_mode_words`,
     `permission_footer_dispatch_declines_unsupported_and_arbitrary_text`, and `screen_reader` tests),
     `cargo clippy --all-targets -- -D warnings` on `farhelm-supervisor`, `python3 -B scripts/spec-for check`,
     `python3 releasing/check-changelog.py format`, `dprint check` on changed Markdown files, and
     `python -B scripts/check-test-sleeps.py` if any Rust test code changed.
   - Run `python3 -B scripts/run-harness-drift.py --no-upgrade --category permission_modes --harness claude` and confirm
     `permission_modes/claude` passes (Guarded, YOLO, and Custom).

## Scope reassessment

Before implementing a substantial departure from the outline (for example, adding a new capture framework, changing
`ticker.rs` latching behavior, or modifying `scripts/capture-agent-screens.py`), run a fresh-context review at your own
model and effort using this exact charter, supplying the original request, settled decisions, outline, current diff, and
proposed departure:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

## PR discipline and stack rules

Build a linear stack on `main@origin` (or on this plan's own open `plan/claude-guarded-footer-spelling/*` PRs when
resuming, never on another plan's PRs) using the `jjstack` skill, set up per `plans/.agents/executing.md`, "Executing
one plan". Name bookmarks `plan/claude-guarded-footer-spelling/<nn>-<short-name>` (here
`plan/claude-guarded-footer-spelling/01-claude-guarded-footer`). Keep PRs as drafts; never mark a PR ready and never
merge. Restructure existing PR commits rather than stacking fixup commits on top (including across earlier runs' open
PRs). Never edit anything under `plans/`. Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", and "Tests
and validation".

## Review gate

Before finishing any PR in this stack, delegate an independent review of its diff to a **single fresh-context Opus 5.5
agent at high effort** (explicit demand for model `Opus 5.5` and effort `high`, launched natively or through
`$scode-harness-shellout`; do not substitute a weaker model or lower effort). Supply the repo root (the checkout the
executing session runs in), the commit range or bookmark to review, the private findings file path in your scratch
directory, `.agents/test-authoring.md` verbatim (because this PR changes tests/fixtures), and this complete charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address all valid findings before moving on.

## Decision logging, unattended fallback, and done criterion

Log every consequential implementation fork in the plan's working log (`plan/claude-guarded-footer-spelling`'s `log.md`)
with a scannable `DECISION` label and the alternatives considered.

Unattended fallback: never ask the maintainer anything in conversation — no harness question tool, no approval prompt,
no "want me to also...?" or menu of optional next steps (`plans/AGENTS.md`, "Unattended means no questions"). Resolve
routine implementation forks within the agreed scope and log them as `DECISION`. If you hit a material scope expansion,
a weakened guarantee, an unapproved spec rule change that needs the maintainer, a missing/unusable `claude` binary or
login needed for the fixture capture or live drift verification, or a Claude Code footer shape that differs from
`⏵⏵ auto mode on`, push consistent work and block per `plans/.agents/executing.md`, "Executing one plan", step 10. Put
things the maintainer should know and optional follow-ups in the closing report, never as questions.

Done criterion: every PR in the stack exists as a draft on GitHub, has passed its Opus 5.5 high review gate and the
execution-time spec-compliance review (`plans/.agents/executing.md`, steps 8 and 11), and satisfies the latest
`## Decisions` entry, if any. Delivering the report is the executor's closing step, not part of this goal.

## Spec compliance

Planning spec-compliance review commands:
`python3 -B scripts/spec-for crates/farhelm-supervisor/src/agent_kind/screen_reader.rs crates/farhelm-supervisor/src/agent_kind/status_line_fixtures.rs crates/farhelm-supervisor/tests/fixtures/status-lines/claude/2.1.300-2026-10-15/not-yolo-status.txt`,
`--part harness-claude`, `--part session-status-row`, `--part launch-agent-options`, `--part agent-integration`.

### Must honor

- `R-J5SR4` (`CONTRACT/agent-integration.md`): Replace `"⏸ auto mode on"` with `"⏵⏵ auto mode on"`; do not retain code
  for Claude Code versions outside the two-week harness support window.
- `R-F64VS` (`INTERNALS.md`): Do not conflict with maintainer-confirmed decision `R-J5SR4`.
- `R-48XTJ` (`INTERNALS.md`): Keep Claude's permission-footer logic inside
  `crates/farhelm-supervisor/src/agent_kind/screen_reader.rs` behind the exhaustive `LaunchHarness` dispatch.
- `R-X67KB` (`CONTRACT/agent-integration.md`): Fix the confirmed Claude Code Guarded footer gap cleanly.
- `R-4RG51` (`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`): Store the captured permission-footer grids under
  `crates/farhelm-supervisor/tests/fixtures/status-lines/claude/<version>-<YYYY-MM-DD>/`, separate from
  `tests/fixtures/screens/`.
- `R-554ZY` (`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`): Capture the grids from a real Claude Code process
  in a real Farhelm terminal host, not synthetic text.
- `R-A47QM` (`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`): Leave
  `crates/farhelm-supervisor/tests/fixtures/screens/` untouched.
- `R-DRWQE` (`crates/farhelm-terminal-emulator/CONTRACT.md`): Capture and test grids in Farhelm's emulator screen-text
  format, and declare `"crates/farhelm-terminal-emulator"` in `agent_kind/CONTRACT.md`'s `depends`.
- `R-X3YRS`, `R-P951M`, `R-SGT28`, `R-9K96Q`, `R-XJB4D` (`CONTRACT/session-status-row.md`): Preserve
  `"⏵⏵ bypass permissions on"` (`Some(true)`) precedence, never escalate Guarded/non-bypass to YOLO, never clear a
  latched YOLO reading on `Some(false)`, and keep observed mode display-only.
- `R-FFRWB`, `R-30RW7`, `R-CB51Q` (`crates/farhelm-supervisor/src/service/status/CONTRACT.md`) and `R-NF1HM`
  (`crates/farhelm-supervisor/src/service/status/INTERNALS.md`): Keep `status_line_yolo` returning `Some(false)` for
  recognized non-bypass footers without latching or hinting helms, and keep plan mode returning `None`.
- `R-XK5ZE` (`crates/gui/farhelm-gui/src/harness/CONTRACT.md`): Keep the GUI's observed-YOLO shield behavior unchanged.
- `R-ANTM3`, `R-QJB3P`, `R-53A55` (`CONTRACT/launch-agent-options.md`) and `R-50PZM`
  (`crates/farhelm-proto/src/launch/CONTRACT.md`): Keep Claude Guarded flags (`--permission-mode auto`) and defaults
  unchanged.
- `R-4MQ7F`, `R-GK71Z`, `R-HSP22`, `R-9PXZ6` (`CONTRACT/agent-integration.md`) and `R-K29Q0`, `R-SGKRV`, `R-B2YZD`,
  `R-R1C0V` (`crates/farhelm-supervisor/src/agent_kind/INTERNALS.md`): Keep permission reading separate from activity
  status and terminal input; keep footer matching anchored on the last non-empty line.
- `R-WKWRY` (`crates/INTERNALS.md`): Keep `cargo clippy --all-targets -- -D warnings` green.
- `R-J8PDG` (`crates/farhelm/INTERNALS.md`): Keep the live `permission_modes/claude` drift run from mutating the user's
  real vendor configuration.

### Must change

None. (Editing `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md` adds `"crates/farhelm-terminal-emulator"` to
`depends` and `"notifications-notices"` to `implements` in TOML front matter only; no rule text changes.)

### Planning concern answers

- `R-3BX7G` (supervisor wire): no — `screen_yolo` stays an additive bool latched only on `Some(true)`.
- `R-6D400` (terminal host wire): no — no terminal host protocol, tag, hello, adoption, or snapshot change.
- `R-RDJKN` (release site and web): no — no remote web or feedback endpoint change.
- `R-ZM4W8` (persisted state): no — `screen_yolo` is in-memory per run only (`R-30RW7`).
- `R-QMPWJ` (running sessions): no — opened `SHARED/running-sessions.md`, `crates/terminal-host/CONTRACT.md`, and
  `CONTRACT/durability-and-upgrades.md` (auto-triggered via `agent_kind`); no hook command, env var, asset, or held path
  changes.
- `R-C5698` (installer and updater layout): no — no installer, updater, uninstall, or Mac bundle change.
- Path-independent checklist (component compatibility, restart survival, installer/release site, taught CLI/terminal
  view, outbound connections/credentials/trust/destructive actions, per-harness branches outside code rules): all no.

### Execution-time review

This plan requires the execution-time spec-compliance review (`plans/.agents/executing.md`, "Executing one plan", steps
8 and 11 — including step 8 before pushing the PR because it edits `agent_kind/CONTRACT.md`'s front matter). Any rule
change not listed above, if it needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the
maintainer"), is a block (step 10).

## Release note

No release note needed.
