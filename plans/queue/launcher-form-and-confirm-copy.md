# Clarify launcher form controls, refusal diagnostics, and YOLO confirmation wording

This goal file instructs an unattended executing session running in a checkout of `scode/farhelm`. It resolves eight
verified user-experience findings in the session launcher and plain radio controls from the `user-experience-tweaks`
effort (`efforts/user-experience-tweaks.md`) as a three-PR linear stack of draft PRs:

1. `efforts/user-experience-tweaks/model-change-moves-restart-controls.md`
2. `efforts/user-experience-tweaks/custom-model-id-not-editable.md`
3. `efforts/user-experience-tweaks/saved-choice-refusal-names-neither.md`
4. `efforts/user-experience-tweaks/custom-command-yolo-lock-unexplained.md`
5. `efforts/user-experience-tweaks/restart-with-id-request-lacks-guidance.md`
6. `efforts/user-experience-tweaks/templates-dead-while-saving-template.md`
7. `efforts/user-experience-tweaks/neutral-launch-cancellation.md`
8. `efforts/user-experience-tweaks/yolo-answers-say-start-for-restart.md`

**Executor effort estimate:** `Medium` — eight focused launcher and radio-control fixes split across three bite-sized
PRs with targeted unit and GPUI view tests, one end-to-end smoke script constant update, one manifest pin, and two
routine module-internals spec updates, with no protocol, schema, or backend changes.

Every project file path in this goal file is relative to the root of the checkout the executing session runs in.

## Dependencies

This plan runs **after `launcher-recents-and-waits.md`, `launcher-validation-errors.md`, `template-dialog-polish.md`,
`shared-control-feedback.md`, and `launcher-search-and-lists-polish.md`** have landed on `main`
(`(after launcher-recents-and-waits.md, launcher-validation-errors.md, template-dialog-polish.md, shared-control-feedback.md, launcher-search-and-lists-polish.md)`),
because those plans edit overlapping functions in `launcher/view.rs`, `launcher/view/model_field.rs`,
`launcher/request.rs`, `launcher/view/search.rs`, `launcher/view/search/start.rs`, and `components/radio_group.rs`.

## Checkout verification

Your first action is to verify that the nearest Git worktree or jj workspace containing your working directory (a `.git`
file counts as well as a `.git` or `.jj` directory; never fall back to an enclosing checkout) is a checkout of
`scode/farhelm`. A checkout matches when any of its remotes points at `scode/farhelm`, compared by host, owner, and
repository name (SSH and HTTPS URLs both match, with or without `.git`).

If the nearest checkout does not match `scode/farhelm`, stop immediately before the resume protocol, write nothing
(including the working log), and report the mismatch.

## Resume protocol and run files

Right after checkout verification, resolve the plan's working log record by running
`cargo xtask records path plan/launcher-form-and-confirm-copy` from the checkout root (`plans/.agents/outside-files.md`,
"Files outside the repository"). Its `log.md` is the working log for this run, and its `notes/` directory holds anything
a later holder needs. Never create a working log beside the checkout.

Invoke the `agent-resumeable` skill with that resolved `log.md` path:

- If `log.md` already exists, read it in full and cross-check it against reality (VCS state, open
  `plan/launcher-form-and-confirm-copy/*` PRs on GitHub, and any `## Decisions` section appended to this goal file, per
  `plans/.agents/executing.md`, "Executing one plan", step 7) rather than starting over.
- If `log.md` does not exist, treat this as a fresh start.

The resource watchdog's status file is not part of the record: place it at
`farhelm-plan-launcher-form-and-confirm-copy-watchdog.json` in the parent directory of the executing checkout (derived
per `scode-build-goal`, "Placing the files"), never inside the `plan/launcher-form-and-confirm-copy` record directory.

## Execution mode

Run this goal in explicit **no-workhorse** mode:

- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. Because no-workhorse was
  explicitly chosen, if `scode-galaxy-brain` is already active when the run starts, this goal file is the user's express
  instruction to stop it before continuing.
- Same-model, same-effort sub-agents are allowed at your judgment when they are likely to finish the work sooner without
  costing quality (running concurrent writers in separate worktrees or jj workspaces and merging the results back if
  they could otherwise conflict). You still own the `jjstack` stack and every PR. Launch sub-agents natively when
  available, or through `$scode-harness-shellout` when a demanded model is unavailable natively.
- The per-PR review gate keeps its demanded model and effort (`gpt-6.3-astra` at `medium` reasoning effort, no skill),
  and scope reassessment runs at your own model and effort.
- The required planning-system sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt from
  any delegation restriction and are never routed through galaxy-brain: the resume check, the cold reads of Blocked
  questions and delivery reports, the step 11 whole-stack spec-compliance review (`.agents/spec-compliance-review.md`),
  and the step 11 holistic user-facing text review (`.agents/user-facing-text-review.md`, hard-coded to `gemini-4-neon`
  at `high` effort via Antigravity).

## Resource watchdog

Right after the resume protocol and before any delegation or heavy workload, start the `scode-build-goal` resource
watchdog so memory and disk stay monitored for the rest of the run:

- **Script and status file.** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Put the status file at `farhelm-plan-launcher-form-and-confirm-copy-watchdog.json` in the parent
  directory of the executing checkout, never inside the `plan/launcher-form-and-confirm-copy` record directory.
- **Watched paths and thresholds.** Pass `--path` for the executing checkout root, the user's home directory, the system
  temp directory, the directory holding the status file, your session scratch directory, and any worktree or build
  directory created on another filesystem (restart the sampler with it added; a removed path is measured at its nearest
  existing parent). Sample every 60 seconds using the script's default alert thresholds (filesystem under 5 GiB free, or
  under a quarter of its size below 20 GiB, or under 10% free while under 20 GiB; memory, including any cgroup limit,
  under 10% available while under 4 GiB).
- **Verification.** In each session, before starting the real monitors, prove the delivery mechanism on throwaway status
  files in your scratch directory using `--interval 5`: a sampler with `--synthetic-alert` delivers `ALERT`; killing a
  sampler via the `pid` in its status file reports an exit; a sampler with `--stall-after 2`, watched by its own
  observer armed first, delivers `STALE` within two sample intervals of the missed sample. Stop all throwaway runs
  afterwards.
- **Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool first, then
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the 30-minute maximum timeout. Keep
  both in step whenever either is re-armed or restarted (stop the other, arm observer first then sampler, and run
  `watchdog check --status <file>`). An expiry notice is routine; a monitor exit is a monitoring failure.
- **Codex.** Arm `watchdog observe --status <file> --exit-on-event` first and `watchdog sample ...` second as two
  separate runs via `skillette-codex-wake-on-exit` (load `skillette` and follow that entry), then run
  `watchdog check --status <file>`. On exit 10, acknowledge and arm a fresh observer; on `STALE`, also stop the hung
  sampler via `wake-on-exit stop`, act on any alert in its `stdout.log`, arm a fresh sampler, and run `check`. Stop
  owned runs only through their handles.
- **Acting on alerts and failures.** On `ALERT`, `WORSE`, or a failing `check` for resource shortage: pause new
  launches, reclaim run-owned worktrees or build caches, wait for or stop the offending workload, and resume only once
  `check` passes (if nothing you own can free enough, log a blocker and keep launches paused). On `STALE`, `ERROR`, a
  monitor exit, or `check` failing on heartbeat age or unreadable sources: pause launches until monitoring is restored
  and `check` passes (stopping any hung sampler via its handle or the `pid` in the status file so two never write the
  same status file); if a restarted sampler dies again before writing a sample or stays unreadable, log a blocker and
  hold launches until the next natural boundary. Run `watchdog check --status <file>` before every new workload launch
  and at natural boundaries.
- **Fallback and lifecycle.** If the harness lacks both delivery mechanisms or verification fails, record that in
  `log.md`, run the sampler as a plain background process, and rely on `check` before launches and at boundaries (never
  poll on a timer or lengthen the interval; missing `deno` is a dead monitor pausing launches). Log monitor handles,
  paths, and delivery mechanism in `log.md`, and carry watchdog state in handoffs. On resume, if the status file's
  heartbeat is still fresh, stop the earlier session's monitors (via logged handles or the status file's `pid`) before
  starting yours, ignore callbacks from runs you did not arm, and run `check` before the first launch. Stop owned
  monitors when the plan closes.

