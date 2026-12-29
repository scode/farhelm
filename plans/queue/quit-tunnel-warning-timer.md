# Return keyboard focus safely when a tunnel warning expires or closes

## Goal

Execute three settled `fix code` triage outcomes from `TRIAGE_OUTCOMES.md` per
`review_feedback_queue/.agents/execute-outcomes.md`, as three reviewable draft PRs in one linear stack based on
`main@origin`:

1. `trailing-cancelling-quit-tunnel-warning-expires.md`
2. `trailing-early-tunnel-expiry-leave-enter.md`
3. `trailing-first-uncovered-frame-leave-focus.md`

All three bugs violate `CONTRACT/keyboard-focus.md` `R-DK175` and `crates/gui/farhelm-gui/src/layers/CONTRACT.md`
`R-EN4P4` (plus `R-9B0KF` when Quit outlives an expiring tunnel warning) by letting focus land on a destructive control
or a confirmation dialog's container (where a fresh Enter confirms) when an approval card's tunnel warning expires or
closes.

### Acceptance criteria

1. All three outcomes land in the stack as three reviewable draft PRs (`plan/quit-tunnel-warning-timer/01-...` through
   `03-...`), in `TRIAGE_OUTCOMES.md` order.
2. Each PR moves its entry (with its final `Execution` field recording change ID, bookmark, and PR URL) from
   `TRIAGE_OUTCOMES.md` to the end of `TRIAGE_OUTCOMES_ARCHIVE.md`, deletes its feedback file from
   `review_feedback_queue/`, removes its `review_feedback_queue/INDEX.md` entry, and adds its changelog fragment under
   `releasing/changelog.d/` (`AGENTS.md`, "Changelog fragments").
3. **~100-line diff gate on each PR**: Each PR carries the verbatim guard from `TRIAGE_OUTCOMES.md` — if any item takes
   more than about 100 lines of diff (code, tests, and docs, not counting `TRIAGE_OUTCOMES.md`,
   `TRIAGE_OUTCOMES_ARCHIVE.md`, the queue removal, or the changelog fragment), block and bring that item back to the
   user.
4. When the Quit question outlives an expiring tunnel warning opened from an approval card while a kept voice
   recording's **Discard** held focus, cancelling Quit skips **Discard** (returning safely per `R-9B0KF`, `R-DK175`, and
   `R-EN4P4`), and a fresh Enter keeps the saved recording bytes intact; `above_region` z-order and
   `above_approval_region_open` remain tied solely to the raised warning layer itself.
