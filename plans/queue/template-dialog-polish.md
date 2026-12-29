# Templates dialog visibility, focus, and summaries

This goal file instructs an unattended executing session running in a checkout of `scode/farhelm`. It fixes six
user-experience defects across Save as template, the Templates dialog, template list summaries, the quick-launch naming
dialog, and template refusal messages, shipped as a three-PR linear stack.

Every project file path in this goal file is relative to the root of the checkout the executing session runs in.

## Checkout verification

Your first action is to verify that the nearest Git worktree or jj workspace containing your working directory (a `.git`
file counts as well as a `.git` directory or `.jj` directory; never fall back to an enclosing checkout) is a checkout of
`scode/farhelm`. A checkout matches when any of its remotes points at `scode/farhelm`, compared by host, owner, and
repository name (SSH and HTTPS URLs both match, with or without `.git`).

If the nearest checkout does not match `scode/farhelm`, stop immediately before the resume protocol, write nothing
(including the working log), and report the mismatch.

## Resume protocol

Right after confirming the checkout, resolve the plan's working log record by running
`cargo xtask records path plan/template-dialog-polish` from the checkout root (`plans/.agents/outside-files.md`, "Files
outside the repository"). The working log is `log.md` in the directory that command prints, and `notes/` beside it holds
anything a later holder needs. Never create a working log beside the checkout.

Invoke the `agent-resumeable` skill with that `log.md` path:

- If `log.md` already exists, read it in full and cross-check it against reality (VCS state, open
  `plan/template-dialog-polish/*` PRs on GitHub, and any `## Decisions` section in this plan file, per
  `plans/.agents/executing.md`, "Executing one plan", step 7) rather than starting over.
- If `log.md` does not exist, treat this as a fresh start.

## Execution mode

Explicit **no-workhorse** mode:

- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when this run starts, this explicit no-workhorse choice is the user's express instruction to stop it
  before continuing.
- Same-model, same-effort sub-agents are allowed when they are likely to finish the work sooner without costing quality,
  at your judgment. Concurrent sub-agents that would otherwise conflict may run in separate worktrees or jj workspaces
  whose results you merge back; you still own the `jjstack` stack and every PR.
- The per-PR review gate keeps the exact model and effort demanded under `## Review gate` below (`opus` at `high`
  effort). Any scope reassessment runs at your own model and effort. When a demanded model is unavailable as a native
  sub-agent type, launch it through `scode-harness-shellout`.
- The required planning-system sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (the resume
  check, cold reads of Blocked questions and delivery reports, the whole-stack spec-compliance review at step 11, and
  the final holistic user-facing text review at step 11 on `gemini-4-neon` at `high` effort via Antigravity) are exempt
  from any delegation restriction and are never routed through galaxy-brain.

## Resource watchdog

Right after the resume protocol and before any delegation or heavy workload, start the `scode-build-goal` resource
watchdog so memory and disk stay monitored for the rest of the run:

- **Script and status file.** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Put the status file at `farhelm-plan-template-dialog-polish-watchdog.json` in the parent directory of the
  executing checkout (derived per `scode-build-goal`, "Placing the files"), never inside the
  `plan/template-dialog-polish` record directory.
- **Watched paths and thresholds.** Pass `--path` for the root of the executing checkout, the user's home directory,
  `/tmp`, the directory holding the status file, your session scratch directory, and any worktree or build directory you
  later create on another filesystem (restart the sampler with it added; a removed path is measured at its nearest
  existing parent). Sample every 60 seconds using the script's default alert thresholds (a filesystem under 5 GiB free,
  or under a quarter of its size for one smaller than 20 GiB, or under 10% free while also under 20 GiB; memory,
  including any cgroup limit, under 10% available while also under 4 GiB).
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

Fix six focused template and quick-launch UX defects so refusals stay visible in default-sized windows, newly added
template fields take keyboard focus immediately, template lists show which host and folder or repository each template
targets, the quick-launch naming dialog explains that the session has already started and naming is optional, and
refused templates give grammatically clean, surface-appropriate, actionable explanations.

### Acceptance criteria

1. **Save as template refusal and saving feedback stay in view (`save-as-template-refusal-below-fold.md` — PR 1):**
   - Draw the open `SavePanel`'s refusal (`save-template-error`, `Role::Alert` in warning ink, keeping the plain warning
     line form without a bordered alert or `"Not launched."` per `R-EZ7S8`) and saving status (`Role::Status`,
     `"Saving…"` in ordinary text per `R-QXVGM`) in the launcher's existing pinned messages/notices area below the
     footer (`crates/gui/farhelm-gui/src/launcher/view.rs` and `launcher/view/save.rs`, alongside `save_refusal_line`,
     matching `R-169ME`, `R-E3V4R`, and `R-84YN8`) instead of at the bottom of the scrolling panel checklist. Remove the
     duplicate error block from the bottom of `SavePanel::render`
     (`crates/gui/farhelm-gui/src/templates/save_panel.rs`).
   - While the Save as template panel is open, draw its refusal or `"Saving…"` line first in the launcher's pinned
     messages/notices region (after `wait_alert` only, keeping any open-question source warning above the scrolling
     region in `footer_band` per `R-6DWQA`), and request `.notices_from_start()` for one draw when a new refusal or
     saving status appears (as `reveal_wait` does, accounting for `R-6A4K7`), so an earlier pinned message or scroll
     position cannot hide it and the user can still scroll the region afterward.
   - Do not add scroll-measurement machinery for the error line and do not scroll the body away from the bottom Save
     button on save start or refusal. Verify in a 1100x760 layout test whether adding the pinned notice causes the
     taller footer to cover part of `save-template-name` right after opening; if it does, call `focus::reveal_control`
     on the name field's handle once after layout without moving focus (`R-1AA63`), only while `save-template-name` has
     focus.
   - Add a 1100x760 layout test covering a local refusal (e.g., spaced or taken name pressed via Enter right after
     opening), a helm-refused save, and a refusal arriving while a source warning and another message are already pinned
     and the notices region is scrolled down, asserting `save-template-error` sits inside the visible dialog viewport
     (and `save-template-name` stays unobstructed). Also add a minimum-window-size test with a long launch failure
     showing and its messages scrolled to the end, verifying a refused template save starts visible (`R-0GZCQ`,
     `R-VE9DD`).
   - Update `R-THAAP` (`CONTRACT/templates.md`) and record its maintainer confirmation in `spec-lore/HISTORY.md`
     (`R-SMCM7`) per `## Spec compliance`.
2. **Templates dialog refusals and status stay pinned in view (`refused-template-save-reason-hidden.md` — PR 1):**
   - In `TemplatesDialog::render` (`crates/gui/farhelm-gui/src/templates/dialog.rs`), move `templates-write-refused`,
     `templates-editor-status` (when not already mounted inside `templates-undo-notice`), and `templates-unavailable`
     out of the scrolling `body` and into `DialogFrame::notices` alongside `templates-undo-notice`.
   - Order every message in the notices region by when it appeared, the Undo offer included (`R-F116A`, `R-DP1WE`,
     `R-0GZCQ`, `R-73S9R`): a new deletion puts `templates-undo-notice` first, and a refusal or status that arrives
     later goes above it. A refused Undo keeps its reason inside `templates-undo-notice` (preserving
     `leave_tests.rs::a_refused_undo_of_a_long_name_scrolls_from_the_keyboard`) and puts that notice first.
   - Request `.notices_from_start()` for one draw whenever any of these newly appears (accounting for `R-6A4K7`), so the
     user can still scroll the region afterward without fighting a repeated reset. Replace the `"Deleted template"`
     `.notices_stop(...)` label with a general label covering every pinned message (e.g., `"Templates messages"`),
     keeping the region keyboard-reachable (`R-W4PPP`).
   - Add a 1100x760 layout test with a scrollable editor (five or more fields, scrolled to Save) verifying that a
     refused Save (e.g. taken name or empty field) and a refused shortcut write render inside the pinned notices above
     the bottom edge of the dialog without further scrolling, and a 720x560 test covering both a refused shortcut write
     while an undo notice and an unavailable-templates message are showing (refusal starts visible at the top) and the
     reverse case of deleting a template while a refusal and the unavailable-templates message are showing
     (`templates-undo-notice` starts visible at the top).
   - Update `R-KRDZQ` (`CONTRACT/templates.md`) per `## Spec compliance`.
3. **Adding a field in the Templates editor focuses the new field (`added-template-field-not-focused.md` — PR 1):**
   - In `Editor::add` (`crates/gui/farhelm-gui/src/templates/editor.rs`), following the `Editor::replace_name` pattern
     (take `Mark`, call `self.edit(...)`, then call `focus::focus_in_layer`), move focus into the added field's
     first/primary interactive control (which waits for the first drawn frame and scrolls it into view without selecting
     or changing any value, `R-1V9GY`):
     - Text-backed fields (`Command`, `Model`, `Wrapper`, `Resume`, `Prompt`, `Destination`, `Name`, and custom-agent
       `Effort`) focus their `TextInputState`.
     - `Agent` focuses its `Select` (`templates-agent`).
     - `Host` focuses its `Runs on` `RadioGroup` (`Role::Group`), attached directly in `Rows::host` on the `RadioGroup`
       returned by `build_placement_controls` (no changes to `launcher/destination_rows.rs`, since authoring mode always
       returns `runs_on`).
     - Choice fields (`Effort` for built-in/unset agent, `Permissions`, and non-custom `Yolo`) focus their entry control
       using one handle per choice field reused across its `Select` and `RadioGroup` (`Role::Group`) presentations.
     - Custom-agent `Field::Yolo` (which renders a static read-only hint with no interactive control) returns focus to
       `+ Add field` (`self.add_focus`) rather than the row's remove `✕` button.
   - Add a caller-supplied entry focus handle option on `RadioGroup` (matching `Select::focus`) restricted to
     `Role::Group` (with a debug assertion), leaving existing `RadioGroup::report_entry_handle` (for `Role::RadioGroup`,
     where the entry option moves with the choice) separate and cross-referencing the two methods in their doc comments.
   - Add tests verifying that adding `Initial prompt` (and representative text, select, choice, and `Host` fields) by
     keyboard places focus in the newly added field's control so typing or arrow/Space input acts on it directly, does
     not auto-select a choice (`R-1V9GY`), and scrolls the field into view when added above the viewport.
