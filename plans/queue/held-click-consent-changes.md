# Ignore held clicks when Restart, Replace, Stop, or Save again changes before release

## Goal

Execute four settled `fix code` triage outcomes from `TRIAGE_OUTCOMES.md` per
`review_feedback_queue/.agents/execute-outcomes.md`, as four reviewable draft PRs in one linear stack based on
`main@origin`:

1. `trailing-click-begun-restart-authorize-stop.md`
2. `trailing-held-stop-acquire-consent-close.md`
3. `trailing-held-save-again-overwrite-newly.md`
4. `trailing-replace-accept-held-click-began.md`

Across all four surfaces, GPUI retains mouse-down by stable element ID and invokes the latest render's `on_click`
handler on release. Calling `ShownAction::shown()` instead of `ShownAction::shown_before_press(cx)` lets a frame
presented between mouse-down and mouse-up supply consent for a button whose meaning changed while held. Require
`shown_before_press(cx)` across all four surfaces while preserving normal keyboard activation
(`focus::press_began_after` checks `moved.count > mark.0` when not releasing a mouse press) and preserving launcher
typed-model commit on mouse-down.

### Acceptance criteria

1. All four outcomes land in the stack as four reviewable draft PRs (`plan/held-click-consent-changes/01-...` through
   `04-...`), in `TRIAGE_OUTCOMES.md` order.
2. Each PR moves its entry (with its final `Execution` field recording change ID, bookmark, and PR URL) from
   `TRIAGE_OUTCOMES.md` to the end of `TRIAGE_OUTCOMES_ARCHIVE.md`, deletes its feedback file from
   `review_feedback_queue/`, removes its `review_feedback_queue/INDEX.md` entry, and adds its changelog fragment under
   `releasing/changelog.d/` (`AGENTS.md`, "Changelog fragments").
3. On `"launcher-launch"` in **Restart with…**, holding the mouse button down while **Restart** changes to **Stop and
   restart** and releasing over the button neither restarts nor stops the agent; a fresh click afterward works; typing a
   model name in **Restart with…** and clicking **Restart** directly still commits the model on mouse-down and launches.
4. Across all single-session `ShownAction` controls in `session_pane` and `session_list` (`header.rs` `action_button`,
   `environment_button`, and `CaretMenu` choices; `menu.rs` `lifecycle`, `environment_items`, and `launcher_item`;
   `card.rs` recovery-card **Restart**, **Replace**, and **Replace with**; `outcome.rs` post-Stop recovery **Suspend**;
   and `unavailable.rs` **Resume** / **Resume host**), mouse releases require `shown_before_press(cx)`. Holding the
   mouse button down on **Stop** (with **Skip session confirmations** on) while a late terminal tab appears and presents
   before release ignores the release instead of sending Stop without the no-tabs guard; a fresh click afterward acts on
   the current state. Recovery-card **Replace** shares the same held-click guard (`R-KJ5VF`, `R-08Z5Q`).
5. In **Settings → Custom agents**, holding the mouse button down on **Save again** (or **Save** / **Discard**) while a
   new custom agent is registered under the same ID ignores the release instead of overwriting via `PUT`; a fresh click
   afterward saves.
6. On `"launcher-launch"` in **Replace with…**, holding the mouse button down on **Replace** while a late Restart offer
   or newly live agent/tab adds or escalates the Replace warning ignores the release; a fresh click afterward submits
   with the updated guard, and existing `replace_with_uses_the_model_typed_in_the_field` continues to pass.
7. Targeted GUI tests, `cargo clippy`, `python3 -B scripts/spec-for check`,
   `python3 releasing/check-changelog.py format`, and the step 11 whole-stack spec-compliance review pass. No
   user-visible in-app wording changes, so the step 11 user-facing text review is skipped with that reason recorded.

## Decisions already made

### Maintainer decisions (from `TRIAGE_OUTCOMES.md` and planning on 2026-12-28 / 2026-12-29)

