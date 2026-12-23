# Make bulk Delete ask about open terminal tabs even when Skip session confirmations is on

You are the executing session. This file is the whole goal: you have none of the conversation that produced it. The work
runs unattended inside a checkout of `scode/farhelm`.

## Goal

Apply regular Delete's open-terminal-tab confirmation policy to bulk Delete of marked sessions (from both the
marked-sessions bar and the combined marked context menu, whether one session or several are marked), so deleting any
non-excluded session with open terminal tabs always asks to confirm even when **Skip session confirmations** is on.
Update the Settings help text, product contracts, tests, and Settings goldens to match.

Acceptance criteria:

- With **Skip session confirmations** enabled, clicking bulk Delete (marked-sessions bar or combined marked context
  menu) when any non-excluded target is drawn with one or more open terminal tabs opens one bulk Delete confirmation
  modal listing every non-excluded target with its status, title, full host, and consequence (naming open tabs on tabbed
  rows).
  - Applies whether one session or several sessions are marked, and in every session state (running, idle, waiting,
    ended, direct-agent Error).
  - Cancel/Close/Escape keeps all marks and deletes nothing; Confirm deletes every shown target with each row's frozen
    `DeleteGuard`.
- An excluded marked session (such as an environment session already being deleted) with open terminal tabs is explained
  on-row and does not force confirmation for remaining tabless ordinary targets.
- Presented-frame and in-place rewording guarantees (`R-MSEN9`, `R-9BG71`, `R-G7ACS`, `R-TS3VJ`) hold:
  - Frame drawn with 0 tabs and a tab opens unpresented -> Delete runs unasked with `refuse_if_tabs_open=true`.
  - Frame drawn with open tabs and the tab closes before redraw -> click still opens the confirmation from the presented
    frame; an unpresented redraw refuses the click until presented.
  - Open bulk Delete modal whose tabbed row closes its tabs while open -> rewords in place and stays open without
    auto-dispatching.
- Bulk Delete of tabless ordinary sessions (running or ended) still skips confirmation when **Skip session
  confirmations** is on.
- Bulk Stop, bulk Restart/Replace, and bulk Stop and suspend are unaffected (bulk Stop still skips open tabs when the
  switch is on).
- Settings → Sessions help text (`crates/gui/farhelm-gui/src/environment_ui.rs::skip_session_confirmations_help`) reads:
  `"Deleting a session with open terminal tabs, or any sandbox or container session, still asks to confirm."` (removing
  `"a single"`).
- `CONTRACT/sessions-delete.md` (`R-PAD9D`), `CONTRACT/destructive-consent.md` (`R-CR7XB`, `R-0CP42`, `R-BTHWQ`), and
  `spec-lore/HISTORY.md` are updated with the maintainer-approved wording below.
- Affected Settings goldens (`linux/settings-sessions--dark.png`, `linux/settings-sessions--light.png` in
  `crates/gui/farhelm-gui/tests/goldens.txt`) are updated and published after visual inspection.
- `website/docs-notes.d/skip-confirmations-single-session.md` is updated for the next docs refresh (do not edit
  `website/src/content/docs/`).
- The covered `TODO.md` entry is removed and a changelog fragment is added (and the superseded context paragraph in
  `releasing/changelog.d/in-app-wording-pass.md` is trimmed if that fragment is still unreleased on `main`).

## Where the requirements come from

- **The maintainer's request**, verbatim TODO entry:

  > **Make bulk Delete of marked sessions ask about open terminal tabs even when Skip session confirmations is on.**
  > Delete's confirmation policy should not differ depending on whether you click Delete from a row, header, or shortcut
  > versus from the marked-sessions bar. Keep the regular Delete policy — always ask to confirm before deleting a
  > session with open terminal tabs, even with Skip session confirmations enabled — and apply it consistently to bulk
  > Delete of marked sessions as well (whether one session or several are marked), removing the bulk-Delete exception
  > from `R-PAD9D` and updating the Settings help text to match. From plan `skip-confirmations-help-single`.