4. **Template summaries show host names and destinations early enough to survive truncation
   (`template-summary-hides-host-and-folder.md` — PR 2):**
   - In `crates/gui/farhelm-gui/src/templates/summary.rs` (`summary::parts`), render:
     - `fields.host` as `Part::Host(display_name(host).raw())` when a non-session-owned host in `hosts` matches
       `install_identity(host) == Some(identity)` (`R-N5PTQ`, `R-WZERZ`, `R-E8CPJ`, `R-FP9RZ`), and
       `Part::Words("Unavailable host")` when no listed host matches.
     - `fields.destination` as `Part::Mono(path)` for a non-empty `TemplateDestination::Folder(path)` (falling back to
       `Part::Words("Folder")` when empty) and `Part::Host(repo)` for a non-empty `TemplateDestination::Github(repo)`
       (falling back to `Part::Words("Destination")` when empty).
   - Order the summary so `unavailable_permission_label` stays first, followed immediately by launch kind, agent type,
     placement (`target`, `recipe`, `host`), and `destination`, moving `"Initial prompt"` after `destination` (so
     `"Initial prompt · Agent launch · Claude · "` does not push host and folder off a 260px row while still honoring
     `R-FFS9P`), followed by the remaining fields.
   - Where `summary.rs` renders a legacy recipe-only template (`fields.recipe`), use `environment_ui.rs` rather than
     inline `"New sandbox · "` wording (`R-C2J4H`).
   - Update `summary_tests.rs` (and any other test or GUI golden asserting summary strings) and inspect/refresh any
     affected GUI goldens.
5. **Quick-launch naming dialog explains itself (`quick-launch-naming-dialog-unexplained.md` — PR 2):**
   - In `crates/gui/farhelm-gui/src/session_list/rename.rs`, distinguish `Subject::Session { naming: true, .. }` from
     ordinary `Subject::Session { naming: false, .. }`:
     - Heading, accessible title, and footer note: `"Name new session"`.
     - Keep the existing `RenameSession` shortcut chip, input placeholder, and input help rather than inventing
       unrequested changes.
     - Show a concise, non-focusable `Role::Label` explanation line (with matching `aria_label`) in the header detail
       area **whether or not the session's row has arrived yet** (`R-4THBT`, not gated on `session_context`, without
       adding a Tab stop or creating a body per `R-NNG26`, `R-F876Z`, and `R-SA17S`): e.g.,
       `"Session started. Type a name, or press Enter or Cancel to keep this one. Turn this off in Settings → Sessions (Name sessions on quick launch)."`
     - Update Cancel and Close tooltips/labels so they make clear that closing does not stop the session (keeping label,
       hover help, and role per `R-NJES0` and `R-XWXS5`, and never promising `"the session stays running"`, since the
       agent may exit on its own while the dialog is open — e.g., Cancel tooltip
       `"Keep this name (doesn't stop the session)"`, Close label `"Close naming"` and tooltip
       `"Keep this name (doesn't stop the session)"`).
     - Keep `"Save"` and `"Cancel"` buttons, Tab order (`R-SA17S`), full initial selection and unchanged-Enter/Escape
       no-op behavior (`R-GSGD4`, `R-57DWE`), and return of focus to the new terminal (`R-Y88B9`).
   - Update `R-HT9A2` (`CONTRACT/sessions-lifecycle.md`) and `R-GSGD4` (`CONTRACT/templates-quick-launch.md`) with the
     exact consolidated summary and detail text under `## Spec compliance`, and add tests in
     `session_list/rename/tests.rs` and `templates/naming_tests.rs`, including a test with the session row absent
     (`R-4THBT`).
6. **Template refusal messages are grammatical, surface-appropriate, and report unreadable recipe lists
   (`template-refusals-garbled-and-unnamed.md` — PR 3):**
   - Refactor `TemplateRefusal` (`crates/farhelm-proto/src/launcher.rs`) with a bounded, smallest-coherent design
     building on `agent-cli-ergonomics.md`:
     - Print `<Field>: <Sentence.>` (still naming the template on every template refusal per `R-94924`, `R-XEKMZ`, and
       `R-KANNM`, never stitching a standalone sentence onto `"its <field> "` or `"<flag> "`). Update
       `TemplateRefusal`'s doc comment so it no longer says `Display` completes `"its {field} ..."`.
     - Make `reason` a small enum: one plain-text variant for the majority of refusal sites, plus structured variants
       ONLY for the sites that genuinely differ between GUI and CLI — agent-scoped model/effort/permissions refusals
       (carrying `LaunchHarness`, the quoted model/effort value where refused so the GUI can isolate it as `Part::Host`
       per `R-N9C6S`/`R-V21EK`, and `LaunchPermission` for permissions), wrong launch kind (agent-fields vs
       command-fields, replacing the `pub const` string matching added by `agent-cli-ergonomics.md`),
       command-declaring-shell/direct-agent (replacing the string matching on `command_agent_refusal` in
       `agent_launch.rs`), unknown host, missing recipe (carrying the recipe name), and missing place (carrying
       `Place`).
     - Keep `refusal.field` as the stable key (`"host"`, `"agent type"`, etc.) so `agent_launch.rs` (`flag_for`,
       `"host"`, `"agent type"`, `R-1Z1R5`, `R-BA5NJ`) continues to match without drift; map `field` to user-facing
       labels only in the GUI formatter.
     - Leave shared reason strings used by other callers (`require_offered`, `RETIRED_CONTAINER_REASON`,
       `CUSTOM_COMMAND_YOLO_REQUIRED`, `command_agent_refusal`, `check_initial_prompt`) intact (`R-1QASV`), rewording at
       the template boundary where needed. Update `template_repository` (`templates/apply.rs`) to return the refused
       text and the app's explanation separately (or an equivalent structured error callers can split) so both the
       editor's Save check (`templates/fields.rs`) and template application build their `HostSentence` from those same
       pieces — keeping the words identical (`R-6BFEX`) while isolating the refused text as its own `Part::Host`
       (`R-N9C6S`, `R-V21EK`).
   - Format GUI refusals (`crates/gui/farhelm-gui/src/templates/apply.rs`, with provider-specific wording and container
     host lookup in `crates/gui/farhelm-gui/src/environment_ui.rs` beside `launch_target_runs` per `R-C2J4H` and
     `R-48XTJ`, reusing `launcher/request.rs::environment_refusal` where it fits):
     - Keep `environment_ui.rs` supplying only the provider-specific words and parts; `templates/apply.rs` adds the
       template name and field label so `settings/CONTRACT.md` stays honest without owning `R-94924`.
     - Return app refusals from `apply.rs` as `Vec<Part>` (not a flat `String` drawn as one `Part::Host`). The app's own
       words are `Part::Words`; the template name, container host name, recipe name, quoted value (model, effort, or
       repository text), and catalog error are each their own `Part::Host` (`R-N9C6S`, `R-V21EK`, `R-07RYQ`). Update
       every `dispatch.rs` refusal caller — including `held_row_refusal` (`dispatch.rs:258`) — to build one
       `HostSentence` from those parts so the GUI never renders `TemplateRefusal`'s CLI `Display`, and update the stale
       comment in `dispatch.rs` saying a refusal goes in whole as host text.
     - Use the GUI's own label helpers so refusals match the controls they refer to: `harness_label`
       (`launcher/draft.rs`), `permission_display` (`permission/words.rs`), real editor/launcher field labels
       (`Agent type`, `Approvals`, `Launch kind` — never the nonexistent `"Launch mode"`), `Agent tab` / `Command tab`,
       the actual missing recipe name, and the container host's name when present in `hosts` (falling back cleanly to
       provider wording in `environment_ui.rs` when absent or host ID 0). Keep stored template JSON unchanged.
     - Give a next-step remedy only where the user can follow it (`R-0GZCQ`, `R-KP0KP`, `R-KANNM`, `R-2YBBH`):
       - In `Restart with` (which holds and hides the Agent/Command tabs per `R-2YBBH`), say that the session's launch
         kind can't change instead of `"Switch to the Agent tab."`
       - Suggest changing the form (switching to the Agent or Command tab, or choosing Existing host under Runs on) ONLY
         when the conflicting launch kind or environment comes from the draft as it was before the batch. When the
         refused template itself or an earlier template in the same batch sets the conflicting launch kind or
         recipe/environment (including a single template setting both a recipe/environment and a non-`~` folder per
         `R-43XN2`, where the formatter can key on `field == "folder"`), say which templates' choices conflict or tell
         the user to change the template in Templates.
   - Keep CLI refusals (`TemplateRefusal`'s `Display` and `crates/farhelm-helm/src/agent_launch.rs`) in command-line
     spelling: preserve the landed `agent-cli-ergonomics.md` CLI remedies and tests for wrong launch kind and
     undeclarable command agents (now driven by the structured `TemplateRefusal::reason` variants instead of `pub const`
     string matching), fix the remaining garbled or unnamed CLI template refusals (stitched sentences, missing recipe
     name, missing place worded generically or via an exhaustive method on `Place` per `R-0GR9Q`/`R-H9ZJQ`, and
     `harness_word`/`permission.wire_word()` on agent-scoped refusals), keep the `--agent grok-build` hint working once
     `reason` is an enum (`R-BA5NJ`), and preserve `R-1Z1R5` and `R-64YSH`.
   - In `crates/gui/farhelm-gui/src/templates/dispatch.rs` and `apply.rs`, replace `known_recipes: &'a [String]` in
     `apply::Context` with `recipes: Result<&'a [String], &'a str>` (listed names or the helm's read error; map the
     unreachable `Recipes::Loading` arm to the existing `LOADING_RECIPES` text if needed, with no extra `Loading` state
     or dedicated `Loading` test). Keep handing `apply_template` an empty slice `&[]` when the catalog is unreadable and
     word the catalog error from the fold's missing-recipe refusal variant (with the catalog error as its own
     `Part::Host`), so `R-DSP39` evaluation order and held-host refusals (`Replace with` / `Restart with`, `R-XWHTV`)
     still win before any recipe-catalog error, and non-recipe templates still apply normally. Remove the stale comments
     in `apply.rs` and `dispatch.rs` saying an unreadable catalog counts as naming no recipe (`R-YAEY1`).
   - Update `R-AZKKN` (`crates/farhelm-proto/src/launch/CONTRACT.md`), `R-64YSH` (`CONTRACT/agent-cli-launch.md`),
     `R-WKNSN` (`crates/farhelm-helm/src/agent_requests/INTERNALS.md`), and `R-6DFVM` (`crates/SHARED/agent-relay.md`)
     per `## Spec compliance`.
   - Update and add tests across `crates/farhelm-proto/src/launcher.rs`, `crates/farhelm-helm/src/agent_launch.rs`,
     `crates/gui/farhelm-gui/src/templates/apply_tests.rs`, `dispatch_tests.rs`, `rows_tests.rs`, and
     `launcher_modes_tests.rs`.
