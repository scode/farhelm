# Polish template editor keyboard, host list, field focus, and shortcut-key labels

**Executor effort:** `Medium` — eight self-contained desktop-GUI fixes across six core Rust modules (plus stale-comment
updates in two supporting focus/prompt modules) in a three-PR linear stack, with targeted layout, focus, and unit tests,
no wire or schema changes, and four routine spec updates (a new host-list rule beside `R-N5PTQ`, `R-JWW47`, `R-1RSBF`,
and `R-K8WN2`).

This goal file instructs an unattended executing session running in a checkout of `scode/farhelm`. It resolves eight
verified user-experience findings from `efforts/user-experience-tweaks/` covering template-editor model/effort catalog
guidance and Retry, never opening an empty `+ Add field` box, listing unavailable hosts with accurate phase-based
reasons in the editor's Host select, Enter-to-save in one-line fields without breaking approval-card focus safety or
clearing clean-draft refusals, preserving the typing caret on empty-space clicks in Templates and Rename, scrolling the
number-key menu in short windows, displaying platform shortcut chords on launcher template rows, and naming unassigned
keys (with live hint clearing and an empty-catalog fallback) in hints and sequence refusals.

Every project file path in this goal file is relative to the root of the checkout the executing session runs in.

## Dependencies

Wait for `template-dialog-polish.md`, `launcher-recents-and-waits.md`, and `session-errors-and-retry.md` to land on
`main` before starting this plan
(`(after template-dialog-polish.md, launcher-recents-and-waits.md, session-errors-and-retry.md)`):

- `template-dialog-polish.md` edits `crates/gui/farhelm-gui/src/templates/dialog.rs`, `templates/editor.rs`,
  `templates/editor/rows.rs`, and `session_list/rename.rs` (including moving editor status and refusals into
  `DialogFrame::notices`, which PR 2's Enter-to-save relies on for visible refusals).
- `launcher-recents-and-waits.md` updates `Rows::host` in `crates/gui/farhelm-gui/src/templates/editor/rows.rs` directly
  above `Rows::host_select`, updates `R-JWW47` in `CONTRACT/launcher-flow.md` (which PR 1 also updates), and edits
  `crates/gui/farhelm-gui/src/launcher/view/search/start.rs`.
- `session-errors-and-retry.md` (which itself waits for `session-list-nav-switcher.md`) edits
  `crates/gui/farhelm-gui/src/session_list/rename.rs`.

(This plan's changes to `session_list/rename.rs` only flip `Dialog::keeps_focus_on_empty_click` and update comments, and
its changes to `launcher/view/search/start.rs` are confined to `template_choice`, so they have no semantic dependency on
other Wave-2 plans.)

## Checkout verification

Your first action is to confirm that the nearest Git worktree or Jujutsu workspace containing your working directory (a
`.git` file counts as well as a `.git` or `.jj` directory; never fall back to an enclosing checkout) is a checkout of
`scode/farhelm`. A checkout matches when any of its remotes points at `scode/farhelm`, compared by host, owner, and
repository name (SSH and HTTPS URLs both match, with or without `.git`).

If the nearest checkout does not match `scode/farhelm`, stop immediately before the resume protocol, write nothing
(including the working log), and report that the goal must be started from a checkout of `scode/farhelm`.

## Resume protocol and run files

Right after confirming the checkout, resolve the plan's working log record by running
`cargo xtask records path plan/template-editor-and-shortcut-polish` from the checkout root
(`plans/.agents/outside-files.md`, "Files outside the repository"). The working log is `log.md` in the directory that
command prints, and `notes/` beside it holds anything a later holder needs. Never create a working log beside the
checkout.

Invoke the `agent-resumeable` skill with that resolved `log.md` path:

- If `log.md` already exists or open `plan/template-editor-and-shortcut-polish/*` PRs exist, read `log.md` in full and
  cross-check it against reality (VCS state, open PRs on GitHub, and any `## Decisions` section appended to this plan
  file, per `plans/.agents/executing.md`, "Executing one plan", step 7) rather than starting over.
- If `log.md` does not exist and no open PRs exist, treat this as a fresh start.

The resource watchdog's status file is not part of the record: place it at
`farhelm-plan-template-editor-and-shortcut-polish-watchdog.json` in the parent directory of the executing checkout (per
the `scode-build-goal` skill), never inside the `plan/template-editor-and-shortcut-polish` record directory.

## Execution mode

Explicit **no-workhorse** mode:

- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. Because `no-workhorse` was
  explicitly chosen, if `scode-galaxy-brain` is already active when this run starts, this goal file is the user's
  express instruction to stop it before doing dependent work.
- Same-model, same-effort sub-agents are allowed when they are likely to finish the work sooner without costing quality,
  at your judgment. Concurrent writers that would otherwise conflict may run in separate worktrees or jj workspaces
  whose results you merge back; you still own the `jjstack` stack and every PR.
- The per-PR review gate keeps the exact model and effort demanded under `## Review gate` below (`gpt-6.3-astra` at
  `medium` reasoning effort), and scope reassessment runs at your own model and effort. When a demanded model is
  unavailable as a native sub-agent type, launch it through `$scode-harness-shellout`.
- The required planning-system sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (the resume
  check, cold reads of Blocked questions and delivery reports, the whole-stack spec-compliance review at step 11 on your
  own model, and the final holistic user-facing text review at step 11 on `gemini-4-neon` at `high` effort via
  Antigravity) are exempt from any delegation restriction and are never routed through galaxy-brain.

## Resource watchdog

Right after the resume protocol and before any delegation or heavy workload, start the `scode-build-goal` resource
watchdog so memory and disk stay monitored for the rest of the run:

- **Script and status file.** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Put the status file at `farhelm-plan-template-editor-and-shortcut-polish-watchdog.json` in the parent
  directory of the executing checkout, never inside the `plan/template-editor-and-shortcut-polish` record directory.
- **Watched paths and thresholds.** Pass `--path` for the root of the executing checkout, the user's home directory, the
  system temporary directory, the directory holding the status file, your session scratch directory, and any worktree or
  build directory you later create on another filesystem (restart the sampler with it added; a removed path is measured
  at its nearest existing parent). Sample every 60 seconds using the script's default alert thresholds (a filesystem
  under 5 GiB free, or under a quarter of its size for one smaller than 20 GiB, or under 10% free while also under 20
  GiB; memory, including any cgroup limit, under 10% available while also under 4 GiB).
- **Verification.** In each session, before starting the real monitors, prove the delivery mechanism on throwaway status
  files in your scratch directory with `--interval 5`: confirm a `--synthetic-alert` sampler delivers `ALERT`, a sampler
  killed via the `pid` in its status file reports an exit, and a `--stall-after 2` sampler watched by its own observer
  armed first delivers `STALE` within two sample intervals of the missed sample. Stop all throwaway runs afterwards.
- **Claude Code.** Run `watchdog observe --status <file>` under one Monitor tool first and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the 30-minute maximum timeout. Keep
  both in step whenever either is re-armed or restarted (stop the other, arm observer first then sampler, and run
  `watchdog check --status <file>`). An expiry notice is routine; a monitor exit is a monitoring failure.
- **Codex.** Arm `watchdog observe --status <file> --exit-on-event` first and `watchdog sample ...` second as two
  separate runs via `skillette-codex-wake-on-exit` (load `skillette` and follow that entry), then run
  `watchdog check --status <file>`. On an observer exit (status 10), acknowledge it and arm a fresh observer; on
  `STALE`, also stop the hung sampler via `wake-on-exit stop`, act on any alert in its `stdout.log`, arm a fresh
  sampler, and run `watchdog check --status <file>`. Stop owned runs only through their handles.
- **Acting on alerts and failures.** On `ALERT`, `WORSE`, or a failing `check` for a resource shortage: stop launching
  new workloads, reclaim run-owned worktrees or temp files, wait for or stop the offending workload, and resume only
  once `check` passes (if nothing the run owns can free enough, log a blocker and keep launches paused). On `STALE`,
  `ERROR`, a monitor exit, or `check` failing on heartbeat age or an unreadable source: pause launches until monitoring
  is restored and `check` passes (stopping any hung sampler via its handle or the `pid` in the status file so two never
  write the same status file); if a restarted sampler dies again before writing a sample or stays unreadable, log a
  blocker and hold launches until the next natural boundary. Run `watchdog check --status <file>` before every new
  workload launch and at natural boundaries.