5. When a tunnel warning opened from an approval card over a confirmation dialog (such as Quit or Delete) expires before
   its first frame paints while focus is still on its opening `start` handle, `close_taking` runs safe focus return onto
   **Cancel** (never onto the confirmation's container or confirming button), so a fresh Enter cancels rather than
   confirming; genuine user focus moves away from `start` before expiry are still respected. PR 2 also updates
   `crates/gui/farhelm-gui/src/focus/CONTRACT.md` `R-RW94D`, the matching comments in `focus.rs`, and
   `spec-lore/crates/gui/farhelm-gui/src/focus/HISTORY.md` to remove the now-obsolete pre-first-frame exception.
6. When a card warning closes back to a persistent control (such as the marked-session bar's **Delete**) whose
   `discards` state flips from `false` to `true` on the first uncovered frame, `focus::settle_home` detects
   `discards(&focused, window, cx)` before clearing `card_return` and redirects focus safely per `R-EN4P4`, so a fresh
   Enter does not run Delete or strand an unsent draft.
7. Targeted GUI tests, `cargo clippy`, `python3 -B scripts/spec-for check`,
   `python3 releasing/check-changelog.py format`, and the step 11 whole-stack spec-compliance review pass. No
   user-visible in-app wording changes, so the step 11 user-facing text review is skipped with that reason recorded.

## Decisions already made

### Maintainer decisions (from `TRIAGE_OUTCOMES.md` and planning on 2026-12-28 / 2026-12-29)

- **`trailing-cancelling-quit-tunnel-warning-expires.md`** (`fix code`):
  - Decision: Recorded on 2026-12-28 without asking, under `review_feedback_queue/.agents/triage.md`, "Preparing each
    item": R-9B0KF, R-DK175, and R-EN4P4 state the required behavior directly with no `open-question:`, HEAD contradicts
    them, and the fix follows directly.
  - Completion criteria: Preserve card-warning provenance separately from `above_region` when `close_as` reparents an
    outliving layer, use that provenance when selecting `focus::ReturnTo::CardWarning`, and add a test covering Quit
    opened over an expiring tunnel warning returning safely away from kept-recording Discard. If this takes more than
    about 100 lines of diff (code, tests, and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal, or the
    changelog fragment), block and bring the item back to the user.
- **`trailing-early-tunnel-expiry-leave-enter.md`** (`fix code`):
  - Decision: Recorded on 2026-12-28 without asking, under `review_feedback_queue/.agents/triage.md`, "Preparing each
    item": R-DK175 and R-EN4P4 state the required behavior directly with no `open-question:`, HEAD contradicts them, and
    the fix follows directly.
  - Completion criteria: Treat focus still on a closed layer's opening `start` handle as focus inside that layer in
    `close_taking` even before its first frame draws, so safe return runs on pre-paint expiry (while still respecting a
    user focus move away from `start`), and add a regression test expiring a card warning before its first frame over a
    Quit/Delete confirmation. If this takes more than about 100 lines of diff (code, tests, and docs, not counting
    `TRIAGE_OUTCOMES.md`, the queue removal, or the changelog fragment), block and bring the item back to the user.
- **`trailing-first-uncovered-frame-leave-focus.md`** (`fix code`):
  - Decision: Recorded on 2026-12-28 without asking, under `review_feedback_queue/.agents/triage.md`, "Preparing each
    item": R-DK175 and R-EN4P4 state the required behavior directly with no `open-question:`, HEAD contradicts them, and
    the fix follows directly.
  - Completion criteria: When `settle_home` settles a `CardReturn` with `check_discard == true` on a still-drawn focus
    handle, recheck `discards(&focused, window, cx)` and move focus safely via `return_from_card` if it now discards
    work; add a regression test covering a marked-session **Delete** button flipping `discards` to `true` on the first
    uncovered frame after a tunnel warning closes. If this takes more than about 100 lines of diff (code, tests, and
    docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal, or the changelog fragment), block and bring the item
    back to the user.
- **Execution mode**: Explicitly `no-workhorse` (settled on 2026-12-29). Stops `scode-galaxy-brain` if active.
- **Per-PR review gate**: Option 1 — a single fresh-context agent with the general charter on **`opus` at `high`
  effort** (settled on 2026-12-29).
- **Release note**: `No release note needed.` (settled on 2026-12-29).

### Settled implementation choices from planning reviews

- **PR 1 reuses existing `Layer::returns_to = focus::ReturnTo::CardWarning` (zero new `Layer` fields)**: Do not add a
  `card_warning_return: bool` field to `Layer`. Set `layer.returns_to = focus::ReturnTo::CardWarning` in both
  `above_approval_region` and `opened_from_approval_card` whenever `layer.from_card && layer.above_region`, let
  `close_as` copy `root.returns_to` as it already does, and remove the redundant
  `bottom.from_card && bottom.above_region` arm in `close_taking`.
- **PR 2 removes `R-RW94D`'s obsolete pre-first-frame exception and leaves `enter_submenu` alone**: Because pre-paint
  closure now calls `focus::return_to(...)` and clears `state.pending`, update `focus/CONTRACT.md` `R-RW94D`, the stale
  comments in `focus.rs`, and `spec-lore/crates/gui/farhelm-gui/src/focus/HISTORY.md` in PR 2 rather than adding a
  special-case carve-out. Leave `enter_submenu` unchanged.
- **PR 3 drops the dead `resting_place` fallback in `settle_home`**: `card_return_target` already returns
  `resting_place(window, cx)` when `layers::top_container` is `None`.

## Implementation outline and requirement sources

### Requirement sources

- **Maintainer request and settled decisions**: The three verbatim `TRIAGE_OUTCOMES.md` entries (including each PR's
  ~100-line diff guard) and the 2026-12-29 planning decisions (no-workhorse mode, `opus` `high` review gate,
  `No release note needed.`).
- **Binding repository constraints**:
  - `review_feedback_queue/.agents/execute-outcomes.md`: one draft PR per triaged outcome in ledger order, single linear
    stack, never combine items, move each entry with final `Execution` to `TRIAGE_OUTCOMES_ARCHIVE.md` and remove its
    feedback file and index line in the same PR.
  - `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (`R-9B0KF`, `R-EN4P4`, `R-4PRNS`, `R-JTDP4`, `R-Z5KZB`, `R-PB8A8`,
    `R-XNZ0F`, `R-56JNK`), `CONTRACT/keyboard-focus.md` (`R-DK175`, `R-JM7S7`),
    `crates/gui/farhelm-gui/src/focus/CONTRACT.md` (`R-RW94D`, `R-60DWB`, `R-XBPQ5`, `R-8GH0R`, `R-C6Q1P`, `R-FZ5CF`),
    `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (`R-BTVHC`), `crates/gui/farhelm-gui/src/components/CONTRACT.md`
    (`R-XY93X`), `CONTRACT/voice-dictation.md` (`R-3J7J9`), `CONTRACT/attachments.md` (`R-WP6AH`).
  - `website/AGENTS.md`, "Regular changes do not edit docs pages": do not edit `website/src/content/docs/` or
    `scripts/docs-shots/`.
- **Planner-proposed implementation choices**: Reusing `Layer::returns_to` in PR 1; keeping `opening_start` without
  first-draw clearing machinery in PR 2; choosing in PR 3 between calling
  `card_return_target(Some(focused), None, window, cx)` directly in `settle_home` vs. adding
  `prior: Option<FocusHandle>` to private `return_from_card` (either is clean; never add a second wrapper or a redundant
  `resting_place` fallback).

### Existing mechanisms reused

- `crates/gui/farhelm-gui/src/layers.rs`:
  - `Layer::returns_to: focus::ReturnTo` and `close_as`'s existing transfer of `root.returns_to`, `root.from_card`,
    `root.opener`, `root.opener_on_card`, and `root.instead` onto reparented outliving children.
  - `above_approval_region`, `opened_from_approval_card`, `fn open`, and `close_taking`.
- `crates/gui/farhelm-gui/src/focus.rs`:
  - `focus::ReturnTo::CardWarning` and `CardReturn { target, check_discard }`.
  - `settle_home`, `card_return_target(prior, instead, window, cx)`, `return_from_card`, and `discards`.

### PR slicing (one PR per outcome, linear stack)

1. **PR 1 (`plan/quit-tunnel-warning-timer/01-quit-outlives-tunnel-warning`) —
   `trailing-cancelling-quit-tunnel-warning-expires.md`**:
   - In `crates/gui/farhelm-gui/src/layers.rs`:
     - Add no new fields to `Layer` and leave `fn open` and `close_as` unchanged.
     - In both `above_approval_region` and `opened_from_approval_card` (so either call order works), set:
       ```rust
       if layer.from_card && layer.above_region {
           layer.returns_to = focus::ReturnTo::CardWarning;
       }
       ```
     - In `close_taking`, delete the now-redundant
       `_ if bottom.from_card && bottom.above_region => focus::ReturnTo::CardWarning` arm so `other => other.clone()`
       yields `focus::ReturnTo::CardWarning`, while keeping the higher-priority
       `_ if bottom.from_card && stack.read(cx).requires_safe_return(window, cx) => focus::ReturnTo::Safe` arm above it.
     - Update local comments in `layers.rs` (`above_approval_region`, `opened_from_approval_card`, `close_taking`)
       citing `R-9B0KF` and `R-EN4P4`.
   - Add regression test in `crates/gui/farhelm-gui/src/session_pane/tests.rs` (alongside
     `card_warning_skips_recording_discard`): focus kept-recording **Discard**, open a tunnel warning from an approval
     card, open the Quit unfinished-messages question over it, expire the tunnel request so the warning closes while
     Quit stays open, cancel Quit, verify focus does not land on **Discard** and a fresh Enter preserves the saved
     recording bytes.
   - Verify the PR stays within the ~100-line diff gate.
   - Triage bookkeeping and changelog fragment (`kind: fixed`).

2. **PR 2 (`plan/quit-tunnel-warning-timer/02-pre-paint-tunnel-expiry`) —
   `trailing-early-tunnel-expiry-leave-enter.md`**:
   - In `crates/gui/farhelm-gui/src/layers.rs`:
     - Add `opening_start: Option<WeakFocusHandle>` on `Layer`, initialized from
       `start.as_ref().map(FocusHandle::downgrade)` in `fn open` (separate from `safe_return`, which `set_safe_return`
       overwrites on `Prompt` questions). Do not add first-draw clearing machinery, and leave `enter_submenu` unchanged
       (keep `opening_start` gated on `layer.takes_focus` so hover-opened submenus stay compliant with `R-56JNK`).
     - In `close_taking`, extend `focus_was_inside` so a closed layer whose `opening_start` is still focused
       (`layer.opening_start.as_ref().and_then(WeakFocusHandle::upgrade).is_some_and(|start| start.is_focused(window))`)
       counts as focus inside that layer even before `layer.container` has painted its first frame. If the user moved
       focus away from `start` before expiry, `start.is_focused(window)` is `false`, respecting the user's move.
   - **Spec, comment, and history updates (in this PR)**:
     - Update `crates/gui/farhelm-gui/src/focus/CONTRACT.md` `R-RW94D` (exact summary and detail edits under
       `## Spec compliance`, `### Must change` below).
     - Update the matching stale comments in `crates/gui/farhelm-gui/src/focus.rs` (which currently state that a dialog
       closed before its first frame returns no focus and keeps `state.pending`) to state that closing a layer before
       its first frame while focus is still on its opening start returns focus and drops the pending move.
     - Add a brief dated entry in `spec-lore/crates/gui/farhelm-gui/src/focus/HISTORY.md` (`## Decisions`) recording the
       removal of `R-RW94D`'s pre-first-frame exception per `trailing-early-tunnel-expiry-leave-enter.md`.
   - Add regression tests:
     - In `crates/gui/farhelm-gui/src/approvals/region_tests.rs` (alongside the tunnel-warning expiry tests) or
       `layers_tests.rs`: open a centered Quit (or Delete) confirmation, move focus to its confirming button (**Discard
       and quit** / **Delete**), click **Tunnel and open** on an approval card, expire the tunnel request before
       painting the warning's first frame, verify focus lands safely on **Cancel** (never on the container or confirming
       button) and a fresh Enter cancels rather than confirming; also verify that if focus was explicitly moved away
       from `start` before pre-paint close, `close_taking` does not steal it back.
     - If it fits comfortably inside the ~100-line diff gate, include a terse assertion in `focus_tests.rs` or
       `layers_tests.rs` verifying that closing a dialog before its first frame while focus is on `opening_start` drops
       a pending `focus_in_layer` move (enforcing updated `R-RW94D`).
   - Verify the PR stays within the ~100-line diff gate.
   - Triage bookkeeping and changelog fragment (`kind: fixed`).

3. **PR 3 (`plan/quit-tunnel-warning-timer/03-first-uncovered-frame-discard-flip`) —
   `trailing-first-uncovered-frame-leave-focus.md`**:
   - In `crates/gui/farhelm-gui/src/focus.rs`:
     - In `settle_home`, when `state.read(cx).card_return` matches `focused.downgrade()`, read `returned.check_discard`
       before clearing `state.card_return = None`.
     - If `check_discard && discards(&focused, window, cx)`, redirect focus safely using
       `card_return_target(Some(focused), None, window, cx)` (either directly via
       `apply(Move::Recover(&target), window, cx); reveal_focused(window, cx); return;` or by adding
       `prior: Option<FocusHandle>` to private `return_from_card` and calling
       `return_from_card(Some(focused), None, window, cx); reveal_focused(window, cx); return;`), returning early so
       `undo_stray_focus` does not run on the old handle. Do not add a redundant `resting_place` fallback (since
       `card_return_target` already returns `resting_place(window, cx)` when `layers::top_container` is `None`).
   - Add regression test in `crates/gui/farhelm-gui/src/session_list/bulk_tests.rs` (alongside
     `card_warning_skips_unconfirmed_marked_actions` and `card_warning_skips_marked_delete_with_a_prompt`): with **Skip
     session confirmations** on, mark two rows (one asking/stopping row and one stopped direct-agent row with a
     substantial draft) so marked **Delete** initially has `discards == false` (it would ask), focus marked **Delete**,
     open a tunnel warning from an approval card, close the tunnel warning and drop the asking row before the first
     uncovered frame finishes so marked **Delete** keeps the same focus handle while `discards` flips to `true`; assert
     that after settling the uncovered frame, marked **Delete** is no longer focused and a fresh Enter sends no
     `DELETE`.
   - Verify the PR stays within the ~100-line diff gate.
   - Triage bookkeeping and changelog fragment (`kind: fixed`).

### Validation checks

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, `.agents/validation.md`, and
`plans/.agents/outside-files.md`, "The maintainer's settings" (use the configured SSH test worker or boat for slow
builds and tests):

- Focused GUI tests via `python3 scripts/record-test-run.py` covering `layers_tests`, `focus_tests`,
  `approvals::region_tests`, `session_pane::tests`, and `session_list::bulk_tests`.
- `python -B scripts/check-test-sleeps.py` with the isolated interpreter per `docs/test-sleep-check.md` (Rust tests
  changed).
- `cargo clippy` on `farhelm-gui`.
- `python3 -B scripts/spec-for check`.
- `python3 releasing/check-changelog.py format`.
- `dprint check` on touched Markdown files.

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
job of an existing one, an unplanned generalization, or a new abstraction/state machine. A close
reuse-versus-duplication call that stays within agreed scope is a routine fork: decide it after reassessment and log it
as `DECISION`. Keep any same-model sub-agents on bounded units inside the outline; if a sub-agent discovers an
unapproved new mechanism mid-unit, it leaves that part unimplemented and reports the dependency back honestly.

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

The working log is the plan's record `plan/quit-tunnel-warning-timer` (`log.md` in the directory printed by
`cargo xtask records path plan/quit-tunnel-warning-timer`, per `plans/.agents/outside-files.md`, "Files outside the
repository"), never a file beside the checkout.

Right after confirming the checkout and opening the claimed record (`plans/.agents/executing.md`, "Executing one plan",
steps 5–7), invoke the `agent-resumeable` skill with the resolved `log.md` path. If `log.md` already exists or open
`plan/quit-tunnel-warning-timer/*` PRs exist, read the entire log and reconcile it against GitHub and VCS state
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

Build a linear stack of three reviewable draft PRs using the `jjstack` skill and
`review_feedback_queue/.agents/execute-outcomes.md`: one PR per outcome in `TRIAGE_OUTCOMES.md` order, never combining
outcomes. Set up the stack base per `plans/.agents/executing.md`, "Executing one plan", step 6 (`main@origin` on a fresh
start, or the plan's own open PRs rebased once onto `main@origin` on resume; never another plan's PRs; never rebase
mid-stack or before delivery per steps 6, 8, and 11).

Name bookmarks `plan/quit-tunnel-warning-timer/<nn>-<short-name>` (matching the PR slicing above). PRs stay drafts;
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

- **Status file**: `farhelm-plan-quit-tunnel-warning-timer-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files"), never inside the `plan/quit-tunnel-warning-timer`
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

Record consequential design or implementation decisions in the `plan/quit-tunnel-warning-timer` working log (`log.md`)
as they happen, tagged `DECISION` with the alternatives considered and why you chose the one you did.

## Unattended fallback

Resolve routine implementation forks within the agreed scope and log consequential choices as `DECISION` with the
alternatives considered. Remove unnecessary planner-invented machinery whenever the requested behavior and repository
constraints still hold.

Never ask the maintainer anything in conversation (`plans/AGENTS.md`, "Unattended means no questions"): no direct
questions, no harness question tools, no optional offers, and no confirmation prompts. Every fork goes one of two ways:
if it stays within agreed scope and specs, decide it, log `DECISION`, and carry on; if any PR would exceed its ~100-line
diff gate or if work requires a material scope expansion, weakened guarantee, omitted required behavior, or an unlisted
rule change that needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer"), push all
consistent work and block per `plans/.agents/executing.md`, "Executing one plan", step 10 (`queue block`). Things the
maintainer should know and possible follow-ups belong in the delivery report, never as questions or blocks.

## Done criterion

The goal is achieved when all three draft PRs exist in one linear stack on the step-6 base, each has passed its `opus`
(`high`) review gate and required validation checks (and stayed within its ~100-line diff gate), every triage entry is
recorded and moved to `TRIAGE_OUTCOMES_ARCHIVE.md` with its queue file and index line removed, and the latest
`## Decisions` entry (if any) is satisfied. Running the whole-stack spec-compliance review, verifying no user-visible
text changed, and delivering the report are the executor's closing steps (`plans/.agents/executing.md`, "Executing one
plan", step 11); merging is the landing monitor's job.

## Spec compliance

### Routing commands

- **Paths** (1 shard):
  ```sh
  python3 -B scripts/spec-for \
    crates/gui/farhelm-gui/src/layers.rs \
    crates/gui/farhelm-gui/src/focus.rs \
    crates/gui/farhelm-gui/src/focus/CONTRACT.md
  ```
- **Product parts** (run one `--part` per invocation):
  - `python3 -B scripts/spec-for --part keyboard-focus`
  - `python3 -B scripts/spec-for --part open-url-and-tunnels`
  - `python3 -B scripts/spec-for --part voice-dictation`
  - `python3 -B scripts/spec-for --part attachments`

### Must honor

- `R-9B0KF` (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`): An outliving exit question takes over the closed parent
  layer's parent and focus-return provenance, returning focus where the closed layer would have.
- `R-EN4P4` (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`): Approval-card dialogs/warnings closing over
  confirmations, menus, or controls that discard unsaved work / unsent answers / kept recordings follow the safe return
  order (including neutral editor controls and `card_home` frames, never the confirmation container or a destructive
  control), while keeping safe openers and genuine user focus moves away.
- `R-DK175` (`CONTRACT/keyboard-focus.md`): Closing a layer returns focus to where it was before opening, with the
  `R-EN4P4` safe-return rules for approval-card dialogs and warnings however opened or closed (dismissal, expiry, or
  completion).
- `R-4PRNS`, `R-JTDP4`, `R-Z5KZB`, `R-PB8A8`, `R-XNZ0F` (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`): Only the
  tunnel warning layer itself carries `above_region` (controlling z-order above the approval region and
  `above_approval_region_open`); an outliving Quit dialog does not inherit `above_region`.
- `R-BTVHC` (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`) and `R-JM7S7` (`CONTRACT/keyboard-focus.md`): Returning to
  a confirmation from an approval card/warning uses its safe-return control (**Cancel** or neutral target), never the
  container where Enter confirms.
- `R-XY93X` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): Controls marked destructive or `discards` (including
  when `discards` flips to `true` on the first uncovered frame) are skipped on card-warning return.
