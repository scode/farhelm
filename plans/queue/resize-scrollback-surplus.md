# Preserve blank-screen resize scrollback and cap live resize surplus

## Goal

Execute two settled triage outcomes from `TRIAGE_OUTCOMES.md` per `review_feedback_queue/.agents/execute-outcomes.md`,
as two reviewable draft PRs in one linear stack based on `main@origin`:

1. `trailing-clearing-blank-screen-evicts-resize.md` (`fix code`)
2. `trailing-repeated-primary-screen-redraws-across.md` (`fix spec+code`)

Together they fix two scrollback-budget bugs in the vendored terminal emulator's resize-surplus accounting:

1. Clearing an already-blank screen (`CSI 2 J`) after shrinking a full terminal must not evict resize-kept scrollback
   surplus or leave attached viewers holding stale lines until reattach.
2. Live resizing must enforce the same 1,000,000-cell resize-surplus ceiling above the 2,400,000-cell history budget
   that v2 checkpoint restore and viewers already use, keeping live memory bounded across repeated width-change redraws
   while never losing history on ordinary resizing or a single full-screen resize at max geometry.

### Acceptance criteria

1. Both outcomes land in the stack as two reviewable draft PRs
   (`plan/resize-scrollback-surplus/01-blank-clear-keeps-resize-surplus` and
   `plan/resize-scrollback-surplus/02-cap-live-resize-surplus`), in `TRIAGE_OUTCOMES.md` order.
2. Each PR moves its entry (with its final `Execution` field recording change ID, bookmark, and PR URL) from
   `TRIAGE_OUTCOMES.md` to the end of `TRIAGE_OUTCOMES_ARCHIVE.md`, deletes its feedback file from
   `review_feedback_queue/`, removes its `review_feedback_queue/INDEX.md` entry, and adds its changelog fragment under
   `releasing/changelog.d/` (`AGENTS.md`, "Changelog fragments").
3. **PR 1 zero-scroll guard and ~100-line diff gate**:
   - In `vendor/alacritty_terminal/src/grid/mod.rs`, `Grid::scroll_up` skips `account_history` (and `compact_replay`
     compaction) when `positions == 0`.
   - After a full-history height shrink onto a blank viewport followed by `CSI 2 J`, resize-kept surplus stays in
     history, `history_evicted()` / `history_trimmed()` stays false, and an attached viewer's history matches a fresh
     reattach line-for-line.
   - `vendor/patches/alacritty_terminal-0.26.0.diff` and `vendor/README.md` (shifted hunk headers) stay in exact sync
     with `vendor/alacritty_terminal/`, verified against pristine `alacritty_terminal-0.26.0.crate` per
     `vendor/README.md`.
   - Carries the verbatim guard from `TRIAGE_OUTCOMES.md`: if PR 1 takes more than about 100 lines of diff (code, tests,
     and docs, not counting `TRIAGE_OUTCOMES.md`, `TRIAGE_OUTCOMES_ARCHIVE.md`, the queue removal, or the changelog
     fragment), block and bring the item back to the user.
4. **PR 2 live 1,000,000-cell resize-surplus cap and spec alignment**:
   - `HistoryBudget` carries `resize_surplus: usize` (set to `1_000_000` by `Emulator::enable_content_budget`, while
     preserving the separate `initial_surplus` of `0` for v1 upgrades and `1_000_000` for v2 budgeted restores).
   - `Grid::resize` in `vendor/alacritty_terminal/src/grid/resize.rs` passes
     `budget.limit.saturating_add(budget.resize_surplus)` instead of `usize::MAX` to `account_history`.
   - Ordinary resizing and a single full-screen shrink at max geometry (`1000 × 1000` = 1,000,000 cells) never evict
     history or set `history_trimmed()`.
   - Repeated width-change + in-place redraw cycles that push surplus past 1,000,000 cells evict the oldest surplus rows
     live, set `history_evicted()` / `history_trimmed()` and `history_limited()` (when no active `TrimMark` exists;
     keeping `trim_remaining()` non-zero while a checkpoint `TrimMark` still has countdown remaining (`left > 0`) per
     `R-H5R7V`), reset attached viewers via the existing resize relayout path, and round-trip identically through a full
     v2 checkpoint restore; v1 upgrades still cut to `limit + 0` on restore before adopting the live 1,000,000-cell
     surplus cap.
   - `vendor/patches/alacritty_terminal-0.26.0.diff` and `vendor/README.md` stay in exact sync with
     `vendor/alacritty_terminal/`, warning-free, and verified against pristine `alacritty_terminal-0.26.0.crate`.
   - Spec, manifest, and history edits in PR 2 are applied per `## Spec compliance`, `### Must change` below:
     `CONTRACT/session-view.md` (`R-KXZG3`), `CONTRACT/terminal-core.md` (`R-1Q9ZE`),
     `crates/farhelm-terminal-emulator/CONTRACT.md` (`R-GW0RR`, `R-B1E1E`, `R-H5R7V`, and
     `implements_rules = ["R-KXZG3", "R-TK73X", "R-YHMHC"]`), `vendor/CONTRACT.md` (pin `"R-KXZG3"` in
     `implements_rules`), and `spec-lore/HISTORY.md` (2026-12-28 entry).
5. All planned tests, vendored crate tests, patch verification, `cargo fmt`,
   `cargo clippy --all-targets -- -D warnings`, `python3 -B scripts/spec-for check`,
   `python3 releasing/check-changelog.py format`, `dprint check`, and the step 11 whole-stack spec-compliance review
   pass. No user-visible in-app wording changes, so the step 11 user-facing text review is skipped with that reason
   recorded.

## Decisions already made