7. **Effort bookkeeping, TODO removal, and changelog fragments:**
   - Remove each resolved finding file under `efforts/user-experience-tweaks/` and its bullet from
     `efforts/user-experience-tweaks/INDEX.md` in the PR that resolves it:
     - PR 1: `save-as-template-refusal-below-fold.md`, `refused-template-save-reason-hidden.md`,
       `added-template-field-not-focused.md`.
     - PR 2: `template-summary-hides-host-and-folder.md`, `quick-launch-naming-dialog-unexplained.md`.
     - PR 3: `template-refusals-garbled-and-unnamed.md`, plus remove this plan's `TODO.md` entry.
   - Leave `efforts/user-experience-tweaks.md` brief untouched (ordinary code plan: do not edit `Status:`, direction,
     decisions, `## Review of ...`, or add new TODOs; reassess the effort in the delivery report per
     `plans/.agents/planning.md`).
   - Add changelog fragments under `releasing/changelog.d/` per `AGENTS.md`, "Changelog fragments".
   - Do not edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/`, and never edit
     `plans/`. In PR 2, consider dropping a brief factual note in `website/docs-notes.d/` pointing out that
     `docs/using/keyboard-shortcuts.mdx` says a quick launch opens the rename dialog, which is now titled
     `"Name new session"`.

## Decisions already made

Do not silently reverse any of these settled decisions:

1. **Focused scope (user triage):** Keep changes focused and unambiguous, dropping out-of-scope polish. Do not change
   stored template JSON or database schema (in particular, do not store host display names inside templates just to name
   a deleted host in a refusal; guide the user to open the template in Templates and choose its host instead).
2. **Product Council principles:** Favor simple, direct UI fixes that surface errors where the user is looking, use
   in-app product terminology rather than internal wire names, and reuse existing dialog/focus components rather than
   inventing parallel mechanisms.
3. **Execution mode & review gate:** Explicit **no-workhorse** mode and Option 1 per-PR review gate (single
   fresh-context reviewer on `opus` at `high` effort with the general charter), unless overridden by a `## Decisions`
   entry.
4. **Save as template refusal and saving status placement (`save-panel-refusal-placement` — confirmed with the
   maintainer):** Pin the open `SavePanel`'s refusal (`save-template-error`) and saving status (`"Saving…"`) in the
   launcher's pinned messages/notices area below the footer (`crates/gui/farhelm-gui/src/launcher/view.rs` and
   `launcher/view/save.rs`, alongside `save_refusal_line`, matching `R-169ME` and `R-E3V4R`), rather than inline under
   the name field or at the bottom of the scrolling panel checklist. Remove the duplicate error block from
   `SavePanel::render`, do not add custom error-line scroll measurement, and do not scroll the body away from the bottom
   Save button on save start or refusal.

## Implementation outline and requirement sources

### Requirement sources

- **User request and settled decisions:** The six findings assigned to `template-dialog-polish` from
  `efforts/user-experience-tweaks/`, the settled triage and maintainer decisions above — including pinning the open
  `SavePanel`'s refusal (`save-template-error`) and `"Saving…"` status in the launcher's existing pinned
  messages/notices area below the footer (`launcher/view.rs`, `launcher/view/save.rs::save_refusal_line`, drawn first
  after `wait_alert` with a one-draw `.notices_from_start()`, avoiding custom error-line height measurement and deferred
  `reveal_bounds` scrolling, never scrolling away from the bottom Save button or on a late helm reply, keeping
  `R-169ME`, `R-E3V4R`, and `R-6DWQA` intact, and using at most one `focus::reveal_control` on the registered name input
  if the taller footer overlaps it while `save-template-name` has focus) — and `efforts/user-experience-tweaks.md` scope
  constraints.