- **The maintainer's decisions** (settled on the planning questions page, 2026-12-22):
  - Approved verbatim the destructive-consent rule updates to `R-PAD9D`, `R-CR7XB`, `R-0CP42`, and `R-BTHWQ` quoted
    under `## Spec compliance` `### Must change` (superseding the 2026-12-13 confirmation of `"a single session"` in
    `R-0CP42`).
  - Review gate: single fresh-context agent on `opus` at `high` reasoning effort.
  - Release note: `No release note needed.` (no highlight; folded full list comes from the changelog fragment).
- **Repository rules**: see `## Spec compliance` and `AGENTS.md`.
- **Planner's choices**, open to challenge:
  - Share one per-row Delete policy between single Delete and bulk Delete by extracting a narrow
    `pub(super) fn asks_row` from `delete::asks` (`crates/gui/farhelm-gui/src/session_list/delete.rs`), removing
    `Target.asks` and `DrawnAction.skips_questions` from `bulk.rs`, and storing a single `asks: bool` on `DrawnTarget`
    computed in `DrawnAction::capture` via `stop::asks(row, skips_questions)` and
    `delete::asks_row(row, target.environment.is_some(), skips_questions, false)`. This is net smaller than adding a
    second boolean onto `Target`, keeps press-time skip state out of `Target` (which `reconciled()` rebuilds while a
    modal is already open), preserves `ActionFrame<DrawnAction, bool>` presented-frame gating and exclusion ordering,
    and prevents single-vs-bulk Delete drift.

## Out of scope

- Changing bulk Stop, bulk Restart/Replace (`R-HEN3Y`), or bulk Stop and suspend (`R-CR7XB`).
- Changing `farhelm-helm`, `farhelm-supervisor`, or `farhelm-proto` (existing `DeleteGuard` flags already enforce
  per-session preconditions).
- Editing user-facing docs pages under `website/src/content/docs/` (`website/AGENTS.md`).

## Implementation outline

Single PR (`plan/bulk-delete-open-tabs-confirm/01-bulk-delete-open-tabs-confirm`,
`fix: ask before bulk-deleting sessions with open terminal tabs`):

1. **Shared per-row confirmation policy (`session_list/delete.rs` & `session_list/bulk.rs`):**
   - In `crates/gui/farhelm-gui/src/session_list/delete.rs`: extract
     `pub(super) fn asks_row(row: &SessionRow, is_environment: bool, skips_questions: bool, ask_when_nothing_alive: bool) -> bool`
     from `delete::asks` and have `delete::asks` call it. Update `asks_despite_skipping`'s doc comment to cover all
     Delete entry points and cite `R-PAD9D`.
   - In `crates/gui/farhelm-gui/src/session_list/bulk.rs`:
     - Remove `asks: bool` from `Target` and `skips_questions: bool` from `DrawnAction`.
     - Add `asks: bool` to `DrawnTarget`, computed in `DrawnAction::capture` from the frame's
       `let skips_questions = menu::skips_questions(collections);` using `stop::asks(row, skips_questions)` for
       `Lifecycle::Stop` and `delete::asks_row(row, target.environment.is_some(), skips_questions, false)` for
       `Lifecycle::Delete`.
     - In `SessionList::bulk_lifecycle`, track `let mut asks = false;` while filtering non-excluded rows
       (`asks |= row.asks;` only for non-excluded rows), then dispatch immediately only when `!asks`.
     - Update the module doc comment and inline comments in `bulk.rs` (citing `R-BTHWQ`, `R-PAD9D`, `R-KZ5JW`), and
       remove `"a single session's"` from `skips_questions`'s doc comment in `session_list/menu.rs` (citing `R-CR7XB`,
       `R-PAD9D`).
2. **Settings help text (`crates/gui/farhelm-gui/src/environment_ui.rs`):**
   - Change
     `"Deleting a single session with open terminal tabs, or any sandbox or container session, still asks to confirm."`
     to `"Deleting a session with open terminal tabs, or any sandbox or container session, still asks to confirm."` and
     update the function's doc comment (citing `R-0CP42`, `R-PAD9D`, `R-KZ5JW`).