### Maintainer decisions (from `TRIAGE_OUTCOMES.md` and planning on 2026-12-28 / 2026-12-29)

- **`trailing-clearing-blank-screen-evicts-resize.md`** (`fix code`):
  - Decision: Recorded on 2026-12-28 without asking, under `review_feedback_queue/.agents/triage.md`, "Preparing each
    item": R-KXZG3 and R-1Q9ZE state the required behavior directly with no `open-question:`, HEAD contradicts them, and
    the fix follows directly.
  - Completion criteria: Skip history budget accounting in `vendor/alacritty_terminal/src/grid/mod.rs`
    (`Grid::scroll_up`) when `positions == 0`, update its patch file under `vendor/`, and add regression tests covering
    a full-history height shrink onto a blank screen followed by `CSI 2 J` on both an attached viewer and reattach. If
    this takes more than about 100 lines of diff (code, tests, and docs, not counting `TRIAGE_OUTCOMES.md`, the queue
    removal, or the changelog fragment), block and bring the item back to the user.
- **`trailing-repeated-primary-screen-redraws-across.md`** (`fix spec+code`):
  - Decision: Maintainer chose "Apply the same 1-million-character resize-surplus cap live too" (`fix spec+code`) on
    2026-12-28. Update `CONTRACT/session-view.md` R-KXZG3 and `crates/farhelm-terminal-emulator/CONTRACT.md` R-GW0RR /
    R-B1E1E.
  - Completion criteria: Cap resize-kept scrollback surplus at 1,000,000 cells during live resizing in
    `vendor/alacritty_terminal/src/grid/resize.rs` (updating its patch file under `vendor/`), matching recovery and
    viewer bounds and setting the trimmed-history notice if ever exceeded, without losing history on ordinary resizing
    or a single full-screen resize at max geometry. Update the spec rules and add tests.
- **Execution mode**: Explicitly `no-workhorse` (settled on 2026-12-29). Stops `scode-galaxy-brain` if active.
- **Per-PR review gate**: Option 1 — a single fresh-context agent with the general charter on **`opus` at `high`
  effort** (settled on 2026-12-29).
- **Release note**: `No release note needed.` (settled on 2026-12-29).

### Settled implementation choices from planning reviews

- **No vendored unit test in PR 2**: Do not add a unit test inside `vendor/alacritty_terminal` (do not patch
  `vendor/alacritty_terminal/src/grid/tests.rs` or enlarge `term/mod.rs` test hunks). Per `vendor/README.md`, place all
  PR 2 `HistoryBudget` behavioral tests in `crates/farhelm-terminal-emulator/tests/history.rs` and
  `crates/farhelm-terminal-emulator/tests/snapshot.rs`.
- **PR 1 viewer test in `grid_output/tests.rs`**: Use the synchronous harness in
  `crates/farhelm-supervisor/src/grid_output/tests.rs` (not `service/grid_stream/tests.rs`). PR 1 shifts only two
  downstream hunk headers in `vendor/README.md`, so the entire PR stays comfortably within its ~100-line diff gate.
- **Complete spec, manifest, and history alignment in PR 2**: Pin `implements_rules = ["R-KXZG3"]` in
  `vendor/CONTRACT.md` and `implements_rules = ["R-KXZG3", "R-TK73X", "R-YHMHC"]` in
  `crates/farhelm-terminal-emulator/CONTRACT.md`; update both summaries and details of `R-GW0RR` and `R-B1E1E` (without
  the false absolute about full checkpoints) and the matching detail sentence of `R-H5R7V`; phrase `R-KXZG3`'s detail as
  the displaced-content notice rather than "the history-trimmed notice"; reconcile `CONTRACT/terminal-core.md`
  `R-1Q9ZE`; and record the 2026-12-28 maintainer decision in `spec-lore/HISTORY.md`.

## Implementation outline and requirement sources

### Requirement sources

- **Maintainer request and settled decisions**: The two verbatim `TRIAGE_OUTCOMES.md` entries (including PR 1's
  ~100-line diff guard and PR 2's 2026-12-28 maintainer decision) and the 2026-12-29 planning decisions (no-workhorse
  mode, `opus` `high` review gate, `No release note needed.`).
- **Binding repository constraints**:
  - `review_feedback_queue/.agents/execute-outcomes.md`: one draft PR per triaged outcome in ledger order, single linear
    stack, never combine items or split `fix spec+code` across PRs, move each entry with final `Execution` to
    `TRIAGE_OUTCOMES_ARCHIVE.md` and remove its feedback file and index line in the same PR.
  - `vendor/README.md` (and `AGENTS.md`, "Frozen material"): never edit `vendor/alacritty_terminal/` without updating
    `vendor/patches/alacritty_terminal-0.26.0.diff` and `vendor/README.md` in the same PR, marking patched spots
    `Farhelm patch`, keeping patches warning-free (`Cargo` does not cap lints for path deps), and verifying against a
    pristine `alacritty_terminal-0.26.0.crate` unpacked in scratch space (`diff -r` empty).
  - `CONTRACT/session-view.md` (`R-KXZG3`, `R-RSRBF`), `CONTRACT/terminal-core.md` (`R-1Q9ZE`, `R-1S5V7`, `R-6F2BJ`,
    `R-4RN86`, `R-VFYDK`), `crates/farhelm-terminal-emulator/CONTRACT.md` (`R-GW0RR`, `R-B1E1E`, `R-H5R7V`, `R-AHE63`,
    `R-N3SAM`, `R-VTYRT`, `R-4QTDA`, `R-N0G1M`, `R-Q0KMA`), `crates/farhelm-supervisor/src/grid/CONTRACT.md` (`R-ARNEJ`,
    `R-7MX1P`), `crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md` (`R-P686G`),
    `crates/farhelm-proto/src/grid/CONTRACT.md` (`R-29ZYE`), `CONTRACT/durability-and-upgrades.md` (`R-5519D`,
    `R-4EKRW`, `R-7J8AC`, `R-W79B6`), `crates/terminal-host/SPEC.md`, and `INTERNALS.md` (`R-4DGJ9`, `R-SMCM7`,
    `R-F64VS`).
  - `website/AGENTS.md`, "Regular changes do not edit docs pages": do not edit `website/src/content/docs/` or
    `scripts/docs-shots/`.