- **Binding repository constraints:** `AGENTS.md` (Code rules, Conventional Commits, Changelog fragments, Tests and
  validation, TODO.md), `plans/AGENTS.md`, `plans/.agents/executing.md`, `website/AGENTS.md` ("Regular changes do not
  edit docs pages"), `.agents/test-authoring.md`, and every rule listed under `## Spec compliance`.
- **Planner-proposed implementation choices (with reuse rationale):**
  - **Reuse `DialogFrame::notices` for Templates dialog refusals:** `TemplatesDialog::render` already mounts
    `templates-undo-notice` in `DialogFrame::notices`. Putting `templates-write-refused`, `templates-editor-status`, and
    `templates-unavailable` into the same pinned notices region, ordering every message (including
    `templates-undo-notice`) by when it appeared (with a refused Undo's reason staying inside `templates-undo-notice`
    and placing that notice first), and requesting `.notices_from_start()` for one draw whenever any of these newly
    appears keeps every new failure or undo offer visible at the top of the 24%-capped region (`R-0GZCQ`, `R-73S9R`,
    `R-F116A`, `R-W4PPP`) with zero changes to `DialogFrame`.
  - **Add a `Role::Group`-only caller-supplied focus handle on `RadioGroup`:** Existing
    `RadioGroup::report_entry_handle` (`components/radio_group.rs:539`, used by `settings/terminal.rs:157`) fills its
    slot while drawing because a `Role::RadioGroup`'s entry option moves with the chosen value, whereas `focus_in_layer`
    needs a handle before the field's first drawn frame (`focus.rs` module docs). Adding a `Select::focus`-style handle
    restricted to `Role::Group` (with a debug assert and cross-referenced doc comments) lets `Editor::add` follow
    `Editor::replace_name` uniformly via `focus::focus_in_layer` without blurring the `Role::RadioGroup` contract.
  - **Reuse `summary::parts`, `hosts::identity::display_name`, `templates::apply::install_identity`, and
    `environment_ui.rs`:** All four template lists (Templates dialog, quick switcher, Cmd+J, launcher `tl:` search)
    already call `summary::parts` with the live `hosts` slice.
  - **Reuse `RenameEditor` header `detail` (`DialogFrame::heading_control`) for naming-mode explanation:** Putting the
    one-line explanation inside the existing header detail area independent of row availability (`R-4THBT`) keeps
    `RenameEditor` body-less on ordinary quick launches (`R-NNG26`), preserves `R-SA17S` Tab order, and avoids
    introducing a separate dialog type (`R-29D8Z`).
  - **Bounded structured `TemplateRefusal` + `Vec<Part>` GUI formatter + `environment_ui.rs`:** `TemplateRefusal` is an
    in-process Rust type (not wire-serialized) shared by `farhelm-gui` and `farhelm-helm::agent_launch`. Keeping
    `reason` as a small enum (plain text plus only the handful of surface-divergent variants, replacing the `pub const`
    matching introduced by `agent-cli-ergonomics.md`) avoids an unnecessary 30-variant refactor while preventing a
    second validation path (`R-AZKKN`). Returning `Vec<Part>` from `apply.rs` isolates every host value (including
    quoted model, effort, and repository text) in `HostSentence` (`R-N9C6S`, `R-V21EK`, `R-07RYQ`) and keeps
    provider-only wording inside `environment_ui.rs` (`R-C2J4H`, `R-48XTJ`) while keeping template name and field label
    in `templates/apply.rs` (`R-94924`).

### Existing mechanisms reused

- Launcher pinned messages/notices area below the footer (`launcher/view.rs`,
  `launcher/view/save.rs::save_refusal_line`) and `DialogFrame::notices`, `DialogFrame::notices_stop`,
  `DialogFrame::notices_from_start` (`crates/gui/farhelm-gui/src/components/dialog.rs`).
- `focus::focus_in_layer`, `focus::reveal_control` (`crates/gui/farhelm-gui/src/focus.rs`).
- `Select::focus` (`crates/gui/farhelm-gui/src/components/select.rs`), `RadioGroup` (`Role::Group`), and
  `Editor::replace_name` (`crates/gui/farhelm-gui/src/templates/editor.rs`).
- `templates::summary::parts`, `templates::apply::install_identity`, `hosts::identity::display_name`,
  `launcher::draft::harness_label`, `permission::words::permission_display`, and `environment_ui`
  (`crates/gui/farhelm-gui/src/environment_ui.rs`) plus `launcher::request::environment_refusal`.
- `session_list::rename::RenameEditor` (`Subject::Session { naming: true, .. }`) and `DialogFrame::heading_control`.
- `farhelm_proto::launcher::apply_template`, `Place::container_host`, and `crate::launcher::request::Recipes`.

### PR slicing and steps

#### PR 1: `plan/template-dialog-polish/01-template-refusal-visibility-and-focus`

1. **`crates/gui/farhelm-gui/src/templates/save_panel.rs`, `launcher/view.rs`, `launcher/view/save.rs`, &
   `templates/save_tests.rs`:**
   - Expose the open `SavePanel`'s current error (`Option<&HostSentence>`) to `Launcher` and render both
     `save-template-error` (`Role::Alert`, plain warning-ink line per `R-EZ7S8`) and a compact `"Saving…"` line
     (`Role::Status`, ordinary text per `R-QXVGM`) in the launcher's pinned messages/notices area below the footer
     (`launcher/view.rs` and `launcher/view/save.rs`), removing the bottom-of-checklist error block from
     `SavePanel::render`.
   - While the Save as template panel is open, draw its refusal or `"Saving…"` line first in the launcher's pinned
     messages/notices region (after `wait_alert` only, keeping any open-question source warning above the scrolling
     region per `R-6DWQA`), and request `.notices_from_start()` for one draw when a new refusal or saving status appears
     (as `reveal_wait` does, mindful of `R-6A4K7`), so an earlier pinned message or scroll offset cannot hide it and the
     user can still scroll the region afterward.
   - Do not scroll the body on save start or refusal; if the 1100x760 layout test shows the taller footer overlapping
     `save-template-name` right after opening, call `focus::reveal_control` on the name field's handle once after layout
     without moving focus (`R-1AA63`), only while `save-template-name` has focus.
   - Add a 1100x760 layout test covering a local refusal (Enter in `save-template-name`), a helm-refused save, and a
     refusal arriving while a source warning and another message are already pinned and the notices region is scrolled
     down, asserting `save-template-error` sits inside the visible dialog viewport and `save-template-name` remains
     unobstructed; also add a minimum-window-size test with a long launch failure showing and its messages scrolled to
     the end verifying a refused template save starts visible (`R-VE9DD`).
2. **`crates/gui/farhelm-gui/src/templates/dialog.rs`, `components/dialog.rs` comment, & `dialog_tests.rs` /
   `editor_tests.rs`:**
   - Move `templates-write-refused`, `templates-editor-status` (when not mounted inside `templates-undo-notice`), and
     `templates-unavailable` into `DialogFrame::notices` alongside `templates-undo-notice`.
   - Order every message in the notices region by when it appeared, the Undo offer included: a new deletion puts
     `templates-undo-notice` first, and a refusal or status arriving later goes above it. A refused Undo keeps its
     reason inside `templates-undo-notice` and puts that notice first. Request `.notices_from_start()` for one draw
     whenever any of these newly appears (mindful of `R-6A4K7`) so the user can still scroll the region. Replace
     `"Deleted template"` on `.notices_stop(...)` with a general label such as `"Templates messages"`.
   - Update the stale comment in `crates/gui/farhelm-gui/src/components/dialog.rs` noting that Templates pins undo,
     refusals, status, and unavailability in `notices`, and update doc comments in `dialog.rs`.
   - Add a 1100x760 layout test with a five-field template scrolled to Save verifying a refused Save and a refused
     shortcut write render inside the visible dialog frame without scrolling further, plus a 720x560 test verifying
     both: (a) a refused shortcut write while an undo notice and an unavailable-templates message are showing stays
     visible at the top of the notices region, and (b) deleting a template while a refusal and the unavailable-templates
     message are showing leaves `templates-undo-notice` visible at the top of the notices region (`R-F116A`, `R-VE9DD`).
3. **`crates/gui/farhelm-gui/src/templates/editor.rs`, `editor/rows.rs`, `components/radio_group.rs`, &
   `editor_tests.rs`:**
   - Add a caller-supplied entry focus handle option on `RadioGroup` (matching `Select::focus`) for `Role::Group` only
     (debug-asserting `Role::Group`), cross-referencing existing `RadioGroup::report_entry_handle` in both doc comments.
   - Store focus handles for non-text template fields in `Editor` / `Rows` (reusing one handle per choice field across
     its `Select` and `RadioGroup` presentations, and attaching the `Host` handle directly to the `RadioGroup` returned
     by `build_placement_controls` in `Rows::host` with no changes to `launcher/destination_rows.rs`).
   - In `Editor::add`, following `Editor::replace_name`, take `Mark`, call `self.edit(...)`, and call
     `focus::focus_in_layer` on the newly added field's first/primary interactive control (falling back to
     `self.add_focus` for custom-agent read-only `Field::Yolo`).
   - Add tests verifying keyboard addition of `Initial prompt`, a text field, `Agent type` (Select), `Effort` /
     `Approvals` (RadioGroup/Select, selecting no value per `R-1V9GY`), and `Host` moves focus directly into the added
     field's control and scrolls it into view.
4. **Spec alignment, history confirmation, bookkeeping & changelog (PR 1):**
   - Update `CONTRACT/templates.md` (`R-THAAP` and `R-KRDZQ`, citing the new PR 1 layout tests in `enforced_by`) per
     `## Spec compliance`.
   - Add a maintainer-confirmation entry in `spec-lore/HISTORY.md` under `## Maintainer-confirmed decisions` citing
     `R-THAAP` (`R-SMCM7`), dated `2026-12-29` (the day the answer was given):
     > `- 2026-12-29 (R-THAAP): the maintainer chose to pin Save as template's refusals and saving status in the launcher's messages area below the footer. At the default window size the old line at the end of the checklist was out of view after Enter in the name field. Source: planning question save-panel-refusal-placement of template-dialog-polish.`
   - Remove `efforts/user-experience-tweaks/save-as-template-refusal-below-fold.md`,
     `efforts/user-experience-tweaks/refused-template-save-reason-hidden.md`,
     `efforts/user-experience-tweaks/added-template-field-not-focused.md`, and their `INDEX.md` entries.
   - Add a `releasing/changelog.d/` fragment (`kind: fixed`).
   - Inspect/update any affected GUI goldens in `crates/gui/farhelm-gui/tests/goldens.txt`.

#### PR 2: `plan/template-dialog-polish/02-template-summaries-and-naming-dialog`

1. **`crates/gui/farhelm-gui/src/templates/summary.rs`, `environment_ui.rs` (if routing legacy recipe-only label), &
   `summary_tests.rs`:**
   - Update `summary::parts(fields, hosts)` to show the matched non-session-owned host's display name (`Part::Host`, via
     `install_identity` + `hosts::identity::display_name`, or `Part::Words("Unavailable host")` when unmatched) and the
     destination value (`Part::Mono(path)` for non-empty `Folder`, `Part::Host(repo)` for non-empty `Github`, with
     `"Folder"` / `"Destination"` fallback if empty).
   - Keep `unavailable_permission_label` first, followed immediately by launch kind, agent type, placement (`target`,
     `recipe`, `host`), and `destination`, moving `"Initial prompt"` after `destination` so host and folder/repo survive
     truncation in narrow lists while still mentioning the initial prompt (`R-FFS9P`). Route legacy recipe-only wording
     through `environment_ui.rs` (`R-C2J4H`).
   - Update `summary_tests.rs` and any affected tests in `rows_tests.rs` / `dialog_tests.rs`.
2. **`crates/gui/farhelm-gui/src/session_list/rename.rs`, `rename/tests.rs`, & `templates/naming_tests.rs`:**
   - Give `Subject::Session { naming: true, .. }` its own heading/accessible title/footer note (`"Name new session"`),
     keep the existing `RenameSession` shortcut chip, input placeholder, and input help, show the non-focusable
     `Role::Label` explanation line in the header detail **whether or not the session's row has arrived yet**
     (`R-4THBT`, `R-NNG26`, `R-F876Z`), and update Cancel/Close tooltips/labels (keeping label, hover help, and role per
     `R-NJES0`, `R-XWXS5`) to clarify that closing does not stop the session while preserving `R-SA17S` Tab order,
     `R-GSGD4`/`R-57DWE` selection/unchanged-Enter semantics, and `R-Y88B9` terminal focus return.
   - Add tests verifying naming-mode copy, accessible labels, Tab order, row-absent rendering (`R-4THBT`), and unchanged
     ordinary Rename mode.
3. **Spec alignment, goldens, bookkeeping & changelog (PR 2):**
   - Update `CONTRACT/sessions-lifecycle.md` (`R-HT9A2`) and `CONTRACT/templates-quick-launch.md` (`R-GSGD4`) with the
     exact consolidated summary and detail text under `## Spec compliance` (adding the new naming-mode test to
     `enforced_by`).
   - Inspect and refresh any affected GUI goldens (`templates-dialog`, `quick-switcher-templates`, `template-launcher`,
     etc.) in `crates/gui/farhelm-gui/tests/goldens.txt`.
   - Remove `efforts/user-experience-tweaks/template-summary-hides-host-and-folder.md`,
     `efforts/user-experience-tweaks/quick-launch-naming-dialog-unexplained.md`, and their `INDEX.md` entries.
   - Add a `releasing/changelog.d/` fragment (`kind: changed`), and optionally add a brief factual note in
     `website/docs-notes.d/` flagging `docs/using/keyboard-shortcuts.mdx` ("opens the rename dialog").