- **Fallback and lifecycle.** If the harness has neither delivery mechanism or verification fails, record that in
  `log.md`, run `watchdog sample` as a plain background process, and rely on `watchdog check` before launches and at
  boundaries (never poll on a timer or lengthen the interval; missing `deno` is a dead monitor pausing launches). Record
  monitor handles, watched paths, and delivery mechanism in `log.md`, and carry watchdog state in handoffs. On resume,
  if the status file's heartbeat is still fresh, stop the earlier session's monitors (via logged handles or the status
  file's `pid`) before starting yours, ignore callbacks from runs you did not arm, and run `check` before the first
  launch. Stop owned monitors when the run closes.

## Goal and acceptance criteria

### Goal

Fix eight everyday template-editor and shortcut usability defects in the desktop app so the editor explains missing
model suggestions (and surfaces failed release-catalog reads with Retry on Model or Effort), never opens an empty
`+ Add field` box, lists unavailable hosts with accurate phase-based reasons instead of silently dropping them, supports
fresh Enter-to-save in editable one-line fields without breaking approval-card focus safety or erasing clean-draft
refusals, preserves the typing caret on empty-space clicks in Templates and Rename, scrolls the number-key menu inside
short windows (revealing the starting key on open), displays platform shortcut chords on launcher template rows (ahead
of the summary in hover help), and names the unassigned key (with live clearing, an empty-catalog fallback, and
instruction-only handling for already-usable openings) in hints and sequence refusals.

### Acceptance criteria

1. **Explain missing model suggestions and allow retrying failed catalog reads
   (`template-model-suggestions-missing-unexplained.md` — PR 1):**
   - In `crates/gui/farhelm-gui/src/templates/dialog.rs`, replace `catalog_requested: bool` with `catalog_loading: bool`
     and `catalog_error: Option<HostText>`.
   - Update `TemplatesDialog::read_catalog` to return early whenever
     `self.catalog.is_some() || self.catalog_error.is_some() || self.catalog_loading` (keeping the
     one-automatic-read-per-dialog behavior). Set `self.catalog_loading = true` ONLY when `read_model_catalog(...)`
     returns `true` (so an unsent read never leaves Retry permanently stuck). In the callback, always clear
     `dialog.catalog_loading = false`; on `Ok(catalog)` set `dialog.catalog = Some(catalog)` and
     `dialog.catalog_error = None`; on `Err(error)` store `dialog.catalog_error = Some(error)` and notify.
   - Add `TemplatesDialog::retry_catalog`, which starts a fresh read via `read_model_catalog` unless
     `self.catalog_loading` is true (setting `self.catalog_loading = true` only when `read_model_catalog` returns
     `true`). Keep `self.catalog_error` and its line — with Retry marked `.busy(self.catalog_loading)` — on screen until
     the retry settles so keyboard focus stays on Retry (`R-KR9GC`). Success stores the catalog and clears
     `catalog_error`; another failure replaces `catalog_error`. Do not add a separate `"Loading model suggestions…"`
     line.
   - In `crates/gui/farhelm-gui/src/templates/editor/rows.rs`:
     - In `Rows::model`, whenever `Field::Model.offered(fields)` holds (preserving `R-72V1B` on incompatible Model
       fields):
       - If no agent type is set (`fields.agent.is_none()`), show a labelled hint via `rows::hint`
         (`templates-model-no-agent`): `"Choose an agent type to see model suggestions."`
       - If a built-in agent that uses the release catalog is chosen
         (`fields.agent.is_some_and(|a| !a.uses_custom_catalog())`) and `self.catalog_error` is `Some(error)`, render a
         `Role::Status` warning line (`templates-model-catalog-error`) using `HostSentence`
         (`"Couldn't load model suggestions: "` + `Part::Host(error)`, honoring `R-0GZCQ`, `R-R6TZG`, `R-N9C6S`,
         `R-07RYQ`) beside a neutral **Retry** button (`templates-model-catalog-retry`, tooltip
         `"Try loading model suggestions again"`, marked `.busy(self.catalog_loading)` while a retry read is in flight,
         calling `TemplatesDialog::retry_catalog`), modeled on `launcher/view.rs::catalog_error_line` (kept as its own
         helper rather than over-parameterizing the launcher's).
     - When a template sets `Field::Effort` (with `Field::Effort.offered(fields)` and a built-in agent
       `fields.agent.is_some_and(|a| !a.uses_custom_catalog())`) and does NOT set `Field::Model`, render the same
       catalog-error line and **Retry** button under Effort so failed catalog reads never stay silent when only Effort
       depends on the release catalog (`R-0GZCQ`). Never draw the error line twice when both Model and Effort are
       present.
   - Add tests verifying: the no-agent hint; a failed catalog read surfacing its escaped reason with **Retry** under
     Model; clicking **Retry** keeping focus on **Retry** while busy and populating model suggestions once the retry
     succeeds; a failed catalog read surfacing the error line and **Retry** under Effort when Model is absent (and
     drawing only once when both are present); and an unsent read (`read_model_catalog` returning `false`) leaving Retry
     unblocked.

2. **Never open an empty `+ Add field` box (`add-field-menu-opens-empty.md` — PR 1):**
   - In `crates/gui/farhelm-gui/src/templates/editor.rs` (`Editor::add_area`), when the menu is open, use `rows::hint`
     (`Role::Label` + matching `aria_label`) so the menu is never empty:
     - Whenever `fields.kind.is_none()` (`"Don't switch"`), render
       `rows::hint("templates-add-switch-hint", "To add agent or command fields, choose Agent or Command above.", palette)`
       inside `templates-add-menu` (below any offered buttons when `!offered.is_empty()`, or as the menu's content when
       `offered.is_empty()`).
     - When `fields.kind.is_some()` and `offered.is_empty()`, render
       `rows::hint("templates-add-empty", "All available fields are already added.", palette)` inside
       `templates-add-menu`.
   - Add tests covering all three states (`Don't switch` with all 3 location/name fields set, `Don't switch` with 1–2
     fields unset, and an `Agent` or `Command` template with every offered field already set).

3. **List unavailable hosts with accurate phase-based reasons in the template editor's Host select
   (`template-host-list-omits-hosts-silently.md` — PR 1):**
   - In `crates/gui/farhelm-gui/src/templates/editor/rows.rs` (`Rows::host_select`):
     - Include every non-session-owned host in `self.hosts` (`!host.is_session_owned`, `R-WZERZ`), keeping hosts with
       `install_identity(host) == Some(identity)` selectable and listing hosts where `install_identity(host)` is `None`
       as `SelectOption::unavailable(...)` with an accurate reason that never suggests a wrong remedy (`R-JWFRY`,
       `R-QPEP8`, `R-DRFP1`, `R-YYJ0Y`):
       - `HostStateView::Connected { .. }` (already connected, reports no install identity):
         `"Doesn't report an install identity, so a template can't name it"`
       - Every other state with no usable install identity (including `IdentityMismatch`, `Duplicate`, `OwnedElsewhere`,
         `SignInNeeded`, `Unreachable`, `Connecting`, `Stopped`, etc.): the host's existing phase words from
         `crate::hosts::identity::phase::host_words(host)` followed by `" — see Hosts"` (for example
         `"Identity mismatch — see Hosts"`, `"Managed by another Farhelm — see Hosts"`, `"Duplicate — see Hosts"`,
         `"Sign-in needed — see Hosts"`).
     - Build every option label with `SelectOption::sentence` and
       `HostSentence::new("templates-host-option").host(&display_name(host))` so right-to-left and hidden-character host
       names stay isolated and escaped (`R-N9C6S`, `R-V21EK`, `R-07RYQ`), and give unavailable options paragraph hover
       help showing the full host name and reason (matching `destination_rows.rs`, `R-VVCRW`). Remove the stale `NOTE`
       in `rows.rs` saying `Select` lacks host-text labels, and refresh the module doc comment (which still says Host
       select's choices are only recorded install identities and quotes `"Unavailable host (retained)"`) and
       `host_select`'s doc comment to match.
     - Option keys: use `host.identity.clone().unwrap_or_else(|| format!("unavailable-host-{}", host.id))` for
       unavailable hosts (`hosts_identity_claim` guarantees recorded identities are unique across hosts). That way a
       saved template targeting an `IdentityMismatch` host automatically displays
       `<host name> · Identity mismatch — see Hosts` in the closed control (`SelectOption::shown()`) while remaining
       unselectable in the dropdown (`R-N5PTQ`), and hosts with no recorded identity get a non-colliding synthetic key.
       A saved identity matching no listed host (deleted host) keeps
       `.retained("Previously saved host (unavailable)", help)`.
   - Add `"crates/farhelm-helm/src/manager"` to `wire_depends` in `crates/gui/farhelm-gui/src/templates/CONTRACT.md`
     (since the editor's Host list now explains the host connection states that module defines, `R-SKZ9H`, `R-DRFP1`),
     add the new product-part rule next to `R-N5PTQ` in `CONTRACT/templates.md`, and update `R-JWW47` in
     `CONTRACT/launcher-flow.md` per `## Spec compliance` (minting the new rule ID in PR 1 and listing the new host-list
     tests in `enforced_by`).
   - Add tests verifying: an unreachable or unverified host with no recorded install identity, a `Duplicate` host with
     no recorded install identity, a `Connected { identity: None }` host, and an `IdentityMismatch` host all appear
     unavailable with their accurate reasons (none telling the user to connect when connecting is not the remedy) and
     cannot be chosen; a saved template targeting the `IdentityMismatch` host shows that host's name and reason in the
     closed control; a deleted host still shows `"Previously saved host (unavailable)"`; and an RTL/hidden-character
     host name is isolated via `SelectOption::sentence`.

4. **Fresh Enter in editable one-line template editor fields triggers Save (`template-editor-ignores-enter.md` — PR
   2):**
   - In `crates/gui/farhelm-gui/src/templates/editor.rs` (`make_input`), handle
     `TextInputEvent::Submitted { held: false, .. }` on every one-line text input (an escaped read-only one reports no
     Enter, `R-FFS9P`; all `Text` variants except the multi-line growing `Text::Field(Field::Prompt)`, which emits no
     `Submitted` and keeps Enter for line breaks per `R-FFS9P`). Ignore `held: true` repeats (`R-9K1CK`).
   - **Preserve clean-draft refusals (`R-0GZCQ`):** Enter on a clean draft must NOT reach `save_editor`'s
     `self.status = None` clear (a refused Undo's reason lives in `TemplatesDialog::status` and would otherwise be
     erased when pressing Enter in a clean editor). Check that the open editor is dirty (and not already writing) before
     calling `dialog.save_editor(window, cx)` — and keep `Editor::save` returning early on `!self.dirty()` or
     `writing.is_some()` — so a clean draft changes nothing and keeps focus in place.
   - `Editor::save` reports refusals in the pinned notices area (`template-dialog-polish.md`) and keeps focus in the
     active field on save or refusal (`R-1RSBF`).
   - **Approval-card focus return safety (`R-EN4P4`):** Because Enter in `Name` now triggers Save, stop registering
     `name` with `focus::card_fallback`. Add a neutral `card_return: FocusHandle` (created via `cx.focus_handle()`, not
     a tab stop, since `return_stop` asserts `!focus.tab_stop`) on `Editor`, and mount it on `templates-editor-title`
     via `crate::components::return_stop` whenever `has_discard || self.card_return.is_focused(window)` (matching
     `SavePanel` in `templates/save_panel.rs`; `components::return_stop` already calls `focus::card_fallback`, so do not
     call `focus::card_fallback` a second time). Replace the stale comment in `templates/editor.rs` saying the editor
     `"saves only on an explicit press"` and that Enter in `Name` leaves every field alone.
   - Update all three approval-card return tests that expect focus on `Name` (keeping their exact names, which `R-EN4P4`
     cites in `enforced_by`) so each expects the neutral heading where Enter sends nothing and loses no edits:
     - `crates/gui/farhelm-gui/src/templates/editor_tests.rs::a_card_keeps_a_typed_template_field`
     - `crates/gui/farhelm-gui/src/templates/editor_tests.rs::a_card_keeps_unparsed_template_text`
     - `crates/gui/farhelm-gui/src/templates/leave_tests.rs::a_card_warning_skips_delete_in_an_edited_template`
   - Update `R-1RSBF` in `CONTRACT/templates.md` per `## Spec compliance` (and refresh the quoted `R-1RSBF` summary in
     `templates/editor_tests.rs::save_writes_the_whole_template_once_and_keeps_focus`), and add tests verifying fresh
     Enter in `Name` and another one-line field (`Model`) saves a dirty draft while keeping focus, held Enter does
     nothing, Enter on a clean draft sends nothing and preserves a refused Undo's status line, and Enter in
     `Initial prompt` inserts a line break without saving.

5. **Keep typing focus on empty-space clicks in Templates and Rename (`template-click-beside-field-loses-caret.md` — PR
   2):**
   - Set `keeps_focus_on_empty_click: true` in `TemplatesDialog`'s `Dialog`
     (`crates/gui/farhelm-gui/src/templates/dialog.rs`) and `RenameEditor`'s `Dialog`
     (`crates/gui/farhelm-gui/src/session_list/rename.rs`). Do not remove the `Dialog::keeps_focus_on_empty_click` field
     or change unrelated dialogs (`R-ED8A6`, `R-PCB77`). Also check whether `TemplatesDialog::focus_before_question` has
     any remaining caller/case once a macOS button press in Templates no longer moves focus to the dialog container, and
     simplify or document accordingly (if removed, a brief dated follow-up line in
     `spec-lore/crates/gui/farhelm-gui/src/templates/HISTORY.md` without claiming maintainer confirmation is fine).
   - Update every stale comment that still describes Templates or Rename as lacking `R-K8WN2` (citing `R-K8WN2` instead
     of restating its dialog list, and using Trash as the example where an unlisted dialog is needed, except where the
     comment goes on to say Enter presses the dialog's main action, which Trash does not have; name no dialog there):
     - `crates/gui/farhelm-gui/src/templates/dialog.rs`
     - `crates/gui/farhelm-gui/src/templates/editor.rs`
     - `crates/gui/farhelm-gui/src/session_list/rename.rs`
     - `crates/gui/farhelm-gui/src/prompt.rs` (module docs, `Question::keeps_focus_on_empty_click`, and
       `Question::returns_to`)
     - `crates/gui/farhelm-gui/src/focus.rs` (`focus_as_the_press_began` doc comment)
     - `crates/gui/farhelm-gui/src/layers_tests.rs` (`a_dialog_without_the_rule_takes_focus_on_an_empty_space_click`)
     - `crates/gui/farhelm-gui/src/prompt_tests.rs` (`open_launcher_with`,
       `a_pointer_answer_returns_focus_under_the_macos_click_rule`, and
       `a_pointer_answer_returns_focus_on_a_mac_where_empty_space_focuses_the_dialog`)
     - `crates/gui/farhelm-gui/src/components/tests/select.rs`
       (`a_click_on_a_dialogs_empty_space_with_a_select_list_open_focuses_the_dialog`)
     - `crates/gui/farhelm-gui/src/session_list/rename/tests.rs` (`a_click_on_the_field_focuses_it`)
     - `crates/gui/farhelm-gui/src/templates/leave_tests.rs` (doc comments on the Keep editing tests)
   - Update the three existing tests whose premise relied on empty-space clicks focusing the dialog container:
     - `templates/leave_tests.rs::keep_editing_returns_focus_inside_the_editor_where_it_was` (keep its exact name, which
       `CONTRACT/templates.md` and `templates/INTERNALS.md` cite: clicking `templates-fields-hint` now keeps focus in
       `Model` instead of moving it outside the editor, while clicking a focusable outside-editor control on Linux still
       exercises the `Name` fallback per `R-W310D`).
     - `templates/dialog_tests.rs::escape_from_the_key_menu_returns_focus_where_it_was` (under the macOS click rule,
       clicking the key button keeps focus on `templates-new` instead of moving it to the dialog container, so Escape
       returns focus to `templates-new` per `R-DK175`).
     - `session_list/rename/tests.rs::escape_on_the_dialog_itself_does_not_close_it_while_saving` (clicking Rename's
       empty margin during a save now keeps focus in the title field, and Escape from there still leaves the editor open
       with its draft per `R-SA17S`; rename this test to match, as no spec cites its old name).
   - Add tests in `templates/editor_tests.rs` and `session_list/rename/tests.rs` verifying that clicking empty space in
     Templates (or clicking a button under the macOS click rule) and clicking empty space in Rename keep focus and the
     caret in the active text field so further typing lands in the field.
   - Update `R-K8WN2` in `CONTRACT/keyboard-focus.md` per `## Spec compliance` (do not record a new maintainer
     confirmation in `spec-lore/HISTORY.md`, per `R-SMCM7`).

6. **Cap and scroll the template number-key menu in short windows (`template-number-key-menu-cut-off.md` — PR 2):**
   - In `crates/gui/farhelm-gui/src/templates/dialog.rs` (`KeyMenu`), add `scroll: ScrollHandle` (initialized in
     `toggle_key_menu`), apply `.max_h(crate::notices_bell::window_cap(window)).overflow_y_scroll()` to
     `layers::panel(cx)`, and wrap the panel in `focus::scroll_region(panel, &self.scroll)` (matching
     `session_list/menu.rs`, `help_menu.rs`, and `components/select.rs`).
   - Reveal the starting item once, as `SelectList::render` does: after the first frame, `window.defer` a call to
     `focus::reveal_control` on the item focus starts on (`R-RQADB`: the coordinator does not scroll to a layer's
     start).
   - Add a 720x560 layout test with the real text system (`laid_out_dialog` style in `templates/dialog_tests.rs`,
     `R-A373P`, `R-VE9DD`, `R-W4PPP`, `R-RQADB`) verifying that `templates-key-menu` never exceeds `window_cap(window)`
     or runs past the viewport bottom, arrowing down to key `0` scrolls it into view, and opening the menu on a template
     already bound to key `0` reveals the focused item.

7. **Show the full platform shortcut chord on launcher template rows (`template-row-shows-bare-digit-key.md` — PR 3):**
   - In `crates/gui/farhelm-gui/src/launcher/view/search/start.rs` (`template_choice`):
     - Render the shortcut chip using `crate::templates::number_key_name(key)` (`⌘1` on macOS, `Ctrl+Shift+1` on Linux)
       instead of the raw digit `key`, matching `session_list/quick_switcher.rs` (`R-KJ5VF`, `R-1W0T8`).
     - Add `format!(" · {}", crate::templates::number_key_name(key))` (when `template.key` is `Some(key)`) and
       `" · Quick launch"` (when `template.marked`) to `label` before `help` is folded from it, so the accessible name
       and the hover help both carry them ahead of the summary, which can fill a short tooltip (`R-AVV1M`, `R-4J7VJ`),
       leaving unmarked, unnumbered rows unchanged.
   - Add focused tests in `crates/gui/farhelm-gui/src/launcher/search_view_tests.rs` verifying the painted key chip uses
     `templates::number_key_name`, the accessible name and hover help surface the shortcut (and quick-launch mark) ahead
     of the summary, and unmarked/unnumbered rows keep their existing accessible names. Inspect and update any affected
     GUI goldens in `crates/gui/farhelm-gui/tests/goldens.txt`.

8. **Name the unassigned key (with live clearing and an empty-catalog fallback) in hints and sequence refusals
   (`unassigned-template-key-not-named.md` — PR 3):**
   - Reuse `sequence::Binding` instead of duplicating its fields inside `Hint`:
     - In `crates/gui/farhelm-gui/src/templates/dialog.rs`, make `Hint` hold `super::sequence::Binding` directly (a thin
       wrapper `pub struct Hint(super::sequence::Binding)` or equivalent) and update `Refusal::hint(&self)` in
       `templates/sequence.rs` to return `Some(Hint::from(binding.clone()))` on `Refusal::Unbound(binding)`.
     - Make `sequence.rs::unbound_sentence(binding: &Binding)` the single source of the "what happened" sentence for
       both the launcher (`Refusal::launcher_sentence`) and Templates (`Hint::text`):
       - `Reference::Key(key), alone: true`: `format!("No template is assigned to {}", super::number_key_name(key))`
       - `Reference::Key(key), alone: false`: `format!("Key {key} in this sequence has no template")`
       - `Reference::Mark, alone: true`: `"No template is marked ⚡ for quick launch"`
       - `Reference::Mark, alone: false`: `"⚡ in this sequence has no template marked for quick launch"`
     - In `Hint::text(&self, catalog_empty: bool) -> String`, start from `unbound_sentence(&self.0)` followed by `". "`
       and the instruction:
       - When `catalog_empty` is true (ONLY when `Collection::Templates` has `Availability::Available` AND
         `templates.is_empty()` — never when templates are `Unavailable` or not yet arrived): one shared line for both
         number keys and `⚡`: `"Create a template with + New template first."`
       - Otherwise: keep the existing instruction
         (`"Assign a number shortcut with the key button next to ⚡. Press <chord> to launch it directly."` for
         `Reference::Key(_)` / `"Mark a template with ⚡ to launch it directly with <chord>."` for `Reference::Mark`).
   - **Live reactivity (`R-A39SS`, `R-KQ634`, `R-H3AH3`, `R-TD05W`):** Check whether the `Reference` `self.hint` names
     has a usable template in the current `bindings` and `templates` (the same exact-name check `dispatch::resolve`
     uses: `Reference::Mark` has a usable template when `bindings.marked` matches an existing template name;
     `Reference::Key(key)` has a usable template when `bindings.keys.get(key)` matches an existing template name):
     - If the reference already has a usable template when the dialog opens (a sequence refuses from its own copy of the
       bindings, `R-H3AH3`, and the switcher's Quick launch row can open Templates after a mark appeared, `R-TD05W`),
       show only today's instruction line, without the "what happened" sentence, and leave it up for that opening.
     - Otherwise show both sentences and clear them once the reference gains a usable template (whether via an edit in
       the open dialog or an external preference push).
   - Update affected tests and add coverage in `templates/dialog_tests.rs`, `templates/sequence_tests.rs`,
     `templates/armed_tests.rs`, `templates/dispatch_tests.rs`, and `templates/launcher_modes_tests.rs` for: an
     unassigned number key pressed alone (with templates, with zero available templates, and while templates are
     `Unavailable`), an unassigned key inside a 3-item sequence (both on the page and inside New), an unassigned `⚡`
     alone and inside a sequence, assigning the named key or marking `⚡` in the open dialog clearing the hint line, and
     (in `templates/armed_tests.rs`) arming, pressing `9`, pushing a binding for `9`, pressing Enter, and expecting
     Templates with the instruction line.

9. **Effort bookkeeping, TODO removal, and changelog fragments:**
   - Remove each resolved finding file under `efforts/user-experience-tweaks/` and its bullet (updating every affected
     section count in the top TOC) in `efforts/user-experience-tweaks/INDEX.md` in the PR that resolves it:
     - PR 1: `template-model-suggestions-missing-unexplained.md`, `add-field-menu-opens-empty.md`,
       `template-host-list-omits-hosts-silently.md` (updates `Launch templates` count).
     - PR 2: `template-editor-ignores-enter.md` (under `Keyboard and accessibility`),
       `template-click-beside-field-loses-caret.md` and `template-number-key-menu-cut-off.md` (under `Launch templates`)
       — update BOTH section counts in the TOC.
     - PR 3: `template-row-shows-bare-digit-key.md`, `unassigned-template-key-not-named.md` (updates `Launch templates`
       count), plus remove this plan's `TODO.md` entry.
   - Leave `efforts/user-experience-tweaks.md` untouched for plan review (do not edit `Status:`, direction, existing
     decisions, `## Review of ...`, or add new TODOs; reassess the effort in the delivery report per
     `plans/.agents/planning.md`, "Planning: "plan to implement <TODO items>"").
   - Add changelog fragments under `releasing/changelog.d/` per `AGENTS.md`, "Changelog fragments".
   - Never edit `plans/`, `website/src/content/docs/`, or `scripts/docs-shots/`. (An optional brief pointer note in
     `website/docs-notes.d/` noting that the template editor now supports Enter to save — which makes
     `website/src/content/docs/docs/using/launch-templates.mdx`'s Save-only sentence stale — is allowed.)

## Decisions already made

Do not silently reverse any of these settled decisions:

1. **Focused scope:** Keep changes strictly to the eight kept findings. Do not remove
   `Dialog::keeps_focus_on_empty_click` from unrelated dialogs (`R-ED8A6` stays tested and intact), do not touch stored
   template JSON or helm/supervisor wire formats, and do not edit website docs pages.
2. **Existing mechanisms over parallel ones:** Reuse `rows::hint` for quiet labelled hints,
   `hosts::identity::phase::host_words` for unavailable host phase wording, `SelectOption::sentence` +
   `SelectOption::unavailable` for unavailable hosts in `host_select`, `components::return_stop` (from `SavePanel`) for
   approval-card return safety when Enter in Name saves, `notices_bell::window_cap` + `focus::scroll_region` +
   `SelectList`'s deferred `focus::reveal_control` pattern for `KeyMenu`, `templates::number_key_name` for launcher
   template rows, and `sequence::Binding` + `sequence::unbound_sentence` for unassigned-key hints and refusals.
3. **Execution mode & review gate:** Explicit **no-workhorse** mode and Option 4 per-PR review gate (single
   fresh-context agent with the general charter on `gpt-6.3-astra` at `medium` reasoning effort, no skill), unless
   overridden by a `## Decisions` entry.

## Implementation outline and requirement sources

### Requirement sources

- **User request and settled decisions:** The eight verified findings from `efforts/user-experience-tweaks/` listed in
  Acceptance criteria 1–8 and the `efforts/user-experience-tweaks.md` scope constraints.
- **Binding repository constraints:** `AGENTS.md` ("Code rules", "Conventional Commits", "Changelog fragments", "Tests
  and validation", "TODO.md and FLAKES.md"), `plans/AGENTS.md`, `plans/.agents/executing.md`, `website/AGENTS.md`
  ("Regular changes do not edit docs pages"), `.agents/test-authoring.md`, and every rule under `## Spec compliance`.
- **Planner-proposed implementation choices (with reuse rationale):**
  - **Model catalog retry in `TemplatesDialog`:** Mirror `Launcher`'s `catalog`/`catalog_error` + `retry_catalog`
    pattern with a small local error + Retry line (kept separate from `Launcher::catalog_error_line` because the
    launcher's Retry also retries typed model text), keeping the error line and busy Retry in place until the read
    settles (`R-KR9GC`) and showing it under Effort too when Model is absent (`R-0GZCQ`).
  - **Unavailable hosts in `Rows::host_select`:** Reuse `SelectOption::sentence`, `SelectOption::unavailable`, and
    `hosts::identity::phase::host_words` (plus the one `Connected { identity: None }` case) so `Select` handles
    closed-control display of a saved `IdentityMismatch` host automatically via `SelectOption::shown()` without a new
    state-mapping table.
  - **Neutral approval-card fallback on `Editor`:** Reuse `components::return_stop` on `templates-editor-title`
    (identical to `SavePanel::card_return` on `save-template-choices-heading`) so enabling Enter-to-save in `Name` keeps
    `R-EN4P4` intact without inventing a new focus guard.
  - **Scrollable `KeyMenu`:** Reuse `notices_bell::window_cap(window)` + `focus::scroll_region(panel, &self.scroll)`
    (matching `RowMenu`, `HelpMenu`, and `SelectList`), plus `SelectList`'s one-shot deferred `focus::reveal_control` on
    the starting item (`R-RQADB`).
  - **Unbound hints & refusals:** Reuse `sequence::Binding` inside `Hint` and share `sequence::unbound_sentence` across
    both the launcher refusal and the Templates hint line so the same event is never modeled or worded twice.

### Existing mechanisms reused

- `launcher::read_model_catalog` (`crates/gui/farhelm-gui/src/launcher.rs`).
- `rows::hint` (`crates/gui/farhelm-gui/src/templates/editor/rows.rs`).
- `hosts::identity::phase::host_words` (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs`).
- `SelectOption::sentence`, `SelectOption::unavailable`, and `Select::retained`
  (`crates/gui/farhelm-gui/src/components/select.rs`).
- `components::return_stop` (`crates/gui/farhelm-gui/src/components/mod.rs`), as used in `templates/save_panel.rs`.
- `Dialog::keeps_focus_on_empty_click` (`crates/gui/farhelm-gui/src/layers.rs`).
- `notices_bell::window_cap`, `focus::scroll_region`, and `focus::reveal_control`
  (`crates/gui/farhelm-gui/src/notices_bell.rs`, `focus.rs`, as used in `components/select.rs::SelectList`).
- `templates::number_key_name` (`crates/gui/farhelm-gui/src/templates.rs`).
- `sequence::Binding`, `sequence::Reference`, and `sequence::unbound_sentence`
  (`crates/gui/farhelm-gui/src/templates/sequence.rs`).

### PR slicing and steps

#### PR 1: `plan/template-editor-and-shortcut-polish/01-editor-guidance-and-host-list`

1. **`crates/gui/farhelm-gui/src/templates/dialog.rs`, `templates/editor.rs`, & `templates/editor/rows.rs` (model &
   effort catalog suggestions):**
   - Replace `catalog_requested: bool` on `TemplatesDialog` with `catalog_loading: bool` and
     `catalog_error: Option<HostText>`. Update `read_catalog` to bail early if
     `catalog.is_some() || catalog_error.is_some() || catalog_loading`, set `catalog_loading` from
     `read_model_catalog`'s `bool` return, clear `catalog_loading` on every reply, clear `catalog_error` on `Ok`, and
     store `Err(error)` on failure.
   - Add `retry_catalog` to start a fresh read when `!self.catalog_loading`, keeping `catalog_error` and its busy
     **Retry** button on screen until the read settles (`R-KR9GC`).
   - Pass `catalog_error: Option<&HostText>` and `catalog_loading: bool` through `Editor::render` into `Rows`.
   - In `Rows::model()` (when `Field::Model.offered(fields)`), show `"Choose an agent type to see model suggestions."`
     via `rows::hint` when `fields.agent.is_none()`, and show `"Couldn't load model suggestions: "` + escaped host error
     - busy **Retry** button on failure for built-in catalog agents. When `Field::Effort` is set (and offered for a
       built-in catalog agent) and `Field::Model` is NOT set, show that same catalog-error + **Retry** line under Effort
       (`R-0GZCQ`), never drawing it twice.
2. **`crates/gui/farhelm-gui/src/templates/editor.rs` (`+ Add field` menu):**
   - In `Editor::add_area`, render `rows::hint("templates-add-switch-hint", ...)` whenever `fields.kind.is_none()` (with
     or without offered buttons) and `rows::hint("templates-add-empty", "All available fields are already added.", ...)`
     when `fields.kind.is_some() && offered.is_empty()`.
3. **`crates/gui/farhelm-gui/src/templates/editor/rows.rs` (`host_select`):**
   - List every non-session-owned host using `SelectOption::sentence`, marking hosts where `install_identity(host)` is
     `None` as `SelectOption::unavailable(...)` with `"Doesn't report an install identity, so a template can't name it"`
     for `HostStateView::Connected { .. }` and `format!("{} — see Hosts", phase::host_words(host))` for every other
     state, plus paragraph hover help. Key unavailable rows by
     `host.identity.clone().unwrap_or_else(|| format!("unavailable-host-{}", host.id))`, keeping deleted hosts on
     `Select::retained("Previously saved host (unavailable)", help)`. Remove the stale `NOTE` at the top of `rows.rs`
     and refresh its module doc comment and `host_select`'s doc comment.
4. **Specs, tests, bookkeeping, and changelog (PR 1):**
   - Add `"crates/farhelm-helm/src/manager"` to `wire_depends` in `crates/gui/farhelm-gui/src/templates/CONTRACT.md`,
     since the editor's Host list now explains the host connection states that module defines (`R-SKZ9H`, `R-DRFP1`).
   - Add the new host-list rule next to `R-N5PTQ` in `CONTRACT/templates.md` and update `R-JWW47` in
     `CONTRACT/launcher-flow.md` per `## Spec compliance` (minting the new rule ID and wiring the new host-list tests
     into `enforced_by`).
   - Add targeted unit/view tests in `templates/editor_tests.rs` and `templates/dialog_tests.rs`.
   - Delete `efforts/user-experience-tweaks/template-model-suggestions-missing-unexplained.md`,
     `efforts/user-experience-tweaks/add-field-menu-opens-empty.md`, and
     `efforts/user-experience-tweaks/template-host-list-omits-hosts-silently.md`, and update
     `efforts/user-experience-tweaks/INDEX.md` (bullets and `Launch templates` count).
   - Add a `releasing/changelog.d/` fragment (`kind: fixed`).

#### PR 2: `plan/template-editor-and-shortcut-polish/02-editor-enter-empty-click-and-key-menu`

1. **`crates/gui/farhelm-gui/src/templates/editor.rs` (Enter to save + card return):**
   - Handle `TextInputEvent::Submitted { held: false, .. }` in `make_input`, checking that the open editor is dirty (and
     not already writing) before invoking `dialog.save_editor(window, cx)` so Enter on a clean draft never clears a
     refused Undo's status line (`R-0GZCQ`; an escaped read-only field reports no Enter, `Text::Field(Field::Prompt)`
     stays multi-line and emits no `Submitted` per `R-FFS9P`, and `held: true` repeats do nothing).
   - Add `card_return: FocusHandle` (non-tab-stop) on `Editor`, wrap `templates-editor-title` in
     `components::return_stop` when `has_discard || self.card_return.is_focused(window)` (which registers
     `focus::card_fallback` automatically), remove the old `focus::card_fallback(&name, ...)` call and stale comment,
     and update all three `R-EN4P4` tests (`templates/editor_tests.rs::a_card_keeps_a_typed_template_field`,
     `templates/editor_tests.rs::a_card_keeps_unparsed_template_text`, and
     `templates/leave_tests.rs::a_card_warning_skips_delete_in_an_edited_template`, keeping their exact names).
2. **`crates/gui/farhelm-gui/src/templates/dialog.rs`, `crates/gui/farhelm-gui/src/session_list/rename.rs`, & comment
   cleanup (empty-space click focus):**
   - Set `keeps_focus_on_empty_click: true` on both `TemplatesDialog` and `RenameEditor` (checking whether
     `TemplatesDialog::focus_before_question` is still needed).
   - Update all stale comments in `templates/dialog.rs`, `templates/editor.rs`, `session_list/rename.rs`, `prompt.rs`,
     `focus.rs`, `layers_tests.rs`, `prompt_tests.rs`, `components/tests/select.rs`, `session_list/rename/tests.rs`, and
     `templates/leave_tests.rs` (citing `R-K8WN2` and using Trash where an unlisted dialog example is needed, except
     where the comment goes on to say Enter presses the dialog's main action, which Trash does not have — name no dialog
     there).
   - Update the three existing tests affected by the new empty-click rule (`templates/leave_tests.rs`,
     `templates/dialog_tests.rs`, and `session_list/rename/tests.rs`, renaming the unreferenced Rename test to match).
3. **`crates/gui/farhelm-gui/src/templates/dialog.rs` (`KeyMenu` scrolling):**
   - Add `scroll: ScrollHandle` to `KeyMenu`, add `.max_h(crate::notices_bell::window_cap(window)).overflow_y_scroll()`,
     and wrap with `focus::scroll_region(panel, &self.scroll)`.
   - Reveal the starting item once, as `SelectList::render` does: after the first frame, `window.defer` a call to
     `focus::reveal_control` on the item focus starts on (`R-RQADB`: the coordinator does not scroll to a layer's
     start).
4. **Specs, tests, bookkeeping, and changelog (PR 2):**
   - Update `R-1RSBF` (`CONTRACT/templates.md`) and `R-K8WN2` (`CONTRACT/keyboard-focus.md`) per `## Spec compliance`,
     wiring new test names into `enforced_by` (without claiming maintainer confirmation in `spec-lore/HISTORY.md`,
     `R-SMCM7`), and refresh the `R-1RSBF` summary quoted in `templates/editor_tests.rs`'s
     `save_writes_the_whole_template_once_and_keeps_focus` doc comment.
   - Add tests in `templates/editor_tests.rs` (including clean-draft Enter preserving a refused Undo's status),
     `templates/dialog_tests.rs` (including the 720x560 `KeyMenu` layout test with the real text system), and
     `session_list/rename/tests.rs`.
   - Delete `efforts/user-experience-tweaks/template-editor-ignores-enter.md`,
     `efforts/user-experience-tweaks/template-click-beside-field-loses-caret.md`, and
     `efforts/user-experience-tweaks/template-number-key-menu-cut-off.md`, and update
     `efforts/user-experience-tweaks/INDEX.md` (bullets and BOTH the `Keyboard and accessibility` and `Launch templates`
     TOC counts).
   - Add a `releasing/changelog.d/` fragment (`kind: fixed`).

#### PR 3: `plan/template-editor-and-shortcut-polish/03-shortcut-chips-and-unbound-hints`

1. **`crates/gui/farhelm-gui/src/launcher/view/search/start.rs` (launcher template shortcut chips):**
   - Use `crate::templates::number_key_name(key)` in `template_choice` instead of bare `key`.
   - Add `format!(" · {}", crate::templates::number_key_name(key))` (when `template.key` is `Some(key)`) and
     `" · Quick launch"` (when `template.marked`) to `label` before `help` is folded from it, so the accessible name and
     the hover help both carry them ahead of the summary (`R-AVV1M`, `R-4J7VJ`) without changing unmarked, unnumbered
     rows.
2. **`crates/gui/farhelm-gui/src/templates/dialog.rs` & `templates/sequence.rs` (named unassigned keys, live clearing,
   and empty-catalog fallback):**
   - Hold `sequence::Binding` inside `Hint` and return it from `Refusal::hint`.
   - Make `sequence.rs::unbound_sentence` the single source of the first sentence for both `Refusal::launcher_sentence`
     and `Hint::text`, naming the chord/key or `⚡` both alone and inside a sequence.
   - In `Hint::text(&self, catalog_empty: bool)`, append one shared empty-catalog instruction when `catalog_empty` is
     true (passed only when `Collection::Templates` is `Availability::Available` and `templates.is_empty()`), or the
     existing binding instruction otherwise.
   - Draw and clear `self.hint` as criterion 8's Live reactivity bullet says.
3. **Tests, goldens, bookkeeping, TODO removal, and changelog (PR 3):**
   - Update and add tests in `launcher/search_view_tests.rs`, `templates/dialog_tests.rs` (including live hint clearing
     on key assignment / ⚡ mark and unavailable-catalog behavior), `templates/sequence_tests.rs`,
     `templates/armed_tests.rs` (including arming, pressing `9`, pushing a binding for `9`, pressing Enter, and
     expecting Templates with the instruction line), `templates/dispatch_tests.rs`, and
     `templates/launcher_modes_tests.rs`.
   - Inspect and refresh any intentionally changed GUI goldens in `crates/gui/farhelm-gui/tests/goldens.txt`
     (`plans/AGENTS.md`, "Trivial fixes go in the work, not the report").
   - Delete `efforts/user-experience-tweaks/template-row-shows-bare-digit-key.md` and
     `efforts/user-experience-tweaks/unassigned-template-key-not-named.md`, update
     `efforts/user-experience-tweaks/INDEX.md` (`Launch templates` count), and remove this plan's `TODO.md` entry.
   - Add a `releasing/changelog.d/` fragment (`kind: fixed`).

### Validation

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, `.agents/validation.md`, and
`.agents/test-authoring.md` (running slow Rust builds and tests on the slot's remote worker or boat when
`cargo xtask records settings` enables them):

- Targeted `cargo nextest` runs via `python3 scripts/record-test-run.py` covering `farhelm-gui` (`templates::`,
  `session_list::rename::`, `session_list::quick_switcher::`, `launcher::search_view_tests::`, `focus_tests::`,
  `layers_tests::`, `prompt_tests::`).
- `cargo clippy -p farhelm-gui --all-targets -- -D warnings` and `cargo fmt --all -- --check`.
- `python3 scripts/check-gui-lints.py` and `python3 scripts/check-gui-goldens.py` (inspecting and publishing any
  intentionally changed golden scenes via `scripts/check-gui-goldens.py --update` and `scripts/gui-goldens.py publish`
  per `plans/AGENTS.md`, "Trivial fixes go in the work, not the report").
- `python -B scripts/check-test-sleeps.py` (with the isolated interpreter per `docs/test-sleep-check.md`).
- `python3 -B scripts/spec-for check`, `python3 -B scripts/todo-picker.py check`,
  `python3 releasing/check-changelog.py format`, and `dprint check` on touched Markdown files.
- At step 11 (`plans/.agents/executing.md`, "Executing one plan", step 11): one whole-stack spec-compliance review
  (sharded as `scripts/spec-for` directs) and one holistic user-facing text review (`gemini-4-neon`, `high`, via
  Antigravity) across the whole stack since all three PRs add or modify user-visible wording.

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, dropping
`Dialog::keeps_focus_on_empty_click` across unrelated dialogs, changing stored template JSON or wire protocols, adding a
new dialog type or focus subsystem, or altering `Select`'s focus/keyboard contract), run a fresh-context review at your
own model and effort with this exact charter:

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
necessary, and which simpler alternative was ruled out). A close reuse-versus-duplication call within agreed scope is a
routine fork: decide it after reassessment and log it as `DECISION`. Repeated corrective reviews of the same component
also require reassessing necessity before another repair round. Give any same-model sub-agents bounded units within the
outline; if an unapproved mechanism is discovered mid-unit, leave it unimplemented and report the dependency honestly at
the checkpoint.

## PR discipline

- Build a three-PR linear stack using `jjstack` on `main@origin` (or on this plan's own open
  `plan/template-editor-and-shortcut-polish/*` PRs when resuming — never another plan's PRs, and never rebase onto
  `main@origin` mid-stack or before delivery; see `plans/.agents/executing.md`, "Executing one plan", steps 6, 8, and
  11).
- Bookmarks:
  - `plan/template-editor-and-shortcut-polish/01-editor-guidance-and-host-list`
  - `plan/template-editor-and-shortcut-polish/02-editor-enter-empty-click-and-key-menu`
  - `plan/template-editor-and-shortcut-polish/03-shortcut-chips-and-unbound-hints`
- Keep all PRs as drafts; never mark ready and never merge. Restructure a PR in place rather than stacking a fixup PR on
  top (including open PRs from earlier runs of this plan).
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments".
- Never edit `plans/`, `website/src/content/docs/`, or `scripts/docs-shots/`.

## Review gate

Before finishing each PR, run an independent review using a single fresh-context agent with the general charter below on
**`gpt-6.3-astra` at `medium` reasoning effort** (Option 4, no skill; launched natively if available, otherwise through
`$scode-harness-shellout`, which owns the launch mechanics; do not embed launch commands here). Address its findings
before moving on.

Supply the reviewer with:

- The root of the executing checkout (filled in at run time).
- The commit range or bookmark for the PR under review.
- A private file path in your scratch directory where the reviewer writes its findings.
- This complete charter:
  > Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against
  > the goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether
  > a simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
  > first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.
- Because every PR modifies and adds tests, include the full text of `.agents/test-authoring.md` verbatim per
  `AGENTS.md`, "Tests and validation".

Per `plans/.agents/executing.md`, "Executing one plan", step 8, do **not** commission a per-PR spec-compliance review or
per-PR user-facing text review; both run once for the whole finished stack at step 11.

## Decision logging

Log every consequential design or implementation choice in `log.md` (inside the
`plan/template-editor-and-shortcut-polish` record) as it happens, prefixed with a scannable `DECISION` label and stating
the alternatives considered.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation — no direct questions, no harness question
prompts, no approval prompts, and no "want me to…?" offers (`plans/AGENTS.md`, "Unattended means no questions").

- Routine implementation forks within agreed scope: choose the option that best fits this plan, its `## Decisions`, and
  the specs, log it as `DECISION` with alternatives considered, and continue. Remove unnecessary planner-invented
  machinery when requested behavior and repository constraints still hold.
- Any material scope expansion, weakened guarantee, omitted required behavior, or unlisted rule change that requires
  maintainer approval under `.agents/spec-compliance-review.md`, "Rules that need the maintainer": push everything that
  is consistent and block via `queue block` (`plans/.agents/executing.md`, "Executing one plan", step 10). A review
  finding or `DECISION` log entry never authorizes an unapproved scope or rule change.
- Things the maintainer should know, effort reassessment, and optional follow-ups go into the delivery report as
  statements, never as questions or blocks.

## Done criterion

The goal is achieved when all three draft PRs exist on GitHub and have passed their `gpt-6.3-astra` (`medium`) review
gates and required validation, all eight kept finding files and their `efforts/user-experience-tweaks/INDEX.md` entries
are removed, this plan's `TODO.md` entry is removed in PR 3, changelog fragments are in place, and the latest
`## Decisions` entry (if any) is satisfied. Running the step 11 whole-stack spec-compliance review, the step 11 holistic
user-facing text review, and delivering the report (including effort reassessment) are the executor's closing steps
(`plans/.agents/executing.md`, "Executing one plan", step 11), not part of the goal itself. Merging belongs to the
landing monitor.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Routing commands

```sh
python3 -B scripts/spec-for \
  crates/gui/farhelm-gui/src/templates/dialog.rs \
  crates/gui/farhelm-gui/src/templates/editor.rs \
  crates/gui/farhelm-gui/src/templates/editor/rows.rs \
  crates/gui/farhelm-gui/src/templates/sequence.rs \
  crates/gui/farhelm-gui/src/session_list/rename.rs \
  crates/gui/farhelm-gui/src/launcher/view/search/start.rs \
  crates/gui/farhelm-gui/src/prompt.rs \
  crates/gui/farhelm-gui/src/focus.rs
```

Affected product parts (each routed separately via `python3 -B scripts/spec-for --part <part>`): `templates`,
`templates-quick-launch`, `keyboard-focus`, `launcher-composer`, `launcher-flow`, `sessions-lifecycle`, `hosts-ui`,
`settings-and-preferences`.

### Must honor

- **Global, security & root principles (`CONTRACT/global.md`, `CONTRACT/security.md`, `INTERNALS.md`,
  `components/CONTRACT.md`):**
  - `R-0GZCQ`: Surface failed `GET /api/launch-catalog` reads in the template editor with a concrete reason and a Retry
    action (on Model, or on Effort when Model is absent), and never let Enter on a clean draft erase a refused Undo's
    status line.
  - `R-KJ5VF`: Present a template's number shortcut consistently across launcher search
    (`launcher/view/search/start.rs`) and the quick switcher / Template launcher (`templates::number_key_name`).
  - `R-48XTJ`: No per-harness or per-provider branches outside the exhaustive dispatch maps.
  - `R-F64VS`, `R-4DGJ9`, `R-SMCM7`, `R-STXSN`: Keep confirmed focus rules intact, do not record a new maintainer
    confirmation for the routine `R-K8WN2` update, and treat product parts as authoritative.
  - `R-N9C6S`, `R-V21EK`, `R-07RYQ`, `R-95RYK`: Isolate and escape every host-supplied value (`HostSentence` /
    `SelectOption::sentence` for host names in `host_select`, catalog read errors, and template names).
- **Hosts, notices, helm queries & preferences (`CONTRACT/hosts-connection.md`, `CONTRACT/hosts-ui.md`,
  `CONTRACT/environments-sandbox-sessions.md`, `CONTRACT/harness-shells.md`, `CONTRACT/notifications-notices.md`,
  `CONTRACT/settings-and-preferences.md`, `crates/farhelm-helm/src/manager/CONTRACT.md`,
  `crates/farhelm-helm/src/launches/CONTRACT.md`, `crates/farhelm-helm/src/ui_channel/CONTRACT.md`,
  `crates/farhelm-helm/src/preferences/CONTRACT.md`):**
  - `R-JWFRY`, `R-QPEP8`, `R-DRFP1`, `R-SKZ9H`, `R-FG2Z5`, `R-YYJ0Y`, `R-SD8RV`: Never point an unavailable host to a
    remedy that does not apply (use `hosts::identity::phase::host_words` + `" — see Hosts"`, and the explicit
    no-identity reason for `Connected { identity: None }`), name hosts by alias where set (`R-SD8RV`), and stay
    consistent with the Hosts panel and launcher.
  - `R-E8CPJ`, `R-43XN2`, `R-8TXJ4`, `R-BJAP4`: Keep session-owned hosts out of the list, leave recipe and place targets
    untouched, and offer no model or effort guidance for a shell.
  - `R-X51GJ`, `R-7RSVJ`, `R-87X6Q`, `R-FG5PA`: Keep Retry as a read-only release-catalog query and keep number-key
    writes on the existing whole-map preference path.
  - `R-A39SS`: Clear the Templates dialog's unassigned-shortcut hint live as soon as the named key or `⚡` acquires a
    usable template in current preferences, except in the already-usable opening criterion 8 describes.
- **Templates, placement & save checks (`CONTRACT/templates.md`, `CONTRACT/launcher-flow.md`,
  `crates/gui/farhelm-gui/src/templates/CONTRACT.md`, `crates/gui/farhelm-gui/src/templates/INTERNALS.md`,
  `crates/farhelm-proto/src/launch/CONTRACT.md`):**
  - `R-N5PTQ`, `R-WZERZ`, `R-JWW47`: Keep session-owned hosts out of `host_select`, keep hosts without a usable install
    identity unselectable, continue matching templates only by usable recorded install identity, and check no launch
    readiness in the editor (`R-JWW47`, whose claim that only a recipe is disabled changes under Must change).
  - `R-867CZ`, `R-TPMHP`, `R-2AMC4`, `R-72V1B`, `R-BKGDB`, `R-V8RAK`, `R-A2R2Q`, `R-JGKYE`, `R-5EZHH`: Keep
    `"Don't switch"` offering only host, destination, and session name; keep incompatible fields visible and blocking
    Save; keep unknown/older model IDs and save-time/apply-time checks unchanged when no catalog is loaded.
  - `R-FFS9P`: Keep `Initial prompt` multi-line (Enter inserts a line break, never saves) and keep escaped read-only
    handling intact.
  - `R-W310D`, `R-1AB5B`, `R-ZMCGP`, `R-MFVYP`, `R-QXHSW`, `R-Y3VFW`: Preserve leave-confirmation focus rules,
    serialized writes, detached-draft handling, and draft preservation on refused saves.
- **Quick launch, shortcuts & launcher (`CONTRACT/templates-quick-launch.md`, `CONTRACT/launcher-composer.md`,
  `CONTRACT/desktop-chrome-and-ui.md`, `crates/gui/farhelm-gui/src/templates/CONTRACT.md`,
  `crates/gui/farhelm-gui/src/templates/INTERNALS.md`, `crates/gui/farhelm-gui/src/launcher/search/CONTRACT.md`):**
  - `R-K4BPH`, `R-DBAH9`, `R-KQ634`, `R-BK6BT`, `R-H3AH3`, `R-TD05W`, `R-QR5S8`, `R-FW585`, `R-S4VRW`, `R-RTA1T`: Keep
    where each shortcut refusal appears unchanged (unbound `⚡` or number keys outside the launcher open Templates with
    a binding hint; a sequence refuses from its own copy of the bindings, `R-H3AH3` / `R-BK6BT`, and the switcher's
    Quick launch row can open Templates after a mark has appeared, `R-TD05W`, so the hint still appears in those
    already-usable openings; inside New refuse below the command field without opening Templates; unavailable templates
    still refuse as before).
  - `R-JPF35`: Keep `KeyMenu`'s options (`No shortcut`, `1`–`9`, `0`), descriptions naming occupants, and accessible
    command names intact while capping height and scrolling.
  - `R-1W0T8`: Show each shortcut only in this platform's form.
  - `R-7Y3X4`, `R-X617Z`, `R-N5DJ6`: Keep launcher start-column template rows non-Tab-stop and consistent with `tl:`
    search.
- **Keyboard focus, sessions & accessibility (`CONTRACT/keyboard-focus.md`, `CONTRACT/sessions-lifecycle.md`,
  `CONTRACT/desktop-chrome-and-ui.md`, `crates/gui/farhelm-gui/src/focus/CONTRACT.md`,
  `crates/gui/farhelm-gui/src/focus/INTERNALS.md`, `crates/gui/farhelm-gui/src/session_list/INTERNALS.md`,
  `crates/gui/farhelm-gui/src/layers/CONTRACT.md`):**
  - `R-R42A3`, `R-PCB77`, `R-ED8A6`: Bring Templates and Rename into alignment with `R-K8WN2` while keeping the
    empty-click property per dialog and leaving unrelated dialogs' opt-out and named remaining gaps intact.
  - `R-EN4P4`, `R-XY93X`, `R-DK175`, `R-JM7S7`, `R-KR9GC`, `R-9K1CK`, `R-RQADB`, `R-MGT79`: Move `Editor`'s
    approval-card return fallback to a neutral `components::return_stop` on the heading so returning from a card over
    the editor never lands on a control where Enter saves or discards; keep focus on **Retry** while retrying a failed
    catalog read; ignore held Enter repeats in one-line fields; reveal `KeyMenu`'s starting item via deferred
    `focus::reveal_control` (which moves no focus, `R-MGT79`) because the focus coordinator does not scroll to a layer's
    start (`R-RQADB`).
  - `R-SA17S`, `R-EQEC0`, `R-29D8Z`, `R-GSGD4`: Keep Rename (and group/quick-launch naming) Tab order, actions, and busy
    Escape handling intact.
  - `R-W4PPP`, `R-A373P`, `R-R6TZG`, `R-4J7VJ`, `R-AVV1M`, `R-VVCRW`, `R-01W00`, `R-VE9DD`, `R-ZXHK1`: Keep `KeyMenu`
    keyboard-scrollable within 720x560 windows, expose all new hints/errors/shortcut labels to assistive technology,
    place launcher template row shortcut and quick-launch labels ahead of the summary so short hover help cannot cut
    them at eight lines (`R-AVV1M`), use paragraph hover help for unavailable host reasons, test layout with the real
    text system, and keep GUI goldens green.

### Must change

All four edits below are routine feature-level alignments in product-part contracts that follow directly from settled
behavior and do not meet any of the three categories in `.agents/spec-compliance-review.md`, "Rules that need the
maintainer":

1. **New rule (`CONTRACT/templates.md`, next to `R-N5PTQ`, ID minted during execution) — PR 1 (follows directly from
   settled behavior):**
   - **Current text:** no current rule.
   - **Proposed summary:**
     `The template editor's Host list shows every ordinary host; one without a usable install identity is unavailable with the reason and cannot be chosen.`
   - **Proposed detail:**
     `Session-owned hosts stay out (R-WZERZ). A saved host whose entry now has an identity mismatch shows that host's name and reason and cannot be chosen again, while templates match only a usable install identity (R-N5PTQ). A saved identity that no listed host has is shown as a previously saved host.`
     (Wire the new PR 1 host-list tests into `enforced_by`.)
2. **`R-1RSBF` (`CONTRACT/templates.md`) — PR 2 (follows directly from settled behavior):**
   - **Current summary:**
     `R-1RSBF: Template saving is explicit; Save is greyed and inert with no unsaved changes and keeps focus after saving.`
   - **Proposed summary:**
     `R-1RSBF: Template saving is explicit (via Save, or a fresh Enter in an editable one-line editor field); Save is greyed and inert with no unsaved changes and keeps focus after saving.`
   - **Current detail:** `There is no autosave.`
   - **Proposed detail:**
     `There is no autosave. A fresh Enter in an editable one-line text field of the template editor triggers Save (doing nothing when there are no unsaved changes or while a write is in flight, and leaving focus in the field after saving); held Enter repeats do nothing, a field shown escaped and read-only (R-FFS9P) takes no Enter, and the multi-line Initial prompt keeps Enter for line breaks.`
     (Add the new Enter-to-save test to `enforced_by`.)
3. **`R-K8WN2` (`CONTRACT/keyboard-focus.md`) — PR 2 (follows directly from settled behavior; record no new maintainer
   confirmation in `spec-lore/HISTORY.md` per `R-SMCM7`):**
   - **Current summary:**
     `R-K8WN2: A primary click on empty space keeps focus on the control in use in the dialogs the detail lists; Rename, tab close, the interrupted card's Replace question and the host update confirmation do not have this rule yet.`
   - **Proposed summary:**
     `R-K8WN2: A primary click on empty space keeps focus on the control in use in the dialogs the detail lists; tab close, the interrupted card's Replace question and the host update confirmation do not have this rule yet.`
   - **Current detail:**
     `The dialogs: the session launcher; Restart with; the dialogs that share the host and Settings installer; the session row and header Stop, Restart, Replace and Delete questions; the Templates dialog's permanent deletion question (R-NNAQK); the bell's Retry now question (R-8P5AM); and the tunnel consent warning.`
     /
     `Known gap: Rename, tab close, the interrupted card's Replace question and the host update confirmation do not have this rule yet. Host Update currently asks no confirmation (R-B6TC1), so that last entry names no dialog today.`
   - **Proposed detail:**
     `The dialogs: the session launcher; Restart with; the Templates dialog and its permanent deletion question (R-NNAQK); the Rename editor (including group and quick-launch naming); the dialogs that share the host and Settings installer; the session row and header Stop, Restart, Replace and Delete questions; the bell's Retry now question (R-8P5AM); and the tunnel consent warning.`
     /
     `Known gap: tab close, the interrupted card's Replace question and the host update confirmation do not have this rule yet. Host Update currently asks no confirmation (R-B6TC1), so that last entry names no dialog today.`
     (Add the new Templates and Rename empty-click tests to `enforced_by`.)
4. **`R-JWW47` (`CONTRACT/launcher-flow.md`) — PR 1 (follows directly from the new host-list rule):**
   - **Current text:** whatever `launcher-recents-and-waits.md` leaves on `main`, including its empty-Recipe-list
     sentences (which stay untouched).
   - **Proposed summary edit:** replace
     `only a recipe whose base the provider cannot run is disabled, and a new environment` with
     `it disables only a recipe whose base the provider cannot run and an existing host without a usable install identity (R-<new>), and a new environment`
     (where `R-<new>` is the host-list rule ID minted in item 1).
   - **Proposed detail edit:** replace
     `a recipe without a built snapshot is offered, and only a recipe whose base the provider cannot run is disabled.`
     with
     `and a recipe without a built snapshot is offered. Only two things are disabled: a recipe whose base the provider cannot run, and a host in Existing host's list without a usable install identity (R-<new>).`
     (Add the new PR 1 host-list tests to `enforced_by`.)

### Concern checklist

- **Root `INTERNALS.md` concern triggers:**
  - `R-3BX7G` (supervisor wire): **No** — GUI-only changes; no helm–supervisor messages or wire types change.
  - `R-6D400` (terminal and agent host wire): **No** — no terminal-host or agent-host protocol or replay changes.
  - `R-RDJKN` (release site and web): **No** — no release-site, updater, or feedback endpoint changes.
  - `R-ZM4W8` (persisted state): **No** — no SQLite schema, stored template JSON, or preferences format changes.
  - `R-QMPWJ` (running sessions): **No** — no changes to running sessions, resumption, or accepted paths.
  - `R-C5698` (installer and updater layout): **No** — no installer, bundle, or updater layout changes.
- **Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):**
  - Wire/protocol/persisted format or default changes: **No**.
  - Restart survival or running-session compatibility: **No**.
  - Installer/updater/Mac bundle/release site: **No**.
  - Agent CLI surface or terminal output: **No**.
  - Outbound connections, credentials, trust decisions, or destructive actions: **No**.
  - Per-harness or per-provider branches outside `AGENTS.md`, "Code rules": **No** (model-suggestion and effort checks
    use the existing `LaunchHarness::uses_custom_catalog()` capability method).
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):**
  - **PR 1 (`retry_catalog`):** `read_model_catalog` (`GET /api/launch-catalog`) is a read-only background fetch already
    issued asynchronously when the first editor opens so the user can edit without waiting for suggestions. Retry
    repeats that read-only fetch while keeping the error line and busy **Retry** button in place and guarding with
    `catalog_loading` so overlapping catalog reads cannot start; no helm mutation or out-of-order reply handling is
    introduced.
  - **PR 2 (Enter-to-save in template editor):** Routes directly through `TemplatesDialog::save_editor` (when dirty),
    which already serializes all dialog writes (`R-MFVYP`), holds inputs read-only, keeps Close/Escape/navigation busy
    until the reply settles, and surfaces refusals in place without closing the dialog.
  - **PR 2 (`KeyMenu`) and PR 3 (labels/hints):** Pure display/scrolling/wording changes; choosing a key still goes
    through the existing serialized `TemplatesDialog::choose_key` write path.

### Execution-time spec review

Run the whole-stack spec-compliance review once at `plans/.agents/executing.md`, "Executing one plan", step 11 (sharded
as `scripts/spec-for --diff` directs), and follow `.agents/spec-compliance-review.md`, "Repeating a review" for any
follow-up repairs. Any unlisted rule change discovered during execution that qualifies under
`.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a block (`queue block`), never resolved
silently.

## Release note

No release note needed.