- **`trailing-click-begun-restart-authorize-stop.md`** (`fix code`):
  - Decision: One question settled 4 findings: "Holding the mouse button down on Restart, Replace, Stop, or Save again
    while what it acts on changes: should releasing that click be ignored?" The maintainer chose "Ignore held clicks
    across changes in all four places" on 2026-12-28. For this finding that means `fix code`.
  - Completion criteria: Check `source` consent on `"launcher-launch"` with `shown_before_press(cx)` while keeping
    button `available` separate so clicking Launch after typing a model name still commits the model and launches. Add a
    held-click test covering **Restart** changing to **Stop and restart** while mouse-down.
- **`trailing-held-stop-acquire-consent-close.md`** (`fix code`):
  - Decision: Same 2026-12-28 maintainer decision ("Ignore held clicks across changes in all four places").
  - Completion criteria: Change `session_pane/header.rs` `action_button` from `captured.shown()` to
    `captured.shown_before_press(cx)` (covering Stop, Restart, Replace, and Delete in the header; verify row menu
    parity) and add a held-click test covering a late terminal tab appearing while **Stop** is held with confirmations
    skipped.
- **`trailing-held-save-again-overwrite-newly.md`** (`fix code`):
  - Decision: Same 2026-12-28 maintainer decision ("Ignore held clicks across changes in all four places").
  - Completion criteria: Switch Custom agents footer **Save**/**Save again** (and **Discard**) in
    `settings/custom_agents.rs` from `action.shown()` to `action.shown_before_press(cx)` and add a test holding a press
    across same-ID re-registration then confirming a fresh click saves.
- **`trailing-replace-accept-held-click-began.md`** (`fix code`):
  - Decision: Same 2026-12-28 maintainer decision ("Ignore held clicks across changes in all four places").
  - Completion criteria: Guard `source` consent (including Replace warnings, delete guard, and Restart availability) on
    `"launcher-launch"` with `shown_before_press(cx)` separate from `available`, and add a held-click test covering a
    late Restart offer or newly live source while **Replace** is held.
- **Execution mode**: Explicitly `no-workhorse` (settled on 2026-12-29). Stops `scode-galaxy-brain` if active.
- **Per-PR review gate**: Option 1 — a single fresh-context agent with the general charter on **`opus` at `high`
  effort** (settled on 2026-12-29).
- **Release note**: `No release note needed.` (settled on 2026-12-29).
- **Out-of-scope bulk controls**: Marked-session bulk controls in `crates/gui/farhelm-gui/src/session_list/marking.rs`
  are a separate surface outside these four single-session/launcher/settings outcomes and stay untouched here.

### Settled implementation choices from planning reviews

- **Reuse `wake_frame` in `launcher/view.rs` (PR 1 and PR 4)**: Do not introduce a second `source_consent_frame`.
  `wake_frame` already guards `source.loses_draft` independently of `available` on `"launcher-launch"` and is already
  checked with `shown_before_press(cx)` in `.on_click`. Widen its `Offer` to `(bool, bool, bool)` in PR 1 and simplify
  it to `(bool, SourceConsent)` in PR 4; drop the redundant `self.source_warning(cx)` string from the click guard.
- **Full single-session parity in PR 2**: Switch every single-session `ShownAction` control in `session_pane` and
  `session_list` (`header.rs`, `menu.rs` including `launcher_item`, `card.rs`, `outcome.rs`, and `unavailable.rs`) to
  `shown_before_press(cx)` so identical single-session controls never diverge (`R-KJ5VF`, `R-08Z5Q`).
- **No duplicate Replace typed-model test in PR 4**: Reuse the existing `replace_with_uses_the_model_typed_in_the_field`
  test in `crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs`.

## Implementation outline and requirement sources

### Requirement sources

- **Maintainer request and settled decisions**: The four verbatim `TRIAGE_OUTCOMES.md` entries above and the 2026-12-29
  planning decisions (no-workhorse mode, `opus` `high` review gate, `No release note needed.`).
- **Binding repository constraints**:
  - `review_feedback_queue/.agents/execute-outcomes.md`: one draft PR per triaged outcome in ledger order, single linear
    stack, never combine items (PR 1 and PR 4 stay separate even though both edit `launcher/view.rs`), move each entry
    with final `Execution` to `TRIAGE_OUTCOMES_ARCHIVE.md` and remove its feedback file and index line in the same PR.
  - `CONTRACT/global.md` `R-KJ5VF` and `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` `R-08Z5Q`: identical
    single-session operations on the same target share press-admission behavior across header, caret menu, row menu,
    recovery card, post-Stop recovery, and unavailable card.
  - `CONTRACT/helm-connection.md` (`R-G9KB0`, `R-XRNS6`), `CONTRACT/destructive-consent.md` (`R-MSEN9`, `R-9BG71`,
    `R-7KJS4`, `R-CR7XB`), `CONTRACT/sessions-lifecycle.md` (`R-94YRK`, `R-6S5D7`, `R-V600X`, `R-2PHC8`),
    `CONTRACT/launcher-composer.md` (`R-BFTM7`, `R-YPHS5`, `R-9RDJC`), `CONTRACT/session-view.md` (`R-3VXG8`),
    `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (`R-DT3YT`), `crates/gui/farhelm-gui/src/settings/INTERNALS.md`
    (`R-2JC9M`), `crates/gui/farhelm-gui/src/templates/INTERNALS.md` (`R-TZDNA`).
  - `website/AGENTS.md`, "Regular changes do not edit docs pages": do not edit `website/src/content/docs/` or
    `scripts/docs-shots/`.
- **Planner-proposed implementation choices**: Widening `wake_frame` in PR 1 and collapsing its `Offer` to
  `(bool, SourceConsent)` in PR 4; placing the new PR 2 parity test in `session_pane/card_tests.rs`; optionally
  appending `enforced_by:` citations on existing rules when adding the regression tests.

### Existing mechanisms reused

- `crates/gui/farhelm-gui/src/prompt.rs::ShownAction::shown_before_press(cx)` (calls `focus::press_began_after`): on
  mouse release (`moved.releasing == true`), checks `moved.primary_press > mark.0`; on keyboard activation
  (`moved.releasing == false`), checks `moved.count > mark.0`, preserving Enter/Space activation.
- `crates/gui/farhelm-gui/src/launcher/view.rs::wake_frame` (`ActionFrame<Option<WakeTarget>, ...>`), which already
  guards `source.loses_draft` independently of `available` and is already checked via `shown_before_press(cx)` in
  `"launcher-launch"`'s `.on_click` handler.
- `crates/gui/farhelm-gui/src/settings/custom_agents.rs` `SettingsDialog::custom_frame` and `FooterAction`
  (`edit_revision` returns `(self.draft(cx), self.stored.is_some(), self.removed)`), matching the precedent in
  `crates/gui/farhelm-gui/src/settings/editing.rs`.

### PR slicing (one PR per outcome, linear stack)

1. **PR 1 (`plan/held-click-consent-changes/01-restart-with-held-click`) —
   `trailing-click-begun-restart-authorize-stop.md`**:
   - In `crates/gui/farhelm-gui/src/launcher/view.rs`:
     - Widen `wake_frame`'s `Offer` from `(bool, bool)` to `(bool, bool, bool)` capturing
       `(self.press_wakes(cx), source.loses_draft, source.stop_working)`.
     - Keep `available` in `source_frame` separate so settling a typed model on mouse-down (`available: false -> true`)
       does not reset `wake_frame`, and keep keyboard `press_current` on `action.shown()`.
     - Preserve the `.filter(...)` on `shown_consent` in `"launcher-launch"`'s `.on_click` handler so
       `press_at(None, ...)` still displays a live refusal when `refusal.is_some()` (`R-TZDNA`).
     - Update `wake_frame`'s doc comment to describe its expanded role and cite `R-G9KB0`, `R-XRNS6`, and `R-6S5D7`.
   - Add regression tests in `crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs`:
     - Holding mouse-down on **Restart** while the agent starts background work (button becomes **Stop and restart** and
       presents) and releasing sends no restart/stop; a fresh click afterward sends it.
     - Typing a model name in **Restart with…** and clicking **Restart** directly (without tabbing out first) still
       commits the model on mouse-down and launches.
   - Triage bookkeeping and changelog fragment (`kind: fixed`).

2. **PR 2 (`plan/held-click-consent-changes/02-header-stop-held-click`) —
   `trailing-held-stop-acquire-consent-close.md`**:
   - Switch all single-session `ShownAction` controls in `session_pane` and `session_list` from `.shown()` to
     `.shown_before_press(cx)`:
     - `crates/gui/farhelm-gui/src/session_pane/header.rs`: `action_button` (Stop, Stop and suspend, Restart, Replace,
       Clone, Delete), `environment_button` (Suspend / Resume), and `CaretMenu` choices (Restart, Restart with…,
       Replace, Replace with…).
     - `crates/gui/farhelm-gui/src/session_list/menu.rs`: `lifecycle`, `environment_items`, and `launcher_item` (Clone,
       Replace with…) for full `R-KJ5VF` / `R-08Z5Q` parity with `header.rs` (the row menu omits Restart and Restart
       with… per `R-08Z5Q`).
     - `crates/gui/farhelm-gui/src/session_pane/card.rs`: `session-card-replace-with`, `session-card-replace`, and
       `restart_from_card` (`session-card-restart`), all sharing `self.header.action()`.
     - `crates/gui/farhelm-gui/src/session_list/outcome.rs`: post-Stop recovery **Suspend**
       (`{surface}-recover-suspend-{key}`).
     - `crates/gui/farhelm-gui/src/session_pane/unavailable.rs`: `resume_button` (`session-unavailable-resume`).
   - Add concise comments where warranted explaining local mechanism and citing `R-G9KB0`, `R-9BG71`, `R-KJ5VF`,
     `R-08Z5Q`.
   - Add regression tests:
     - `crates/gui/farhelm-gui/src/session_pane/header_tests.rs` and
       `crates/gui/farhelm-gui/src/session_list/menu_tests.rs`: with **Skip session confirmations** on, hold mouse-down
       on **Stop** with 0 tabs, deliver a late shell tab and present the frame, release over **Stop**, verify no Stop
       request is sent, then verify a fresh click sends Stop.
     - `crates/gui/farhelm-gui/src/session_pane/card_tests.rs`: held-click parity test on `session-card-replace`
       (holding mouse-down on **Replace** while **Skip session confirmations** turns on or a non-ended failed direct run
       / late tab changes and presents before release, confirming the release is ignored and a fresh click acts).
   - Triage bookkeeping and changelog fragment (`kind: fixed`).

3. **PR 3 (`plan/held-click-consent-changes/03-custom-agents-footer-held-click`) —
   `trailing-held-save-again-overwrite-newly.md`**:
   - In `crates/gui/farhelm-gui/src/settings/custom_agents.rs`:
     - Switch footer **Discard** (`discard_action.shown()`) and **Save** / **Save again** (`action.shown()`) to
       `.shown_before_press(cx)`, matching `settings/editing.rs`.
     - Confirm `FooterAction`'s `edit_revision` (`(self.draft(cx), self.stored.is_some(), self.removed)`) mints a new
       `ShownAction` when same-ID re-registration flips `removed` from `true` to `false`.
   - Add regression test in `crates/gui/farhelm-gui/src/settings/tests.rs`: delete a custom agent while its editor is
     dirty (**Save again** shown), hold mouse-down on **Save again**, push a new registration under the same ID and
     present the frame (**Save** shown), release over the button and verify no `PUT` is sent, then confirm a fresh click
     sends `PUT`.
   - Triage bookkeeping and changelog fragment (`kind: fixed`).

4. **PR 4 (`plan/held-click-consent-changes/04-replace-with-held-click`) —
   `trailing-replace-accept-held-click-began.md`**:
   - In `crates/gui/farhelm-gui/src/launcher/view.rs`:
     - Simplify `wake_frame`'s `Offer` from `(bool, bool, bool)` to `(bool, SourceConsent)`, capturing
       `(self.press_wakes(cx), source)` (covering `stop_working`, `delete: Option<DeleteGuard>`,
       `shows_replace_warning`, and `loses_draft` in one `Copy` struct, with no redundant `self.source_warning(cx)`
       string).
     - Because `SourceConsent.delete` carries `DeleteGuard::FailedRun { run, .. }`, a newer failed run arriving mid-hold
       mints a fresh snapshot and rejects the held release, while one frame presented before a fresh click or Enter
       still authorizes the newer failed run (`R-2PHC8`).
     - Update `wake_frame`'s doc comment to reflect `(bool, SourceConsent)` and cite `R-G9KB0`, `R-XRNS6`, `R-2PHC8`,
       and `R-6S5D7`.
   - Regression tests in `crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs`:
     - Hold mouse-down on **Replace** with no warning, deliver a late Restart offer (adding the conversation-loss
       warning) and present, release over **Replace**, verify no Replace/Delete is sent, then verify a fresh click
       submits.
     - Hold mouse-down on **Replace** while the source starts running or gains a live tab and presents, release over
       **Replace**, verify no Replace/Delete is sent.
     - Run existing `replace_with_uses_the_model_typed_in_the_field` to verify typed-model commit on click; do not write
       a duplicate test.
   - Triage bookkeeping and changelog fragment (`kind: fixed`).

### Validation checks

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, `.agents/validation.md`, and
`plans/.agents/outside-files.md`, "The maintainer's settings" (use the configured SSH test worker or boat for slow
builds and tests):

- Focused GUI tests via `python3 scripts/record-test-run.py` covering `launcher::restart_with_tests`,
  `launcher::replace_with_tests`, `launcher::typed_model_tests`, `session_pane::header_tests`,
  `session_pane::card_tests`, `session_list::menu_tests`, and `settings::tests`.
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

The working log is the plan's record `plan/held-click-consent-changes` (`log.md` in the directory printed by
`cargo xtask records path plan/held-click-consent-changes`, per `plans/.agents/outside-files.md`, "Files outside the
repository"), never a file beside the checkout.

Right after confirming the checkout and opening the claimed record (`plans/.agents/executing.md`, "Executing one plan",
steps 5–7), invoke the `agent-resumeable` skill with the resolved `log.md` path. If `log.md` already exists or open
`plan/held-click-consent-changes/*` PRs exist, read the entire log and reconcile it against GitHub and VCS state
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

Build a linear stack of four reviewable draft PRs using the `jjstack` skill and
`review_feedback_queue/.agents/execute-outcomes.md`: one PR per outcome in `TRIAGE_OUTCOMES.md` order, never combining
outcomes. Set up the stack base per `plans/.agents/executing.md`, "Executing one plan", step 6 (`main@origin` on a fresh
start, or the plan's own open PRs rebased once onto `main@origin` on resume; never another plan's PRs; never rebase
mid-stack or before delivery per steps 6, 8, and 11).

Name bookmarks `plan/held-click-consent-changes/<nn>-<short-name>` (matching the PR slicing above). PRs stay drafts;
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

- **Status file**: `farhelm-plan-held-click-consent-changes-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files"), never inside the `plan/held-click-consent-changes`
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

Record consequential design or implementation decisions in the `plan/held-click-consent-changes` working log (`log.md`)
as they happen, tagged `DECISION` with the alternatives considered and why you chose the one you did.

## Unattended fallback

Resolve routine implementation forks within the agreed scope and log consequential choices as `DECISION` with the
alternatives considered. Remove unnecessary planner-invented machinery whenever the requested behavior and repository
constraints still hold.

Never ask the maintainer anything in conversation (`plans/AGENTS.md`, "Unattended means no questions"): no direct
questions, no harness question tools, no optional offers, and no confirmation prompts. Every fork goes one of two ways:
if it stays within agreed scope and specs, decide it, log `DECISION`, and carry on; if it requires a material scope
expansion, weakened guarantee, omitted required behavior, or an unlisted rule change that needs the maintainer
(`.agents/spec-compliance-review.md`, "Rules that need the maintainer"), push all consistent work and block per
`plans/.agents/executing.md`, "Executing one plan", step 10 (`queue block`). Things the maintainer should know and
possible follow-ups belong in the delivery report, never as questions or blocks.

## Done criterion

The goal is achieved when all four draft PRs exist in one linear stack on the step-6 base, each has passed its `opus`
(`high`) review gate and required validation checks, every triage entry is recorded and moved to
`TRIAGE_OUTCOMES_ARCHIVE.md` with its queue file and index line removed, and the latest `## Decisions` entry (if any) is
satisfied. Running the whole-stack spec-compliance review, verifying no user-visible text changed, and delivering the
report are the executor's closing steps (`plans/.agents/executing.md`, "Executing one plan", step 11); merging is the
landing monitor's job.

## Spec compliance

### Routing commands

- **Paths** (2 shards; Shard 1: `crates/gui/farhelm-gui`, `crates/farhelm-proto`, `crates/farhelm-helm-client`; Shard 2:
  `crates/farhelm-helm`, `crates/farhelm-supervisor`):
  ```sh
  python3 -B scripts/spec-for \
    crates/gui/farhelm-gui/src/launcher/view.rs \
    crates/gui/farhelm-gui/src/session_pane/header.rs \
    crates/gui/farhelm-gui/src/session_pane/card.rs \
    crates/gui/farhelm-gui/src/session_pane/unavailable.rs \
    crates/gui/farhelm-gui/src/session_list/menu.rs \
    crates/gui/farhelm-gui/src/session_list/outcome.rs \
    crates/gui/farhelm-gui/src/settings/custom_agents.rs
  ```
- **Product parts** (run one `--part` per invocation):
  - `python3 -B scripts/spec-for --part destructive-consent`
  - `python3 -B scripts/spec-for --part sessions-lifecycle`
  - `python3 -B scripts/spec-for --part helm-connection`
  - `python3 -B scripts/spec-for --part harness-custom`

### Must honor

- `R-KJ5VF` (`CONTRACT/global.md`) and `R-08Z5Q` (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`): Every control
  performing the same single-session operation on the same target (header buttons, caret menus, row menu including
  `launcher_item`, recovery card, post-Stop recovery Suspend, unavailable-card Resume) behaves identically on held
  clicks across state changes.
- `R-0GZCQ`, `R-569FE` (`CONTRACT/global.md`): Real operation failures and refusals continue to surface visibly; defend
  against accidental held-click release without weakening existing guards.
- `R-48XTJ` (`INTERNALS.md`): Introduce no per-harness or per-provider branches outside mapped exhaustive homes.
- `R-G9KB0`, `R-XRNS6` (`CONTRACT/helm-connection.md`): Pointer and keyboard actions act only on what was shown;
  **Restart with…** and **Replace with…** act only on the action and source consent shown before the press began, while
  preserving keyboard and screen-reader activation.
- `R-MSEN9`, `R-9BG71`, `R-7KJS4`, `R-CR7XB` (`CONTRACT/destructive-consent.md`): Destructive actions and skipped
  prompts authorize only what was on screen when the press began; **Stop**, **Restart**, **Replace**, and **Delete**
  keep displayed preconditions (including no-tabs on skipped Stop and failed-run pinning); a late tab arriving before
  release requires a fresh click.
- `R-94YRK`, `R-6S5D7`, `R-V600X`, `R-2PHC8` (`CONTRACT/sessions-lifecycle.md`): **Stop** / **Stop and suspend** keep
  work and tab guards; plain **Restart** in **Restart with…** never acquires `stop_working` consent from a held click;
  **Replace with…** ignores held clicks when warnings or guards change before release while preserving the accepted gap
  for identically worded newer failed runs after a presented frame before a fresh press.
- `R-ZHVGQ`, `R-2AHS7`, `R-9H18Q`, `R-3XDE5` (`CONTRACT/sessions-restart.md`): Restart / Restart with asks before
  stopping work (including background work while Waiting); Replace / Replace with preserves confirmation and late-Resume
  warning protections.
- `R-PAD9D` (`CONTRACT/sessions-delete.md`): Delete confirmations (including always asking when terminal tabs are open,
  even with Skip on) stay intact across all single-session surfaces.
- `R-CGF1W`, `R-T5Y4Q`, `R-WK9P2`, `R-W3T7H`, `R-N0VYH`, `R-39JPZ`, `R-5Y41Z`, `R-JNWNQ`, `R-9XTR3`
  (`CONTRACT/environments-sandbox-sessions.md`) and `R-MQH4Q`, `R-0QQ0X`, `R-D008V`, `R-Y79SG`
  (`CONTRACT/tensorlake-hosts.md`): Environment Delete always asks; Stop and suspend, Suspend, and Resume keep their
  offers, activity checks, and held-click protection across header, menu, and cards.
- `R-BFTM7`, `R-YPHS5`, `R-9RDJC` (`CONTRACT/launcher-composer.md`): Clicking **Restart** or **Replace** after typing a
  model name still commits the model on mouse-down and launches once that frame presents, while a click too quick to
  show the typed model launches nothing; keyboard Enter rules remain unchanged.
- `R-3VXG8` (`CONTRACT/session-view.md`), `R-5939G`, `R-12H9H` (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`):
  Skipped confirmations in the session view (top row and recovery card alike) honor the screen's consent and existing
  guards, pin failed runs, and require fresh presentation when background work changes.
- `R-DT3YT`, `R-TS3VJ`, `R-2TZ5M`, `R-45WFZ` (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`) and `R-CEG08`, `R-665XY`
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md`): Controls act on what was shown via `ActionFrame` /
  `ShownAction::shown_before_press(cx)` while keeping keyboard `on_key_down` activation and `Button::refused` intact.
- `R-2JC9M` (`crates/gui/farhelm-gui/src/settings/INTERNALS.md`), `R-X0YPF` (`CONTRACT/harness-custom.md`), `R-FNTWK`
  (`crates/gui/farhelm-gui/src/settings/custom_agents/CONTRACT.md`): Custom-agent footer **Save**/**Save again** and
  **Discard** act only on the page and draft revision shown before the press began, matching `settings/editing.rs`.