## Goal and acceptance criteria

Make the session launcher's form controls, refusal diagnostics, cancellation notices, and YOLO confirmations clear and
predictable: keep Restart with… controls still under a click when a typed model settles, let users edit or copy an
applied custom model ID in place, identify and mark the exact unsupported saved model, effort, or permission choice,
explain why a custom command agent locks YOLO on, give actionable Restart with… conversation guidance with a Replace
fallback, show why template rows are unavailable while Save as template is open, use neutral setup-changed wording for
canceled launches, and match YOLO confirmation answer labels and help to Start, Restart, or Replace.

### Acceptance criteria

1. **Hold Model-settle layout lines steady across an outside press (`model-change-moves-restart-controls.md` — PR 1):**
   - Extend `ModelField::shown_at_press` in `crates/gui/farhelm-gui/src/launcher/view/model_field.rs` from holding only
     `Option<Unapplied>` to a compact snapshot holding every line that settling a typed model at mouse-down can add or
     remove under Model, Effort, and Permissions until `model_press_released` or `forget_press`:
     - the typed-model error (`Option<Unapplied>`),
     - whether the Model `● Changed` marker was showing (`bool`; `launcher/view/changed.rs` rebuilds its text from the
       immutable stored baseline),
     - whether the Effort `● Changed` marker was showing (`bool`; settling a model runs `clear_incompatible_effort`,
       `R-TZYXB`),
     - the choice notice (`Option<String>`, `launcher-choice-notice`, which `clear_incompatible_effort` can add), and
     - criterion 3's saved-choice incompatibility diagnostic (`Option<CatalogIncompatibility>`, which settling a model
       can add or clear).
   - Keep applying the typed model on press outside the field (`model_pressed_outside`) as usual so a click on Restart,
     Effort, or Permissions acts on the settled model (`R-BFTM7`, `R-RXD4A`).
   - Add `"R-RXD4A"` to `implements_rules` in `crates/gui/farhelm-gui/src/launcher/model/CONTRACT.md` per
     `## Spec compliance`, and update the `shown_at_press` doc comment in `model_field.rs`.
   - Cover all four transitions in `restart_with_tests.rs` (or `typed_model_tests.rs`):
     - typing a different model in Restart with… (where Model `● Changed` would appear),
     - typing back the original stored model (where Model `● Changed` would disappear),
     - typing a model that does not offer the current effort (where `clear_incompatible_effort` would add Effort
       `● Changed` and `launcher-choice-notice`), and
     - typing a model that clears a saved-choice incompatibility line, each while pressing and clicking Effort,
       Permissions, or Restart — verifying the clicked control does not shift between press and release and the click
       lands.

2. **Keep an applied custom model ID editable on focus (`custom-model-id-not-editable.md` — PR 1):**
   - When `model_focused` opens the Model list (whether by focus, Up/Down, or a click reopening a closed list in an
     already-focused field) and `!self.model_field.typed`:
     - Keep `draft.agent.model` (`Some(id)`) in `model_input` and select all (`select_all`) when `id` contains no
       escaped invisible characters (`draft.agent.model.as_deref() == Some(model_display(&self.draft).as_str())`,
       `R-3K9DF`) **and** the loaded catalog does not offer `id` for `draft.agent.harness`: with `self.catalog` loaded,
       compare via `harness.catalog_model_id(id)` so bare OpenCode names match their catalog rows (`R-TZYXB`); while
       `self.catalog` is `None` (unread), keep any non-escaped `Some(id)` (consistent with `restore_recent`, where saved
       models count as custom until the catalog arrives, and harmless because typing still replaces the selection).
     - Leave `self.model_field.typed = false` until the user edits.
     - Do **not** add a special caret-preserving branch in `capture_any_mouse_down`: a click that reopens a closed list
       still calls `model_focused` and selects the kept custom ID so typing immediately replaces it (`R-CE2QH`), while
       Left, Right, or a click inside the open field places the caret to edit or copy the ID in place.
   - Add one shared query helper on `Launcher` (e.g. `model_query(&self, cx: &App) -> SharedString`) returning
     `self.model_input.text(cx)` when `self.model_field.typed`, else `""`, and use it in `model_rows`,
     `model_highlight`, `model_row`'s `"Loading models…"` hint, `resolve_typed_model`, `model_waits_for_catalog`, and
     `typed_model_refusal`:
     - opening the dropdown on a kept custom ID lists the agent's catalog rows unfiltered;
     - a kept family-word custom ID (such as `sonnet` or `sol`) never triggers `Loading` / `ListUnread` or the
       `"Loading models…"` hint while the catalog is unread or failed (`R-HX6HR`);
     - the existing stale-highlight check (`self.model_field.highlighted.is_some() && explicit.is_none()`) in
       `resolve_typed_model` stays ahead of `model_enter_target` so Enter on a vanished highlighted row still shows
       `"That option is no longer available. Pick another from the list."` (`R-0S9JG`, `R-WHFSN`);
     - when `!self.model_field.typed && self.model_field.highlighted.is_none()`, `model_enter_target` already returns
       `ModelEnterTarget::Nothing` and closes the list keeping the chosen model with no extra early-return branch.
   - In `sync_model_field`, when `!self.model_field.typed` and the draft's model changed while the list is open (for
     example via a template shortcut), update the kept field text to match the new choice (keeping and selecting it if
     the new choice is a kept custom ID, or emptying the open field if the new choice is a catalog model,
     `"Agent default"`, or an ID with invisible characters (`R-3K9DF`), preserving
     `templates/dispatch_tests.rs::a_templates_model_shows_in_the_emptied_field`), while ensuring an arriving model
     catalog changes nothing in the field (`R-RBT5F`).
   - Keep `"Agent default"`, catalog models, and IDs with invisible characters (`R-3K9DF`,
     `a_spelled_out_id_never_becomes_part_of_a_typed_one`) behaving as before.
   - Update `crates/gui/farhelm-gui/src/launcher/model/INTERNALS.md` (`R-CE2QH` detail and `enforced_by`) per
     `## Spec compliance`, and update `model_field.rs` module docs ("empties it for typing").
   - Update `typed_model_tests.rs::typing_again_replaces_the_model_shown` only for the intermediate `model_text == ""`
     assertion in the custom-ID `"enter"` + `"click"` case (the final launch still sends `"second"`), and add tests
     covering: focusing and editing/copying a custom ID in place via Left/Right and via clicking the open field, Enter
     on a vanished highlighted row while holding a kept custom ID, Enter on a kept family-word ID with the catalog
     unread and with its read failed, a template shortcut replacing a kept custom ID while the list is open, and an
     arriving catalog leaving an open kept custom ID and caret/selection untouched.