3. **Tests and Settings goldens:**
   - Update
     `crates/gui/farhelm-gui/src/session_list/bulk_tests.rs::skip_session_confirmations_runs_bulk_stop_and_delete_unasked`
     (keep bulk Stop with tabs and bulk Delete of tabless running sessions unasked; update its docstring).
   - Add tests in `crates/gui/farhelm-gui/src/session_list/bulk_tests.rs`:
     - single marked tabbed session (running and ended) via marked bar with Skip on -> asks, Confirm sends frozen guard;
     - mixed batch (running with tabs, direct-agent Error with tabs, running without tabs, ended without tabs) via
       marked bar with Skip on -> asks once listing all targets, Cancel keeps marks, Confirm sends each row's frozen
       guard;
     - excluded deleting environment with tabs + tabless ordinary session with Skip on -> skips prompt for the ordinary
       session while explaining the excluded row;
     - unpresented tab close (drawn with tabs -> tab closes before redraw still asks; unpresented redraw refuses click
       until presented) and live tab close while modal is open (rewords in place without auto-dispatching, `R-G7ACS`).
   - Add a smoke test in `crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs` verifying `MENU_DELETE_ID` with
     Skip on and a tabbed marked target closes the menu and opens the bulk Delete modal.
   - Update
     `crates/gui/farhelm-gui/src/settings/transfer_tests.rs::the_skip_confirmations_help_names_configuration_import` and
     its docstring to assert `"Deleting a session with open terminal tabs"` (and not `"a single session"`).
   - Regenerate, inspect, and publish the 2 affected Settings goldens (`linux/settings-sessions--dark.png`,
     `linux/settings-sessions--light.png`) via `scripts/check-gui-goldens.py --update` and
     `scripts/gui-goldens.py publish`.
4. **Specs, history, docs note, changelog, and TODO:**
   - Apply all four approved rule edits in `CONTRACT/sessions-delete.md` (`R-PAD9D`) and
     `CONTRACT/destructive-consent.md` (`R-CR7XB`, `R-0CP42`, `R-BTHWQ`), updating `enforced_by` (replacing
     `skip_session_confirmations_runs_bulk_stop_and_delete_unasked` in `R-PAD9D` with the new tabbed bulk-Delete tests,
     and adding them to `R-CR7XB` and `R-BTHWQ`).
   - Append a dated entry under `## Destructive consent` in `spec-lore/HISTORY.md` citing `R-PAD9D`, `R-CR7XB`,
     `R-0CP42`, and `R-BTHWQ`, stating that the maintainer reversed the bulk-Delete exception for open terminal tabs
     (superseding the `"a single session"` scope in the 2026-12-13 `R-0CP42` entry).
   - Update `website/docs-notes.d/skip-confirmations-single-session.md` so the next docs refresh updates
     `website/src/content/docs/docs/using/stop-restart-resume.mdx:159` (`settings.md` already matches).
   - Add a `fixed` (or `changed`) changelog fragment under `releasing/changelog.d/`, and remove the superseded context
     paragraph from `releasing/changelog.d/in-app-wording-pass.md` if that file is still present on `main`.
   - Remove the covered TODO entry from `TODO.md`.

## Expected complexity

- **Extends:** `session_list/delete.rs`, `session_list/bulk.rs`, `environment_ui.rs`, and existing bulk/settings tests.
- **Adds:** One 6-line `pub(super) fn asks_row` helper and one `asks: bool` field on `DrawnTarget` (removing two fields:
  `Target.asks` and `DrawnAction.skips_questions`). No helm, supervisor, or wire changes.

## Validation

Choose narrow validation per `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, and
`.agents/validation.md` (running runtime tests through `python3 scripts/record-test-run.py`):

- `cargo nextest run -p farhelm-gui -E 'test(session_list::) + test(settings::transfer_tests::) + test(session_pane::)'`
- `scripts/check-gui-goldens.py` (update + visual inspection + `scripts/gui-goldens.py publish` + clean verify)
- `cargo clippy -p farhelm-gui --all-targets -- -D warnings`
- `python3 -B scripts/spec-for check`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/check-test-sleeps.py`, and `dprint check`.
- User-visible in-app wording changes (Settings help text), so step 11's holistic user-facing text review
  (`.agents/user-facing-text-review.md`) applies.