- `R-60DWB`, `R-XBPQ5`, `R-8GH0R`, `R-C6Q1P`, `R-FZ5CF` (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`): Button-opened
  return rules, modal Tab trapping and stray-focus recovery, the per-step drawn-focus invariant, resting-place home
  fallback, and pending in-layer moves remain intact.
- `R-56JNK` (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`): Hover-opened submenus do not claim keyboard ownership
  until entered.
- `R-3J7J9` (`CONTRACT/voice-dictation.md`) and `R-WP6AH` (`CONTRACT/attachments.md`): Cancelling Quit after a card
  warning expires leaves kept voice recordings intact and does not alter Quit's unfinished-input checks or prompt exit.
- `R-NM54E`, `R-Z0J91`, `R-6D9A7`, `R-34JY5` (`CONTRACT/open-url-and-tunnels.md`), `R-G7ACS`
  (`CONTRACT/destructive-consent.md`), `R-0Q647` (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`), `R-RY01J`, `R-XDAA9`
  (`CONTRACT/session-list.md`): Tunnel warning presentation, bulk-action consent, and marked-bar behavior stay intact.

### Must change

1. **`R-RW94D`** (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`) — _follows directly from settled
   `trailing-early-tunnel-expiry-leave-enter.md`, `R-DK175`, and `R-EN4P4`; routine module-contract cleanup removing an
   incidental pre-paint exception (did not require separate maintainer confirmation)_; edit in PR 2 alongside updating
   the matching comments in `focus.rs` and recording a dated entry in
   `spec-lore/crates/gui/farhelm-gui/src/focus/HISTORY.md`:
   - **Current Summary**:
     > Any other focus move drops the pending move, and area code never schedules a focus move on a frame itself
     > (exception in detail); an action, or an update that takes a control away (pushed, or an answer from the helm),
     > may name where recovery goes for one frame, via `focus::recover_in_layer_to`. For a control under another layer,
     > the update instead uses `layers::return_instead_to`, which holds until that layer closes. Only a safe replacement
     > qualifies on returns under R-EN4P4.
   - **Planned new Summary**:
     > Any other focus move drops the pending move, and area code never schedules a focus move on a frame itself; an
     > action, or an update that takes a control away (pushed, or an answer from the helm), may name where recovery goes
     > for one frame, via `focus::recover_in_layer_to`. For a control under another layer, the update instead uses
     > `layers::return_instead_to`, which holds until that layer closes. Only a safe replacement qualifies on returns
     > under R-EN4P4.
   - **Current Detail** (`### R-RW94D: Newer moves win`):
     > Any other focus move but the coordinator's own recovery drops the pending move, and so does a layer that took
     > focus closing with focus returned, so a newer move wins. Area code never schedules a focus move on a frame
     > itself.
     >
     > Exception: a dialog closed before its first frame keeps the pending move, harmlessly, since its target is never
     > drawn elsewhere.
   - **Planned new Detail** (`### R-RW94D: Newer moves win`): delete the `Exception:` paragraph so only the main rule
     remains.