3. **Name and mark the exact unsupported saved model, effort, or permission (`saved-choice-refusal-names-neither.md` —
   PR 1):**
   - Replace the `bool`-returning `selection_fits_catalog` / `selection_is_compatible` in
     `crates/gui/farhelm-gui/src/launcher/request.rs` with a compact typed diagnostic enum `CatalogIncompatibility`,
     exposed on `LaunchDraft` (e.g.
     `catalog_incompatibility(&self, catalog: Catalog<'_>) -> Option<CatalogIncompatibility>`):
     - `ModelOwnedElsewhere { catalog_id: String, owners: Vec<LaunchHarness> }` — saved current catalog model offered
       only by other agents (`catalog_id` is the matching catalog entry's canonical ID, i.e., release data rather than
       raw saved input, so `R-N9C6S` and `R-07RYQ` still hold, and `owners` are the matching latest entries' harnesses,
       matching `launcher/model.rs` so borrowed variants do not count as separate owners, `R-0WA5C`);
     - `UnsupportedModelForAgent` — saved model or effort on an agent with `!harness.offers_model()`;
     - `EffortNotOffered` — saved effort not offered by the agent/model (reads `harness`, `effort`, and
       `model.is_some()` from the draft);
     - `PermissionNotOffered` — saved permission not offered by the agent (reads `harness` and `permissions` from the
       draft);
     - `Other` — defensive fallback for `check_permission_flags` mismatch (naming the Permissions control).
   - Keep `agent_refusal` running `validate_builtin_model_id` (from `launcher-validation-errors.md`) before
     `catalog_incompatibility`, and map each variant to accurate, plain-spoken, actionable copy (using **"doesn't
     offer"**, never "no longer offers", since the agent may never have offered it, and naming only controls or actions
     the user can reach in the current launcher mode, `R-0GZCQ`, `R-0WA5C`):
     - `ModelOwnedElsewhere { catalog_id, owners }`: reuse `owned_elsewhere_message(&catalog_id, harness, &owners)`
       (`crates/gui/farhelm-gui/src/launcher/model.rs`, satisfying `R-0WA5C`).
     - `EffortNotOffered`:
       - When `harness.offers_effort()`:
         `"<Agent> doesn't offer <Effort> effort for this model. Choose another effort before launching."` (omitting
         `"for this model"` when no model is set).
       - When `!harness.offers_effort()` (e.g. OpenCode, where the Effort control is hidden):
         `"<Agent> doesn't offer <Effort> effort."` plus a reachable remedy —
         `"Choose another agent or press Reset choices before launching."` in New, Clone, and Replace with… (verified:
         `reset_choices` clears `self.agent` there), or `"Use Replace with… to start a fresh session instead."` in
         Restart with… (where agent is held and `reset_choices` restores the stored launch).
     - `UnsupportedModelForAgent` (`!harness.offers_model()`, where Model is hidden):
       `"<Agent> doesn't take a model or effort."` plus the same mode-appropriate reachable remedy above.
     - `PermissionNotOffered`:
       - When `!harness.is_shell()`:
         `"<Agent> doesn't offer <Permission> permissions. Choose another permission mode before launching."`
       - When `harness.is_shell()` (where Permissions is hidden): `"<Agent> doesn't take a permission mode."` plus the
         same mode-appropriate reachable remedy above.
     - `Other`: `"The saved permission settings aren't valid for <Agent>. Choose a permission mode before launching."`
   - Never interpolate untrusted raw model IDs into a plain `String` (`R-N9C6S`, `R-07RYQ`).
   - Mark the offending control in the launcher view with a warning `choices::status_line` (`Role::Status`, `R-R6TZG`)
     **only when that control is actually drawn**, respecting `ModelField::shown_at_press` during outside model presses:
     - under Model in `launcher/view/model_field.rs::model_row` (which only renders when `harness.offers_model()`) when
       `ModelOwnedElsewhere` is active and no typed-model error is already shown;
     - `launcher-effort-error` under Effort in `launcher/view/choices.rs::model_choices` only when
       `harness.offers_effort()` and `EffortNotOffered` is active;
     - `launcher-permissions-error` under Permissions in `launcher/view/choices.rs::model_choices` only when
       `!harness.is_shell()` and `PermissionNotOffered` or `Other` is active;
     - draw **no** field marker for `UnsupportedModelForAgent` or for an `EffortNotOffered` / `PermissionNotOffered` on
       an agent whose control is hidden.
   - Update `view_tests.rs::a_carried_effort_the_model_does_not_offer_stays_offered` and add tests covering
     `ModelOwnedElsewhere` (verifying `R-0WA5C` wording), `EffortNotOffered` (both with a drawn Effort control and on
     OpenCode in Clone and Restart with… where Effort is hidden), `UnsupportedModelForAgent`, and `PermissionNotOffered`
     (`R-KRCHY`, `R-0WA5C`, `R-0GZCQ`).