## How to run this goal

- **Checkout.** Confirm the nearest Git worktree or jj workspace containing your working directory belongs to
  `scode/farhelm` (checking remotes by host, owner, and name). If not, stop before touching anything (including the log)
  and report it. Every project path here is relative to that checkout's root.
- **Resuming.** Your working log is the record `plan/bulk-delete-open-tabs-confirm`: find its `log.md` with
  `cargo xtask records path plan/bulk-delete-open-tabs-confirm` once you hold the claim. If it exists, read it,
  cross-check against VCS and open PRs, and resume; otherwise start fresh. Follow the `agent-resumeable` skill with that
  log path.
- **Setup, blocking, and closing** follow `plans/.agents/executing.md`, "Executing one plan". Never edit `plans/`.
- **Execution mode.** Explicit **no-workhorse mode**: do the work at your own model and effort. Never invoke, load, or
  follow `scode-galaxy-brain` or `scode-model-routing` (if galaxy-brain is active, stop it). Same-model sub-agents at
  your own effort are fine at your judgment where they save time; separate worktrees or jj workspaces are fine if
  needed, while you own the `jjstack` stack and every PR. The sub-agents required by `plans/AGENTS.md`, "Sub-agents this
  file requires" are exempt from any delegation restriction.
- **PRs.** Use the `jjstack` skill for one linear stack on `main@origin` (or on this plan's own open PRs when resuming,
  never on another plan's). Bookmark is `plan/bulk-delete-open-tabs-confirm/01-bulk-delete-open-tabs-confirm`. PRs stay
  drafts; never mark ready and never merge. Restructure a PR that needs fixing rather than stacking a fixup PR on top.
  Do not rebase onto `main@origin` mid-run or before delivery.
- **Review gate.** Before finishing the PR, delegate a review to a single fresh-context agent on **opus** at **high**
  reasoning effort (launched natively or via `scode-harness-shellout`), with this exact charter: review the PR's changes
  for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against this goal's acceptance
  criteria), design (whether the shape of the change fits the codebase and the goal, and whether a simpler shape would),
  and idiomatic code for the languages involved; report findings to a named file, most severe first, with the file, the
  quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state. Supply the checkout root, the
  commit range, this goal file, the findings path, and `.agents/test-authoring.md` verbatim for test changes. Address
  findings before moving on.
- **Scope reassessment.** Before implementing a substantial departure from the outline — or after repeated corrective
  reviews on the same component — run a fresh-context review at your own model and effort with this charter:
  > Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
  > has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing
  > facility or narrower supported behavior would suffice. Where the plan builds something that does substantially the
  > same job as an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve
  > both uses, or whether keeping them separate is better because sharing would blur two different contracts, and what
  > generalizing would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against
  > each other: a plan is not simpler for copying a mechanism, and not better for generalizing one nobody else needs.
  > Propose the smallest coherent design that avoids needless duplication. Challenge planner-authored requirements;
  > identify any simplification that would change an explicit user requirement or repository constraint, and mark any
  > reuse-versus-duplication choice that is a close judgment call rather than clear-cut. Report concrete findings and
  > alternatives, or say no unnecessary complexity or duplication was found. Do not manufacture objections, add
  > safeguards to justify an unnecessary subsystem, or add abstraction to justify a generalization. Write findings to
  > the supplied private file; change no product files or VCS state.
- **Resource watchdog.** Right after the resume protocol and before the first delegation or heavy build, start the
  `scode-build-goal` skill's `scripts/watchdog` per `scode-build-goal`, "Resource watchdog" (including its startup
  verification), placing its status file at `farhelm-plan-bulk-delete-open-tabs-confirm-watchdog.json` in the parent
  directory of the executing checkout (never inside the record directory). Run `watchdog check` before heavy launches
  and at natural boundaries, act on shortages, and stop the monitors when done.