#### PR 3: `plan/template-dialog-polish/03-clear-template-refusals`

1. **`crates/farhelm-proto/src/launcher.rs`:**
   - Refactor `TemplateRefusal` to format as `<Field>: <Sentence.>` (still naming the template on every template
     refusal, never stitching standalone sentences onto `"its {field} "`). Update `TemplateRefusal`'s doc comment so it
     no longer says `Display` owns the opening and `field`/`reason` complete `"its {field} ..."`.
   - Make `reason` a small enum: a plain-text variant for most sites, plus structured variants only for the sites that
     differ between GUI and CLI — agent-scoped model/effort/permissions refusals (carrying `LaunchHarness`, the quoted
     model/effort text where refused so the GUI isolates it as `Part::Host`, and `LaunchPermission` for permissions),
     wrong launch kind (replacing the `pub const` kind-mismatch strings introduced by `agent-cli-ergonomics.md`),
     command-declaring-shell/direct-agent, unknown host, missing recipe with its name, and missing place with `Place`.
     Keep `refusal.field` as the stable key (`"host"`, `"agent type"`, etc.). Keep shared reason strings used by other
     callers (`require_offered`, `RETIRED_CONTAINER_REASON`, `CUSTOM_COMMAND_YOLO_REQUIRED`, `command_agent_refusal`,
     `check_initial_prompt`) intact (`R-1QASV`).
   - Have `TemplateRefusal`'s `Display` produce clean CLI wording (wire words, CLI flags/fields, named missing recipes,
     missing place worded generically or via an exhaustive method on `Place` per `R-0GR9Q`/`R-H9ZJQ`, never
     `"Agent tab"` or `"Command tab"`).
2. **`crates/gui/farhelm-gui/src/environment_ui.rs`, `templates/apply.rs`, `templates/fields.rs`, &
   `templates/dispatch.rs`:**
   - Put provider-specific refusal wording for missing recipes, missing/disabled places (including container host name
     lookup from `hosts` and fallback when absent or host ID 0), and unreadable recipe catalogs in
     `crates/gui/farhelm-gui/src/environment_ui.rs` beside `launch_target_runs` (`R-C2J4H`, `R-48XTJ`), reusing
     `launcher/request.rs::environment_refusal` where it fits. `environment_ui.rs` supplies only the provider-specific
     words and parts; the template name and field label are added in `templates/apply.rs` (so `settings/CONTRACT.md`
     does not need to claim `R-94924`; if the full sentence were moved there instead, `"R-94924"` would have to be added
     to `settings/CONTRACT.md`'s `implements_rules`).
   - Replace `known_recipes: &'a [String]` in `apply::Context` with `recipes: Result<&'a [String], &'a str>` wired from
     `Recipes::of(collections)` in `dispatch.rs` (mapping the unreachable `Recipes::Loading` arm to `LOADING_RECIPES`).
     Pass `&[]` to `apply_template` when `Err(err)` and render the catalog error from the fold's missing-recipe refusal
     variant so `R-DSP39` and held-field refusals (`R-XWHTV`) keep their priority and non-recipe templates still apply
     normally. Remove the stale comments in `apply.rs` and `dispatch.rs` saying an unreadable catalog counts as naming
     no recipe (`R-YAEY1`).
   - Add one GUI refusal formatter in `templates/apply.rs` returning `Vec<Part>` where the app's words are `Part::Words`
     and the template name, container host name, recipe name, quoted value (model, effort, or repository text), and
     catalog error are each their own `Part::Host` (`R-N9C6S`, `R-V21EK`, `R-07RYQ`). Use `harness_label`,
     `permission_display`, real editor/launcher field labels (`Agent type`, `Approvals`, `Launch kind`, etc.), and mode-
     and batch-appropriate remedies (`R-0GZCQ`, `R-2YBBH`, `R-KP0KP`, `R-KANNM`):
     - In `Restart with`, say the session's launch kind can't change instead of `"Switch to the Agent tab."`
     - Suggest changing the form (a tab, or Existing host under Runs on) ONLY when the conflicting launch kind or
       environment comes from the draft as it was before the batch. When the refused template itself or an earlier
       template in the same batch sets it (including a recipe + non-`~` folder conflict, where the formatter can key on
       `field == "folder"`), say which templates' choices conflict or tell the user to change the template in Templates.
   - Update `template_repository` to return the refused text and the app's explanation separately (or an equivalent
     structured error callers can split). Update both `templates/fields.rs` (the editor's Save check) and
     `templates/apply.rs` to build their `HostSentence` from those same pieces so the words stay identical (`R-6BFEX`)
     and the refused text is isolated as its own `Part::Host` (`R-N9C6S`, `R-V21EK`), adding the `Destination:` prefix
     in the caller.
   - Update every `dispatch.rs` refusal caller — including `held_row_refusal` — to build one `HostSentence` from
     `apply.rs`'s `Vec<Part>` so the GUI never renders `TemplateRefusal`'s CLI `Display`, and update the stale comment
     in `dispatch.rs` saying a refusal goes in whole as host text.
3. **`crates/farhelm-helm/src/agent_launch.rs`:**
   - Replace the `pub const` and `command_agent_refusal` string matching introduced by `agent-cli-ergonomics.md` in
     `flag_refusal` and `apply_templates` with matches on the new structured `TemplateRefusal::reason` variants, keeping
     the landed command-line remedies and their tests intact.
   - Use the non-garbled `TemplateRefusal` CLI formatting for the remaining template and flag refusals (missing recipe,
     missing place, stitched sentences, agent-scoped model/effort/permissions) while keeping the `--agent grok-build`
     hint working on the plain-text variant or finished sentence (`R-BA5NJ`) and preserving `R-1Z1R5` and `R-64YSH`.
     Update `refusals_name_the_template_or_flag_at_fault` if its prefix format changes while keeping its flag-first
     checks and verifying no CLI launch refusal contains `"Agent tab"` or `"Command tab"`.
4. **Spec alignment, tests, bookkeeping, TODO removal & changelog (PR 3):**
   - Update `crates/farhelm-proto/src/launch/CONTRACT.md` (`R-AZKKN`), `CONTRACT/agent-cli-launch.md` (`R-64YSH`),
     `crates/farhelm-helm/src/agent_requests/INTERNALS.md` (`R-WKNSN`), and `crates/SHARED/agent-relay.md` (`R-6DFVM`)
     per `## Spec compliance`.
   - Update existing refusal assertions and add targeted tests in `crates/farhelm-proto/src/launcher.rs`,
     `crates/farhelm-helm/src/agent_launch.rs`, `crates/gui/farhelm-gui/src/templates/apply_tests.rs`,
     `dispatch_tests.rs`, `rows_tests.rs`, and `launcher_modes_tests.rs` (covering: table comparing GUI vs CLI wording
     with no wire words in GUI and no `"Agent tab"`/`"Command tab"` in CLI, including a case where the remedy depends on
     what the template sets; RTL + hidden-character container host name, Hebrew/RTL model text, and Hebrew/RTL
     repository text each isolated as its own `Part::Host` with no `Part::Words` containing it; `held_row_refusal`
     matching apply wording; `Replace with` held-host winning over an unreadable recipe catalog; `Restart with` command
     session refusing a model template without naming Agent tab; both single-template and two-template sequence
     conflicts for recipe + non-`~` folder and command-kind + model suggesting Templates/conflicting templates rather
     than Existing host or Agent tab; unreadable recipe catalog with and without a recipe template; and garbled-sentence
     regression cases).
   - Remove `efforts/user-experience-tweaks/template-refusals-garbled-and-unnamed.md`, its `INDEX.md` entry, AND this
     plan's `TODO.md` entry.
   - Add a `releasing/changelog.d/` fragment (`kind: fixed`).

### Validation

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, `.agents/validation.md`, and
`.agents/test-authoring.md` (running slow Rust builds and tests on the slot's remote worker or boat when
`cargo xtask records settings` enables them):

- Targeted `cargo nextest` runs via `python3 scripts/record-test-run.py` covering `farhelm-proto` (`launcher`),
  `farhelm-helm` (`agent_launch`, `agent_requests`, `launches`), and `farhelm-gui` (`templates::`,
  `session_list::rename::`, `components::`, `launcher::search_view_tests::`, `launcher::view_tests::`,
  `session_list::quick_switcher::`).
- `cargo clippy -p farhelm-proto -p farhelm-helm -p farhelm-gui --all-targets -- -D warnings` and
  `cargo fmt --all -- --check`.
- `python3 scripts/check-gui-lints.py` and `python3 scripts/check-gui-goldens.py` (inspecting and publishing any
  intentionally changed golden scenes via `scripts/check-gui-goldens.py --update` and `scripts/gui-goldens.py publish`
  per `plans/AGENTS.md`, "Trivial fixes go in the work, not the report").
- `python -B scripts/check-test-sleeps.py` (with the isolated interpreter per `docs/test-sleep-check.md`).
- `python3 -B scripts/spec-for check`, `python3 -B scripts/todo-picker.py check`,
  `python3 releasing/check-changelog.py format`, and `dprint check` on touched Markdown files.
- At step 11 (`plans/.agents/executing.md`, "Executing one plan", step 11): one whole-stack spec-compliance review
  (sharded as `scripts/spec-for` directs) and one holistic user-facing text review (`gemini-4-neon`, `high`, via
  Antigravity) across the whole stack since all three PRs add or modify user-visible text.

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, changing stored template JSON or
database schemas, modifying `DialogFrame`'s layout contract, expanding `TemplateRefusal::reason` into a variant for
every refusal site, altering `apply_template` evaluation order `R-DSP39`, or splitting naming mode out of
`RenameEditor`), run a fresh-context review at your own model and effort with this exact charter:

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
  `plan/template-dialog-polish/*` PRs when resuming — never another plan's PRs, and never rebase onto `main@origin`
  mid-stack or before delivery; see `plans/.agents/executing.md`, "Executing one plan", steps 6, 8, and 11).