- **Planner-proposed implementation choices**: Keeping `const RESIZE_SURPLUS: usize = 1_000_000;` local in
  `crates/farhelm-terminal-emulator/src/emulator.rs` (preserving zero internal crate deps); placing PR 1's test in
  `grid_output/tests.rs` (plus an optional terse ~15-line test in `tests/history.rs` if comfortably within PR 1's
  ~100-line gate); placing all PR 2 tests in `crates/farhelm-terminal-emulator/tests/{history,snapshot}.rs`.

### Existing mechanisms reused

- `vendor/alacritty_terminal/src/grid/mod.rs::Grid::scroll_up` and `Grid::account_history` (existing `ceiling` argument
  and `HistoryBudget::remove` setting `budget.evicted = true`, which already drives `Emulator::history_evicted()`,
  `history_trimmed()`, `history_limited()`, and `v2::FLAG_LIMITED`).
- `crates/farhelm-supervisor/src/grid_output.rs::HistoryCursor` (already resets attached viewers via
  `HistoryReset::Relayout` on every size-changing resize counted by `relayouts`).
- `crates/farhelm-proto/src/grid.rs::history_row_limit` (already budgets 2,400,000 history cells + 1,000,000 screen
  cells, so no wire or viewer change is needed).
- `crates/farhelm-supervisor/src/grid_output/tests.rs` synchronous viewer/reattach harness (matching
  `a_resize_preserves_history_across_reattachment`).

### PR slicing (one PR per outcome, linear stack)

1. **PR 1 (`plan/resize-scrollback-surplus/01-blank-clear-keeps-resize-surplus`) —
   `trailing-clearing-blank-screen-evicts-resize.md`**:
   - In `vendor/alacritty_terminal/src/grid/mod.rs` (`Grid::scroll_up`): wrap the
     `if let Some(budget) = self.budget.take() ... else if self.compact_replay ...` block inside
     `if positions > 0 { ... }`, marked `Farhelm patch`. When `clear_viewport` (`CSI 2 J`) calls `scroll_up(&region, 0)`
     on a blank screen, skipping `account_history` leaves resize surplus untouched and keeps
     `lines_scrolled_into_history` and viewer numbering in sync.
   - Regenerate `vendor/patches/alacritty_terminal-0.26.0.diff` and update the two shifted hunk headers in
     `vendor/README.md`, verifying against pristine `alacritty_terminal-0.26.0.crate` per `vendor/README.md`.
   - Add regression test in `crates/farhelm-supervisor/src/grid_output/tests.rs` (alongside
     `a_resize_preserves_history_across_reattachment`): full-history height shrink onto a blank viewport followed by
     `CSI 2 J`, verifying resize surplus is retained, `!terminal_state(&em).history_trimmed`, and the attached viewer's
     history matches a fresh reattach line-for-line. (An optional terse emulator-only test in
     `crates/farhelm-terminal-emulator/tests/history.rs` may also be added only if the full PR stays comfortably under
     the ~100-line diff gate.)
   - Verify the PR stays within the ~100-line diff gate.
   - Triage bookkeeping and changelog fragment (`kind: fixed`).

2. **PR 2 (`plan/resize-scrollback-surplus/02-cap-live-resize-surplus`) —
   `trailing-repeated-primary-screen-redraws-across.md`**:
   - In `vendor/alacritty_terminal/src/grid/mod.rs`: add `resize_surplus: usize` to `HistoryBudget`, passed via
     `Grid::set_history_budget(limit, minimum, initial_surplus, resize_surplus, evicted)` so `initial_surplus` handles
     the initial restore trim (`0` for v1 upgrades, `1_000_000` for v2 budgeted restores) while `resize_surplus` is
     stored for live resizes.
   - In `vendor/alacritty_terminal/src/grid/resize.rs`: in `Grid::resize`, pass
     `budget.limit.saturating_add(budget.resize_surplus)` instead of `usize::MAX` to `account_history`, and update the
     stale local comment ("Keep the content, even if a smaller screen put us over budget") to explain the surplus
     ceiling and cite `R-KXZG3` / `R-GW0RR`.
   - In `crates/farhelm-terminal-emulator/src/emulator.rs`: define `const RESIZE_SURPLUS: usize = 1_000_000;`, pass
     `initial_surplus = if resized { RESIZE_SURPLUS } else { 0 }` and `resize_surplus = RESIZE_SURPLUS`, update the
     stale local comment ("only a scroll caused by output enforces the limit"), and update the stale comment on
     `Emulator::trim_remaining` ("until actual output displaces it") to match `R-H5R7V` (output or the resize-surplus
     cap).
   - Regenerate `vendor/patches/alacritty_terminal-0.26.0.diff` (warning-free, marked `Farhelm patch`) and update
     `vendor/README.md` ("History budget" prose — replacing "A resize rebuilds the lengths without evicting anything" —
     and hunk headers), verified against pristine `alacritty_terminal-0.26.0.crate` per `vendor/README.md`.
   - Apply all spec, manifest, and history edits listed under `## Spec compliance`, `### Must change`:
     - `CONTRACT/session-view.md` (`R-KXZG3` summary and detail)
     - `CONTRACT/terminal-core.md` (`R-1Q9ZE` summary)
     - `crates/farhelm-terminal-emulator/CONTRACT.md` (`R-GW0RR` summary and detail, `R-B1E1E` summary and detail,
       `R-H5R7V` detail, and `implements_rules = ["R-KXZG3", "R-TK73X", "R-YHMHC"]`)
     - `vendor/CONTRACT.md` (add `"R-KXZG3"` to `implements_rules`)
     - `spec-lore/HISTORY.md` (add dated 2026-12-28 maintainer-decision entry)
     - Update `enforced_by` on `R-KXZG3`, `R-1Q9ZE`, `R-GW0RR`, `R-B1E1E`, and `R-H5R7V` with the new regression test
       names.
   - Add regression tests exclusively in `crates/farhelm-terminal-emulator/tests/history.rs` and
     `crates/farhelm-terminal-emulator/tests/snapshot.rs` (no vendored unit test in `vendor/alacritty_terminal`):
     - ordinary resizing and a single max-geometry (`1000 × 1000`) full-screen shrink keep all history with
       `history_trimmed() == false`;
     - repeated width-change + in-place erase + redraw cycles cap surplus at `limit + 1_000_000` cells, set
       `history_trimmed() == true` and `history_limited() == true` (when no active `TrimMark`), keep `trim_remaining()`
       non-zero when hitting the live surplus cap while a checkpoint `TrimMark` still has `left > 0` (and clear
       `trim_remaining()` to `None` with `history_limited() == true` when `left == 0` was pinned at `Some(1)` before
       surplus-cap eviction displaced the oldest rows, `R-H5R7V`), and round-trip identically through a full v2
       checkpoint restore;
     - v1 upgrade still cuts to `limit + 0` on restore and then enforces the `1_000_000` surplus cap on subsequent live
       resizes.
   - Triage bookkeeping and changelog fragment (`AGENTS.md`, "Changelog fragments").