- **Decisions.** Log consequential implementation choices in the working log with a `DECISION` label and the
  alternatives considered.
- **Unattended fallback & no questions.** Follow `plans/AGENTS.md`, "Unattended means no questions": never ask the
  maintainer anything in conversation, not even an optional question or offer. Resolve routine forks within scope and
  log them as `DECISION`. Any material scope expansion, weakened guarantee, omitted required behavior, or unlisted rule
  change that needs the maintainer is a block per `plans/.agents/executing.md`, "Executing one plan" (step 10). Put
  things worth knowing and possible follow-ups in the delivery report.
- **Conventions.** Commit messages, changelog fragments, code rules, docstrings/comments, and validation follow
  `AGENTS.md`. Do not edit `website/src/content/docs/`.

## Done

The PR above exists as a draft, has passed its review gate and spec-compliance / user-facing text checks, and meets all
acceptance criteria (with the latest `## Decisions` entry, if any, satisfied). Delivering the report is the executor's
closing step, not part of this goal.

## Spec compliance

Checked during execution per `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and
`.agents/spec-compliance-review.md`, "Repeating a review" (for this one-PR plan, a single combined step-8/step-11 spec
review covering the final candidate satisfies both). Any unlisted rule change that needs the maintainer under
`.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block. Verified local text and spec
corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-KJ5VF` (`CONTRACT/global.md`): Keep bulk Delete confirmation behavior consistent across the marked bar and combined
  marked context menu and aligned with single-session Delete on open terminal tabs.
- `R-48XTJ` (`INTERNALS.md`) & `R-C2J4H`, `R-QPZ8A`, `R-V46F9` (`farhelm-helm/src/environment/CONTRACT.md`): Keep
  `skip_session_confirmations_help()` in `crates/gui/farhelm-gui/src/environment_ui.rs` under the exhaustive
  `ProviderKind` match with no provider branches in shared code.
- `R-4DGJ9`, `R-SMCM7`, `R-F64VS` (`INTERNALS.md`): Reconcile all detailed contracts, `spec-lore/HISTORY.md`, tests, and
  code comments citing `R-PAD9D`, `R-CR7XB`, `R-0CP42`, and `R-BTHWQ` in the same change.
- `R-MSEN9`, `R-9BG71` (`CONTRACT/destructive-consent.md`), `R-399SH`, `R-M429Y` (`farhelm-proto/CONTRACT.md`): Judge
  open tabs and freeze each target's `DeleteGuard` from the presented frame; tabless bulk Deletes still carry
  `refuse_if_tabs_open=true` (and `failed_run` / `only_if_nothing_alive` as applicable).
- `R-T55JR`, `R-MVW5B`, `R-FMMJV` (`CONTRACT/destructive-consent.md`): The bulk Delete modal lists every non-excluded
  target with status, title, full host, consequence naming open tabs (or environment lane consequence), and conditional
  managed-checkout line.
- `R-KZ5JW`, `R-HXPNJ`, `R-1PRZX`, `R-SBZ3E`, `R-7KJS4`, `R-WDCMN`, `R-849X5` (`CONTRACT/destructive-consent.md`): Keep
  environment Delete always asking, other unskippable prompts and Stop and suspend's open-tabs exemption unchanged,
  Cancel keeping marks, and Confirm returning focus to the marked count.
- `R-X4PSX` (`CONTRACT/destructive-consent.md`): Keep bulk Stop unaffected (still skips open tabs when Skip session
  confirmations is on).
- `R-G7ACS` (`CONTRACT/destructive-consent.md`) & `R-CYFE7`, `R-DT3YT`, `R-TS3VJ`, `R-BW9DK`, `R-DAVT7`, `R-MND9D`,
  `R-45WFZ`, `R-0Q647`, `R-16YDR` (`prompt/CONTRACT.md`): Reword open bulk Delete modals in place when tabs or target
  facts change without auto-dispatching or widening targets, and never act on an unpresented frame.
- `R-K3WPG` (`CONTRACT/sessions-delete.md`): Keep Delete working in every session state.
- `R-XDAA9`, `R-RY01J`, `R-KS7NC`, `R-3VDST`, `R-Q4DVY`, `R-87FAP`, `R-HEN3Y` (`CONTRACT/session-list.md`), `R-5EYGS`,
  `R-94YRK`, `R-MCT2Z` (`CONTRACT/sessions-lifecycle.md`), `R-PWN9D`, `R-3VXG8` (`CONTRACT/session-view.md`): Marked bar
  and combined marked menu share bulk Delete behavior; excluded rows stay out of targets and do not force confirmation
  for remaining tabless targets; bulk Restart/Replace and environment actions stay unaffected.
- `R-YNKQ8`, `R-4PAGG`, `R-R6TZG` (`CONTRACT/keyboard-focus.md`), `R-G9KB0`, `R-YT23K` (`CONTRACT/helm-connection.md`),
  `R-QSAZ4` (`CONTRACT/settings-and-preferences.md`), `R-08Z5Q`, `R-5939G`, `R-P529B`, `R-12H9H`
  (`session_list/CONTRACT.md`): Preserve focus defaults, presented-frame consent, shared helm preference, and raw-status
  guards.

### Must change

All four destructive-consent rule changes below were **confirmed verbatim by the maintainer on the planning questions
page (2026-12-22)**. Apply all four in PR 1:

- **`R-PAD9D`** (`CONTRACT/sessions-delete.md`) — _confirmed with the maintainer (2026-12-22)_:
  - Current summary:
    `Delete's confirmation names the live program or open tabs; a single Delete from the row menu, the header or the Delete shortcut of a session with an open tab always asks, even with session confirmations skipped (bulk Delete follows the switch).`
  - New summary:
    `Delete's confirmation names the live program or open tabs; deleting a session with an open terminal tab always asks (row menu, header, Delete shortcut, or bulk Delete of marked sessions), even with session confirmations skipped.`
  - Current detail:
    `Delete's confirmation names the main program or open tabs when present, unless session confirmations are skipped. A session with an open terminal tab is always asked about, whether its Delete comes from the row menu, the header or the Delete shortcut, even with Skip session confirmations on; this is judged from the row as drawn, like any consent. Exception: a bulk Delete of marked sessions still follows the Skip session confirmations switch, open tabs or not. Why: so that a keystroke meant for a tab cannot end the session and every tab.`
  - New detail:
    `Delete's confirmation names the main program or open tabs when present, unless session confirmations are skipped. A session with an open terminal tab is always asked about, whether its Delete comes from the row menu, the header, the Delete shortcut, or a bulk Delete of marked sessions (whether one session or several are marked, from the marked bar or the combined marked context menu), even with Skip session confirmations on; this is judged from the row as drawn, like any consent. An excluded marked session (such as an environment session already being deleted, R-RY01J) does not force confirmation for remaining tabless targets. Why: so that a keystroke meant for a tab cannot end the session and every tab, and so Delete's confirmation policy does not differ by entry point (R-KJ5VF).`
  - `enforced_by`: replace `skip_session_confirmations_runs_bulk_stop_and_delete_unasked` with the new tabbed
    bulk-Delete tests (marked bar and combined marked context menu).