- Bookmarks:
  - `plan/template-dialog-polish/01-template-refusal-visibility-and-focus`
  - `plan/template-dialog-polish/02-template-summaries-and-naming-dialog`
  - `plan/template-dialog-polish/03-clear-template-refusals`
- Keep all PRs as drafts; never mark ready and never merge. Restructure a PR in place rather than stacking a fixup PR on
  top (including open PRs from earlier runs of this plan).
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments".
- Never edit `plans/`, `website/src/content/docs/`, or `scripts/docs-shots/`.

## Review gate

Before finishing each PR, run an independent review using a single fresh-context agent on **`opus` at `high` effort**
(launched natively if available, otherwise through `scode-harness-shellout`, which owns the launch mechanics; do not
embed launch commands here). Address its findings before moving on.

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
per-PR user-facing text review; both run once for the whole finished stack at step 11 (spec-compliance review sharded
per `scripts/spec-for`, followed by the holistic user-facing text review on `gemini-4-neon` at `high` effort via
Antigravity).

## Decision logging

Log every consequential design or implementation choice in `log.md` (inside the `plan/template-dialog-polish` record) as
it happens, prefixed with a scannable `DECISION` label and stating the alternatives considered.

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

## Dependencies

Wait for `agent-cli-ergonomics.md` to land (`(after agent-cli-ergonomics.md)` on this plan's queue entry). It gives
command-line launch refusals and agent template writes their own wording and edits `R-6DFVM`, `R-64YSH`, and `R-WKNSN`.
PR 3 here then replaces the refusal constants and string matches it uses in `agent_launch.rs` with structured
`TemplateRefusal::reason` variants, keeping its command-line remedies and their tests while fixing the remaining garbled
or unnamed CLI template refusals and adding the GUI refusal formatter.

Note also that `[in-flight] save-template-recreated-original.md` edits `crates/gui/farhelm-gui/src/templates/dialog.rs`
and `editor.rs` (store observation/detachment vs pinned notices and added-field focus), and
`[in-flight] launcher-yolo-visible-before-enter.md` may refresh entries in `crates/gui/farhelm-gui/tests/goldens.txt`;
those changes address separate concerns and need no `(after ...)` ordering.

## Done criterion

The goal is achieved when all three draft PRs exist on GitHub and have passed their `opus` (`high`) review gates and
required validation, all six finding files and their `efforts/user-experience-tweaks/INDEX.md` entries are removed, this
plan's `TODO.md` entry is removed in PR 3, changelog fragments are in place, and the latest `## Decisions` entry (if
any) is satisfied. Running the step 11 whole-stack spec-compliance review, the step 11 holistic user-facing text review,
and delivering the report (including effort reassessment) are the executor's closing steps
(`plans/.agents/executing.md`, "Executing one plan", step 11), not part of the goal itself. Merging belongs to the
landing monitor.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Routing commands

```sh
python3 -B scripts/spec-for \
  crates/gui/farhelm-gui/src/templates/save_panel.rs \
  crates/gui/farhelm-gui/src/launcher/view.rs \
  crates/gui/farhelm-gui/src/launcher/view/save.rs \
  crates/gui/farhelm-gui/src/templates/dialog.rs \
  crates/gui/farhelm-gui/src/components/dialog.rs \
  crates/gui/farhelm-gui/src/templates/editor.rs \
  crates/gui/farhelm-gui/src/templates/editor/rows.rs \
  crates/gui/farhelm-gui/src/components/radio_group.rs \
  crates/gui/farhelm-gui/src/templates/summary.rs \
  crates/gui/farhelm-gui/src/session_list/rename.rs \
  crates/gui/farhelm-gui/src/templates/apply.rs \
  crates/gui/farhelm-gui/src/templates/fields.rs \
  crates/gui/farhelm-gui/src/templates/dispatch.rs \
  crates/gui/farhelm-gui/src/environment_ui.rs \
  crates/farhelm-proto/src/launcher.rs \
  crates/farhelm-helm/src/agent_launch.rs
```

Affected product parts: `--part templates`, `--part templates-quick-launch`, `--part launcher-composer`,
`--part sessions-lifecycle`, `--part keyboard-focus`, `--part agent-cli-launch`.

### Must honor

- **Global, history & security (`INTERNALS.md`, `CONTRACT/global.md`, `CONTRACT/security.md`,
  `components/CONTRACT.md`):**
  - `R-0GZCQ`, `R-73S9R`: Every failed save, shortcut write, template application, or unreadable recipe catalog surfaces
    a concrete, actionable error that is visible without scrolling (regardless of what else is pinned), and every
    refusal suggests only a next step the user can follow in the current launcher mode and template batch.
  - `R-SMCM7`, `R-F64VS`: Record the maintainer-confirmed `R-THAAP` placement choice in `spec-lore/HISTORY.md` and
    preserve maintainer-confirmed decisions.
  - `R-KJ5VF`: Every template list shares `summary::parts` and displays the same summary.
  - `R-N9C6S`, `R-V21EK`, `R-07RYQ`: Every host-supplied value in a refusal or summary (template name, host name, recipe
    name, quoted model/effort/repository text, catalog error) is its own escaped, left-to-right isolated `HostSentence`
    part — never formatted into an app string or drawn as one `Part::Host`.