### Validation checks

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, `.agents/validation.md`, `vendor/README.md`, and
`plans/.agents/outside-files.md`, "The maintainer's settings" (use the configured SSH test worker or boat for slow
builds and tests):

- `cargo fmt --all -- --check`
- `cargo clippy --all-targets -- -D warnings`
- Vendored crate tests (`vendor/README.md`, "Running their tests"):
  - `cargo test --locked --lib --manifest-path vendor/alacritty_terminal/Cargo.toml`
  - `cargo test --locked --manifest-path vendor/pair-tests/Cargo.toml`
- Patch verification against pristine `alacritty_terminal-0.26.0.crate` unpacked in your scratch directory (`diff -r`
  empty, per `vendor/README.md`).
- Focused Rust tests via `python3 scripts/record-test-run.py` covering `farhelm-terminal-emulator` and
  `farhelm-supervisor` (`grid_output::` and `service::grid_stream::`).
- `python -B scripts/check-test-sleeps.py` with the isolated interpreter per `docs/test-sleep-check.md` (Rust tests
  changed).
- `python3 -B scripts/spec-for check`.
- `python3 releasing/check-changelog.py format`.
- `dprint check` on touched Markdown/JSON files.

## Scope reassessment

Before implementing any substantial departure from the outline above — or if repeated corrective reviews hit the same
component — run a fresh-context review at the executing agent's own model and effort with this exact charter:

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

Supply the original request, settled decisions, this outline, the current diff, and the proposed departure (what
changed, why it is necessary, and which simpler alternative was ruled out). Signals include a new mechanism doing the
job of an existing one, an unplanned generalization, or a new wire/snapshot field. A close reuse-versus-duplication call
that stays within agreed scope is a routine fork: decide it after reassessment and log it as `DECISION`. Keep any
same-model sub-agents on bounded units inside the outline; if a sub-agent discovers an unapproved new mechanism
mid-unit, it leaves that part unimplemented and reports the dependency back honestly.

## The checkout

This goal runs inside the checkout the executing session runs in, identified by the GitHub repository `scode/farhelm`.
The checkout is the nearest Git worktree or jj workspace containing the session's working directory (a `.git` file
counts as well as a `.git` directory; never fall back to an enclosing checkout if the nearest one fails). A checkout
matches when any of its remotes points at `scode/farhelm` (compared by host, owner, and name; SSH and HTTPS match, with
or without `.git`).

Before doing anything else — before touching any record or log — confirm that the nearest checkout matches
`scode/farhelm`. If it does not, stop immediately, write nothing (no log), and tell the caller to start from a checkout
of `scode/farhelm`. Every project file path in this goal file is relative to the executing checkout's root.

## Resume protocol

The working log is the plan's record `plan/resize-scrollback-surplus` (`log.md` in the directory printed by
`cargo xtask records path plan/resize-scrollback-surplus`, per `plans/.agents/outside-files.md`, "Files outside the
repository"), never a file beside the checkout.

Right after confirming the checkout and opening the claimed record (`plans/.agents/executing.md`, "Executing one plan",
steps 5–7), invoke the `agent-resumeable` skill with the resolved `log.md` path. If `log.md` already exists or open
`plan/resize-scrollback-surplus/*` PRs exist, read the entire log and reconcile it against GitHub and VCS state
(including step 7's fresh-context resume check sub-agent) before continuing; never start over and never inspect another
holder's checkout or scratch directory (handoff notes live in the record's `notes/` directory). If neither exists, this
is a fresh start.

## Execution mode

Explicit **no-workhorse** mode. Do not send any unit of your own decomposition to a weaker model or a lower effort than
your own, and do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. Because
no-workhorse mode was explicitly chosen, if `scode-galaxy-brain` is already active when this run starts, this goal file
is the express instruction to stop it.

