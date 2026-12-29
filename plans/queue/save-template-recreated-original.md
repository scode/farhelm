# Plan: Detach template editor draft when its original template disappears

Execute triage outcome `trailing-save-remove-newly-recreated-template.md` (`fix spec+code`) from `TRIAGE_OUTCOMES.md` as
one draft PR, following `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes".

## Checkout

This goal runs inside a checkout of `scode/farhelm`. The checkout is the nearest Git worktree or jj workspace containing
the executing session's working directory (a `.git` file counts as well as a `.git` directory or `.jj` directory). That
is the innermost checkout; never fall back to an enclosing checkout if the nearest one fails.

Before doing anything else, verify that a remote of that nearest checkout points at `scode/farhelm` (comparing host,
owner, and repository name; SSH and HTTPS URLs match, with or without `.git`). If it does not, stop before the resume
protocol, write nothing (including the log), and tell the caller to run from a checkout of `scode/farhelm`.

Every repository file path in this goal is relative to the root of the checkout the executing session runs in.

## Resume protocol

Right after confirming the checkout, resolve the plan's working log by running
`cargo xtask records path plan/save-template-recreated-original` from the checkout root
(`plans/.agents/outside-files.md`, "Files outside the repository"). The working log is `log.md` in the directory that
command prints.

Invoke the `agent-resumeable` skill with that `log.md` path. If `log.md` already exists, read it in full and cross-check
it against reality (VCS state, open `plan/save-template-recreated-original/*` PRs on GitHub, and any `## Decisions`
entries in this plan file, per `plans/.agents/executing.md`, "Executing one plan", step 7) rather than starting over. If
`log.md` does not exist, this is a fresh start.

## Execution mode

Explicit **no-workhorse** mode.

- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when this run starts, this explicit no-workhorse choice is the user's instruction to stop it before
  continuing.
- Same-model, same-effort sub-agents are allowed when they will finish the work sooner without costing quality, at your
  judgment. Concurrent sub-agents that would otherwise conflict may run in separate worktrees or jj workspaces whose
  results you merge back; you still own the `jjstack` stack and every PR.
- The per-PR review gate keeps the exact model and effort demanded under `## Review gate` below (`opus` at `high`
  effort). Any scope reassessment runs at your own model and effort. When a demanded model is not available as a native
  sub-agent type, launch it through `scode-harness-shellout`.
- The sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads of Blocked
  questions and reports, the whole-stack spec-compliance review at step 11, and the step 11 user-facing text review if
  any user-visible wording changes) are exempt from any delegation restriction and are never routed through
  galaxy-brain.

## Resource watchdog

Right after the resume protocol and before launching any sub-agent, start the `scode-build-goal` resource watchdog so
memory and disk stay monitored for the rest of the run.

- **Script and status file:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Put the status file at `farhelm-plan-save-template-recreated-original-watchdog.json` in the parent
  directory of the executing checkout (derived per `scode-build-goal`, "Placing the files", never inside the
  `plan/save-template-recreated-original` record directory).
- **Watched paths and thresholds:** Pass `--path` for the root of the executing checkout, the user's home directory, the
  system temporary directory, the directory holding the status file, your own scratch directory, and any worktree or
  build directory you later create on another filesystem (restarting the sampler when adding one; a removed path is
  measured at its nearest existing parent). Sample every 60 seconds using the script's default alert levels (a
  filesystem under 5 GiB free, or under a quarter of its size below 20 GiB, or under 10% free while under 20 GiB;
  memory, including any cgroup limit, under 10% available while under 4 GiB).
- **Verification:** In each session, before starting the real monitors, verify the delivery mechanism on throwaway
  status files in your scratch directory with `--interval 5`: confirm a `--synthetic-alert` sampler delivers `ALERT`, a
  sampler killed via the `pid` in its status file reports an exit, and a `--stall-after 2` sampler watched by an
  observer armed first delivers `STALE` within two intervals. Stop the throwaway runs afterwards.
- **Claude Code:** Run `watchdog observe --status <file>` under one Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum 30-minute timeout. Keep
  them in step: whenever either is re-armed or restarted, stop the other, arm observer first then sampler, and run
  `watchdog check --status <file>`.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first and then
  `watchdog sample --status <file> --path <dir>...` as two separate `skillette-codex-wake-on-exit` runs (load
  `skillette` and follow that entry), then run `watchdog check --status <file>`. On an observer exit (status 10),
  acknowledge it, re-arm the observer, and on `STALE` stop the hung sampler via `wake-on-exit stop`, act on any alert in
  its `stdout.log`, arm a fresh sampler, and run `watchdog check --status <file>`. Stop your own runs only through their
  handles.
- **Acting on alerts and failures:** Treat `ALERT`, `WORSE`, or a failing `check` as an instruction to stop new
  launches, reclaim run-owned worktrees or temp files, wait for or stop the offending sub-agent, and resume only once
  `check` passes. On `STALE`, `ERROR`, a monitor exit, or an unreadable source, pause launches until monitoring is
  restored and `check` passes (stopping any hung sampler first so two never share the status file). Log unrecoverable
  shortages or repeated monitor failures as blockers. Run `watchdog check --status <file>` before every new workload
  launch and at natural boundaries.
- **Fallback and lifecycle:** If neither delivery mechanism is available or verification fails, record that in `log.md`,
  run `watchdog sample` as a plain background process, and rely on `watchdog check` before launches and at boundaries
  (never poll on a timer or lengthen the interval). Without `deno`, launches stay paused until `deno` is available.
  Record handles, watched paths, and delivery mechanism in `log.md`; on resume, stop any still-fresh previous session's
  monitors before starting yours and run `check` before the first launch. Stop owned monitors when the run closes.

## Goal and acceptance criteria

### Goal

Once a readable template-catalog update shows that the stored template open in the Templates editor has disappeared,
permanently detach the open editor draft from `previous` so it becomes a new template (using the existing
`"New template"` state only, with no extra banner) and neither footer **Save**, the leave question's **Save**, nor an
already-open **Delete permanently** confirmation can later delete or steal shortcuts from a newly recreated template of
the old name.

### Acceptance criteria

1. `TemplatesDialog` observes the current store through `session::observe_current` (`R-TA0MY`) so every readable
   `Collection::Templates` push is seen even if two pushes (delete, then recreate under the same name) arrive between
   frames or while a leave or delete prompt is open.
2. When `Collection::Templates` has `Availability::Available`, the open editor has `previous == Some(old)`, and `old` is
   absent from the pushed collection (checked directly via `collections.meta(Collection::Templates)` and
   `collections.get::<LaunchTemplate>(old).is_none()`, without cloning all template names):
   - If `!editor.is_writing()`: `Editor` permanently detaches (`previous = None`, `baseline = Draft::default()`,
     `stored_delete = None`, `delete_frame.clear()`).
   - If `editor.is_writing()`: `Editor` latches `missing_while_writing = true` instead of discarding the observation.
     `Ended::Saved` and `Ended::Deleted` clear the latch (our own succeeding rename/delete retired `old`). On
     `Ended::Saved`, after `finish_save(name)` clears `missing_while_writing`, `write_settled` calls
     `self.sync_editor_source(cx)` before dispatching any pending `self.leaving` departure so an external deletion of
     the newly saved or renamed target arriving between the save push and the reply detaches immediately (`R-Y3VFW`,
     `R-2SRFP`). On `Ended::Stopped` (a refused write never removes `old` per `R-HQ281`), the dialog detaches if
     `editor.take_missing_while_writing()` is `true` OR `old` is currently absent from an `Available` catalog.
3. Once detached, the editor immediately shows the existing `"New template"` state (no extra hint banner): heading
   switches to `"New template"`, `"Unsaved changes"` shows so **Save** is enabled even for a previously unedited
   template, **Duplicate** and **Delete** disappear from the footer, the sidebar no longer draws a row pressed, and
   `quick_state` reflects an unsaved new draft. `leave_baseline` stays intact so an unedited detached draft does not pop
   a spurious leave confirmation, while an edited draft still asks `"Save these changes before leaving?"`.
4. A failed template read (`Availability::Unavailable`), a missing initial snapshot, or a disconnect never detaches
   `previous`.
5. Once detached, if another writer recreates a template under the old name:
   - Saving under a free new name (from footer **Save** or the leave question's **Save**) sends
     `PUT /api/templates/<new-name>` and never sends `POST /api/template-rename`, leaving the recreated original and its
     shortcuts untouched.
   - Saving while the draft still holds the recreated old name is refused by `name_refusal(None, name, ...)` as a taken
     name (never silently overwriting the recreated template via `PUT`).
   - Clicking **Delete** or **Delete permanently** on a pre-redraw button after detachment refuses without sending
     `DELETE` or opening a confirmation and surfaces `"This template has already been deleted."` on `editor.status`
     (clearing `dialog.status`, calling `cx.notify()`, honoring `R-0GZCQ`).
   - Confirming an already-open **Delete permanently** prompt after detachment refuses without sending `DELETE` and
     reports accurately that the template has already been deleted (never the false `"The template name changed..."`
     message, honoring `R-0GZCQ`).
   - Clicking **Duplicate** on a pre-redraw button after detachment checks `editor.previous().is_some()` before calling
     `self.leave(Departure::Duplicate, ...)` so an edited detached draft never opens a bogus
     `"Save these changes before leaving?"` question (`R-1AB5B`, `R-2TZ5M`); instead it keeps the draft, writes a
     concrete status message explaining why Duplicate could not run to `editor.status` (not only `dialog.status`, which
     `editor.status` hides in `render`, clearing `dialog.status`), and calls `cx.notify()` (`R-0GZCQ`).
   - Clicking **Discard** on an already-open `Departure::Duplicate` leave prompt after detachment does not silently do
     nothing: it keeps the draft, writes that concrete Duplicate-refusal message to `editor.status` (clearing
     `dialog.status` so an earlier refusal cannot shadow it), and calls `cx.notify()` (`R-0GZCQ`).
6. `sync_editor_source(&mut self, cx: &mut Context<Self>) -> bool` calls `cx.notify()` whenever detachment changes state
   (`R-NY4Y2`) and is called from `observe_store`, `write_settled` (on `Ended::Saved` after `finish_save(name)` before
   dispatching `self.leaving`, and on `Ended::Stopped`), and at the top of `save_editor`, `delete_editor` (and inside
   `delete_editor`'s confirmation callback), and `duplicate`. The redundant `&& self.stored(cx).is_some()` check in
   `Editor::save` is removed so detachment is the single authoritative missing-source gate.
7. `crates/gui/farhelm-gui/src/templates/CONTRACT.md` (`R-Y3VFW`),
   `spec-lore/crates/gui/farhelm-gui/src/templates/HISTORY.md`, stale doc comments in `dialog.rs` and `editor.rs`,
   updated and new regression tests in `editor_tests.rs` and `leave_tests.rs`, `TRIAGE_OUTCOMES.md` ->
   `TRIAGE_OUTCOMES_ARCHIVE.md` graduation, removal of
   `review_feedback_queue/trailing-save-remove-newly-recreated-template.md` and its `INDEX.md` entry, and a changelog
   fragment under `releasing/changelog.d/` all land in the single draft PR.
8. No files under `website/src/content/docs/`, `scripts/docs-shots/`, or `plans/` are edited.

## Settled decisions

### From the planning questions page (2026-12-29)

- **Detached editor indicator:** **Option A — Existing `"New template"` state only** (no extra hint banner).
- **Execution mode:** Explicit `no-workhorse` (stops `scode-galaxy-brain` if active).
- **Per-PR review gate:** Option 1 — single fresh-context reviewer on `opus` at `high` effort with the general charter.
- **Release note:** `No release note needed.`

### Verbatim triage decision from `TRIAGE_OUTCOMES.md` (2026-12-28)

- **`trailing-save-remove-newly-recreated-template.md`** (`fix spec+code`):
  - **Decision:** Maintainer chose "Detach the draft as a new template once the original disappears" (`fix spec+code`)
    on 2026-12-28. Update `crates/gui/farhelm-gui/src/templates/CONTRACT.md` R-Y3VFW.
  - **Completion criteria:** Once a readable template-catalog update shows the original template being edited has
    disappeared (never on a failed read or disconnect), detach the open editor draft from `previous` so it becomes a new
    template (showing that state in the editor) and both footer **Save** and the leave question create via `PUT` without
    ever deleting or stealing shortcuts from a recreated template of the old name. Update R-Y3VFW and add tests.

## Implementation outline and requirement sources

### Requirement sources

- **Maintainer decisions:** The 2026-12-28 triage decision in `TRIAGE_OUTCOMES.md` and the 2026-12-29 planning-page
  decisions (existing `"New template"` state only with no extra banner, no-workhorse mode, `opus` high review gate, no
  release note).
- **Binding repository constraints:** `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes"
  (single draft PR for one `fix spec+code` outcome); `CONTRACT/global.md` `R-0GZCQ` (accurate, concrete, actionable
  errors on refused permanent-delete confirmation and failed `Departure::Duplicate` after detachment) and `R-KJ5VF`
  (footer Save and leave-question Save behave identically); `CONTRACT/destructive-consent.md` `R-MSEN9`, `R-2SRFP`;
  `crates/gui/farhelm-gui/src/store/CONTRACT.md` `R-TA0MY` (follow current store via `session::observe_current`);
  `crates/farhelm-helm/src/ui_channel/CONTRACT.md` `R-YAEY1`, `R-6XCCZ`; `CONTRACT/templates.md` `R-W310D`, `R-1RSBF`,
  `R-ZMCGP`, `R-F116A`, `R-NNAQK`; `crates/gui/farhelm-gui/src/templates/CONTRACT.md` `R-95N90`, `R-TZWDV`, `R-Y3VFW`;
  `AGENTS.md`, "Testability and tests" and `.agents/test-authoring.md`.
- **Planner choices (from scope and spec-compliance reviews):**
  - Latch `missing_while_writing: bool` on `Editor` so an external delete + recreate during an in-flight refused write
    still detaches at `Ended::Stopped`.
  - Check `collections.meta(Collection::Templates)` (`Availability::Available`) and
    `collections.get::<LaunchTemplate>(old).is_none()` directly in `sync_editor_source` instead of allocating a
    `Vec<String>` via `available_names(cx)` on every store push.
  - Drop the redundant `&& self.stored(cx).is_some()` branch in `Editor::save` so `sync_editor_source` + `Editor`'s
    detached state is the single missing-source rule.
  - Reuse existing `"This template has already been deleted."` wording where natural (or surface clear Cancel-guiding /
    Duplicate-refusal prose, running the step 11 user-facing text review whenever any new user-visible wording is
    introduced).

### Existing paths and mechanisms reused

- `crates/gui/farhelm-gui/src/session.rs::observe_current` (`session::ObservingCurrent`) for observing pushed
  `HelmStore` updates across UI sessions (`R-TA0MY`).
- `crates/gui/farhelm-gui/src/templates/editor.rs` (`Editor::previous`, `baseline`, `leave_baseline`, `stored_delete`,
  `delete_frame.clear()`, `heading`, `quick_state`, `footer`, `name_refusal`) — existing new-template UI and `PUT` path
  trigger automatically once `previous` becomes `None` and `baseline` resets to `Draft::default()`.
- `crates/gui/farhelm-gui/src/templates/dialog.rs` (`open_dialog`, `write_settled`, `save_editor`, `delete_editor`,
  `duplicate`, `depart`).

### Single PR (`plan/save-template-recreated-original/01-detach-deleted-template-draft`)

Commit title: `fix: detach template draft when its original disappears` (follow `AGENTS.md`, "Conventional Commits", and
`AGENTS.md`, "Changelog fragments" with `kind: fixed`).

1. **`crates/gui/farhelm-gui/src/templates/editor.rs`:**
   - Add `missing_while_writing: bool` on `Editor` (default `false`; cleared when a write starts, on `Ended::Saved`, and
     on `Ended::Deleted`, with helper `mark_missing_while_writing(&mut self)` and
     `take_missing_while_writing(&mut self) -> bool`).
   - Add `pub(super) fn detach_deleted_original(&mut self)` clearing `self.previous = None`,
     `self.baseline = Draft::default()`, `self.stored_delete = None`, `self.delete_frame.clear()`, and
     `self.missing_while_writing = false` (leaving `self.leave_baseline` untouched).
   - Remove `&& self.stored(cx).is_some()` from `Editor::save` so `match self.previous.as_deref()` is the single
     authoritative rename-vs-create gate.
   - Update stale doc comments (e.g., around `editor.rs:46` and `editor.rs:976-978`) to cite `R-Y3VFW` and reflect
     immediate/deferred detachment instead of live-at-save fallback.
2. **`crates/gui/farhelm-gui/src/templates/dialog.rs`:**
   - Add `_store: session::ObservingCurrent` to `TemplatesDialog`, wired in `open_dialog` via
     `session::observe_current(cx, |dialog: &mut Self, cx| dialog.observe_store(cx))`.
   - Implement `observe_store(&mut self, cx: &mut Context<Self>)` calling `self.sync_editor_source(cx)`.
   - Implement `sync_editor_source(&mut self, cx: &mut Context<Self>) -> bool`: check
     `collections.meta(Collection::Templates)` has `Availability::Available` and
     `collections.get::<LaunchTemplate>(old).is_none()` directly (no `available_names` allocation). If `old` is absent
     and `editor.is_writing()`, call `editor.mark_missing_while_writing()` and return `false`; otherwise call
     `editor.detach_deleted_original()`, call `cx.notify()` (`R-NY4Y2`), and return `true`.
   - In `write_settled`: on `Ended::Stopped`, if `editor.take_missing_while_writing()` is `true`, call
     `editor.detach_deleted_original()` and `cx.notify()`; otherwise call `self.sync_editor_source(cx)`. On
     `Ended::Saved`, after `finish_save(name)` clears `missing_while_writing`, call `self.sync_editor_source(cx)` before
     dispatching any pending `self.leaving` departure (`R-Y3VFW`, `R-2SRFP`). On `Ended::Deleted`, clear
     `missing_while_writing`.
   - Call `self.sync_editor_source(cx)` at the top of `save_editor`, `delete_editor`, `delete_editor`'s confirmation
     callback (`dialog.rs:547-563`), and `duplicate`.
   - In `delete_editor`: after `self.sync_editor_source(cx)` (and returning early if `self.writing(cx)`), if
     `self.editor` is present with `editor.previous().is_none()` (a pre-redraw click on Delete / Delete permanently
     after detachment), do not silently return on `filter(|e| e.previous() == Some(name))`; instead set `editor.status`
     to `"This template has already been deleted."`, clear `self.status = None`, call `cx.notify()`, and return without
     sending `DELETE` or opening a confirmation (`R-0GZCQ`).
   - In `delete_editor`'s permanent-delete confirmation callback (`dialog.rs:554-563`): distinguish
     `editor.previous().is_none()` from `Some(other)` so a detached draft fails with an accurate message stating the
     template has already been deleted and to choose Cancel (never `"The template name changed..."`, `R-0GZCQ`).
   - In `duplicate`: after `self.sync_editor_source(cx)` (and returning early if `self.writing(cx)`), check
     `editor.previous().is_some()` before calling `self.leave(Departure::Duplicate, ...)`. If `self.editor` is detached
     (`editor.previous().is_none()`), do not call `self.leave(Departure::Duplicate, ...)` (so an edited detached draft
     never opens a bogus `"Save these changes before leaving?"` prompt, `R-1AB5B`, `R-2TZ5M`); instead keep the draft,
     set the concrete Duplicate-refused status message on `editor.status` (e.g., via `editor.set_status(...)`, clearing
     `self.status = None`), call `cx.notify()`, and return (`R-0GZCQ`).
   - In `depart` for `Departure::Duplicate` (`dialog.rs:795-811`): when `editor.duplicate(...)` returns `None` after
     detachment, keep the user's draft, set the concrete Duplicate-refused status message on `editor.status` (not only
     `self.status`, which `editor.status` hides in `render`, clearing `self.status = None`), and call `cx.notify()`
     (`R-0GZCQ`).
   - Update stale doc comments in `dialog.rs` citing `R-Y3VFW`.
3. **Spec and history:**
   - Update `crates/gui/farhelm-gui/src/templates/CONTRACT.md` `R-Y3VFW` (summary, detail, and `enforced_by` with the
     new regression tests) per `## Spec compliance` below.
   - Add a dated entry under `## Decisions` in `spec-lore/crates/gui/farhelm-gui/src/templates/HISTORY.md` citing
     `R-Y3VFW` and `trailing-save-remove-newly-recreated-template.md`.
4. **Tests (`crates/gui/farhelm-gui/src/templates/editor_tests.rs` and `leave_tests.rs`):**
   - Update `leave_tests.rs::deleting_a_template_deleted_elsewhere_sends_nothing` to assert detached `"New template"`
     state (Duplicate/Delete gone, no `DELETE` sent even on a pre-redraw click, and the pre-redraw click surfaces
     `"This template has already been deleted."`).
   - Strengthen `editor_tests.rs::a_missing_source_before_save_creates_the_new_template` (heading becomes
     `"New template"`, Duplicate/Delete disappear).
   - Add deterministic regression tests covering:
     1. Footer **Save** after delete + recreate under the same name -> sends `PUT /api/templates/<new-name>`, never
        `POST /api/template-rename`.
     2. Leave question **Save** after back-to-back delete + recreate under the same name (even without an intervening
        frame while the leave question is open) -> sends `PUT`, never renames/deletes recreated original.
     3. Unrenamed draft after delete + recreate under the same name -> Save refused as taken name (never overwrites
        recreated template).
     4. Unavailable catalog (`Availability::Unavailable`) -> does not detach; when `Availability::Available` returns
        with original present, renaming still sends `POST /api/template-rename`.
     5. Unedited template deleted elsewhere -> detaches to `"New template"` with **Save** enabled and no spurious leave
        question on closing or selecting another row.
     6. External delete + recreate during an in-flight refused write -> detaches on `Ended::Stopped` and retrying Save
        with a free name sends `PUT` (never `POST /api/template-rename`); and an external delete of the newly saved or
        renamed target arriving before `write_settled` runs for `Ended::Saved` detaches immediately via
        `sync_editor_source` before dispatching `self.leaving`.
     7. Already-open **Delete permanently** confirmation after delete + recreate -> sends no `DELETE` and reports
        accurately that the template was already deleted (not `"The template name changed..."`).
     8. Pre-redraw **Duplicate** click on an edited detached draft -> does not open the leave question and surfaces the
        concrete Duplicate-refused status on `editor.status`; and `Departure::Duplicate` leave question -> **Discard**
        after original disappears -> keeps draft and writes the Duplicate-refused status to `editor.status` (replacing
        any earlier Save refusal rather than being shadowed by it).
     9. Focus recovery when detaching while **Delete** or **Duplicate** is focused, and `R-95N90` / `R-TS3VJ` fresh
        frame check if the detached draft is later saved back under the old name.
5. **Triage bookkeeping and changelog fragment:**
   - Remove `review_feedback_queue/trailing-save-remove-newly-recreated-template.md` and its `INDEX.md` entry, move the
     `TRIAGE_OUTCOMES.md` entry with final `Execution` change ID, bookmark, and PR URL to the end of
     `TRIAGE_OUTCOMES_ARCHIVE.md`, and add a `releasing/changelog.d/` fragment (`kind: fixed`).

### Validation

Follow `AGENTS.md`, "Tests and validation", `.agents/validation.md`, and `.agents/test-evidence.md` (running slow Rust
builds/tests on the slot's remote worker or boat when `cargo xtask records settings` enables them):

- `python3 scripts/record-test-run.py ... -- cargo nextest run -p farhelm-gui --lib -E 'test(/^templates::/)'`
- `cargo clippy -p farhelm-gui --all-targets -- -D warnings`
- `python -B scripts/check-test-sleeps.py`
- `python3 -B scripts/spec-for check`
- `python3 releasing/check-changelog.py format`
- `dprint check` on touched Markdown files.
- At step 11 (`plans/.agents/executing.md`, "Executing one plan", step 11), run the whole-stack spec-compliance review,
  and run the holistic user-facing text review (`gemini-4-neon`, `high`, via Antigravity) whenever any new user-visible
  wording is introduced (for the permanent-delete confirmation refusal or `Departure::Duplicate` failure status).

## Scope reassessment

Before implementing any substantial departure from the outline above (for example, adding helm-side rename generation
tokens, changing wire protocols, adding a detachment banner, or altering `HelmStore` globally), run a fresh-context
review at your own model and effort with this exact charter:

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

Supply the original request, settled decisions, outline, current diff, and proposed departure (what changed, why it is
necessary, and which simpler alternative was ruled out). A close reuse-versus-duplication call within agreed scope is
decided after reassessment and logged as `DECISION`. Repeated corrective reviews of the same component also require
reassessing necessity before another repair round. Give any same-model sub-agent bounded units within the outline; if an
unapproved mechanism is discovered mid-unit, leave it unimplemented and report the dependency back.

## PR discipline

- Follow `jjstack` and `plans/.agents/executing.md`, "Executing one plan" (steps 6, 8, and 9).
- Base the PR on `main@origin` (or the plan's own open `plan/save-template-recreated-original/*` PR when resuming, never
  another plan's PRs). Stay on the step-6 base; never rebase onto `main@origin` mid-run or before delivery.
- Bookmark: `plan/save-template-recreated-original/01-detach-deleted-template-draft`.
- Keep the PR a draft; never mark it ready and never merge.
- Amend/restructure the PR in place if review or checks find issues rather than stacking a fixup PR on top.
- Never edit `plans/`, `website/src/content/docs/`, or `scripts/docs-shots/`.

## Review gate

Before finishing the PR, run an independent review using a single fresh-context agent on **`opus` at `high` effort**
(launched natively if available, otherwise through `scode-harness-shellout`, which owns the launch mechanics). Address
its findings before finishing.

The review prompt must give the reviewer:

- The root of the executing checkout (filled in at run time).
- The commit range or bookmark for the PR under review.
- A private file path in your scratch directory where the reviewer writes its findings.
- This complete charter:
  > Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against
  > the goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether
  > a simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
  > first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.
- Because the PR modifies and adds tests, also include the full text of `.agents/test-authoring.md` verbatim per
  `AGENTS.md`, "Tests and validation".

Per `plans/.agents/executing.md`, "Executing one plan", step 8, do **not** commission a per-PR spec-compliance review;
the single whole-stack spec-compliance review runs at step 11.

## Decision logging

Log every consequential judgment call in `log.md` as it happens with a scannable `DECISION` label and the alternatives
considered.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation — no direct questions, no harness question
prompts, no approval prompts, and no "should I ...?" offers (`plans/AGENTS.md`, "Unattended means no questions"). Every
fork goes one of two ways:

- Routine implementation forks within the agreed scope: choose the option that best fits this plan, its `## Decisions`,
  and the specs, log it as `DECISION` with alternatives considered, and continue. Remove unnecessary planner-invented
  machinery when requested behavior and repository constraints still hold.
- Any material scope expansion, weakened guarantee, omitted required behavior, or unlisted rule change that requires
  maintainer approval under `.agents/spec-compliance-review.md`, "Rules that need the maintainer": push everything that
  is consistent and block via `queue block` (`plans/.agents/executing.md`, "Executing one plan", step 10). A review
  finding or a `DECISION` log entry never authorizes an unapproved scope or rule change.

Things the maintainer should know and optional follow-ups go into the delivery report as statements, never as questions
or blocks.

## Done criterion

The goal is achieved when the draft PR exists on GitHub, has passed its `opus` `high` review gate and required
validation, its triage outcome is archived with its feedback file, index entry, and changelog fragment in place, and the
latest `## Decisions` entry (if any) is satisfied. Running the step 11 whole-stack spec-compliance review, any required
step 11 user-facing text review, and delivering the report are the executor's closing steps
(`plans/.agents/executing.md`, "Executing one plan", step 11), not part of the goal itself. Merging belongs to the
landing monitor.

## Spec compliance

### Routing commands

Paths command:

```sh
python3 -B scripts/spec-for \
  crates/gui/farhelm-gui/src/templates/dialog.rs \
  crates/gui/farhelm-gui/src/templates/editor.rs \
  crates/gui/farhelm-gui/src/templates/editor_tests.rs \
  crates/gui/farhelm-gui/src/templates/leave_tests.rs \
  crates/gui/farhelm-gui/src/templates/CONTRACT.md
```

Relevant product-part commands: `--part templates`, `--part destructive-consent`.

### Must honor

- `CONTRACT/global.md` `R-0GZCQ`, `R-KJ5VF`: Every failed or refused operation — including pre-redraw **Delete** or
  **Duplicate** after detachment, confirming an already-open **Delete permanently** prompt after detachment, and
  clicking **Discard** on a `Departure::Duplicate` leave prompt after detachment — surfaces a concrete, accurate,
  visible error on `editor.status` (never shadowed by an earlier refusal); footer **Save** and leave-question **Save**
  share the same detached state and behavior.
- `CONTRACT/destructive-consent.md` `R-MSEN9`, `R-2SRFP`, `R-C8Q6V`: Keep template disappearance current for destructive
  rename/delete fencing so neither Save nor Delete can silently act on a recreated template.
- `CONTRACT/templates.md` `R-1RSBF`, `R-ZMCGP`, `R-W310D`, `R-F116A`, `R-NNAQK`, `R-G1759`, `R-RDBA3`, `R-TSDZ2` and
  `crates/farhelm-helm/src/launches/CONTRACT.md` `R-HQ281`, `R-Y9CTY`: Keep Save explicit (no autosave); keep refused
  drafts and never retry; ask before leaving only on actual user edits (`leave_baseline` preserved on detach); hide
  Delete on detach; enforce new-name rules on detached creates; keep in-place last-write-wins while attached.
- `CONTRACT/templates-quick-launch.md` `R-ERVXQ`, `R-NE523` and `crates/farhelm-helm/src/preferences/CONTRACT.md`
  `R-KG4WS`: Detached saves use `PUT` and never move or steal shortcuts from a recreated template of the old name.
- `crates/gui/farhelm-gui/src/templates/CONTRACT.md` `R-TY8RF`, `R-TZWDV`, `R-95N90`, `R-DP1WE`, `R-GZH60` and
  `INTERNALS.md` `R-1AB5B`, `R-QXHSW`, `R-MFVYP`: Check detached names against the pushed catalog (refusing taken
  recreated names and unavailable catalogs), clear `delete_frame` on detach so `R-TS3VJ` holds if later saved back under
  the old name, never open a leave confirmation for an already-detached `Duplicate` press, and preserve serialized
  editor writes and undo notices.
- `crates/gui/farhelm-gui/src/store/CONTRACT.md` `R-TA0MY`, `R-H800G`, `R-NY4Y2`, `R-Z9S77`, `R-7P3DR` and
  `crates/farhelm-helm/src/ui_channel/CONTRACT.md` `R-YAEY1`, `R-6XCCZ`: Follow the current store via
  `session::observe_current`, call `cx.notify()` on every state-changing detach (from `observe_store`, `write_settled`,
  and action handlers), never detach on unavailable catalogs or disconnects, and defer detachment while an own write is
  in flight (re-checking on `Ended::Saved` before dispatching `self.leaving`).
- `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` `R-CYFE7`, `R-DT3YT`, `R-TS3VJ`, `R-2TZ5M`, `R-45WFZ`, `R-GYPW2`,
  `R-JGR7C`, `R-BTVHC`: Keep frozen confirmation semantics, live-state refusals before asking a new question (including
  in `duplicate`) or dispatching Delete, and fallible-prompt error handling.
- `CONTRACT/keyboard-focus.md` `R-1AA63`, `R-RBT5F`, `R-WNTDZ`, `R-KR9GC` and
  `crates/gui/farhelm-gui/src/focus/CONTRACT.md` `R-XBPQ5`, `R-8GH0R`: Detachment preserves typed text, caret, and
  active text-field focus, and recovers focus inside the dialog if Duplicate or Delete was focused when removed.

### Must change

1. **`R-Y3VFW`** (`crates/gui/farhelm-gui/src/templates/CONTRACT.md`) — _follows directly from settled 2026-12-28 triage
   decision (`trailing-save-remove-newly-recreated-template.md`)._
   - **Current summary:**
     `A template rename sends one atomic helm request with the old name, new name and draft fields. Only an old template already gone from the pushed catalog falls back to a plain save. The editor refuses a taken name, and the helm checks again on rename (race on a plain save: R-TY8RF).`
   - **Planned summary:**
     `A template rename sends one atomic helm request with the old name, new name and draft fields. Once a readable catalog update shows the open template has disappeared, the editor detaches the draft as a new template (settling after an in-flight write fails) so Save creates via PUT and never renames or deletes a recreated template of the old name. The editor refuses a taken name, and the helm checks again on rename (race on a plain save: R-TY8RF).`
   - **Current detail:**
     `Renaming a stored template sends one atomic helm rename (POST /api/template-rename) carrying the old name, new name and draft fields (R-HQ281). On failure the helm leaves templates and shortcuts unchanged and the editor keeps the draft against the old name, ready for the user to retry. The editor refuses a name another template already has (R-TZWDV) and the helm checks again on rename. If the old template disappeared from the pushed catalog before Save, Save writes the draft as a new template via PUT once the catalog shows the new name is free.`
   - **Planned detail:**
     `Renaming a stored template sends one atomic helm rename (POST /api/template-rename) carrying the old name, new name and draft fields (R-HQ281). On failure the helm leaves templates and shortcuts unchanged and the editor keeps the draft against the old name, ready for the user to retry, unless a readable catalog update showed the old template had disappeared. The editor refuses a name another template already has (R-TZWDV) and the helm checks again on rename. Once a readable catalog update shows the open template has disappeared (never on an unavailable catalog or disconnect), the editor permanently detaches the draft as a new template; if the editor's own write is in flight when that update arrives, detachment waits for the write's outcome and still runs if the write is refused (a successful rename or delete retires the old name itself). Once detached, both footer Save and the leave question's Save write via PUT once the catalog shows the draft's name is free, and never rename, delete, or move shortcuts from a later template recreated under the old name.`
   - Update `enforced_by:` with the new regression tests and add a dated entry under `## Decisions` in
     `spec-lore/crates/gui/farhelm-gui/src/templates/HISTORY.md` citing `R-Y3VFW` and
     `trailing-save-remove-newly-recreated-template.md`.

### Planning checklist of concerns

- **Root `INTERNALS.md` triggers:** `R-3BX7G` (supervisor wire) — No; `R-6D400` (terminal/agent host wire) — No;
  `R-RDJKN` (release site/web) — No; `R-ZM4W8` (persisted state) — No (stored template schema and helm routes are
  unchanged); `R-QMPWJ` (running sessions) — No; `R-C5698` (installer/updater layout) — No.
- **Path-independent concerns:**
  1. Older/newer component compatibility / snapshot fixtures: No (existing Templates GUI goldens do not delete the open
     template).
  2. Restart survival or running-session update needs: No.
  3. Installer/updater layout, Mac bundle, release site: No.
  4. Agent CLI surface or terminal output: No.
  5. Outbound connection, credential flow, trust decision, or destructive action: **Yes** (destructive-action guard
     preventing stale Save or Delete from removing a recreated template) — opened `CONTRACT/templates.md`,
     `CONTRACT/templates-quick-launch.md`, `CONTRACT/destructive-consent.md`,
     `crates/gui/farhelm-gui/src/templates/{CONTRACT,INTERNALS}.md`, and
     `crates/gui/farhelm-gui/src/prompt/CONTRACT.md`.
  6. Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": No.
- **Short UI operations:** Template saves (`PUT`, `POST /api/template-rename`) and deletes (`DELETE`) remain serialized
  one at a time by `TemplatesDialog::writing(cx)` (`R-MFVYP`). Detachment is synchronous in-memory reconciliation on
  store updates with no new overlap or async flow.

### Execution-time spec review

Run the whole-stack spec-compliance review once before delivery per `plans/.agents/executing.md`, "Executing one plan",
step 11 (sharded as `scripts/spec-for` directs), and follow `.agents/spec-compliance-review.md`, "Repeating a review",
for any follow-up fixes. Any rule change not listed under `### Must change` above that qualifies under
`.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block (step 10). Verified local text and
spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