4. **Explain why a custom command agent locks YOLO on, and dim disabled plain-radio text
   (`custom-command-yolo-lock-unexplained.md` — PR 2):**
   - Note: `crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs::yolo_reason` already handles custom agent
     declarations on the Command tab (`"Farhelm treats custom agent launches as YOLO."` /
     `"Farhelm treats launches of <name> as YOLO."`), so leave `yolo_reason` unchanged.
   - On the Command tab (`crates/gui/farhelm-gui/src/launcher/view.rs`), when
     `self.draft.command.agent.is_some_and(LaunchHarness::uses_custom_catalog)` forces YOLO, use one shared explanation
     sentence (e.g. `"Custom agents always count as YOLO, so this answer is fixed."` or
     `"Custom agents always count as YOLO."`, matching the Agent tab's wording in `choices.rs`) for:
     - the `"Runs in YOLO mode"` group hover help while locked (replacing
       `"Whether this command skips safety checks. Farhelm trusts your answer."`, which is false while locked),
     - the disabled `"No"` radio's hover help while locked, and
     - a labelled inline explanation line directly under the `"Runs in YOLO mode"` row (with accessible name and role).
   - Choosing a non-custom agent type or `None` restores the ordinary help, hides the inline lock note, and re-enables
     `"No"` with the user's saved answer intact (`R-XR5J9`, `R-TFMRJ`).
   - In `crates/gui/farhelm-gui/src/components/radio_group.rs::OptionState::radio`, dim the label text of a disabled
     plain radio using `palette.fg_2` when `!self.enabled` (instead of `palette.fg_1`, `R-ZXHK1`), update the stale
     comment in `OptionState::circle`, and inspect/refresh any affected `radio-group` golden in
     `crates/gui/farhelm-gui/tests/goldens.txt`.

5. **Give agent-specific naming and a shared Replace fallback in Restart with…'s required conversation help
   (`restart-with-id-request-lacks-guidance.md` — PR 2):**
   - In `crates/gui/farhelm-gui/src/launcher/view/more_options.rs`:
     - Update `required_conversation_help(harness: LaunchHarness)` so its `StreamKind::Grid` branch names only what this
       agent takes via `harness.conversation_field_name()` (`"conversation ID"`, `"session ID"`, or `"session file"` —
       never `"ID or session file"`), and update its doc comment. Keep the `StreamKind::DirectAgent` text (`R-AVXBQ`),
       the inline Codex (Farhelm) `requires_goal_inspection()` text (`R-0B625`, `R-93YG7`), and `tracking_skip_help`
       (including its field hover help, `R-1DHJ0`) intact.
     - Push **one shared `help_line`** immediately after that `if / else if / else if` block whenever
       `required && !waiting_for_registration`, covering terminal, direct-agent, Codex (Farhelm), and
       `tracking_skip_help` in one place: tell the user that if they don't have one, they can close Restart with… and
       choose **Replace** or **Replace with…** to start a new conversation in the same folder (deleting the current
       session, `R-FHFW5`).
     - Do **not** invent per-vendor CLI/TUI instructions for where each vendor displays its ID
       (`.agents/real-agent-tui.md`).
   - Keep the test name `restart_with_tests.rs::required_conversation_help_follows_the_current_launch` when updating it
     (cited by `R-1DHJ0`), and add tests in `restart_with_tests.rs` verifying that Pi/OMP mention `"session file"`,
     Goose/OpenCode mention `"session ID"`, Claude/Codex mention `"conversation ID"`, none says `"ID or session file"`,
     and the shared Replace fallback appears across terminal, direct-agent, Codex (Farhelm), and `tracking_skip_help`
     cases.

6. **Mark template rows disabled with a reason while Save as template is open, and clear the refusal on close
   (`templates-dead-while-saving-template.md` — PR 2):**
   - In `crates/gui/farhelm-gui/src/launcher/view/search.rs::row_disabled`, return a shared constant refusal (e.g.
     `TEMPLATE_SAVE_PANEL_OPEN = "Finish or cancel saving the template before applying one."`) for `Row::Template(_)`
     whenever `self.save_panel.is_some()` (checked before held-host refusals).
   - Remove the silent early returns and stale-refusal bypasses for templates while `self.save_panel.is_some()` in
     `launcher/view/search/start.rs::take_start_choice` and `launcher/view/search.rs` (`take_search_row`,
     `search_enter`, `take_drawn_search_row`), so a withdrawn template keeps its own stale-choice message (`R-WHFSN`,
     `R-KSDXN`).
   - In `crates/gui/farhelm-gui/src/launcher/view/save.rs::close_save_panel`, clear `self.search_box.refusal` if it is
     showing `TEMPLATE_SAVE_PANEL_OPEN` (mirroring `save_wait_over`), so closing or canceling Save as template never
     leaves the save-panel refusal stuck on screen.
   - Verify that while Save as template is open:
     - template rows in both the side column and `tl:` search render dimmed/disabled (`OptionRow::disabled(true)`) with
       the reason in hover help and accessible description (`R-R6TZG`, `R-0GZCQ`);
     - clicking a template row leaves the draft, Save panel, and focus in `save-template-name` untouched (with
       `shared-control-feedback.md` keeping hover help visible on click);
     - pressing Enter on a highlighted template row in the side column or `tl:` search shows the reason below the
       command field (`self.search_box.refusal`, closing search results if open) without changing the draft or closing
       the Save panel;
     - canceling Save as template clears that refusal;
     - template keyboard shortcuts (`Launcher::apply_batch`) remain silently consumed without changing the draft
       (`R-Y78T9`, `R-B589R`).
   - Update `crates/gui/farhelm-gui/src/templates/INTERNALS.md` (`R-B589R` detail and `enforced_by`) per
     `## Spec compliance`, update `search_view_tests.rs::a_template_click_leaves_the_save_panel_and_draft_untouched`,
     and add tests covering Enter on side-column and `tl:` template rows while Save as template is open and clearing
     that refusal when the Save panel closes.

7. **Use neutral setup-changed wording when a pending launch is canceled (`neutral-launch-cancellation.md` — PR 3):**
   - In `crates/gui/farhelm-gui/src/launcher/view.rs`, update:
     - `LAUNCH_CANCELED` to `"Launch canceled because the setup changed. Launch again when you're ready."`
     - `TEMPLATE_AND_LAUNCH_DROPPED` to
       `"Template not applied and launch canceled because the setup changed. Launch again when you're ready."`
   - Do not add change-origin tracking. Existing tests in `view_tests.rs`, `checkout_tests.rs`, and
     `escalation_tests.rs` already assert against these constants; no duplicate literal-string tests are needed. Reword
     the two test doc comments that say both lines would repeat `"because you changed the setup"`
     (`launcher/checkout_tests.rs`, `templates/dispatch_tests.rs`) to say two lines would give the same reason twice.

8. **Match YOLO confirmation answer labels and help to Start, Restart, or Replace
   (`yolo-answers-say-start-for-restart.md` — PR 3):**
   - Add a three-variant `YoloVerb` enum (`Start`, `Restart`, `Replace`) carried on `YoloAsk` in
     `crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs`:
     - Set from `self.draft.mode` when the launcher builds `YoloAsk` (`Mode::New | Mode::Clone { .. }` ->
       `YoloVerb::Start`, `Mode::RestartWith(_)` -> `YoloVerb::Restart`, `Mode::ReplaceWith { .. }` ->
       `YoloVerb::Replace`);
     - Set to `YoloVerb::Replace` in `YoloAsk::for_stored_launch` for plain Replace (`launcher/entry.rs`).
     - Do **not** add a `StopAndRestart` variant: `Launcher::verb` transitions live when the source starts or stops
       working while the question is open (`R-V600X`), and `YoloVerb::Restart` stays accurate in both states because the
       live pinned warning (`R-6DWQA`) already states `"The agent is working. This action stops it before restarting."`
   - Keep the question title (`"Confirm YOLO launch"`), Cancel's help (`"Cancel: go back without starting anything"`),
     `"… Nothing has been started."`, and `stop_asking_failed` (`"Nothing was started"`) unchanged so every line stays
     true, `stop_asking_failed` stays consistent, and `scripts/docs-shots/release-notes.py` /
     `scripts/test-docs-shots.py` (which regular plans must not edit) continue waiting on `"Confirm YOLO launch"`.
   - Drive the three approving answers' **labels and hover help** (guarded in `ask_pending_yolo` and
     `GuardedAction::replace`, permanent preserving the existing host-settings undo explanation, and one-time YOLO) from
     `YoloVerb`:
     - **`Start` (New / Clone):** keep existing wording unchanged:
       - Guarded: `"Start guarded session instead"` /
         `"Start this session in guarded mode instead, where the agent's own safety checks stay on"`
       - Permanent: `"Start, and don't ask again on this host"` /
         `"Start this session and skip future YOLO confirmations on this host. To require confirmation again, turn off “Start YOLO sessions without asking” under Permissions in this host's settings."`
       - One-time: `"Start YOLO session anyway"` /
         `"Start the session in YOLO mode, where the agent acts without asking"`
     - **`Restart` (Restart with…, idle or working source):**
       - Guarded: `"Restart guarded instead"` /
         `"Restart this session in guarded mode instead, where the agent's own safety checks stay on"`
       - Permanent: `"Restart, and don't ask again on this host"` /
         `"Restart this session and skip future YOLO confirmations on this host. To require confirmation again, turn off “Start YOLO sessions without asking” under Permissions in this host's settings."`
       - One-time: `"Restart YOLO session anyway"` /
         `"Restart the session in YOLO mode, where the agent acts without asking"`
     - **`Replace` (Replace with… and plain Replace):**
       - Guarded: `"Replace as guarded instead"` / `"Replace this session with a fresh one in guarded mode"` (shared
         with `GuardedAction::replace`, `R-W7PNN`, `R-QK6P5`)
       - Permanent: `"Replace, and don't ask again on this host"` /
         `"Replace this session and skip future YOLO confirmations on this host. To require confirmation again, turn off “Start YOLO sessions without asking” under Permissions in this host's settings."`
       - One-time: `"Replace as YOLO anyway"` /
         `"Replace this session with a fresh one in YOLO mode, where the agent acts without asking"`
   - Preserve every answer's tier, reading/Tab order (Cancel, guarded, permanent, one-time), initial focus on Cancel,
     and host-settings undo help (`R-V6G9Y`, `R-F8ZQN`, `R-W7PNN`, `R-W3WBW`, `R-1QBY8`), and update `yolo_question.rs`
     module docs (which currently list the fixed `"Start..."` answers).
   - Update `YOLO_ONE_OFF` in `scripts/gui-e2e-smoke.py` (used only by step 54's plain Replace) from
     `"Start YOLO session anyway"` to `"Replace as YOLO anyway"`.
   - Update existing button-label assertions in `replace_with_tests.rs`, `restart_with_tests.rs`,
     `session_list/lifecycle_tests.rs`, `yolo_tests.rs`, and `wake_tests.rs` as needed, and add tests covering all three
     `YoloVerb` variants (labels and hover help, including Restart with… for both idle and working sources). Also update
     the comments and test doc comments that quote the old `"Start…"` labels for Restart with… and Replace
     (`launcher/request.rs::guarded_still_changes`, `launcher/restart_with_tests.rs`, `session_list/lifecycle_tests.rs`,
     `session_pane/header_tests.rs`).

9. **Bookkeeping and fences:**
   - Delete each resolved finding file under `efforts/user-experience-tweaks/` and remove its bullet (updating the
     **Launcher** count) in `efforts/user-experience-tweaks/INDEX.md` in the PR that resolves it:
     - PR 1: `model-change-moves-restart-controls.md`, `custom-model-id-not-editable.md`,
       `saved-choice-refusal-names-neither.md`.
     - PR 2: `custom-command-yolo-lock-unexplained.md`, `restart-with-id-request-lacks-guidance.md`,
       `templates-dead-while-saving-template.md`.
     - PR 3: `neutral-launch-cancellation.md`, `yolo-answers-say-start-for-restart.md`, plus **remove this plan's
       `TODO.md` entry**.
   - Leave `efforts/user-experience-tweaks.md` untouched (ordinary code plan: do not edit `Status:`, direction,
     decisions, `## Review of ...`, or add new TODOs; reassess the effort in the delivery report, explaining what you
     learned and recommending how much to take on next or stopping).
   - Do not edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`,
     "Regular changes do not edit docs pages"), and never edit anything under `plans/`.

## Decisions already made

Do not silently reverse any of these settled decisions (any later `## Decisions` entry appended to this file wins over
contradicting text below):

- **Focused scope:** Implement only the eight kept findings above. Two originally grouped findings
  (`launcher-mixes-harness-and-agent`, `yolo-stop-asking-hides-the-undo`) are already fixed on `main` (commit
  `6468665d2` / `#7006`), and one (`conversation-id-folder-requirement-unsaid`) was excluded because verifying
  folder-scoping across all built-in vendor TUIs requires a separate real-agent investigation.