Sub-agents at your own model and effort are allowed at your judgment when likely to finish sooner without costing
quality (for example, parallel read-only checks or isolated implementation splits in separate worktrees or jj workspaces
that you merge back; you still own the `jjstack` stack and every PR). Launch sub-agents natively when available, or
through `scode-harness-shellout` when a required model is unavailable natively.

The sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads of Blocked
questions and delivery reports, whole-stack spec-compliance review, and the user-facing text review if applicable), the
per-PR review gate (which keeps its demanded model and effort), and scope reassessment (at your own model and effort)
are required and exempt from any delegation ban.

## PR discipline

Build a linear stack of two reviewable draft PRs using the `jjstack` skill and
`review_feedback_queue/.agents/execute-outcomes.md`: one PR per outcome in `TRIAGE_OUTCOMES.md` order, never combining
outcomes and never splitting PR 2's `fix spec+code` across PRs. Set up the stack base per `plans/.agents/executing.md`,
"Executing one plan", step 6 (`main@origin` on a fresh start, or the plan's own open PRs rebased once onto `main@origin`
on resume; never another plan's PRs; never rebase mid-stack or before delivery per steps 6, 8, and 11).

Name bookmarks `plan/resize-scrollback-surplus/<nn>-<short-name>` (matching the PR slicing above). PRs stay drafts;
never mark a PR ready and never merge. If a PR in the stack (including one pushed by an earlier run) needs correction,
restructure that PR in place rather than stacking a fixup PR on top, and avoid churn across PRs. Follow `AGENTS.md`,
"Conventional Commits" and "Changelog fragments". Never edit `plans/`, `website/src/content/docs/`, or
`scripts/docs-shots/`. Before every push, follow `plans/.agents/executing.md`, step 9 (confirm your claim id via
`queue status`, push records before pushing the bookmark, and log pushed commits).

## Review gate

Before finishing any PR in the stack, delegate an independent review of that PR's changes to a **single fresh-context
agent on `opus` at `high` effort** (Option 1 — explicit demand). Launch natively if your harness supports `opus` at
`high` effort natively, or through `scode-harness-shellout` otherwise; `scode-harness-shellout` owns the launch
mechanics (do not invent an ad-hoc shell command).

Pass the reviewer:

- the executing checkout's root (filled in at run time),
- the commit range or bookmark to review,
- the relevant goal, settled decisions, and acceptance criteria,
- the private output file path in your scratch directory where findings go,
- the full verbatim text of `.agents/test-authoring.md` whenever the PR changes tests or test fixtures (`AGENTS.md`,
  "Tests and validation"), and
- this complete review charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the supplied private file,
> most severe first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS
> state.

Address what the reviewer finds before moving on. Per `plans/.agents/executing.md`, "Executing one plan", step 8, do NOT
commission a per-PR spec-compliance review; the unit of spec-compliance review is the whole stack at step 11.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog to monitor
memory and disk for the rest of the run. Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with
`realpath` at run time so every harness runs the same file.

- **Status file**: `farhelm-plan-resize-scrollback-surplus-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files"), never inside the `plan/resize-scrollback-surplus`
  record directory.
- **Watched paths** (each passed to `sample` as `--path`): the root of the executing checkout, the home directory, the
  system temporary directory, the directory holding the status file, your own scratch directory, and any worktree or
  build directory you later create on another filesystem (restart the sampler with it added). Interval: 60 seconds, with
  the script's default alert levels (filesystem under 5 GiB free, or under a quarter of its size for one smaller than 20
  GiB, or under 10% free while under 20 GiB; memory including any cgroup limit under 10% available while under 4 GiB).
- **Verification**: In each session before starting the real monitors, prove the mechanism on fresh throwaway status
  files in your scratch directory with `--interval 5`: a sampler with `--synthetic-alert` delivers an `ALERT`; a sampler
  killed via the `pid` in its status file reports an exit; and a sampler with `--stall-after 2` watched by its own
  observer armed first produces `STALE` within two intervals of the missed sample. Stop the throwaway runs afterward.
- **Claude Code**: Run `watchdog observe --status <file>` under the Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at maximum timeout (30 minutes). Keep
  the two in step: whenever either is re-armed or restarted, stop the other, arm observer first then sampler, and run
  `check`.
- **Codex**: Arm `watchdog observe --status <file> --exit-on-event` first, then
  `watchdog sample --status <file> --path <dir>...`, as two separate runs via `skillette-codex-wake-on-exit` (load
  `skillette` and follow that entry), then run `check`. On an observer callback (exit 10), acknowledge it, arm a fresh
  observer (and on `STALE`, stop the hung sampler via `wake-on-exit stop`, act on any alert in its `stdout.log`, and arm
  a new sampler), then run `check` and act.
- **Acting on it**: On `ALERT`, `WORSE`, or a failing `check`, stop launching new delegates, remove gated worktrees and
  build caches you own, wait for or kill the delegate most likely responsible, and resume launches only once `check`
  passes again; if nothing you own can free enough, log a blocker and keep launches paused. On `STALE`, `ERROR`, a
  monitor exit, or `check` failing on heartbeat age or an unreadable source, pause launches until monitoring is restored
  and `check` passes (stopping any hung sampler first so two never write the same status file); if a sampler dies again
  before writing a sample or stays unreadable, log a blocker and keep launches paused. Run
  `watchdog check --status <file>` before every new workload launch and at natural boundaries.
- **Fallback**: If the harness has neither mechanism or verification fails, log that, run `sample` as a plain background
  process, and rely on `check` before launches and at boundaries (never poll on a timer or lengthen the interval). If
  `deno` is absent, there is no watchdog and launches stay paused until it is installed.
- **Lifecycle**: Record monitor handles, status and watched paths, and delivery mechanism in the working log and handoff
  notes. On resume, if the status file's heartbeat is fresh, stop the earlier session's monitors (via logged handles or
  the `pid` in the status file) before starting your own, ignore callbacks from earlier runs, and run `check` before the
  first launch. Stop owned monitors when the run ends.

## Decision logging

Record consequential design or implementation decisions in the `plan/resize-scrollback-surplus` working log (`log.md`)
as they happen, tagged `DECISION` with the alternatives considered and why you chose the one you did.

## Unattended fallback

Resolve routine implementation forks within the agreed scope and log consequential choices as `DECISION` with the
alternatives considered. Remove unnecessary planner-invented machinery whenever the requested behavior and repository
constraints still hold.

Never ask the maintainer anything in conversation (`plans/AGENTS.md`, "Unattended means no questions"): no direct
questions, no harness question tools, no optional offers, and no confirmation prompts. Every fork goes one of two ways:
if it stays within agreed scope and specs, decide it, log `DECISION`, and carry on; if PR 1 would exceed its ~100-line
diff gate or if work requires a material scope expansion, weakened guarantee, omitted required behavior, or an unlisted
rule change that needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer"), push all
consistent work and block per `plans/.agents/executing.md`, "Executing one plan", step 10 (`queue block`). Things the
maintainer should know and possible follow-ups belong in the delivery report, never as questions or blocks.

## Done criterion

The goal is achieved when both draft PRs exist in one linear stack on the step-6 base, each has passed its `opus`
(`high`) review gate and required validation checks (with PR 1 staying within its ~100-line diff gate), both triage
entries are recorded and moved to `TRIAGE_OUTCOMES_ARCHIVE.md` with their queue files and index lines removed, and the
latest `## Decisions` entry (if any) is satisfied. Running the whole-stack spec-compliance review, verifying no
user-visible text changed, and delivering the report are the executor's closing steps (`plans/.agents/executing.md`,
"Executing one plan", step 11); merging is the landing monitor's job.