- `R-TZDNA` (`crates/gui/farhelm-gui/src/templates/INTERNALS.md`): Pressing Launch in **Replace with…** or **Restart
  with…** with a live refusal still displays the refusal without launching.
- `R-B2QVC`, `R-HHW48`, `R-2ET33`, `R-Y7NHS`, `R-43TD4` (`crates/farhelm-helm/src/sessions/CONTRACT.md`), `R-G5ZC9`,
  `R-WC0FH`, `R-8KXJG`, `R-865W8` (`crates/farhelm-helm/src/environment/CONTRACT.md`), `R-128QJ`
  (`crates/farhelm-helm/src/launches/CONTRACT.md`), `R-6XCCZ`, `R-898GY`
  (`crates/farhelm-helm/src/ui_channel/CONTRACT.md`), `R-4WW32`
  (`crates/farhelm-supervisor/src/service/status/CONTRACT.md`): Backend guard, CRUD, push-update, and background-work
  contracts remain unchanged.

### Must change

None. All four outcomes are `fix code` aligning GUI click admission with existing rules. (Optional mechanical
`enforced_by:` test citations may be appended on existing rules in their owning PRs if helpful, verified with
`python3 -B scripts/spec-for check`.)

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
  5. Outbound connection, credential flow, trust decision, or destructive action: No — tightens press-time consent
     admission on existing destructive and overwrite controls (`CONTRACT/destructive-consent.md`,
     `CONTRACT/sessions-lifecycle.md`, `CONTRACT/sessions-restart.md`, `CONTRACT/sessions-delete.md`,
     `CONTRACT/environments-sandbox-sessions.md`, `CONTRACT/helm-connection.md`, `CONTRACT/global.md`,
     `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`, `crates/gui/farhelm-gui/src/settings/INTERNALS.md` opened and
     checked).
  6. Per-harness or per-provider branch outside mapped places (`R-48XTJ`): No.
- **Short UI operations**: Satisfied — reuses existing `ShownAction::shown_before_press(cx)` without adding new overlap
  or concurrency machinery.

### Execution-time spec review

Run the whole-stack spec-compliance review once at delivery per `plans/.agents/executing.md`, "Executing one plan", step
11, and follow `.agents/spec-compliance-review.md`, "Repeating a review" for any follow-up edits. Any rule change not
listed under `### Must change` that meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a
block (`plans/.agents/executing.md`, step 10). Verified local text and spec corrections do not restart ordinary code
review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