(Optional mechanical `enforced_by:` test citations may also be appended on `R-9B0KF`, `R-DK175`, `R-EN4P4`, and
`R-RW94D` in their owning PRs, verified with `python3 -B scripts/spec-for check`.)

### Planning checklist of concerns

- **Root `INTERNALS.md` concern triggers**:
  - `R-3BX7G` (helm–supervisor wire): No.
  - `R-6D400` (terminal and agent host wire): No.
  - `R-RDJKN` (release site and web): No.
  - `R-ZM4W8` (persisted state): No.
  - `R-QMPWJ` (running sessions): No.
  - `R-C5698` (installer and updater layout): No.
- **Path-independent concerns (`.agents/spec-compliance-review.md`)**:
  1. Older/newer component wire or persisted compatibility: No.
  2. Surviving restart or running session after update: No.
  3. Installer/updater layout, Mac bundle, or release site: No.
  4. CLI surface agents are taught or what an agent sees in its terminal: No.
  5. Outbound connection, credential flow, trust decision, or destructive action: No — prevents unintended keyboard
     focus from landing on existing destructive actions (`CONTRACT/keyboard-focus.md`,
     `crates/gui/farhelm-gui/src/layers/CONTRACT.md`, `crates/gui/farhelm-gui/src/focus/CONTRACT.md`,
     `crates/gui/farhelm-gui/src/components/CONTRACT.md`, `CONTRACT/attachments.md`, `CONTRACT/voice-dictation.md`,
     `CONTRACT/destructive-consent.md` opened and checked).
  6. Per-harness or per-provider branch outside mapped places (`R-48XTJ`): No.
- **Short UI operations**: Satisfied — repairs focus-return state tracking on layer closure and first-frame settlement
  without adding any new UI operation or overlapping action flow.

### Execution-time spec review

Run the whole-stack spec-compliance review once at delivery per `plans/.agents/executing.md`, "Executing one plan", step
11, and follow `.agents/spec-compliance-review.md`, "Repeating a review" for any follow-up edits. Any rule change not
listed under `### Must change` that meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a
block (`plans/.agents/executing.md`, step 10). Verified local text and spec corrections do not restart ordinary code
review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