- **No fabricated vendor ID instructions:** For `restart-with-id-request-lacks-guidance`, name the exact selector
  (`LaunchHarness::conversation_field_name`) and offer one shared Replace / Replace with… fallback line without
  inventing unverified per-vendor CLI/TUI instructions (`.agents/real-agent-tui.md`).
- **No change-origin tracking:** For `neutral-launch-cancellation`, use neutral wording without adding origin-tracking
  machinery.
- **Three-verb YOLO answers without inline rewording:** Use `YoloVerb` (`Start`, `Restart`, `Replace`) for the three
  approving answers' labels and help (unifying Replace with… and plain Replace on `YoloVerb::Replace`, keeping New/Clone
  unchanged on `YoloVerb::Start`, and using `YoloVerb::Restart` in both idle and working Restart with… states so the
  answers never contradict the live main button or warning under `R-V600X`). Keep `"Confirm YOLO launch"`, Cancel's
  help, `"Nothing has been started."`, and `stop_asking_failed` unchanged so docs-shot scripts and error lines remain
  intact.
- **Execution mode and review gate:** Explicit **no-workhorse** mode; Option 4 per-PR review gate (single fresh-context
  agent with the general charter on `gpt-6.3-astra` at `medium` reasoning effort, no skill).

## Implementation outline and requirement sources

### Requirement sources

- **User request and settled decisions:** The eight kept findings under `efforts/user-experience-tweaks/`, the effort
  brief's scope rules (`efforts/user-experience-tweaks.md`), the settled decisions above, and any `## Decisions` entry
  appended to this file.