- **`R-CR7XB`** (`CONTRACT/destructive-consent.md`) — _confirmed with the maintainer (2026-12-22)_:
  - Current detail (Exceptions):
    `Exceptions: an environment session's Delete (R-KZ5JW); a single session's Delete while it has an open terminal tab (R-PAD9D, the sessions-delete part); and the questions of R-HXPNJ. For single and bulk Stop and suspend the switch skips only the open-tabs trigger.`
  - New detail (Exceptions):
    `Exceptions: an environment session's Delete (R-KZ5JW); any session Delete (single or bulk) while a target has an open terminal tab (R-PAD9D, the sessions-delete part); and the questions of R-HXPNJ. For single and bulk Stop and suspend the switch skips only the open-tabs trigger.`
  - `enforced_by`: keep `skip_session_confirmations_runs_bulk_stop_and_delete_unasked` and add the new tabbed
    bulk-Delete test(s).
- **`R-0CP42`** (`CONTRACT/destructive-consent.md`) — _confirmed with the maintainer (2026-12-22), superseding the
  2026-12-13 confirmation_:
  - Current detail:
    `Beyond R-CR7XB (what the switch skips): the switch is in Settings' Sessions section, off by default. Its help names Stop, Delete, Replace, Restart and tab Close and notes the exclusions: YOLO, host, trash and configuration-import questions, deleting a single session with open terminal tabs (R-PAD9D), and deleting a sandbox or container session (R-KZ5JW).`
  - New detail:
    `Beyond R-CR7XB (what the switch skips): the switch is in Settings' Sessions section, off by default. Its help names Stop, Delete, Replace, Restart and tab Close and notes the exclusions: YOLO, host, trash and configuration-import questions, deleting a session with open terminal tabs (R-PAD9D), and deleting a sandbox or container session (R-KZ5JW).`