## Spec compliance

### Routing commands

- **Paths** (1 shard):
  ```sh
  python3 -B scripts/spec-for \
    vendor/alacritty_terminal/src/grid/mod.rs \
    vendor/alacritty_terminal/src/grid/resize.rs \
    vendor/patches/alacritty_terminal-0.26.0.diff \
    vendor/README.md \
    vendor/CONTRACT.md \
    crates/farhelm-terminal-emulator/CONTRACT.md \
    crates/farhelm-terminal-emulator/src/emulator.rs \
    crates/farhelm-supervisor/src/grid_output.rs \
    CONTRACT/session-view.md \
    CONTRACT/terminal-core.md
  ```
- **Product parts** (run one `--part` per invocation):
  - `python3 -B scripts/spec-for --part session-view`
  - `python3 -B scripts/spec-for --part terminal-core`
  - `python3 -B scripts/spec-for --part durability-and-upgrades`

### Must honor

- `R-4DGJ9`, `R-SMCM7`, `R-F64VS` (`INTERNALS.md`): Reconcile detailed contracts (`R-1Q9ZE`, `R-GW0RR`, `R-B1E1E`,
  `R-H5R7V`) alongside `R-KXZG3`, record the 2026-12-28 maintainer decision in `spec-lore/HISTORY.md`, and stay within
  what it authorized.
- `R-WKWRY` (`crates/INTERNALS.md`): Keep `cargo clippy --all-targets -- -D warnings` green, including warning-free
  vendored patches.
- `R-1S5V7` (`CONTRACT/terminal-core.md`): Preserve scrollback up to the content budget across supervisor restarts and
  upgrades; keep v1 upgrade trimming at `0` initial surplus with its loss notice.
- `R-6F2BJ`, `R-4RN86` (`CONTRACT/terminal-core.md`): Preserve attach screen-then-history replay and append-only live
  history without skipping lines.
- `R-VFYDK` (`CONTRACT/terminal-core.md`) and `R-AHE63` (`crates/farhelm-terminal-emulator/CONTRACT.md`): Preserve the
  16 MiB `MAX_SNAPSHOT` size-reduction ladder (titles, then oldest history marked trimmed, then screens).
- `R-RSRBF` (`CONTRACT/session-view.md`): Keep an attached viewer's history identical to a fresh reattach, including
  after a full-history height shrink onto a blank viewport followed by `CSI 2 J`.
- `R-N3SAM`, `R-VTYRT`, `R-4QTDA` (`crates/farhelm-terminal-emulator/CONTRACT.md`): Leave v1 and v2 snapshot wire
  formats, golden fixtures, and untrusted-blob decoding untouched.
- `R-H5R7V` (`crates/farhelm-terminal-emulator/CONTRACT.md`): Never let resizing advance `lines_scrolled_into_history`
  or prematurely expire a checkpoint `TrimMark` while `left > 0` (the countdown still has rows remaining); its detail
  sentence is updated under `### Must change` below.
- `R-N0G1M` (`crates/farhelm-terminal-emulator/CONTRACT.md`) and `R-TK73X`, `R-YHMHC` (`CONTRACT/sessions-restart.md`):
  Keep Restart seeds as v2 snapshots of primary history above a blank screen in default modes.
- `R-Q0KMA` (`crates/farhelm-terminal-emulator/CONTRACT.md`): Preserve the 64 MiB cell-extras cap.
- `R-ARNEJ`, `R-7MX1P`, `R-N3K87`, `R-TZ3PE`, `R-AT0XX`, `R-M37BD` (`crates/farhelm-supervisor/src/grid/CONTRACT.md`):
  Never skip history or leave viewers holding evicted prefixes; reset viewers via `HistoryReset::Relayout` under
  `R-7MX1P` whenever a size-changing resize changes history shape or evicts surplus.