- **Templates (`CONTRACT/templates.md`, `CONTRACT/templates-quick-launch.md`, `templates/CONTRACT.md`,
  `templates/INTERNALS.md`):**
  - `R-DSP39`, `R-94924`, `R-P14BV`, `R-XWHTV`, `R-JCMPE`, `R-KP0KP`, `R-KANNM`: Keep template application order (launch
    kind, agent type, rest), all-or-nothing refusal naming both the template and the field (sequences included), no-op
    equality on held fields, and held-field refusals winning before the unreadable recipe-catalog check.
  - `R-XEKMZ`, `R-RTA1T`, `R-XENXN`, `R-QR5S8`, `R-E3M68`, `R-QYKWR`, `R-TZWDV`, `R-95N90`, `R-DP1WE`: Refusals keep
    their lead-ins and places (a switcher pick's names the template and does not start with `"Not launched."`); Save
    panel anchoring, undo timer ownership, and theme tokens stay intact.
  - `R-6BFEX`: The template editor, Save as template, and template application refuse an invalid GitHub repository in
    the exact same words (`template_repository` returns the refused text and explanation separately so both callers
    build the same `HostSentence` words while isolating the refused text as `Part::Host`).
  - `R-N5PTQ`, `R-82KPV`, `R-WZERZ`, `R-E8CPJ`, `R-FP9RZ`: Match template hosts by usable install identity against
    pushed non-session-owned host rows so alias edits appear immediately and session-owned hosts are never named.
  - `R-7TM3J`, `R-42F0M`, `R-3MAZA`, `R-TPMHP`, `R-2FT2A`, `R-FFS9P`, `R-1RSBF`, `R-ZMCGP`, `R-W310D`, `R-F116A`,
    `R-NNAQK`: Keep lists showing names and summaries mentioning initial prompts, editor drafts surviving refused saves,
    and undo/delete behavior intact (with a newly triggered Undo offer appearing at the top of the notices region).
  - `R-DRAAD`, `R-MFVYP`: Saves keep blocking conflicting launcher/dialog actions while in flight.
- **Quick-launch naming & Rename editor (`CONTRACT/templates-quick-launch.md`, `CONTRACT/sessions-lifecycle.md`,
  `session_list/INTERNALS.md`):**
  - `R-6NG9A`, `R-PRE6K`, `R-29D8Z`, `R-57DWE`, `R-Y88B9`, `R-PTJQY`, `R-RQ0T4`: Naming stays a mode of `RenameEditor`
    without holding up startup, leaves the preference and default unchanged, preselects the created name, treats
    unchanged Enter/Escape as no-ops, and returns focus to the new terminal.
  - `R-4THBT`, `R-NNG26`, `R-Q7T27`, `R-XTJN0`, `R-W077Z`, `R-SA17S`, `R-F876Z`, `R-2YBBH`: The naming explanation shows
    even before the session's row arrives, lives in the dialog frame's control header without creating a body or adding
    a Tab stop, preserves Close-first Tab order (`Close`, title, body when shown, `Cancel`, `Save`) with focus starting
    in the title field, keeps `Restart with` holding the launch kind (`R-2YBBH`), and keeps `R-EQEC0`, `R-JV4T2`,
    `R-XRY0V`, `R-SPGRC` (group naming, ordinary Rename, its shortcut, and its save results) unchanged.
- **Launcher, keyboard focus & components (`CONTRACT/launcher-composer.md`, `CONTRACT/session-creation.md`,
  `CONTRACT/keyboard-focus.md`, `launcher/INTERNALS.md`, `prompt/CONTRACT.md`, `components/CONTRACT.md`,
  `focus/CONTRACT.md`):**
  - `R-169ME`, `R-E3V4R`, `R-QXVGM`, `R-EZ7S8`, `R-84YN8`, `R-6DWQA`: Keep the Save as template panel inline in the
    launcher body, its Escape order intact, refusals pinned in the launcher's bounded messages/notices region below the
    footer as a plain warning-ink line without a bordered alert or `"Not launched."` (reachable by Tab after the footer
    actions), `"Saving…"` in ordinary text, and source warnings beside an open question live and in view above the
    scrolling region.
  - `R-V4D20`, `R-FZ5CF`, `R-895Y0`, `R-RW94D`, `R-DK175`: Focus after adding a field goes only through
    `focus::focus_in_layer`.
  - `R-1AA63`, `R-MGT79`, `R-3ZXYP`, `R-RQADB`, `R-4XB1H`, `R-6A4K7`: Reveals use drawn positions, scroll the least
    distance, never steal focus, and do not rely on redraw requests dropped during prepaint.
  - `R-1V9GY`: Adding or focusing a choice field selects no value.
  - `R-W4PPP`, `R-KR9GC`, `R-GN61V`, `R-4QMTF`, `R-KNSJK`, `R-A06TZ`: Keep `DialogFrame`'s pinning and
    keyboard-scrollable notices intact and focus inside dialogs.
  - `R-R6TZG`, `R-4J7VJ`, `R-NJES0`, `R-XWXS5`, `R-VE9DD`, `R-ZXHK1`: All warning/status text and the naming explanation
    reach assistive technology, changed Close and Cancel controls keep a label, hover help, and a role, layout tests use
    the real text system, and GUI goldens remain inspected and green.
- **Environments, recipes & harnesses (`INTERNALS.md`, `CONTRACT/environments-sandbox-sessions.md`,
  `CONTRACT/launcher-flow.md`, `environment/CONTRACT.md`, `ui_channel/CONTRACT.md`):**
  - `R-48XTJ`, `R-C2J4H`, `R-H9ZJQ`, `R-0GR9Q`: No comparisons of individual agents or providers in shared code; all
    per-provider wording and container host lookups live in `environment_ui.rs` (and CLI missing-place wording is
    generic or an exhaustive method on `Place`).
  - `R-YAEY1`: Never treat an unreadable recipe catalog as an empty list.
  - `R-43XN2`, `R-RHA5A`, `R-3PHWN`: Recipe and place travel together; missing recipes, missing/disabled container
    hosts, and recipes with non-home folders stay inapplicable and name missing recipes by name alone.
- **Shared launch fold & CLI (`farhelm-proto/src/launch/CONTRACT.md`, `CONTRACT/agent-cli-launch.md`,
  `CONTRACT/agent-cli-environments.md`, `agent_requests/CONTRACT.md`, `launches/CONTRACT.md`):**
  - `R-Q9RWS`, `R-4WMR6`, `R-53JY9`, `R-TZYXB`, `R-M72RW`: Keep `apply_template` as the single shared fold with
    unchanged YOLO combining, harness/model reconciliation, and eligibility fold.
  - `R-HVVWM`, `R-RWJSJ`, `R-V8Z4G`, `R-MA7AJ`, `R-D3FC0`, `R-8AECG`, `R-BA5NJ`, `R-1Z1R5`, `R-4FDET`, `R-YHNGN`,
    `R-D3VJ6`, `R-ACPZM`, `R-EPJHB`, `R-PZPBN`: Preserve template-then-flags order, strict spawn host refusal
    (`refusal.field == "host"`), `--agent grok-build` remedy (`refusal.field == "agent type"`), Cursor refusal, command
    refusal of directly integrated agents, agent template-write field naming, and flag-naming refusals.
  - `R-CPHK4`, `R-8WQ9G`, `R-S521F`, `R-BN9KY`, `R-ZZXEG`, `R-6W088`: Keep recipe templates out of agent template verbs,
    confined-agent refusal fixed, and nothing retired from the CLI.
  - `R-1QASV`: Keep shared REST/create refusal strings (`require_offered`, `RETIRED_CONTAINER_REASON`,
    `CUSTOM_COMMAND_YOLO_REQUIRED`, `command_agent_refusal`, `check_initial_prompt`) unchanged for their other callers.
  - `R-MDN9D`, `R-A2R2Q`, `R-CRWGR`, `R-JGKYE`, `R-5EZHH`, `R-TQZ9Q`, `R-4X5BZ`, `R-5XAQR`, `R-BHMV9`, `R-GHG95`: Leave
    save checks, stored template JSON, and helm-supervisor wire messages unchanged.

### Must change

`R-THAAP` is **confirmed with the maintainer** via the settled `save-panel-refusal-placement` decision
(`pin-below-footer`); the remaining seven edits **follow directly from settled behavior** in the six UX findings and
reconcile with `agent-cli-ergonomics.md`. Every edit is an explicit step in its owning PR:

1. **`R-THAAP` (`CONTRACT/templates.md`) + `spec-lore/HISTORY.md`** — **confirmed with the maintainer**
   (`save-panel-refusal-placement` = `pin-below-footer`; PR 1).
   - **Current summary:**
     `Save as template refuses a taken name without overwriting. It warns and refuses when both Host and Destination are checked and their installations differed when the panel opened (R-EJQPF). Enter in the name field saves without launching. Success opens the template in the editor.`
   - **Planned summary:**
     `Save as template refuses a taken name without overwriting. It warns and refuses when both Host and Destination are checked and their installations differed when the panel opened (R-EJQPF). Enter in the name field saves without launching. Refusals and saving status stay pinned in the launcher's notices region below the footer. Success opens the template in the editor.`
   - **Planned detail:** After `"errors preserve the launcher draft"`, add:
     `"Refusals and the saving status appear in the launcher's pinned notices region below the footer so they stay visible without scrolling away from the form (R-169ME, R-E3V4R)."`
   - **`enforced_by`:** Keep existing entries and add the new PR 1 layout tests.
   - **History confirmation (`spec-lore/HISTORY.md`, `R-SMCM7`):** Under `## Maintainer-confirmed decisions`, add:
     `- 2026-12-29 (R-THAAP): the maintainer chose to pin Save as template's refusals and saving status in the launcher's messages area below the footer. At the default window size the old line at the end of the checklist was out of view after Enter in the name field. Source: planning question save-panel-refusal-placement of template-dialog-polish.`
2. **`R-KRDZQ` (`CONTRACT/templates.md`)** — **follows directly from settled behavior** (PR 1).
   - **Current summary:**
     `The Templates dialog's shared header supplies Close, and the whole editor, including its action footer, scrolls within the dialog.`
   - **Planned summary:**
     `The Templates dialog's shared header supplies Close, and the whole editor, including its action footer, scrolls within the dialog. Refusals, the editor's status and a failed template read stay pinned below it.`
   - **Current detail:** _(empty)_
   - **Planned detail:**
     `A save or shortcut change can be refused while the editor is scrolled to its end, so the reason must not depend on the scroll position.`
   - **`enforced_by`:** Keep existing entries and add the new PR 1 layout tests.
3. **`R-HT9A2` (`CONTRACT/sessions-lifecycle.md`)** — **follows directly from settled behavior** (PR 2).
   - **Current summary:**
     `The rename editor's header has the title field with Close (×) on its right. When the row is available, a line below the field shows the agent, host, directory and status with their marks. A body appears for an escaped view of the current title when escaping changes it, for unavailability, for a refusal, or for the waiting message or late result of a rename past the 20-second host reply bound. The footer shows "Rename session", Cancel and Save.`
   - **Planned summary:**
     `The rename editor's header has the title field with Close (×) on its right. When the row is available, a line below the field shows the agent, host, directory and status with their marks. In quick-launch naming mode the header always explains, even before the row arrives, that the session has started, that naming it is optional and where to turn the prompt off (R-GSGD4). A body appears for an escaped view of the current title when escaping changes it, for unavailability, for a refusal, or for the waiting message or late result of a rename past the 20-second host reply bound. The footer shows "Rename session" ("Name new session" in naming mode), Cancel and Save.`
   - **Current detail:**
     `The title field is in the header with Close (×) on its right. When the session's row is available, a line below the field shows the session's agent, host, directory and status with their marks. A body appears when escaping the current session title changes it (showing the current title with invisible and direction-changing characters made visible, per R-07RYQ, so ordinary titles stay uncluttered), for unavailability, for a refusal, or for the waiting message or late result of a rename past the 20-second host reply bound. The footer shows "Rename session", Cancel and Save.`
   - **Planned detail:**
     `The title field is in the header with Close (×) on its right. When the session's row is available, a line below the field shows the session's agent, host, directory and status with their marks. In quick-launch naming mode the header also holds the explanation R-GSGD4 describes. It is plain text with no tab stop, it does not depend on the row, and it does not by itself make a body appear. A body appears when escaping the current session title changes it (showing the current title with invisible and direction-changing characters made visible, per R-07RYQ, so ordinary titles stay uncluttered), for unavailability, for a refusal, or for the waiting message or late result of a rename past the 20-second host reply bound. The footer shows "Rename session", or "Name new session" in naming mode, then Cancel and Save.`
   - **`enforced_by`:** Keep existing entries and add the new naming-mode test.
4. **`R-GSGD4` (`CONTRACT/templates-quick-launch.md`)** — **follows directly from settled behavior** (PR 2).
   - **Current summary:**
     `The naming dialog selects the created name, and a title pushed before the user edits it replaces it, still selected if all of it was; unchanged Enter or Escape sends no rename; the terminal takes no input while it is open.`
   - **Planned summary:**
     `The naming dialog is titled "Name new session", explains that the session has started, naming is optional, and Settings → Sessions ("Name sessions on quick launch") turns it off, and selects the created name; a title pushed before the user edits it replaces it, still selected if all of it was; unchanged Enter or Escape sends no rename; the terminal takes no input while it is open.`
   - **Current detail:**
     `The actual created name is focused and fully selected. If something else renames the session before the user edits the field, the field shows the new title, fully selected if the old one still was. A changed name uses ordinary rename. Closing returns to the new terminal.`
   - **Planned detail:**
     `The dialog is titled "Name new session". A line in its header says that the session has started, that naming it is optional and that **Name sessions on quick launch** in Settings → Sessions turns the prompt off (R-6NG9A). The line is there as soon as the dialog opens, even before the session's row arrives. Closing the dialog never stops the session.`
     (Followed by the existing paragraph unchanged.)
   - **`enforced_by`:** Keep existing entries and add the new naming-mode test.
5. **`R-AZKKN` (`crates/farhelm-proto/src/launch/CONTRACT.md`)** — **follows directly from settled behavior** (PR 3).
   - **Current summary:**
     `Template application is one pure function shared by UI and helm, giving a new launcher state or a refusal naming the field, in launch kind, agent type, rest order.`
   - **Planned summary:**
     `Template application is one pure function shared by UI and helm, giving a new launcher state or a refusal naming the field, in launch kind, agent type, rest order. Each side words the refusal for its own surface.`
   - **Planned detail:** After the existing paragraph, add:
     `The refusal carries the template and the field, and carries the reason as data wherever the two surfaces word it differently. The app words it with the names its forms show. The command line names a refused flag by its flag and a refused template by its name and field, using command-line values where the two surfaces differ (shared reasons kept verbatim, such as a retired agent type's, keep their shared wording). Neither side validates the template a second time. Either may look at what the templates set to choose the next step it suggests.`
   - **`enforced_by`:** Add the PR 3 test comparing GUI and CLI wordings (including one case where the remedy depends on
     what the template sets).
6. **`R-64YSH` (`CONTRACT/agent-cli-launch.md`, detail only)** — **follows directly from settled behavior**, rebased
   onto `agent-cli-ergonomics.md` (PR 3).
   - **Current summary (after `agent-cli-ergonomics.md`):**
     `CLI launches are validated by the same rules as GUI launches. A refused flag or template is named in command-line terms, a template together with its field. Checks on the assembled launch keep the shared field names. Remembered GUI defaults never fill a gap.`
   - **Planned summary:** Unchanged from `agent-cli-ergonomics.md`.
   - **Planned detail:** Before the existing paragraph about remembered permissions, add:
     `The checks and the field at fault are the same as in the app (R-AZKKN). Where the two surfaces spell agent types, permissions, or remedies differently, the command line uses its flags and the values they accept, and a launch refusal never points to a tab; reasons shared verbatim (such as a retired agent type's) keep their shared wording.`
7. **`R-WKNSN` (`crates/farhelm-helm/src/agent_requests/INTERNALS.md`, detail only)** — **follows directly from settled
   behavior**, rebased onto `agent-cli-ergonomics.md` (PR 3).
   - **Current summary (after `agent-cli-ergonomics.md`):**
     ``The helm applies the templates, then the flags, to an empty launcher using the same `apply_template` as the GUI, so the CLI and `tl:` agree. A refused flag or template is named in command-line terms, not the GUI's launcher or tab terms.``
   - **Planned summary:** Unchanged from `agent-cli-ergonomics.md`.
   - **Current detail sentences (after `agent-cli-ergonomics.md`):**
     ``A flag refusal names the flag rather than an unnamed template. For wrong launch kind or an undeclarable command agent, the CLI uses the shared refusal constants and `command_agent_refusal` to phrase the refusal in command-line terms rather than GUI launcher or tab terms.``
   - **Planned detail sentence (replacing those two sentences):**
     `A flag refusal names the flag rather than an unnamed template, in command-line terms rather than the app's launcher or tab terms (R-AZKKN).`
8. **`R-6DFVM` (`crates/SHARED/agent-relay.md`)** — **wording alignment following directly from settled behavior**,
   rebased onto `agent-cli-ergonomics.md` (PR 3; escaping and capping are unchanged, so every participant still
   complies).
   - **Current summary (after `agent-cli-ergonomics.md`):**
     `The agent CLI escapes and caps a refusal before printing it: a shared operation's wording is the UI's except where R-1QASV says otherwise, but bytes may be escaped and the tail cut.`
   - **Planned summary:**
     `The agent CLI escapes and caps a refusal before printing it: a shared operation's wording is the UI's except where R-1QASV or R-64YSH says otherwise, but bytes may be escaped and the tail cut.`
   - **Current detail last sentence (after `agent-cli-ergonomics.md`):**
     `So a shared operation's wording is the UI's (exception: R-1QASV), while the bytes may be escaped and the tail cut.`
   - **Planned detail last sentences:**
     `So a shared operation's wording is the UI's (exception: R-1QASV), while the bytes may be escaped and the tail cut. Template and launch-flag refusals use the command line's own words (R-64YSH).`

### Concern checklist

- **Root `INTERNALS.md` concern triggers:**
  - `R-3BX7G` (supervisor wire): **No** — `TemplateRefusal` is not wire-serialized; no wire message, framing, hello, or
    stored launch changes.
  - `R-6D400` (terminal and agent host wire): **No** — no terminal-host or agent-host wire or checkpoint changes.
  - `R-RDJKN` (release site and web): **No** — no release-site, notice-feed, or feedback-endpoint changes.
  - `R-ZM4W8` (persisted state): **No** — stored template JSON, preferences, schemas, and defaults are unchanged
    (explicitly keeping host display names out of stored templates).
  - `R-QMPWJ` (running sessions): **No** — running sessions and resumed conversations are untouched.
  - `R-C5698` (installer and updater layout): **No** — no installer, updater, Mac bundle, or release-artifact changes.
- **Path-independent concerns (`.agents/spec-compliance-review.md`):**
  1. Older/newer component wire/persisted compatibility or snapshot fixtures: **No** wire or persisted-format changes;
     GUI golden hashes in `crates/gui/farhelm-gui/tests/goldens.txt` are inspected and updated if summary or refusal
     scenes change (`R-ZXHK1`).
  2. Surviving restart of helm, supervisor, or desktop app, or running-session update needs: **No**.
  3. Installer/updater layout, Mac bundle, or release site: **No**.
  4. CLI surface agents are taught, or what an agent sees in its terminal: **Yes** (error text only:
     `farhelm agent create` / `farhelm spawn` template and launch-flag refusals in `agent_launch.rs` fix garbled
     sentences and name missing recipes while keeping CLI flag names and wire spellings and never mentioning GUI tabs) —
     opened `CONTRACT/agent-cli-launch.md` (`R-64YSH`, `R-BA5NJ`), `crates/farhelm-proto/src/launch/CONTRACT.md`
     (`R-AZKKN`, `R-Q9RWS`), and `crates/SHARED/agent-relay.md` (`R-6DFVM`).
  5. Outbound connection, credential flow, trust decision, or destructive action: **No**.
  6. Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": **No** — uses `harness_label` /
     `permission_display`, `environment_ui.rs` exhaustive methods, and generic or `Place`-exhaustive CLI wording
     (`R-48XTJ`, `R-C2J4H`, `R-0GR9Q`, `R-H9ZJQ`).
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):** All touched save/write
  operations (`SavePanel::save`, `TemplatesDialog` saves/shortcut writes, `RenameEditor::save`) already serialize and
  block conflicting navigation/dismissal while in flight (`R-DRAAD`, `R-MFVYP`, `R-SA17S`). Adding a field, rendering
  summaries, pinning notices, and formatting refusals are synchronous local UI operations introducing no new overlap or
  async flow.