- **`R-BTHWQ`** (`CONTRACT/destructive-consent.md`) — _confirmed with the maintainer (2026-12-22)_:
  - Current summary:
    `Bulk Stop and Delete ask once if any target needs confirmation, unless Skip session confirmations is on; environment Delete always asks. Resume never asks. Suspend and Stop and suspend ask once for skips, activity, uncertainty or unskipped tab warnings.`
  - New summary:
    `Bulk Stop and Delete ask once if any target needs confirmation, unless Skip session confirmations is on; environment Delete and bulk Delete of any target with open terminal tabs always ask. Resume never asks. Suspend and Stop and suspend ask once for skips, activity, uncertainty or unskipped tab warnings.`
  - Current detail (first paragraph):
    `Bulk Stop and Delete ask once if any target normally asks and **Skip session confirmations** is off. Any environment Delete forces a question (R-KZ5JW).`
  - New detail (first paragraph):
    `Bulk Stop and Delete ask once if any target normally asks and **Skip session confirmations** is off. Any environment Delete (R-KZ5JW) or any non-excluded bulk Delete target with an open terminal tab (R-PAD9D) forces a question.`
  - `enforced_by`: keep `skip_session_confirmations_runs_bulk_stop_and_delete_unasked` and add the new tabbed
    bulk-Delete test(s).
- **`spec-lore/HISTORY.md`**: append a dated entry under `## Destructive consent` citing `R-PAD9D`, `R-CR7XB`,
  `R-0CP42`, and `R-BTHWQ`, recording the maintainer's confirmation reversing the bulk-Delete open-tabs exception and
  superseding the `"a single session"` scope in the 2026-12-13 `R-0CP42` entry.

### Concern checklist

- Supervisor wire (`R-3BX7G`): no — `DeleteGuard` already enforces `refuse_if_tabs_open` per session.
- Terminal and agent host wire (`R-6D400`): no.
- Release site and web (`R-RDJKN`): no.
- Persisted state (`R-ZM4W8`): yes (meaning only) — `skip_session_confirmations = true` narrows its skip scope so bulk
  Delete asks when any non-excluded target has open terminal tabs; no schema, format, or default change
  (`CONTRACT/settings-and-preferences.md`, `CONTRACT/destructive-consent.md`, `CONTRACT/durability-and-upgrades.md`).
- Running sessions (`R-QMPWJ`): no.
- Installer and updater layout (`R-C5698`): no.
- Snapshot fixtures: yes — 2 Settings UI goldens (`linux/settings-sessions--dark.png`,
  `linux/settings-sessions--light.png`) update for the revised help copy.
- CLI surface agents are taught: no.
- Outbound connection, credential flow, trust decision, or destructive action: yes — destructive-action consent
  (`CONTRACT/destructive-consent.md`, `CONTRACT/sessions-delete.md`), tightened to close the bulk-Delete open-tabs gap.
- Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": no (`environment_ui.rs` is the exhaustive UI
  home).

## Release note

No release note needed.