- `R-P686G`, `R-GQ33G`, `R-01600` (`crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`): Count every
  size-changing resize under the emulator lock so live resize-surplus eviction always notifies attached viewers.
- `R-29ZYE`, `R-0FJN8` (`crates/farhelm-proto/src/grid/CONTRACT.md`): Keep live history within `history_row_limit(cols)`
  and `GRID_MAX_HISTORY_CAP` without changing grid wire decoding.
- `R-5519D`, `R-4EKRW`, `R-7J8AC`, `R-W79B6`, `R-FZ8NX` (`CONTRACT/durability-and-upgrades.md`): Keep supervisor
  restarts lossless for ordinary and single max-geometry resizes without unapproved data loss.
- `crates/terminal-host/SPEC.md`: Keep terminal host protocol, journal, child spec, and bounds untouched.

### Must change

All edits below belong to PR 2 (`trailing-repeated-primary-screen-redraws-across.md`) and follow directly from the
maintainer's confirmed 2026-12-28 decision ("Apply the same 1-million-character resize-surplus cap live too"):

1. **`R-KXZG3`** (`CONTRACT/session-view.md`) — _confirmed with the maintainer on 2026-12-28_:
   - **Current Summary**:
     > A host-side PTY terminal retains and replays its screen and a size-bounded history with room for at least 10,000
     > ordinary 200-column lines. Larger lines can leave room for fewer. Resizing or changing text size alone never
     > evicts history, even in hidden tabs. Indicate when new output displaces older content. Shell tabs keep the same
     > guarantee. Direct-agent transcripts retain their own bound (R-VVYHG).
   - **Planned new Summary**:
     > A host-side PTY terminal retains and replays its screen and a size-bounded history with room for at least 10,000
     > ordinary 200-column lines. Larger lines can leave room for fewer. Ordinary resizing or changing text size alone
     > never evicts history, even in hidden tabs; resize-kept surplus above the budget is capped at 1,000,000 cells
     > (detail). Indicate when output or that surplus cap displaces older content. Shell tabs keep the same guarantee.
     > Direct-agent transcripts retain their own bound (R-VVYHG).
   - **Current Detail**:
     > Count a line across its soft wraps. Blank lines count too. Padding before a wide character that wraps to the next
     > row does not. If shrinking the screen pushes more into history than fits, keep it until output scrolls again.
   - **Planned new Detail**:
     > Count a line across its soft wraps. Blank lines count too. Padding before a wide character that wraps to the next
     > row does not. If shrinking the screen pushes more into history than fits, keep up to 1,000,000 surplus cells
     > above the content budget until output scrolls again (enough for a full screen at the largest supported geometry,
     > so ordinary resizing never evicts history); if resizes push surplus past that cap (for example, repeated redraws
     > across width changes), evict the oldest surplus rows and show the same displaced-content notice as output
     > eviction.

2. **`R-1Q9ZE`** (`CONTRACT/terminal-core.md`) — _follows directly from settled `R-KXZG3` per `R-4DGJ9`_:
   - **Current Summary**:
     > Changing width, height or font size alone never evicts history, including in hidden tabs. Show when new output
     > displaces older content. When an append cannot show a change, resend all retained history once it settles, not at
     > every step of a resize drag.
   - **Planned new Summary**:
     > Ordinary width, height or font-size changes never evict history, including in hidden tabs, up to the
     > 1,000,000-cell resize-surplus cap (R-KXZG3). Show when output or that cap displaces older content. When an append
     > cannot show a change, resend all retained history once it settles, not at every step of a resize drag.

3. **`R-GW0RR`** (`crates/farhelm-terminal-emulator/CONTRACT.md`) — _confirmed with the maintainer on 2026-12-28_:
   - **Current Summary**:
     > A restore refuses screens over its cell bound before allocating anything and drops history beyond it, marked
     > trimmed; the bound is each build's policy, not the format's.
   - **Planned new Summary**:
     > A restore refuses screens over its cell bound before allocating anything and drops history beyond it, marked
     > trimmed; budgeted terminals also enforce the same 1,000,000-cell resize-surplus ceiling above the 2,400,000-cell
     > content budget during live resizing and v2 restore (v1 upgrades apply 0 initial surplus); these bounds are each
     > build's policy, not the format's.
   - **Current Detail**:
     > The two screens and history together must fit `MAX_RESTORE_CELLS`. History also has a `MAX_RESTORE_ROWS` limit of
     > 4,000,000 rows. This bounds the cost of row storage even at one column. The encoder uses the same limits.
   - **Planned new Detail**:
     > The two screens and history together must fit `MAX_RESTORE_CELLS`. History also has a `MAX_RESTORE_ROWS` limit of
     > 4,000,000 rows. This bounds the cost of row storage even at one column. The encoder uses the same limits.
     > Separately, budgeted terminals (2,400,000-cell content budget) enforce the same 1,000,000-cell resize-surplus
     > ceiling during live resizing and v2 checkpoint restore (evicting the oldest surplus rows and marking history
     > evicted when exceeded), while v1 upgrades trim with 0 initial surplus before adopting the live ceiling. Live
     > resizing therefore never accumulates resize surplus past the v2 restore surplus ceiling (a checkpoint can still
     > drop rows under `MAX_RESTORE_CELLS`, `MAX_RESTORE_ROWS` or the 16 MiB `MAX_SNAPSHOT` limit, R-AHE63).