### Execution-time spec review

Run the whole-stack spec-compliance review once before delivery per `plans/.agents/executing.md`, "Executing one plan",
step 11 (sharded as `scripts/spec-for` directs), and follow `.agents/spec-compliance-review.md`, "Repeating a review",
for any follow-up fixes. Any rule change not listed under `### Must change` above that qualifies under
`.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block (step 10). Verified local text and
spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.

## Decisions

### 2026-12-29: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-29 (claim b6bfa3).
>
> Should the template dialog work wait for the command-line changes as planned? I recommend adding the missing queue
> dependency on `agent-cli-ergonomics.md` before returning `template-dialog-polish.md` to pending.
>
> For example, when a command template conflicts with a Bash session, the command line can tell the user to choose Bash
> on the Agent tab. There is no tab in the terminal. The command-line plan will point them to the conflicting command
> template or `--command` instead. Building the template changes first risks keeping that unusable advice or losing the
> fix when both plans change the same refusal. The template plan’s Dependencies section requires the command-line plan
> to land first. The queue currently allows the reverse order. The command-line plan is still pending, and its remedies
> and tests are absent from main. The template plan’s third PR expects to preserve those remedies while changing how
> both surfaces identify the reason for a refusal.
>
> Waiting delays the unrelated dialog fixes but lets us check that the command-line advice survives. To ship the dialog
> fixes sooner, split the refusal work into a later plan that waits for the command-line changes. That would require
> revising the agreed three-PR scope. No draft has been pushed.

The maintainer's answer:

Answered by the landing monitor on the maintainer's behalf, under the standing delegation for blocked plans. This isn't
a new product choice. The plan's own Dependencies section already says that `agent-cli-ergonomics` lands first.

**Go ahead now.** `agent-cli-ergonomics` has landed (#7321, #7326, #7329), so nothing is left to wait for. Build all
three PRs as planned, on the latest main.

The third PR must keep the advice that plan added. A command-line refusal about launch options or templates names the
conflicting option or template, and never sends the reader to a tab or button in the app. Check the refusals on main
before changing them, and keep their tests passing unless this plan's own wording changes them.

No dependency line needs adding to the queue, and the scope stays as agreed. Mention this block in the report in a
sentence. It needs no follow-up.