- **Binding repository constraints:**
  - `AGENTS.md` ("Code rules", "Conventional Commits", "Changelog fragments", "TODO.md and FLAKES.md", "Tests and
    validation"), `plans/AGENTS.md`, `plans/.agents/executing.md`, `.agents/spec-compliance-review.md` ("Short UI
    operations"), `.agents/test-authoring.md`, `.agents/test-evidence.md`, `.agents/validation.md`, and
    `website/AGENTS.md` ("Regular changes do not edit docs pages").
  - Governing spec rules listed in `## Spec compliance` below.
- **Planner-proposed implementation choices (with reuse rationale):**
  - **Hold all Model-settle layout lines in `ModelField::shown_at_press`:** `ModelField::shown_at_press` already freezes
    the model error line across outside presses and coordinates with `DialogFrame::footer_height` via `press_held()`.
    Extending it to a compact struct holding `error`, `model_changed: bool`, `effort_changed: bool`, `notice`, and
    `incompatibility` keeps all Model/Effort/Permissions lines steady without storing redundant marker strings or adding
    a second mouse-release watcher.
  - **Single `model_query` helper for untyped custom IDs:** One helper returning `""` while `!self.model_field.typed`
    serves `model_rows`, `model_highlight`, `model_row`'s loading hint, `resolve_typed_model`,
    `model_waits_for_catalog`, and `typed_model_refusal`, avoiding scattered special cases and letting
    `model_enter_target`'s existing `Nothing` branch handle untouched Enter without bypassing `R-0S9JG`'s
    stale-highlight check.
  - **Compact `CatalogIncompatibility` enum reusing `owned_elsewhere_message` and `choices::status_line`:** Replaces the
    `bool` return of `selection_fits_catalog` / `selection_is_compatible` without duplicating draft fields in enum
    payloads, satisfies `R-0WA5C` by calling `owned_elsewhere_message` with the catalog entry's canonical ID, and draws
    inline warning markers only under controls that are rendered.
  - **One shared Replace fallback `help_line` in `more_options.rs`:** Appending one line when
    `required && !waiting_for_registration` covers terminal, direct-agent, Codex (Farhelm), and `tracking_skip_help`
    without duplicating wording or touching `R-0B625` / `R-AVXBQ` / `R-1DHJ0` sentences.
  - **Reuse `Launcher::row_disabled` and `close_save_panel` for template rows while saving:** Every side-column and
    search template row already routes disabled rendering, hover help, accessible state, and Enter refusal through
    `row_disabled`; clearing the matching refusal in `close_save_panel` mirrors `save_wait_over`.
  - **Three-variant `YoloVerb` enum on `YoloAsk`:** Plain Replace (`GuardedAction::replace`) and launcher modes already
    converge on `yolo_question::question`. Keeping one 3×3 answer table in `yolo_question.rs` avoids scattering
    overrides and avoids adding an inline-reword mechanism to `prompt::Inline`.

### PR slicing (3 bite-sized draft PRs, linear stack)

1. **PR 1 (`plan/launcher-form-and-confirm-copy/01-model-field-and-saved-choice-diagnostics`):**
   `fix: keep custom models editable, hold changed markers on click, and name unsupported saved choices`
   - `crates/gui/farhelm-gui/src/launcher/view/model_field.rs` & `launcher/view/changed.rs`: hold typed-model error,
     Model and Effort `● Changed` booleans, choice notice, and saved-choice incompatibility in
     `ModelField::shown_at_press` across outside presses; keep non-escaped custom model IDs selected on `model_focused`
     (via `catalog_model_id` when loaded, or any non-escaped ID when unread); route query call sites through one
     `model_query` helper; update kept field text on external draft model changes while open without disturbing it on
     catalog arrival; render `ModelOwnedElsewhere` status line under Model when no typed-model error is shown; update
     `model_field.rs` module and `shown_at_press` docs.
   - `crates/gui/farhelm-gui/src/launcher/request.rs` & `launcher/view/choices.rs`: replace `selection_fits_catalog`'s
     `bool` with `CatalogIncompatibility`, return `owned_elsewhere_message` / accurate `"doesn't offer"` / reachable
     hidden-control remedies in `agent_refusal`, and render `launcher-effort-error` / `launcher-permissions-error` only
     when their controls are drawn.
   - `crates/gui/farhelm-gui/src/launcher/model/CONTRACT.md`: add `"R-RXD4A"` to `implements_rules` per
     `## Spec compliance`.
   - `crates/gui/farhelm-gui/src/launcher/model/INTERNALS.md`: update `R-CE2QH` detail and `enforced_by` per
     `## Spec compliance`.
   - Tests in `typed_model_tests.rs`, `restart_with_tests.rs`, `request_tests.rs`, `view_tests.rs`, and
     `templates/dispatch_tests.rs`.
   - Remove `model-change-moves-restart-controls.md`, `custom-model-id-not-editable.md`,
     `saved-choice-refusal-names-neither.md` and their `efforts/user-experience-tweaks/INDEX.md` lines (decrementing
     **Launcher** by 3); add a changelog fragment in `releasing/changelog.d/` (`kind: fixed`).

2. **PR 2 (`plan/launcher-form-and-confirm-copy/02-command-yolo-lock-and-restart-guidance`):**
   `fix: explain locked command YOLO, Restart with IDs, and disabled templates while saving`
   - `crates/gui/farhelm-gui/src/launcher/view.rs` & `components/radio_group.rs`: share one custom-agent YOLO lock
     explanation across Command tab group help, disabled No help, and an inline note beneath the row; dim disabled
     plain-radio text with `palette.fg_2` (updating the stale `OptionState::circle` comment and any affected
     `radio-group` golden in `crates/gui/farhelm-gui/tests/goldens.txt`).
   - `crates/gui/farhelm-gui/src/launcher/view/more_options.rs`: update `required_conversation_help`'s
     `StreamKind::Grid` branch to use `harness.conversation_field_name()` (updating its doc comment) and push one shared
     Replace / Replace with… fallback `help_line` when `required && !waiting_for_registration` across terminal,
     direct-agent, Codex (Farhelm), and `tracking_skip_help`.
   - `crates/gui/farhelm-gui/src/launcher/view/search.rs`, `launcher/view/search/start.rs`, & `launcher/view/save.rs`:
     disable template rows in `row_disabled` while `self.save_panel.is_some()`, remove the silent template early returns
     and stale-refusal bypasses, and clear `TEMPLATE_SAVE_PANEL_OPEN` from `self.search_box.refusal` in
     `close_save_panel`.
   - `crates/gui/farhelm-gui/src/templates/INTERNALS.md`: update `R-B589R` detail and `enforced_by` per
     `## Spec compliance`.
   - Tests in `view_tests.rs`, `restart_with_tests.rs`, `search_view_tests.rs`, and `components/tests/radio_group.rs`.
   - Remove `custom-command-yolo-lock-unexplained.md`, `restart-with-id-request-lacks-guidance.md`,
     `templates-dead-while-saving-template.md` and their `efforts/user-experience-tweaks/INDEX.md` lines (decrementing
     **Launcher** by 3); add a changelog fragment in `releasing/changelog.d/` (`kind: fixed`).

3. **PR 3 (`plan/launcher-form-and-confirm-copy/03-neutral-cancel-and-yolo-action-verbs`):**
   `fix: use neutral launch cancellation wording and match YOLO answer verbs to the action`
   - `crates/gui/farhelm-gui/src/launcher/view.rs`: update `LAUNCH_CANCELED` and `TEMPLATE_AND_LAUNCH_DROPPED` to
     neutral setup-changed wording.
   - `crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs`, `launcher/entry.rs`, & `launcher/request.rs`: add
     three-variant `YoloVerb` (`Start`, `Restart`, `Replace`) on `YoloAsk` and drive the three approving answers' labels
     and hover help from it (sharing `Replace`'s guarded wording with `GuardedAction::replace`, keeping
     `"Confirm YOLO launch"`, Cancel help, `"Nothing has been started."`, and `stop_asking_failed` unchanged, and
     updating `yolo_question.rs` module docs and `request.rs::guarded_still_changes` doc comment).
   - `scripts/gui-e2e-smoke.py`: update `YOLO_ONE_OFF` to `"Replace as YOLO anyway"`.
   - `crates/gui/farhelm-gui/tests/goldens.txt`: refresh the `session-list-guarded-replace` and
     `launcher-replace-yolo-question` lines for the new `Replace` answer labels.
   - Update and add tests in `yolo_tests.rs`, `restart_with_tests.rs`, `replace_with_tests.rs`,
     `session_list/lifecycle_tests.rs`, and `wake_tests.rs`, and update the stale test doc comments in
     `restart_with_tests.rs`, `session_list/lifecycle_tests.rs`, `session_pane/header_tests.rs`, `checkout_tests.rs`,
     and `templates/dispatch_tests.rs`.
   - Remove `neutral-launch-cancellation.md`, `yolo-answers-say-start-for-restart.md` and their
     `efforts/user-experience-tweaks/INDEX.md` lines (decrementing **Launcher** by 2), **remove this plan's `TODO.md`
     entry**, and add a changelog fragment in `releasing/changelog.d/` (`kind: fixed`).

### Validation approach

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, and `## Finishing work` plus the applicable
check entries in `.agents/validation.md`. Run targeted tests per PR via `python3 scripts/record-test-run.py` (using the
slot's boats or SSH test worker when configured per `plans/.agents/outside-files.md`, "The maintainer's settings"):

- PR 1: targeted `farhelm-gui` tests (`launcher::typed_model_tests`, `launcher::restart_with_tests`,
  `launcher::request_tests`, `launcher::view_tests`, `templates::dispatch_tests`), plus `cargo clippy` on `farhelm-gui`,
  `python -B scripts/check-test-sleeps.py`, `python3 -B scripts/spec-for check`,
  `python3 releasing/check-changelog.py format`, `dprint check` on edited Markdown, and a `scripts/check-gui-goldens.py`
  comparison (PR 1 changes launcher drawing code; no scene is expected to change, so treat a difference as a finding
  unless this plan explains it).
- PR 2: targeted `farhelm-gui` tests (`launcher::view_tests`, `launcher::restart_with_tests`,
  `launcher::search_view_tests`, `templates::dispatch_tests`, `components::tests::radio_group`), plus `cargo clippy` on
  `farhelm-gui`, `python -B scripts/check-test-sleeps.py`, `python3 -B scripts/spec-for check`,
  `python3 releasing/check-changelog.py format`, `dprint check`, and `scripts/check-gui-goldens.py` (updating and
  publishing via `scripts/gui-goldens.py publish` if the `radio-group` or launcher goldens change per `plans/AGENTS.md`,
  "Trivial fixes go in the work, not the report").
- PR 3: targeted `farhelm-gui` tests (`launcher::yolo_tests`, `launcher::restart_with_tests`,
  `launcher::replace_with_tests`, `launcher::view_tests`, `launcher::checkout_tests`, `launcher::wake_tests`,
  `session_list::lifecycle_tests`, `session_pane::header_tests`), `python3 -B scripts/test-gui-e2e-smoke.py`, and the
  recorded `python3 -B scripts/gui-e2e-smoke.py` run (per `.agents/validation.md` for edits to
  `scripts/gui-e2e-smoke.py`), plus `cargo clippy` on `farhelm-gui`, `python -B scripts/check-test-sleeps.py`,
  `python3 -B scripts/spec-for check`, `python3 -B scripts/todo-picker.py check`,
  `python3 releasing/check-changelog.py format`, `dprint check`, and `scripts/check-gui-goldens.py`, updating,
  inspecting, and publishing via `scripts/gui-goldens.py publish` the intentionally changed
  `session-list-guarded-replace` and `launcher-replace-yolo-question` scenes (plain Replace and Replace with… draw the
  new `Replace` answers; `launcher-yolo-question` and `launcher-custom-yolo-question` keep the `Start` wording and
  should not change).

## Scope reassessment

Before implementing a substantial departure from the outline above, run a fresh-context review at your own model and
effort with the full planning charter below. Supply the original request, settled decisions, this outline, the current
diff, and the proposed departure (what changed, why it is necessary, and which simpler alternative was ruled out). A new
parser, installation registry, recovery protocol, or compatibility layer can signal such a departure, and so can a new
mechanism that does the job of an existing one or a generalization the outline did not plan. A close
reuse-versus-duplication call that planning did not foresee is a routine fork when every option stays within the agreed
scope: decide it after the reassessment and log it as `DECISION`. Repeated corrective reviews of the same component also
require reassessing its necessity before another repair round. Give any same-model sub-agents bounded units within the
outline; unapproved new mechanisms are outside their task (if discovered mid-unit, leave that part unimplemented and
report the dependency at the sub-agent's report back).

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

## PR discipline

- Build one linear stack of draft PRs using the `jjstack` skill on top of `main@origin` (or on top of this plan's own
  open `plan/launcher-form-and-confirm-copy/*` PRs on resume, set up per `plans/.agents/executing.md`, "Executing one
  plan", step 6). Never stack on another plan's PRs and never rebase onto `main@origin` mid-stack.
- Name bookmarks `plan/launcher-form-and-confirm-copy/01-model-field-and-saved-choice-diagnostics`,
  `plan/launcher-form-and-confirm-copy/02-command-yolo-lock-and-restart-guidance`, and
  `plan/launcher-form-and-confirm-copy/03-neutral-cancel-and-yolo-action-verbs`.
- Keep every PR as a draft; never mark a PR ready and never merge.
- Within a run, restructure a PR that needs fixing rather than stacking a correction commit on top (including open PRs
  built by an earlier run).
- Never edit anything under `plans/`.
- Follow `AGENTS.md`, "Conventional Commits" for commit messages and PR titles, and `AGENTS.md`, "Changelog fragments"
  for `releasing/changelog.d/` fragments.

## Review gate

- **Per-PR code review (explicit demand — Option 4):** Before finishing each PR, run a single fresh-context reviewer
  with the general charter on **`gpt-6.3-astra` at `medium` reasoning effort** (no skill; launched natively if
  available, else through `$scode-harness-shellout`). Supply the checkout root (filled in at run time), the commit range
  or bookmark to review, the private findings file path in your scratch directory, the verbatim text of
  `.agents/test-authoring.md` whenever the PR changes tests or fixtures, and this complete charter:
  > Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against
  > the goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether
  > a simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most
  > severe first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS
  > state. Address every concrete finding before moving on to the next PR.
- **No per-PR spec-compliance review:** Do not run spec-compliance review on individual PRs
  (`plans/.agents/executing.md`, "Executing one plan", step 8).
- **Whole-stack step 11 reviews:** Once all three PRs pass their per-PR code review gate and the done criterion holds,
  run:
  1. One whole-stack spec-compliance review over `<stack-base>..<tip>` per `plans/.agents/executing.md`, "Executing one
     plan", step 11 and `.agents/spec-compliance-review.md`.
  2. One holistic user-facing text review over `<stack-base>..<tip>` per `.agents/user-facing-text-review.md`
     (hard-coded to **`gemini-4-neon` at `high` effort via Antigravity**), because this stack adds and modifies
     user-visible launcher copy. Fold accepted wording improvements back into their owning PRs and update affected
     tests.

## Decision logging and unattended fallback

- Log every consequential implementation choice in `log.md` with a scannable `DECISION` label and the alternatives
  considered.
- Follow `plans/AGENTS.md`, "Unattended means no questions" and `plans/.agents/executing.md`, "Executing one plan", step
  10 (Blocking): never ask the maintainer anything in conversation, not even an optional question or offer of more work.
  Settle routine implementation forks within agreed scope and log them as `DECISION`; block via `queue block` only when
  remaining work waits on a decision only the maintainer can make (including any unlisted rule change that meets
  `.agents/spec-compliance-review.md`, "Rules that need the maintainer"). Things worth knowing and possible follow-ups
  go in the delivery report.

## Done criterion

The goal is complete when all three draft PRs exist in a linear stack on GitHub, every PR has passed its `gpt-6.3-astra`
`medium` per-PR review gate, all eight finding files are deleted from `efforts/user-experience-tweaks/` and removed from
`efforts/user-experience-tweaks/INDEX.md`, this plan's `TODO.md` entry is removed in PR 3, all validation checks pass,
the step 11 whole-stack spec-compliance review and user-facing text review are resolved, and any `## Decisions` entry on
this plan is satisfied. Delivering the report is the executor's closing step (`plans/.agents/executing.md`, "Executing
one plan", step 11).

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Routing commands

```
python3 -B scripts/spec-for \
  crates/gui/farhelm-gui/src/launcher/view.rs \
  crates/gui/farhelm-gui/src/launcher/view/model_field.rs \
  crates/gui/farhelm-gui/src/launcher/view/changed.rs \
  crates/gui/farhelm-gui/src/launcher/view/more_options.rs \
  crates/gui/farhelm-gui/src/launcher/view/yolo_question.rs \
  crates/gui/farhelm-gui/src/launcher/view/search.rs \
  crates/gui/farhelm-gui/src/launcher/view/search/start.rs \
  crates/gui/farhelm-gui/src/launcher/view/save.rs \
  crates/gui/farhelm-gui/src/launcher/view/choices.rs \
  crates/gui/farhelm-gui/src/launcher/request.rs \
  crates/gui/farhelm-gui/src/launcher/entry.rs \
  crates/gui/farhelm-gui/src/components/radio_group.rs \
  crates/gui/farhelm-gui/src/launcher/model/CONTRACT.md \
  crates/gui/farhelm-gui/src/launcher/model/INTERNALS.md \
  crates/gui/farhelm-gui/src/templates/INTERNALS.md \
  scripts/gui-e2e-smoke.py

python3 -B scripts/spec-for --part launcher-composer
python3 -B scripts/spec-for --part launch-agent-options
python3 -B scripts/spec-for --part sessions-lifecycle
python3 -B scripts/spec-for --part templates-quick-launch
python3 -B scripts/spec-for --part harness-custom
python3 -B scripts/spec-for --part session-creation
python3 -B scripts/spec-for --part destructive-consent
```

### Must honor

- `CONTRACT/global.md` `R-0GZCQ`, `R-KJ5VF`: Every refused or unavailable action surfaces a concrete, actionable error
  (never directing the user to a hidden control); the same operation behaves consistently across surfaces (Replace with…
  and plain Replace share Replace YOLO answer wording).
- `INTERNALS.md` `R-48XTJ`, `R-F64VS`: Per-harness naming and capabilities stay in exhaustive `LaunchHarness` methods
  (`conversation_field_name`, `uses_custom_catalog`, `offers_model`, `offers_effort`, `offers_permission`,
  `catalog_model_id`); never branch on named harnesses in shared launcher code, and raise any conflict with a
  maintainer-confirmed decision.
- `CONTRACT/security.md` `R-07RYQ`, `crates/gui/farhelm-gui/src/components/CONTRACT.md` `R-3K9DF`, `R-BHA03`, `R-N9C6S`,
  `R-ZXHK1`, `R-1A6DV`, `R-NJES0`: Never turn an escaped invisible-character model ID into editable/saved text; never
  interpolate untrusted raw model IDs into plain app refusal strings; draw dimmed disabled radio text using theme tokens
  (`palette.fg_2`); keep `OptionRow` non-focusing and keep labels, hover help, and roles on every control.
- `CONTRACT/keyboard-focus.md` `R-R6TZG`, `R-RBT5F` and `CONTRACT/helm-connection.md` `R-G9KB0`: Expose inline
  warning/status lines and disabled template rows to assistive technology; an arriving model catalog never overwrites
  text the user is editing; input acts on the frame shown.
- `CONTRACT/launcher-composer.md` `R-BFTM7`, `R-QXVGM`, `R-WHFSN`,
  `crates/gui/farhelm-gui/src/launcher/model/INTERNALS.md` `R-0S9JG`, `R-95K17`, and
  `crates/gui/farhelm-gui/src/launcher/search/INTERNALS.md` `R-KSDXN`: Model text typed or edited settles on Enter,
  blur, click outside, or template pick, and unapplied text blocks launch; refusal/warning lines use warning ink while
  neutral notices use ordinary text; a highlighted model row wins over typed text, and a vanished highlighted model or
  withdrawn template/search row keeps its own stale-choice message.
- `crates/farhelm-proto/src/launch/CONTRACT.md` `R-DG88S`, `R-TZYXB`, `R-HX6HR`, `R-YMH1Y`, `R-MH24P`, `R-2NW45`,
  `R-05AM3`, `R-53JY9`: Keep one conversation-field name per agent; compare models in the agent's own catalog spelling
  and keep model-ownership and effort-clearing semantics; keep family-word catalog waits; keep effective YOLO and
  permission/reconciliation rules unchanged.
- `CONTRACT/launch-agent-options.md` `R-KRCHY`, `R-0WA5C`, `R-1QBY8`, `R-V6G9Y`, `R-W3WBW`, `R-F8ZQN`, `R-W7PNN`,
  `R-Y0FQK`, `R-NDFEJ`: Invalid harness/model/effort/permission combinations cannot launch; current catalog models
  offered only by other agents use `owned_elsewhere_message`; YOLO confirmations remain inline with no Close, keep
  Cancel -> guarded -> permanent -> one-time reading and Tab order, start focus on Cancel (with plain Replace's moved-on
  exception), keep `"Replace as guarded instead"` (`R-W7PNN`, `R-QK6P5`), and keep consent, changed-launch handling, and
  the host-settings undo explanation intact.
- `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` `R-CYFE7`, `R-6DWQA`, `R-45WFZ`: Prompt answers act on what was shown,
  source warnings stay live, and answers wait until drawn.
- `CONTRACT/sessions-lifecycle.md` `R-RXD4A`, `R-0B625`, `R-V600X`, `R-2PHC8`, `R-2RVX3`, `R-FHFW5`, `R-QK6P5`,
  `CONTRACT/harness-cursor.md` `R-HPYP7`, `CONTRACT/sessions-restart.md` `R-2S4A6`, `R-ZHVGQ`, `R-9H18Q`, `R-S249S`,
  `R-3VMY2`, `CONTRACT/harness-codex.md` `R-93YG7`, `CONTRACT/durability-and-upgrades.md` `R-EY4Z6`,
  `CONTRACT/session-view.md` `R-1DHJ0`, `CONTRACT/checkouts.md` `R-QHP63`, and
  `crates/gui/farhelm-gui/src/launcher/INTERNALS.md` `R-AVXBQ`: Restart with… marks edited fields, requires and explains
  the conversation field when no captured conversation is available (preserving Codex (Farhelm)'s
  host/folder/stop-other-session guidance, direct-agent continuation-error guidance, and tracking-skip reasons), keeps
  its live action/warning aligned with working status, points the Replace fallback only where Replace is offered and
  notes that Replace deletes the current session, keeps Replace with…'s button as delete confirmation, and still says
  when a pending launch is dropped.
- `CONTRACT/harness-custom.md` `R-XR5J9` and `CONTRACT/session-creation.md` `R-TFMRJ`, `R-QD59H`: Custom agent
  declarations on the Command tab always count as YOLO while preserving the user's underlying explicit answer when
  switching back to a non-custom agent type; conversation selector labels match each agent.
- `CONTRACT/templates-quick-launch.md` `R-Y78T9` and `crates/gui/farhelm-gui/src/templates/INTERNALS.md` `R-TZDNA`,
  `R-DRAAD`: Template shortcuts are still consumed without changing the draft while Save as template is open, Launch
  stays held while the panel is open, and a dropped template still says so.

### Must change

All edits below are routine module-manifest and module-internals updates that follow directly from settled behavior;
none meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer" (no security-critical rule change, no
fundamental cross-cutting principle change, and no genuine product ambiguity).

1. **`crates/gui/farhelm-gui/src/launcher/model/CONTRACT.md` — `implements_rules` manifest pin (PR 1, follows directly
   from settled behavior):**
   - **Current `implements_rules`:** `["R-G9KB0","R-P2EH0","R-QH32R","R-07RYQ","R-XCQ5R","R-NJ651","R-P8CTX","R-5BEXS"]`
   - **Proposed `implements_rules`:**
     `["R-G9KB0","R-P2EH0","R-QH32R","R-07RYQ","R-XCQ5R","R-NJ651","R-P8CTX","R-5BEXS","R-RXD4A"]`
   - Why: `launcher/view/model_field.rs` (owned by `launcher/model`) now controls whether Restart with…'s `● Changed`
     marker (`R-RXD4A`) is held across outside presses.

2. **`crates/gui/farhelm-gui/src/launcher/model/INTERNALS.md` — `R-CE2QH` (detail sentences, PR 1, follows directly from
   settled behavior):**
   - Keep the preceding three sentences of paragraph 1 (`Beyond R-98DHP ... instead of joining it.`) and the `Why:`
     paragraph unchanged; replace only the remaining sentences of paragraph 1.
   - **Current text:**
     > Opening the list by focus, a click, Up or Down empties the field, unless it holds text not yet applied (R-BFTM7).
     > A shown model id can still be edited in place by first moving the caret with the keyboard. An id that holds
     > invisible characters cannot, since its spelled-out form must never be saved (R-3K9DF). The words "Agent default"
     > never become part of a typed id.
   - **Proposed text:**
     > Opening the list by focus, a click, Up or Down empties the field, unless it holds text not yet applied (R-BFTM7)
     > or an applied custom model id without invisible characters. An applied custom model id stays in the field
     > selected when the list opens, so typing replaces it while Left, Right, or a click inside the open field places
     > the caret to edit or copy it, without filtering the open catalog rows until the user types. Before the model list
     > is read, a saved model id that may be custom is kept the same way. When something else changes the chosen model,
     > such as a template shortcut, the new choice replaces a kept id nobody has edited (emptying the open field if the
     > new choice is a catalog model, Agent default or an id with invisible characters); an arriving model list changes
     > nothing in the field (R-RBT5F). A shown catalog model id can still be edited in place by first moving the caret
     > with the keyboard. An id that holds invisible characters cannot, since its spelled-out form must never be saved
     > (R-3K9DF). The words "Agent default" never become part of a typed id.
   - Also cite the new custom-model-editing tests in `R-CE2QH`'s `enforced_by`.

3. **`crates/gui/farhelm-gui/src/templates/INTERNALS.md` — `R-B589R` (detail sentence, PR 2, follows directly from
   settled behavior):**
   - Keep paragraph 1 (`During either Restart setup save...`) and the remaining sentences of paragraph 2
     (`The panel does not open while a press still waits...`) unchanged; replace only the first sentence of paragraph 2.
   - **Current text:**
     > Beyond R-Y78T9: While Save as template's panel is open: a shortcut or template row pick changes nothing; the
     > sequence prefix arms nothing; and the launcher's text fields keep the prefix chord, as every other field does.
   - **Proposed text:**
     > Beyond R-Y78T9: While Save as template's panel is open: a shortcut or template row pick changes nothing; template
     > rows in the launcher's side column and `tl:` search render disabled with a reason and show that reason under the
     > command field if Enter reaches one; the sequence prefix arms nothing; and the launcher's text fields keep the
     > prefix chord, as every other field does. Closing the panel takes that reason away.
   - Also cite the new Save-panel template-row and panel-close tests in `R-B589R`'s `enforced_by` (using full
     `crates/gui/farhelm-gui/src/launcher/search_view_tests.rs::...` paths since those tests live outside `templates/`).

### Concern checklist

- **Root `INTERNALS.md` concern triggers:**
  - `R-3BX7G` (wire messages, framing, hello, streams, stored launches): **No** — GUI-only form, validation-wording, and
    confirmation-copy changes; no wire type, request field, or stored launch changes.
  - `R-6D400` (terminal/agent hosts, adoption/replay, stored snapshots/checkpoints): **No** — no host process or
    snapshot format changes.
  - `R-RDJKN` (fetches from `get.farhelm.io` / `farhelm.io`, feedback endpoint): **No** — no network fetch or feedback
    endpoint changes.
  - `R-ZM4W8` (persistence across restarts, schema, file format, defaults): **No** — no schema, state layout, or stored
    default changes.
  - `R-QMPWJ` (older sessions or resumed conversations handing unaccepted data): **Yes, checked** — opened
    `CONTRACT/launch-agent-options.md` (`R-KRCHY`, `R-0WA5C`) and `crates/farhelm-proto/src/launch/CONTRACT.md`
    (`R-MH24P`, `R-TZYXB`). Older stored launches in Clone, Replace with…, and Restart with… can hold a model, effort,
    or permission this build refuses. The set of refused choices is unchanged; only the refusal message and its inline
    marker change.
  - `R-C5698` (installer, updater, uninstall, release site): **No** — no packaging or release-site changes.
- **Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):**
  - Wire/protocol/persisted format or default change: **No** (same as `R-3BX7G` / `R-ZM4W8`).
  - Restart survival or running session after update: **No**.
  - Installer/updater/Mac bundle/release site: **No**.
  - CLI surface agents are taught or terminal output: **No**.
  - Outbound connection, credential flow, trust decision, or destructive action: **Yes, checked** — opened
    `CONTRACT/destructive-consent.md`, `CONTRACT/launch-agent-options.md` (`R-V6G9Y`, `R-F8ZQN`, `R-W7PNN`, `R-W3WBW`,
    `R-Y0FQK`), `CONTRACT/sessions-lifecycle.md` (`R-V600X`, `R-2PHC8`), `CONTRACT/sessions-restart.md` (`R-ZHVGQ`), and
    `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (`R-45WFZ`, `R-6DWQA`). The YOLO answers that also stop or replace a
    session are reworded (`Start`, `Restart`, `Replace`), while what each answer sends, the live warning, answer order,
    initial focus, and the consent it carries are unchanged.
  - Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": **No** — all harness-dependent checks use
    existing exhaustive `LaunchHarness` methods (`conversation_field_name`, `uses_custom_catalog`, `offers_model`,
    `offers_effort`, `offers_permission`, `catalog_model_id`, `agent_kind().stream_kind()`).
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):**
  - Complies. No new asynchronous operation, background task, or concurrent-overlap machinery is introduced. The press
    hold inside `ModelField::shown_at_press` spans only a single synchronous pointer press-to-release, and the YOLO
    host-setting write keeps its existing hold on the launcher.

### Execution-time spec review

Run the whole-stack spec-compliance review once before delivery (`plans/.agents/executing.md`, "Executing one plan",
step 11), covering `<stack-base>..<tip>`, and govern any follow-up repairs under `.agents/spec-compliance-review.md`,
"Repeating a review". Any unlisted rule change discovered during execution that qualifies under
`.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a block (`plans/.agents/executing.md`,
"Executing one plan", step 10). Verified local wording, comment, and spec corrections close without restarting ordinary
code review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