4. **`R-B1E1E`** (`crates/farhelm-terminal-emulator/CONTRACT.md`) — _confirmed with the maintainer on 2026-12-28_:
   - **Current Summary**:
     > One supervisor-side terminal at full scrollback (12,000 lines of 200 columns) is budgeted 80 MiB for ordinary
     > output and bounded at about 190 MiB for hostile output.
   - **Planned new Summary**:
     > One supervisor-side terminal at full scrollback (12,000 lines of 200 columns, 2,400,000 cells) is budgeted 80 MiB
     > for ordinary output and bounded at about 190 MiB for hostile output; live resizing caps resize-kept surplus at
     > 1,000,000 cells above that history budget so repeated resize redraws stay bounded.
   - **Current Detail**: Existing paragraph ending _"The crate docs ("Memory budget") have the measurements and the
     arithmetic."_
   - **Planned new Detail**: Append to the existing paragraph:
     > Live resizing caps resize-kept scrollback surplus at 1,000,000 cells above the 2,400,000-cell history budget
     > (matching recovery and viewer bounds), preventing repeated redraws across width changes from growing live
     > terminal memory without bound.

5. **`R-H5R7V`** (`crates/farhelm-terminal-emulator/CONTRACT.md`) — _follows directly from reusing `budget.evicted` for
   live surplus-cap eviction under the 2026-12-28 decision_:
   - **Current Detail sentence**:
     > Keep the mark until output has also displaced older content since the cut.
   - **Planned new Detail sentence**:
     > Keep the mark until output or the resize-surplus cap has also displaced older content since the cut.
   - Summary stays unchanged (it already delegates to detail for what counts as turned over, and resizing alone still
     never advances the countdown). Also update the matching stale comment on `Emulator::trim_remaining` in
     `crates/farhelm-terminal-emulator/src/emulator.rs`.

6. **Manifest routing pins and history record (explicit steps in PR 2)**:
   - `vendor/CONTRACT.md`: add `"R-KXZG3"` to `implements_rules`.
   - `crates/farhelm-terminal-emulator/CONTRACT.md`: add `implements_rules = ["R-KXZG3", "R-TK73X", "R-YHMHC"]`.
   - `spec-lore/HISTORY.md`: add a dated 2026-12-28 maintainer-decision entry recording the narrowing of `R-KXZG3` /
     `R-1Q9ZE` and updates to `R-GW0RR` / `R-B1E1E` / `R-H5R7V`.

### Planning checklist of concerns

- **Root `INTERNALS.md` concern triggers**:
  - `R-3BX7G` (helm–supervisor wire): No.
  - `R-6D400` (terminal and agent host wire): Yes (checked; format unchanged) — opened `crates/terminal-host/SPEC.md`,
    `crates/farhelm-terminal-emulator/CONTRACT.md`, `SHARED/running-sessions.md`, and
    `CONTRACT/durability-and-upgrades.md`. No wire frame, client tag, hello negotiation, or snapshot format version
    changes; live resizing now matches v2 checkpoint restore's 1,000,000-cell surplus ceiling.
  - `R-RDJKN` (release site and web): No.
  - `R-ZM4W8` (persisted state): Yes (checked; format unchanged) — opened `crates/farhelm-terminal-emulator/CONTRACT.md`
    (`R-N3SAM`, `R-GW0RR`, `R-H5R7V`) and `CONTRACT/durability-and-upgrades.md`. Snapshot layout and restore defaults
    are unchanged (v1 upgrades keep `0` initial surplus; v2 restores keep `1,000,000`).
  - `R-QMPWJ` (running sessions): Yes (checked; compatible) — opened `SHARED/running-sessions.md` and
    `crates/terminal-host/SPEC.md`. Older running terminal hosts and their v1/v2 snapshots continue to adopt and restore
    unchanged.
  - `R-C5698` (installer and updater layout): No.
- **Path-independent concerns (`.agents/spec-compliance-review.md`)**:
  1. Older/newer component wire or persisted compatibility: No — wire messages, protocol version, and snapshot formats
     are unchanged; golden fixtures stay untouched.
  2. Surviving restart or running session after update: Yes — opened `crates/farhelm-terminal-emulator/CONTRACT.md`,
     `SHARED/running-sessions.md`, `CONTRACT/durability-and-upgrades.md`, and `crates/terminal-host/SPEC.md`. Aligning
     live resize surplus with v2 checkpoint restore prevents supervisor restarts from dropping live-retained resize
     surplus.
  3. Installer/updater layout, Mac bundle, or release site: No.
  4. CLI surface agents are taught or what an agent sees in its terminal: Yes — opened `CONTRACT/terminal-core.md`
     (`R-1Q9ZE`) and `CONTRACT/session-view.md` (`R-KXZG3`). Blank-screen `CSI 2 J` no longer evicts resize surplus;
     repeated resizes pushing surplus past 1,000,000 cells evict oldest surplus rows live and show the displaced-content
     notice. Manifest pins added on `vendor/CONTRACT.md` and `crates/farhelm-terminal-emulator/CONTRACT.md` so `R-KXZG3`
     is routed directly.
  5. Outbound connection, credential flow, trust decision, or destructive action: No.
  6. Per-harness or per-provider branch outside mapped places (`R-48XTJ`): No.
- **Short UI operations**: Not applicable — no UI controls, dialogs, or user-initiated UI operations are added or
  changed.

### Execution-time spec review

Run the whole-stack spec-compliance review once at delivery per `plans/.agents/executing.md`, "Executing one plan", step
11, and follow `.agents/spec-compliance-review.md`, "Repeating a review" for any follow-up edits. Any rule change not
listed under `### Must change` that meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a
block (`plans/.agents/executing.md`, step 10). Verified local text and spec corrections do not restart ordinary code
review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
