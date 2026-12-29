# Polish launcher search matching, dropdown focus, and list state across app switches

This goal file instructs an unattended executing session running in a checkout of `scode/farhelm`. It implements ten
verified user-experience improvements in the session launcher and managed-checkout guide from the
`user-experience-tweaks` effort (`efforts/user-experience-tweaks.md`) as a three-PR linear stack of draft PRs:

1. `efforts/user-experience-tweaks/reopen-focused-path-lists.md`
2. `efforts/user-experience-tweaks/app-switch-closes-launcher-search.md`
3. `efforts/user-experience-tweaks/app-switch-resets-launcher-lists.md`
4. `efforts/user-experience-tweaks/search-empty-message-names-missing-control.md`
5. `efforts/user-experience-tweaks/recent-search-misses-words-on-row.md`
6. `efforts/user-experience-tweaks/agent-search-misses-common-names.md`
7. `efforts/user-experience-tweaks/host-search-cannot-find-new-environments.md`
8. `efforts/user-experience-tweaks/sandbox-size-needs-label.md`
9. `efforts/user-experience-tweaks/host-name-clips-state.md`
10. `efforts/user-experience-tweaks/checkout-guide-misdescribes-repository-suggestions.md`

**Executor effort estimate:** `Medium` — ten tightly scoped GUI launcher fixes plus one repository guide paragraph
across three PRs, reusing existing GPUI helpers and unit/view test harnesses, with no protocol, helm, or supervisor
changes.

Every project file path in this goal file is relative to the root of the checkout the executing session runs in.

## Dependencies

This plan runs **after `launcher-recents-and-waits.md` and `launcher-validation-errors.md`** have landed on `main`
(`(after launcher-recents-and-waits.md, launcher-validation-errors.md)`), because those plans edit overlapping
session-launcher files (`launcher/view.rs`, `launcher/view/search.rs`, `launcher/view/model_field.rs`,
`launcher/search.rs`, `launcher/destination_rows.rs`, `CONTRACT/launcher-composer.md`, and `CONTRACT/launcher-flow.md`).
When starting execution, recheck the quoted current rule texts in `CONTRACT/launcher-composer.md` and
`CONTRACT/launcher-flow.md` against `main` before applying the `### Must change` edits.

## Checkout verification

Your first action is to verify that the nearest Git worktree or jj workspace containing your working directory (a `.git`
file counts as well as a `.git` or `.jj` directory; never fall back to an enclosing checkout) is a checkout of
`scode/farhelm`. A checkout matches when any of its remotes points at `scode/farhelm`, compared by host, owner, and
repository name (SSH and HTTPS URLs both match, with or without `.git`).

If the nearest checkout does not match `scode/farhelm`, stop immediately before the resume protocol, write nothing
(including the working log), and tell the caller to start from a checkout of `scode/farhelm`.

## Resume protocol and run files

Right after checkout verification, resolve the plan's working log record by running
`cargo xtask records path plan/launcher-search-and-lists-polish` from the checkout root
(`plans/.agents/outside-files.md`, "Files outside the repository"). Its `log.md` is the working log for this run, and
its `notes/` directory holds anything a later holder needs. Never create a working log beside the checkout.

Invoke the `agent-resumeable` skill on that resolved `log.md` path:

- If `log.md` already exists, read it in full and cross-check it against reality (VCS state, open
  `plan/launcher-search-and-lists-polish/*` PRs on GitHub, and any `## Decisions` section appended to this goal file)
  before resuming where the previous session left off (`plans/.agents/executing.md`, "Executing one plan", step 7).
- If `log.md` does not exist, treat this as a fresh start.

The resource watchdog's status file is not part of the record: place it at
`farhelm-plan-launcher-search-and-lists-polish-watchdog.json` in the parent directory of the executing checkout (derived
per `scode-build-goal`, "Placing the files"), never inside the `plan/launcher-search-and-lists-polish` record directory.
Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath` at run time.

## Execution mode

Run this goal in explicit `no-workhorse` mode:

- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. Because `no-workhorse` was
  explicitly chosen, if `scode-galaxy-brain` is already active when the run starts, this goal file is the user's express
  instruction to stop it before continuing.
- Same-model, same-effort sub-agents are allowed at your judgment when they are likely to finish the work sooner without
  costing quality (running concurrent writers in separate worktrees or jj workspaces and merging the results back when
  they could otherwise conflict). You still own the `jjstack` stack and every PR. Launch sub-agents natively when
  available, or through `$scode-harness-shellout` when a demanded model is unavailable natively.
- The per-PR review gate keeps its demanded model and effort (`gpt-6.3-astra` at `medium` reasoning effort, no skill),
  and scope reassessment runs at your own model and effort.
- The required planning-system sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt from
  any delegation ban and are never routed through galaxy-brain: the resume check, the cold reads of Blocked questions
  and delivery reports, the whole-stack spec-compliance review (`.agents/spec-compliance-review.md`), and the single
  final holistic user-facing text review (`.agents/user-facing-text-review.md`, hard-coded to `gemini-4-neon` at `high`
  effort via Antigravity).

## Resource watchdog

Right after the resume protocol and before any delegation or heavy workload, start the `scode-build-goal` watchdog
(`scripts/watchdog` inside the `scode-build-goal` skill directory, resolved with `realpath` at run time) writing to
`farhelm-plan-launcher-search-and-lists-polish-watchdog.json` in the parent directory of the executing checkout:

- **Watched paths and thresholds.** Pass `--path` for the executing checkout root, the user's home directory, the system
  temp directory, the directory holding the status file, your session scratch directory, and any worktree or build
  directory created on another filesystem (restart the sampler with it added; a removed path is measured at its nearest
  existing parent). Sample every 60 seconds with the script's default alert thresholds (filesystem under 5 GiB free, or
  under a quarter for filesystems smaller than 20 GiB, or under 10% while under 20 GiB; memory including any cgroup
  limit under 10% available while under 4 GiB).
- **Verification.** Before arming the real monitors in each session, prove the delivery mechanism on throwaway status
  files in your scratch directory using `--interval 5`: a sampler with `--synthetic-alert` delivers `ALERT`; killing a
  sampler via the `pid` in its status file reports an exit; a sampler with `--stall-after 2`, watched by its own
  observer armed first, delivers `STALE` within two sample intervals of the missed sample. Stop all throwaway runs
  afterwards.
- **Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool first, then
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the 30-minute maximum timeout. Keep
  both in step whenever either is re-armed or restarted (observer first), then run `watchdog check --status <file>`. An
  expiry notice is routine; a monitor exit is a monitoring failure.
- **Codex.** Arm `watchdog observe --status <file> --exit-on-event` first and `watchdog sample ...` second as two
  separate runs via `skillette-codex-wake-on-exit`, then run `check`. On exit 10, acknowledge and arm a fresh observer;
  on `STALE`, also stop the hung sampler via `wake-on-exit stop`, act on any alert in its `stdout.log`, arm a fresh
  sampler, and run `check`. Stop owned runs only through their handles.
- **Acting on alerts and failures.** On `ALERT`, `WORSE`, or a failing `check` for resource shortage: pause new
  launches, prune owned build caches or worktrees, wait for or stop the offending workload, and resume only once `check`
  passes (if nothing you own can free enough, log a blocker and keep launches paused). On `STALE`, `ERROR`, a monitor
  exit, or `check` failing on heartbeat age or unreadable sources: pause new launches, stop any hung sampler (via its
  handle or the `pid` in the status file) so two never share the status file, restart, and resume only once `check`
  passes; if a restarted sampler dies again before writing a sample or stays unreadable, log a blocker and hold launches
  until the next natural boundary. Run `watchdog check --status <file>` before every new workload launch and at natural
  boundaries.
- **Fallback and lifecycle.** If the harness lacks both delivery mechanisms or verification fails, record that in
  `log.md`, run the sampler as a plain background process, and rely on `check` at launches and boundaries (never poll on
  a timer or lengthen the interval; missing `deno` is a dead monitor pausing launches). Log monitor handles, paths, and
  delivery mechanism in `log.md` and carry watchdog state in handoffs. On resume, if the status file's heartbeat is
  still fresh, stop the earlier session's monitors (via logged handles or the status file's `pid`) before starting
  yours, ignore callbacks from runs you did not arm, and run `check` before the first launch. Stop owned monitors when
  the plan closes.

## Goal and acceptance criteria

Polish launcher dropdown focus, app-switch preservation, composer search matching and empty reasons, sandbox recipe
hover details, closed Host picker wrapping, and the managed-checkout guide's description of repository suggestions —
staying focused on the ten assigned findings without altering unrelated behavior or safety guards.

### Acceptance criteria

1. **Reopen focused Folder and Repository lists on click, and open Repository on Up/Down
   (`reopen-focused-path-lists.md`):**
   - Clicking back into an already-focused editable **Folder** field (`launcher-folder`) or **Repository** field
     (`launcher-repository`) while its dropdown is closed (for example after Escape or an outside click that left focus
     in the field) reopens the dropdown, matching Model's `capture_any_mouse_down` pattern. Reuse `folder_focused`
     (which already opens without clearing text or `folder_list.filtering`) and `open_repository_list` (which already
     checks `Field::Destination`).
   - Reopening Folder or Repository on click preserves the typed path or query and Folder's active filtering state
     (`folder_list.filtering`), and leaves the caret where the click put it, with no automatic row selection and no
     destination change. Guard Folder and Repository list opening/reopening against `hook_save_holds_form` (in addition
     to held destinations) so a read-only field during a Restart setup save never opens a list (`R-5BEXS`).
   - Pressing **Up** or **Down** in **Repository** while its dropdown is closed opens the list (guarded by
     `hook_save_holds_form` and `!self.draft.holds(Field::Destination)`), matching Folder's `folder_arrow` (which
     already opens on Up and Down), and moves the highlight to the first (Down) or last (Up) row when suggestions exist
     (or shows the empty/loading/failed status when none exist).
   - Update `CONTRACT/launcher-flow.md` (`R-ZW3TV`, `R-NE0C2`) and `CONTRACT/checkouts.md` (`R-A5CD9`), listing the new
     tests in `enforced_by`. Leave `crates/gui/farhelm-gui/src/launcher/INTERNALS.md` `R-MN0BY` unchanged. Two comments
     quote `R-NE0C2`'s old words "typing reopens it" (`folder_typed` in `launcher/view/folder_list.rs` and
     `typing_filters_reopens_and_drops_the_highlight` in `folder_list_tests.rs`); cite the rule ID there without the
     quotation. Remove `efforts/user-experience-tweaks/reopen-focused-path-lists.md` and its entry (updating the
     Launcher count) in `efforts/user-experience-tweaks/INDEX.md` in PR 1.

2. **Preserve launcher search results and dropdown lists across app switches (`app-switch-closes-launcher-search.md`,
   `app-switch-resets-launcher-lists.md`):**
   - Share one window-activation focus-guard mechanism across all five launcher controls — **Model** (replacing
     `ModelField::window_left`), **Search**, **Folder**, **Host**, and **Repository** — rather than keeping five
     separate copies. Prefer a single launcher-level `Option<ListControl>` on `Launcher` (since only one control holds
     focus when the window goes inactive), with one draw-time check that clears the recorded control and defers its
     normal leave handler when the window becomes active with focus elsewhere. Comments on the guard cite each control's
     governing rule (`R-BFTM7`, `R-9TKH5`, `R-D5KC3`, `R-NE0C2`, `R-A5CD9`) rather than restating them.
   - When the window loses activation (`!window.is_window_active()` in GPUI's blur listener) and later becomes active
     again with focus still on the same control:
     - **Search:** open results (both wide inline results and narrow popover results), the arrow-picked row
       (`typed_choice`), and any empty-field highlighted recent setup or template (`start_highlight`) stay as they were.
       Enter then acts on that same picked row rather than resetting the highlight or firing the main button.
     - **Folder:** an open folder dropdown and its arrow-highlighted row stay open; a folder dropdown closed with Escape
       before leaving stays closed on return.
     - **Repository:** an open repository dropdown and its arrow-highlighted row stay open; a repository dropdown closed
       with Escape before leaving stays closed on return.
     - **Host:** an open host picker list and its highlighted choice stay open.
     - **Model:** keeps all existing `R-BFTM7` app-switch guarantees (`another_app_and_back_leaves_the_field_as_it_was`
       and `coming_back_to_another_control_leaves_the_field` continue to pass unchanged).
   - **Normal updates while away keep their effect:** An update that changes a list's rows while another app is in front
     still has its usual effect on the highlight (`drop_folder_highlight`, repository history updates, `R-WHFSN`,
     `R-QH32R`). Switching apps by itself has none. Add a test where an open Folder list's history changes while another
     app is in front and verify the list stays open while its highlight drops so Enter does not take a different row.
   - Leaving any of these controls inside the window (Tab, Escape, click outside) still closes its list/results and
     drops its highlight. Returning to the active window with focus on a _different_ control (whether via a click on
     that control or via a programmatic focus move without a click, which delivers no second blur to the previous
     control) still closes the previous control's list/results and settles/clears its state on the first active draw,
     just as `model_field.rs` does today (`R-BFTM7`, `R-2805S`).
   - Update `CONTRACT/launcher-composer.md` (`R-9TKH5`, `R-D5KC3`), `CONTRACT/launcher-flow.md` (`R-NE0C2`),
     `CONTRACT/checkouts.md` (`R-A5CD9`), and `crates/gui/farhelm-gui/src/launcher/INTERNALS.md` (`R-88QMK`), updating
     both summary and detail where listed in `### Must change` and listing the new tests in `enforced_by`. Remove
     `efforts/user-experience-tweaks/app-switch-closes-launcher-search.md` and
     `efforts/user-experience-tweaks/app-switch-resets-launcher-lists.md` and their entries (updating the Launcher
     count) in `efforts/user-experience-tweaks/INDEX.md` in PR 1.

3. **Give honest empty-search reasons when the chosen agent or tab lacks that control
   (`search-empty-message-names-missing-control.md`):**
   - In `crates/gui/farhelm-gui/src/launcher/search.rs::empty_message`, inspect `inputs.tab` and exhaustive
     `LaunchHarness` capability methods (`is_retired()`, `is_shell()`, `offers_model()`, `offers_effort()`) — never
     branching on individual harnesses (`R-48XTJ`) — so empty scoped results do not blame spelling when the chosen agent
     or tab has no such setting (`R-PZ31S`, `R-6HS4Y`, `R-8TXJ4`):
     - `Scope::Model` on the Agent tab when the chosen non-retired, non-shell agent has `!offers_model()` (Grok Build
       2.x): state that this agent has no model choice. **Check this before `inputs.catalog_pending`**, so
       `"Loading models…"` never hides the reason while the catalog is loading; test it with `catalog_pending: true`.
       Keep `"No model matches"` for shells, retired agents, and the Command tab, because `model:` searches every
       agent's catalog and can switch agents there (`R-5N5HH`, `R-GV6GH`, preserving the non-GrokBuild cases of
       `a_model_miss_names_the_model_field_only_where_there_is_one`). Note in PR 2's description why shells keep
       `"No model matches"` for `model:` when deleting the finding file.
     - `Scope::Effort`: on the Agent tab, when the chosen non-retired agent or shell has `!offers_effort()` (OpenCode,
       Grok Build 2.x, Bash, Zsh), state that it has no effort setting (either distinguishing shells via `is_shell()` or
       using one concise sentence that covers both); on the Command tab, state that commands have no effort setting.
       Keep `"No effort matches"` for registered custom agents (which have an Effort field) and keep
       `"Choose an agent first"` for retired agents (`R-6HS4Y`).
     - `Scope::Perms`: on the Command tab, state that YOLO for a command is set in the form below (for example
       `"Set YOLO in the form below for a command."`); on the Agent tab with a shell chosen (`is_shell()`), state that
       shells have no permission setting. A retired agent whose saved Custom flags are shown (`R-P2C21`) keeps
       `"Choose an agent first"` (`R-6HS4Y`, already handled by `needs_harness` and pinned by
       `saved_custom_flags_of_a_retired_agent_hold_back_permission_words`).
   - Update `CONTRACT/launcher-composer.md` (`R-PZ31S`), listing the new tests in `enforced_by`. Remove
     `efforts/user-experience-tweaks/search-empty-message-names-missing-control.md` and its entry (updating the Launcher
     count) in `efforts/user-experience-tweaks/INDEX.md` in PR 2.

4. **Match words shown on recent-setup rows and `~/`-abbreviated paths in search
   (`recent-search-misses-words-on-row.md`):**
   - Under `Scope::Recent` (`recent:`), split the trimmed query on whitespace and require every word (case-insensitive,
     matching raw bytes rather than `<U+XXXX>` escape text so hidden characters never match literal `<u+...>`) to appear
     in a single combined raw lowercase string built from the setup's drawn fields plus stored/abbreviated path and
     custom agent ID:
     - destination as stored (`destination_label`) and with personal home abbreviated via
       `crate::session_list::abbreviate_home`;
     - placement label (`placement.name.raw()` and phase — covering sandbox/container recipe names, `"sandbox"`,
       `"container"`, container host names, and ordinary host names);
     - agent label (`harness_label`), product display name (`harness.display_name()`), `"shell"` when
       `harness.is_shell()` (matching `"Bash shell"` / `"Zsh shell"` drawn by `summary_without_wrapper`), and custom
       agent ID plus current display name — do **not** include non-displayed aliases such as `"terminal"`;
     - **for non-shell setups only (`!selection.harness.is_shell()`):** model ID, effort (known label or custom effort
       text), and effective permission display label (e.g., `"YOLO"`, `"Guarded"`, `"Approve"`, `"Smart approve"`,
       `"Chat"`, `"Custom"`, including default Guarded or omitted Goose/Pi YOLO per `R-K1R78`, `R-CP8PB`);
     - wrapper prefix words (`joined(selection.wrapper_prefix.as_deref())`) and retired `"container"` marker.
   - **Shell setups (`R-8TXJ4`):** A shell setup has no model, effort, or permission to match. Do not append model,
     effort, or `"Default"` permission text for a shell setup, and add a test confirming `recent:default` does not match
     a Bash or Zsh setup.
   - This makes `recent:high`, `recent:yolo`, `recent:<recipe-name>`, `recent:~/src`, and out-of-order multi-word
     queries like `recent:codex widgets` all find matching setups, while preserving `Scope::All` unlabelled separation
     (so bare `high` or `yolo` still does not flood results with recent setups or interfere with `needs_harness`, and
     `R-EYQVX`'s parenthetical `farhelm` ranking rule remains intact). Accepted limitation: multi-word `recent:` queries
     underline nothing in `underline_matches` because it matches the whole query; do not add per-word underlining.
   - For saved folders (`Row::Folder` under `Scope::Folder` and `Scope::All`) and for `Scope::All` recent-setup
     destination matching, also match `crate::session_list::abbreviate_home(&path)` alongside the raw stored path (still
     matching raw bytes, never escaped `<U+...>` text), so typing `~/src` or `folder:~/src` finds a saved folder whose
     drawn path begins with `~/src`.
   - Update the module doc comment at the top of `crates/gui/farhelm-gui/src/launcher/search.rs` (currently "A query is
     never split into words") so it reflects word splitting under `recent:`.
   - Update `recent_setups_match_their_place_agent_and_model` in `search_tests.rs` so it continues to verify unlabelled
     separation and adds explicit coverage for `recent:` matching effort, permission (including default Guarded and
     omitted Goose/Pi YOLO), wrapper, recipe/placement, abbreviated home path, multi-word out-of-order queries,
     non-matching `recent:default` on shell setups, and `folder:~/...` matching.
   - Update `CONTRACT/launcher-composer.md` (`R-EYQVX`), listing the new tests in `enforced_by`. Remove
     `efforts/user-experience-tweaks/recent-search-misses-words-on-row.md` and its entry (updating the Launcher count)
     in `efforts/user-experience-tweaks/INDEX.md` in PR 2.

5. **Match common agent product names and shell words (`agent-search-misses-common-names.md`):**
   - Reuse existing `LaunchHarness::display_name()` (which already returns `"Claude Code"` and `"Muse Code"`, under
     `crates/farhelm-proto/src/launch/CONTRACT.md`) and `LaunchHarness::is_shell()` directly in
     `crates/gui/farhelm-gui/src/launcher/search.rs` — do **not** add a separate `harness::search_aliases` function or
     edit `harness.rs`, `harness/CONTRACT.md`, or `agent_kind/mod.rs` (`R-48XTJ`).
   - Match a built-in harness row by `harness_word(harness)` (substring, as today) **OR** by an exact whole-word /
     whole-phrase alias match (case-insensitive):
     - `harness.display_name().eq_ignore_ascii_case(value)` (matching `"claude code"` and `"muse code"`), or
     - `harness.is_shell() && (lower == "shell" || lower == "terminal")` (matching both Bash and Zsh). Whole-word
       matching prevents fragments (`hel`, `term`, `min`, `mi`, `cod`, `code`) from injecting shells or extra agents
       ahead of folders (`~/src/farhelm`, `~/src/termtest`), efforts (`minimal` on Muse/Pi/OMP, `R-4BWJH`, `R-Z7D9B`,
       `R-50J8Y`), or models (Gemini `min`).
   - In `default_index`, check exact real words (`exact_word()`) across all priority groups first as today, and check
     exact alias matches only when no exact real word matched. That way:
     - a registered custom agent with ID `terminal` still wins on `terminal` (`R-5N5HH`, `R-F64VS`);
     - typing `claude code` offers and preselects `Row::Harness(LaunchHarness::Claude)` instead of falling back to
       `Row::Name("claude code")`;
     - typing `shell` or `terminal` (without a custom agent of that exact ID) offers `Row::Harness(LaunchHarness::Bash)`
       and `Row::Harness(LaunchHarness::Zsh)` under **Shells** with Bash preselected, while still listing any matching
       saved folder;
     - `R-EYQVX`'s parenthetical ranking rule (only applying when a built-in agent matched solely inside parentheses)
       and `R-5N5HH` / `R-1EK0W` tests continue to pass unchanged.
   - Add tests for `claude code`, `muse code`, `shell`, `terminal`, a custom agent with ID `terminal` beating Bash, a
     saved folder named `terminal` still listed alongside the shells, and non-matching fragments `hel` (folder
     `~/src/farhelm`), `term` (folder `~/src/termtest`), and `min` (Effort: Minimal with Muse chosen, and a Gemini
     model).
   - Update `CONTRACT/launcher-composer.md` (`R-EYQVX`, `R-1EK0W`), listing the new tests in `enforced_by`. Remove
     `efforts/user-experience-tweaks/agent-search-misses-common-names.md` and its entry (updating the Launcher count) in
     `efforts/user-experience-tweaks/INDEX.md` in PR 2.

6. **Offer the Host picker's new environments under `host:` search (`host-search-cannot-find-new-environments.md`):**
   - Pass the Host picker's offered new-environment providers (derived from `self.offered_environments(cx)`, empty while
     `hosts` is empty per `R-BN12N`) into `search::Inputs` as `offered_environments: &'a [ProviderKind]`. Do **not**
     pass `LaunchAvailability` into `Inputs`; `draw_search_rows` in `launcher/view/search.rs` already has the `Launcher`
     and reads `launcher.account.settings().ok()` for `ProviderUi(provider).launch_offer_tag(...)`, just as
     `host_picker.rs` does.
   - Add `Row::NewEnvironment(ProviderKind)` (in `Group::Hosts`, listed after ordinary hosts, matching the Host picker's
     order) and match it under `Scope::Host` against `ProviderUi(provider).segment()` (case-insensitively, so
     `host:sandbox`, `host:container`, `host:new`, and `host:` offer the available new environments while `host:local`
     continues to pick the helm-local host). Use `ProviderUi` methods exhaustively (`segment()`, `segment_help()`,
     `launch_offer_tag(account)`, `mark()`) with zero provider comparisons in shared code (`R-48XTJ`).
   - Make `HostChoiceId` and `pick_host_choice` visible (`pub(super)`) in `host_picker.rs`, and pick
     `Row::NewEnvironment(provider)` through `self.pick_host_choice(HostChoiceId::New(provider), window, cx)` so it
     resolves the current `LaunchTarget`, keeps Browse and setup-save guards, calls `pick_environment`, clears the
     search box, closes results, and keeps focus in the search box (`R-P3FVM`, `R-17G3N`, `R-KJ5VF`).
   - Refuse `Row::NewEnvironment(_)` in `held_by_row` identically to `Row::Host` (`Field::Host` -> `"host"`, and refused
     during `browse_pending()`). In `search_row_refusal`, check whether `provider` is still in
     `self.offered_environments(cx)` and return `STALE_ROW` if withdrawn (`R-WHFSN`). `same_search_choice` needs no new
     arm (its `_ => a == b` fallback compares `ProviderKind`), and `search_option_id` keys the row by provider
     (`("new-environment", vec![format!("{provider:?}")])`, `R-SAMRN`, `R-VZ0AB`). Add tests covering `host:sandbox`,
     `host:container`, `host:local`, held-host refusals, and a withdrawn new-environment row returning `STALE_ROW`.
   - Unconditionally add `"crates/gui/farhelm-gui/src/settings"` to `depends` in
     `crates/gui/farhelm-gui/src/launcher/search/CONTRACT.md` (since `launcher/search.rs` and `launcher/view/search.rs`
     use `crate::environment_ui`, owned by `settings/CONTRACT.md`), and verify with `python3 -B scripts/spec-for check`.
   - Update `CONTRACT/launcher-composer.md` (`R-1BKS4`), listing the new tests in `enforced_by`. Remove
     `efforts/user-experience-tweaks/host-search-cannot-find-new-environments.md` and its entry (updating the Launcher
     count) in `efforts/user-experience-tweaks/INDEX.md` in PR 2.

7. **Show sandbox recipe name, CPU, and memory on hover even without a description label
   (`sandbox-size-needs-label.md`):**
   - Update `recipe_choice_help` in `crates/gui/farhelm-gui/src/environment_ui.rs` so it includes the full choice
     sentence (`shown`, carrying recipe name, optional label, and CPU/memory size) in hover help whenever a size is
     present — not only when `recipe.label.is_some() || refusal.is_some()`. Pass `has_size` (true when
     `listing.as_ref().is_some_and(|listing| listing.size.is_some())`) from
     `crates/gui/farhelm-gui/src/launcher/destination_rows.rs`, and `false` from
     `crates/gui/farhelm-gui/src/hosts/add/tensorlake.rs` (where recipe choices do not append a size, `R-QRKZW`).
   - Test both labeled and unlabeled sandbox recipes (confirming hover help on both the open option row and the closed
     Recipe select shows the full recipe name, CPU, and memory) and unlabeled container recipes (confirming no sandbox
     size appears, `R-X40DV`).
   - Remove `efforts/user-experience-tweaks/sandbox-size-needs-label.md` and its entry (updating the Launcher count) in
     `efforts/user-experience-tweaks/INDEX.md` in PR 3.

8. **Wrap the closed Host picker button in New and Clone so long names do not clip state (`host-name-clips-state.md`):**
   - In `crates/gui/farhelm-gui/src/launcher/view/host_picker.rs::host_control`, replace `.h(control_content_height())`
     with `.min_h(control_content_height())`, remove `.truncate()` on the closed Host picker button's label wrapper
     (keeping `flex_1()`, `min_w_0()`, mark, and chevron aligned), and update the stale comment above `content` that
     assumed a clipped single line. No change to `address_line` in `launcher/view.rs` is needed: Restart with and
     Replace with already draw a wrapped multi-line host inside the same `address_line`. This keeps `(Suspended)`,
     `(Stopped)`, and other phase suffixes visible in **New** and **Clone** (`R-YYJ0Y`, `R-MQ2SJ`).
   - Ordinary short host names remain single-line at `ADDRESS_HEIGHT`.
   - Add real-text-system layout bounds tests (alongside `wake_tests.rs::a_long_host_name_leaves_its_phase_on_screen`)
     verifying that New and Clone wrap long host names and long aliases when `(Suspended)` or `(Stopped)` is shown while
     ordinary short names stay on one line.
   - Update `CONTRACT/launcher-composer.md` (`R-YYJ0Y`), listing the new New and Clone layout tests in `enforced_by`.
   - Check GUI goldens (`scripts/check-gui-goldens.py`) and update `crates/gui/farhelm-gui/tests/goldens.txt` via
     `scripts/gui-goldens.py publish` only if an existing rendered golden scene changes intentionally after visual
     inspection (`plans/AGENTS.md`, "Trivial fixes go in the work, not the report").
   - Remove `efforts/user-experience-tweaks/host-name-clips-state.md` and its entry (updating the Launcher count) in
     `efforts/user-experience-tweaks/INDEX.md` in PR 3.

9. **Fix the managed-checkout guide's description of repository suggestions
   (`checkout-guide-misdescribes-repository-suggestions.md`):**
   - In `docs/github-checkouts.md` (currently line 60), replace the paragraph's first three sentences ("Suggestions come
     from ..." through "... `@branch` suffix.") with:
     > Suggestions come from repositories you recently launched as managed checkouts, on any host. Launches an agent
     > requested don't add any. Farhelm doesn't scan host folders or query GitHub for suggestions. You can enter any
     > other repository directly as `owner/repo`, not as a URL or with an `@branch` suffix. This matches
     > `CONTRACT/checkouts.md` (`R-4X34Q`, `R-4F17H`, `R-WX9YP`), `crates/farhelm-helm/src/launches/CONTRACT.md`
     > (`R-HZ6W7`), and `crates/farhelm-helm/src/sessions.rs::github_repositories`.
   - Remove `efforts/user-experience-tweaks/checkout-guide-misdescribes-repository-suggestions.md` and its entry
     (updating the Launcher count) in `efforts/user-experience-tweaks/INDEX.md` in PR 3.

10. **Bookkeeping:**
    - Remove this plan's `TODO.md` entry in PR 3 (the last code PR of the stack).
    - Leave `efforts/user-experience-tweaks.md` untouched (ordinary code plan: do not edit `Status:`, direction,
      decisions, `## Review of ...`, or add new TODOs; reassess the effort and recommend next steps in the delivery
      report).
    - Do not edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/`
      (`website/AGENTS.md`, "Regular changes do not edit docs pages"). Add a brief factual pointer note in
      `website/docs-notes.d/` only if a non-obvious nuance would otherwise be missed during a future docs refresh.

## Decisions already made

Do not silently reverse any of these settled decisions (any later `## Decisions` entry appended to this file wins over
contradicting text below):

- **Focused scope from UX triage:** Implement only the ten verified findings assigned to this plan; drop out-of-scope
  polish and keep changes minimal, clear, and unambiguous.
- **Shared window-activation focus guard:** Share one window-activation focus-guard mechanism across Model, Search,
  Folder, Host, and Repository instead of duplicating `window_left` logic five times; prefer a single launcher-level
  `Option<ListControl>` on `Launcher`.
- **Whole-word agent product-name and shell matching without duplicating names (`R-48XTJ`, `R-5N5HH`, `R-EYQVX`):**
  Reuse `LaunchHarness::display_name()` and `LaunchHarness::is_shell()` directly in `launcher/search.rs` (no new
  `harness::search_aliases` function); match product names (`claude code`, `muse code`) and shell aliases (`shell`,
  `terminal`) only as whole words/phrases, and preselect exact real words/registration IDs before aliases in
  `default_index`.
- **Scope separation and shell exclusion in `recent:` (`R-EYQVX`, `R-8TXJ4`):** Multi-word matching across effort,
  permission, wrapper, and placement/recipe applies under `recent:` (`Scope::Recent`), omitting model, effort, and
  permission for shell setups (`R-8TXJ4`) and omitting non-displayed aliases such as `"terminal"`, while keeping
  unlabelled (`Scope::All`) recent matching separate from effort/permission words so each unlabelled row stays one kind
  of choice and `R-EYQVX`'s parenthetical ranking stays intact. Home-abbreviated `~/` matching applies to both `folder:`
  / saved folders and recent setups without matching `<U+...>` escape text. Multi-word `recent:` queries leaving
  `underline_matches` empty is accepted.
- **Host search includes offered new environments (`R-1BKS4`, `R-48XTJ`, `R-WHFSN`):** Offer the Host picker's new
  environments directly under `host:` as `Row::NewEnvironment(ProviderKind)` (using `offered_environments`,
  `ProviderUi`, `pick_host_choice`, and a `STALE_ROW` check in `search_row_refusal`).
- **Execution mode and review gate:** Explicit `no-workhorse` mode; per-PR review gate Option 4 (single fresh-context
  agent with the general charter on `gpt-6.3-astra` at `medium` reasoning effort, no skill).

## Implementation outline and requirement sources

### Requirement sources

- **User request and settled decisions:** The ten verified findings in `efforts/user-experience-tweaks/` assigned to
  this plan, the effort brief's scope boundaries (`efforts/user-experience-tweaks.md`), and any `## Decisions` entries
  appended to this file.
- **Binding repository constraints:**
  - `AGENTS.md` ("Code rules", "Conventional Commits", "Changelog fragments", "TODO.md and FLAKES.md", "Tests and
    validation"), `plans/AGENTS.md`, `plans/.agents/executing.md`, `.agents/spec-compliance-review.md` ("Short UI
    operations"), `.agents/test-authoring.md`, `.agents/test-evidence.md`, `.agents/validation.md`, and
    `website/AGENTS.md` ("Regular changes do not edit docs pages").
  - Governing spec rules listed in `## Spec compliance` below.
- **Planner-proposed implementation choices (reusing existing mechanisms):**
  - **Single launcher-level app-switch guard (`launcher/view.rs`, `model_field.rs`, `folder_list.rs`, `checkout.rs`,
    `host_picker.rs`, `search.rs`):** Preferred shape: replace `ModelField::window_left: bool` with one
    `window_left: Option<ListControl>` on `Launcher` (naming `Model`, `Search`, `Folder`, `Host`, or `Repository`). A
    blur while `!window.is_window_active()` records that control and returns; a focus event for the same control clears
    it and returns (leaving Escape-closed lists closed); one draw-time check clears it and defers that control's normal
    leave handler if the window is active and focus is on another control. Apply Model's `capture_any_mouse_down`
    focused-click reopen to Folder (`view.rs`, reusing `folder_focused`) and Repository (`checkout.rs`, reusing
    `open_repository_list`), add `hook_save_holds_form` guards to both, and open the closed list in `repository_arrow`
    (`checkout.rs`).
  - **Search matching, empty messages, and `host:` environments (`launcher/search.rs`, `launcher/view/search.rs`,
    `launcher/view/host_picker.rs`):**
    - Match built-in harnesses by `harness_word(h)` (substring) or whole-word `h.display_name()` / shell `"shell"` or
      `"terminal"` (`h.is_shell()`), with `default_index` trying exact real words across all priority groups first and
      exact aliases only as fallback.
    - Reuse `crate::session_list::abbreviate_home` in `launcher/search.rs` for saved folders and recent setups, and
      build one combined raw lowercase string per setup under `recent:` (excluding model, effort, and permission for
      shells).
    - Pass `offered_environments: &[ProviderKind]` into `Inputs`, add `Row::NewEnvironment(ProviderKind)`, render tags
      in `draw_search_rows` from `launcher.account.settings().ok()`, pick via `pick_host_choice(HostChoiceId::New(..))`,
      and check `self.offered_environments(cx)` in `search_row_refusal`.
    - Refine `empty_message` in `launcher/search.rs` using `inputs.tab` and `LaunchHarness` capability methods, checking
      `!offers_model()` before `inputs.catalog_pending`.
  - **Recipe hover help, Host picker wrap, and checkout guide (`environment_ui.rs`, `destination_rows.rs`,
    `hosts/add/tensorlake.rs`, `host_picker.rs`, `docs/github-checkouts.md`):**
    - Generalize `environment_ui::recipe_choice_help` with `has_size: bool` so `destination_rows.rs` shows full name +
      CPU/memory on hover whenever `listing.size.is_some()` and `hosts/add/tensorlake.rs` passes `false`.
    - Update `host_picker.rs::host_control` (`min_h`, no `.truncate()`, updated comment).
    - Replace the repository-suggestion sentences in `docs/github-checkouts.md` with the exact wording in criterion 9.

### PR slicing (3 bite-sized draft PRs, linear stack)

1. **`plan/launcher-search-and-lists-polish/01-dropdown-reopen-and-app-switch`**:
   `fix: keep launcher lists and search open across app switches`
   - Single launcher-level app-switch focus guard across Model, Search, Folder, Host, and Repository (replacing
     `ModelField::window_left`); focused-click reopen for Folder and Repository with `hook_save_holds_form` guards;
     Up/Down open on closed Repository list; GPUI view tests covering `deactivate_window` / `activate_window` (wide and
     narrow search, empty-field `start_highlight`, open and Escape-closed Folder and Repository, open Host, a Folder
     history update while another app is in front, and returning to another control by click or focus move) plus
     focused-click reopen and Repository arrows; spec updates (`R-9TKH5`, `R-D5KC3`, `R-ZW3TV`, `R-NE0C2`, `R-A5CD9`,
     `R-88QMK`, listing new tests in `enforced_by`); delete the 3 finding files and update
     `efforts/user-experience-tweaks/INDEX.md`; changelog fragment.
2. **`plan/launcher-search-and-lists-polish/02-launcher-search-matching`**:
   `fix: improve launcher search matches, empty reasons and host rows`
   - Whole-word `display_name()` and `is_shell()` (`shell`/`terminal`) matching with real-word-first `default_index`,
     `empty_message` missing-control reasons (`!offers_model()` checked before `catalog_pending`), multi-word / full-row
     `recent:` matching (omitting model/effort/permission for shells) + `abbreviate_home` matching for folders and
     recents + module doc update, and `Row::NewEnvironment(ProviderKind)` under `host:` via `pick_host_choice` with
     `STALE_ROW` check; manifest update adding `"crates/gui/farhelm-gui/src/settings"` to `depends` in
     `crates/gui/farhelm-gui/src/launcher/search/CONTRACT.md`; unit and view tests in `search_tests.rs` and
     `search_view_tests.rs`; spec updates (`R-EYQVX`, `R-1EK0W`, `R-1BKS4`, `R-PZ31S`, listing new tests in
     `enforced_by`); delete the 4 finding files and update `efforts/user-experience-tweaks/INDEX.md`; changelog
     fragment.
3. **`plan/launcher-search-and-lists-polish/03-picker-display-and-checkout-guide`**:
   `fix: keep sandbox size, host state and checkout guide accurate`
   - `recipe_choice_help` size-aware hover help (`environment_ui.rs`, `destination_rows.rs`, `hosts/add/tensorlake.rs`),
     closed Host picker button wrapping in New and Clone (`host_picker.rs`), and repository-suggestions correction in
     `docs/github-checkouts.md`; tests covering labeled/unlabeled sandbox and container recipes and real-text-system
     Host picker bounds in New and Clone; spec update (`R-YYJ0Y`, listing new layout tests in `enforced_by`); delete the
     3 finding files and update `efforts/user-experience-tweaks/INDEX.md`; remove this plan's `TODO.md` entry; changelog
     fragment.

### Validation

Choose and record validation per `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, and the applicable
entries in `.agents/validation.md` (using the slot's boats or SSH test worker when configured per
`plans/.agents/outside-files.md`, "The maintainer's settings"):

- Targeted `farhelm-gui` unit and GPUI view tests run through `python3 scripts/record-test-run.py`:
  - PR 1: `launcher::folder_list_tests`, `launcher::checkout_tests`, `launcher::search_view_tests`,
    `launcher::typed_model_tests`, `launcher::view_tests` (covering focused-click reopen, Repository Up/Down, app-switch
    preservation for all five controls, history updates while inactive, and return-to-other-control close).
  - PR 2: `launcher::search_tests`, `launcher::search_view_tests` (covering missing-control empty messages including
    pending catalog, `recent:` multi-word / effort / permission / wrapper / recipe / `~/` matching and shell exclusion
    on `recent:default`, unlabelled separation and `R-EYQVX` parenthetical ranking, `claude code` / `muse code` /
    `shell` / `terminal` whole-word matching, custom agent ID `terminal` precedence, fragment non-matches `hel`/`term`/
    `min`, and `host:sandbox` / `host:container` / `host:local` / held-host and withdrawn-environment refusals).
  - PR 3: `launcher::sandbox_view_tests`, `launcher::environment_view_tests`, `launcher::environment_tests`,
    `launcher::wake_tests`, `hosts::add::tensorlake_tests` (covering sandbox recipe hover help with and without labels,
    and closed Host picker wrapping in New and Clone for long names/aliases and ordinary names).
- `cargo clippy` on affected targets (`-p farhelm-gui`), `dprint check` on edited Markdown,
  `python3 -B scripts/spec-for check`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, and `python -B scripts/check-test-sleeps.py` (when changing Rust tests).
- In PR 3, run `scripts/check-gui-goldens.py` (on a boat when configured) to check whether wrapping the closed Host
  picker changes any rendered golden scene; if it does and the visual diff is intended, update
  `crates/gui/farhelm-gui/tests/goldens.txt` and publish via `scripts/gui-goldens.py publish`.

## Scope reassessment

Before implementing a substantial departure from the outline above, run a fresh-context review at your own model and
effort with the full charter below. Supply the original request, settled decisions, this outline, the current diff, and
the proposed departure (what changed, why it is necessary, and which simpler alternative was ruled out). A new parser,
installation registry, recovery protocol, or compatibility layer can signal such a departure, and so can a new mechanism
that does the job of an existing one or a generalization the outline did not plan. A close reuse-versus-duplication call
that planning did not foresee is a routine fork when every option stays within the agreed scope: decide it after the
reassessment and log it as `DECISION`. Repeated corrective reviews of the same component also require reassessing its
necessity before another repair round. Give any same-model sub-agents bounded units within the outline; unapproved new
mechanisms are outside their task (if discovered mid-unit, leave that part unimplemented and report the dependency at
the sub-agent's report back).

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

## PR discipline, review gate, and unattended execution

- **PR stack (`jjstack`):** Build one linear stack of draft PRs on `main@origin` (or on this plan's own open
  `plan/launcher-search-and-lists-polish/*` PRs when resuming per `plans/.agents/executing.md`, "Executing one plan",
  step 6) with bookmarks `plan/launcher-search-and-lists-polish/01-dropdown-reopen-and-app-switch`,
  `plan/launcher-search-and-lists-polish/02-launcher-search-matching`, and
  `plan/launcher-search-and-lists-polish/03-picker-display-and-checkout-guide`. Never stack on another plan's PRs and
  never rebase onto `main@origin` mid-stack or before delivery; never mark PRs ready or merge; never edit files under
  `plans/`. Within a run, restructure a PR in place rather than stacking a correction on top (including open PRs built
  by an earlier run). Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments".
- **Per-PR review gate (Option 4 — explicit demand):** Before finishing each PR, run a single fresh-context agent with
  the general charter on **`gpt-6.3-astra` at `medium` reasoning effort, no skill** (launched natively when available,
  or through `$scode-harness-shellout`). Supply the checkout root (filled in at run time), the commit range or bookmark
  to review, the private findings file path in your scratch directory, the verbatim text of `.agents/test-authoring.md`
  whenever the PR changes tests or fixtures, and this complete charter:
  > Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against
  > the goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether
  > a simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most
  > severe first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS
  > state. Address every concrete finding before moving on to the next PR. Do NOT run a spec-compliance review or
  > user-facing text review per PR.
- **Whole-stack step 11 reviews:** Once all three PRs pass their per-PR code review gate and the done criterion holds,
  run (`plans/.agents/executing.md`, "Executing one plan", step 11):
  1. One whole-stack spec-compliance review over `<stack-base>..<tip>` per `.agents/spec-compliance-review.md`.
  2. One holistic user-facing text review over `<stack-base>..<tip>` per `.agents/user-facing-text-review.md`
     (hard-coded to **`gemini-4-neon` at `high` effort via Antigravity**), because this stack adds and modifies
     user-visible launcher search wording. Fold accepted wording improvements back into their owning PRs and update
     affected tests.
- **Decision logging and unattended fallback:** Log consequential implementation choices in `log.md` with a scannable
  `DECISION` label and the alternatives considered. Follow `plans/AGENTS.md`, "Unattended means no questions" and
  `plans/.agents/executing.md`, "Executing one plan", step 10 (Blocking): never ask the maintainer anything in
  conversation, not even an optional question or offer of more work. Settle routine implementation forks within agreed
  scope and log them as `DECISION`; block via `queue block` only when remaining work waits on a decision only the
  maintainer can make (such as an unlisted rule change meeting `.agents/spec-compliance-review.md`, "Rules that need the
  maintainer"). Things worth knowing and potential follow-ups belong in the delivery report.

## Done criterion

The goal is complete when all three draft PRs exist in a linear stack on GitHub, every PR has passed its `gpt-6.3-astra`
`medium` per-PR review gate, all ten finding files are deleted from `efforts/user-experience-tweaks/` and removed from
`efforts/user-experience-tweaks/INDEX.md` (with its Launcher count updated), this plan's `TODO.md` entry is removed in
PR 3, all validation checks pass, the whole-stack step 11 spec-compliance review and user-facing text review are
resolved, and any `## Decisions` entry on this plan is satisfied. Delivering the report is the executor's closing step
(`plans/.agents/executing.md`, "Executing one plan", step 11).

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Routing commands

```sh
python3 -B scripts/spec-for \
  crates/gui/farhelm-gui/src/launcher/view.rs \
  crates/gui/farhelm-gui/src/launcher/view/folder_list.rs \
  crates/gui/farhelm-gui/src/launcher/view/checkout.rs \
  crates/gui/farhelm-gui/src/launcher/view/host_picker.rs \
  crates/gui/farhelm-gui/src/launcher/view/search.rs \
  crates/gui/farhelm-gui/src/launcher/view/model_field.rs \
  crates/gui/farhelm-gui/src/launcher/search.rs \
  crates/gui/farhelm-gui/src/launcher/destination_rows.rs \
  crates/gui/farhelm-gui/src/environment_ui.rs \
  crates/gui/farhelm-gui/src/hosts/add/tensorlake.rs \
  docs/github-checkouts.md \
  CONTRACT/launcher-composer.md \
  CONTRACT/launcher-flow.md \
  CONTRACT/checkouts.md \
  crates/gui/farhelm-gui/src/launcher/INTERNALS.md \
  crates/gui/farhelm-gui/src/launcher/search/CONTRACT.md
python3 -B scripts/spec-for --part launcher-composer
python3 -B scripts/spec-for --part launcher-flow
python3 -B scripts/spec-for --part launch-agent-options
python3 -B scripts/spec-for --part checkouts
python3 -B scripts/spec-for --part environments-sandbox-sessions
python3 -B scripts/spec-for --part environments-containers
python3 -B scripts/spec-for --part environments-recipes
python3 -B scripts/spec-for --part keyboard-focus
python3 -B scripts/spec-for --part harness-shells
```

### Must honor

- `INTERNALS.md` `R-48XTJ`, `R-F64VS`, `R-STXSN`: Per-harness and per-provider behavior uses exhaustive capability
  methods (`LaunchHarness::display_name`, `LaunchHarness::is_shell`, `offers_model`, `offers_effort`, `ProviderUi`) with
  no `kind == X`, `matches!`, or wildcard `_` arms in shared code; maintainer-confirmed decisions (`R-5N5HH`, `R-6HS4Y`,
  `R-EYQVX`, `R-PZ31S`, `R-BFTM7`) are preserved; user-visible behavior lives in product parts.
- `CONTRACT/global.md` `R-KJ5VF`: Picking a new environment from `host:` behaves identically to picking it in the Host
  picker, with the same guards and holds.
- `CONTRACT/security.md` `R-07RYQ` and `crates/gui/farhelm-gui/src/components/CONTRACT.md` `R-N9C6S`, `R-V21EK`,
  `R-95RYK`, `R-EC8PY`: Host-supplied text stays escaped as `HostText` / `HostSentence`, and search matches raw stored
  text rather than `<U+XXXX>` escape text.
- `CONTRACT/launcher-composer.md` `R-GRJYD`, `R-BN12N`, `R-WZERZ`, `R-W091R`, `R-T7A0N`, `R-6HS4Y`, `R-5N5HH`,
  `R-CZ78B`, `R-EDRXC`, `R-P3FVM`, `R-17G3N`, `R-ZVB57`, `R-WHFSN`, `R-9XP79`, `R-9RDJC`, `R-BFTM7`: Host picker omits
  session-owned hosts and stays empty before hosts arrive; `host:` honors `R-BN12N`, `R-WZERZ`, and `R-WHFSN`
  (`STALE_ROW` on withdrawn providers); held fields in Replace with and Restart with remain refused; a retired agent's
  saved Custom flags keep `"Choose an agent first"` (`R-6HS4Y`); an exact registration ID (`terminal`) beats an alias
  (`R-5N5HH`); unlabelled search keeps effort/permission words separate and preserves `R-EYQVX`'s parenthetical
  `farhelm` ranking; Model field keeps all `R-BFTM7` guarantees on the shared app-switch guard.
- `CONTRACT/launcher-flow.md` `R-W2PMD`, `R-B0KFE`, `R-Q6GC6`, `R-BMT37`, `R-CHJ9S`, `R-0XVZ2`, `R-N11FS`, `R-MQ2SJ`:
  Host picker and `host:` offer New sandbox and usable New container; folder dropdown highlights no row until an arrow
  moves; wrapping the closed Host picker keeps `(Suspended)` and `(Stopped)` visible before a wake-authorizing press in
  New and Clone (`R-MQ2SJ`).
- `crates/gui/farhelm-gui/src/launcher/INTERNALS.md` `R-V3TH6`, `R-4KRJE`, `R-GTHSB`, `R-0ASCM`, `R-FXEER`, `R-VEBV5`,
  `R-1H5PE`, `R-GHNGD`, `R-MN0BY`: List updates while another app is in front still clear the folder highlight, and a
  recent folder stays bound to its installation (`R-GTHSB`); Repository still reads its list once per opening
  (`R-MN0BY`).
- `crates/gui/farhelm-gui/src/launcher/search/CONTRACT.md` `R-N11WK`, `R-SSYB3` and its `INTERNALS.md` `R-DTNEW`,
  `R-KSDXN`, `R-HVQ8T`, plus `crates/gui/farhelm-gui/src/launcher/model/INTERNALS.md` `R-CE2QH`, `R-0S9JG`: Dismissal
  order, wide/narrow presentation, and model-field internals stay intact.
- `crates/gui/farhelm-gui/INTERNALS.md` `R-SAMRN`, `R-VZ0AB`, `R-1A872`, `R-9CBSD`, `R-VE9DD`, plus
  `crates/gui/farhelm-gui/src/layers/CONTRACT.md` `R-RWZ0K`: Choice-based element IDs for `Row::NewEnvironment`; no
  stale-slot press transfer; in-process app-switch tests and real-text-system layout tests.
- `CONTRACT/keyboard-focus.md` `R-2805S`, `R-P7CB7`, `R-8E0C9`, `R-K8WN2`, `R-R6TZG`, `R-RXA7R`: Switching apps does not
  close or reset open launcher lists or search results; leaving a control or returning to a different control still
  closes them; updated status/help strings stay accessible.
- `CONTRACT/agent-integration.md` `R-5BEXS`: Reopening Folder or Repository on click or arrows respects
  `hook_save_holds_form`.
- `CONTRACT/helm-connection.md` `R-G9KB0`, `R-P2EH0`, `R-QH32R`, `R-XRNS6` and `CONTRACT/sessions-lifecycle.md`
  `R-THAT6`, `R-8885F`, `CONTRACT/session-creation.md` `R-GV6GH`: Stale highlights and presses on changing rows stay
  protected; held results in Restart with and Replace with stay refused; `R-XRNS6` stays intact for Replace with and
  Restart with.
- `CONTRACT/harness-shells.md` `R-8TXJ4`, `CONTRACT/harness-custom.md` `R-DG1QC`, `R-MNKMN`,
  `CONTRACT/launch-agent-options.md` `R-P2C21`, `CONTRACT/harness-grok.md` `R-DGSFQ`, `CONTRACT/harness-opencode.md`
  `R-Y8VWY`, `CONTRACT/harness-pi.md` `R-4BWJH`, `R-CP8PB`, `CONTRACT/harness-omp.md` `R-Z7D9B`,
  `CONTRACT/harness-muse.md` `R-50J8Y`, `CONTRACT/harness-goose.md` `R-K1R78`, `CONTRACT/harness-antigravity.md`
  `R-GXK7M`: Shells have no model, effort, or permission in messages or `recent:` matching; `minimal` stays reachable by
  typing `min`; omitted Goose/Pi permissions match as YOLO; Antigravity (Farhelm) keeps its words separate.
- `CONTRACT/environments-sandbox-sessions.md` `R-X40DV`, `R-DHHS2`, `R-G5A4N`, `R-SM6K2`, `R-8N38Y`, `R-1FQYB`,
  `R-QNERE`, `R-E8CPJ`, `CONTRACT/environments-recipes.md` `R-3PHWN`, `CONTRACT/environments-containers.md` `R-2XF7D`,
  `CONTRACT/tensorlake-hosts.md` `R-QRKZW`, `R-6J06Y`, `CONTRACT/hosts-connection.md` `R-SD8RV`, `R-505C2`,
  `crates/farhelm-helm/src/environment/CONTRACT.md` `R-0GR9Q`, `R-H9ZJQ`, `R-C2J4H`, `R-A4RH6`, `R-P15Y8`, `R-MGEX3`,
  and `crates/farhelm-helm/src/manager/CONTRACT.md` `R-PBV73`, `R-FP9RZ`: Sandbox recipes show full name, CPU, and
  memory on hover even without a label; container-only recipes show no sandbox size; Add host passes `has_size = false`
  and keeps size in its summary; picking a new environment from search keeps existing build/creation flows unchanged.
- `CONTRACT/checkouts.md` `R-H68JG`, `R-4X34Q`, `R-4F17H`, `R-WX9YP`, `crates/farhelm-helm/src/launches/CONTRACT.md`
  `R-HZ6W7`, and its `INTERNALS.md` `R-8RHAP`, `R-V97RC`, `R-4G3AJ`, `R-MBK41`, `R-FHEFS`, `R-SDCQG`: Repository
  suggestions come only from the user's recent managed-checkout launches across all hosts (up to 100 distinct
  repositories, never agent-requested launches, never scanning host folders or querying GitHub);
  `docs/github-checkouts.md` matches these rules; stored history is only read.

### Must change

All edits below are routine feature-level updates that follow directly from the settled UX improvements and existing
app-switch/search contracts; none meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer". Each PR's
spec step also adds the new tests verifying each edited rule to that rule's `enforced_by` list.

- **`CONTRACT/launcher-composer.md` `R-9TKH5` (PR 1 — follows directly from settled behavior):**
  - Current summary:
    `Spaces alone never launch; Escape or an outside click closes results without clearing the query; Enter on a closed nonempty query reopens it, and a separate Enter picks the highlight.`
  - Proposed summary:
    `Spaces alone never launch; Escape or an outside click closes results without clearing the query; Enter on a closed nonempty query reopens it, and a separate Enter picks the highlight. Switching to another app and back leaves the results and the highlight as they were.`
  - Proposed detail addition: append
    `Switching to another app is not leaving the search box. Open results, the picked row and a highlighted recent setup or template stay, subject to normal updates while away (R-WHFSN). Coming back to another control closes them.`
- **`CONTRACT/launcher-composer.md` `R-D5KC3` (PR 1 — follows directly from settled behavior):**
  - Current summary:
    `The host picker is a single-choice keyboard list (arrows, Home and End browse, Enter or Space choose, typeahead, Escape closes unchanged); Enter on the closed field launches.`
  - Proposed summary:
    `The host picker is a single-choice keyboard list (arrows, Home and End browse, Enter or Space choose, typeahead, Escape closes unchanged); Enter on the closed field launches. Switching to another app and back leaves an open list and its highlight as they were.`
  - Proposed detail addition: append
    `Switching apps by itself changes nothing, though updates while away keep their usual effect. Coming back to another control closes the list.`
- **`crates/gui/farhelm-gui/src/launcher/INTERNALS.md` `R-88QMK` (PR 1 — follows directly from settled behavior):**
  - Current summary:
    `In the host picker, Up, Down, Home and End browse without committing, Enter or Space picks, Escape, a press outside or focus leaving close without a choice, and Enter on the closed picker presses the main action under the choice controls' Enter rule (a held Enter never launches).`
  - Proposed summary:
    `In the host picker, Up, Down, Home and End browse without committing, Enter or Space picks, Escape, a press outside or focus leaving (switching apps does not count, R-D5KC3) close without a choice, and Enter on the closed picker presses the main action under the choice controls' Enter rule (a held Enter never launches).`
  - Detail: unchanged (`R-D5KC3` carries the detail).
- **`CONTRACT/launcher-flow.md` `R-ZW3TV` (PR 1 — follows directly from settled behavior):**
  - Current summary: unchanged
    (`The folder field's dropdown lists up to eight recent folders and Home/Local home under Reset; typing filters by substring (details in detail).`).
  - Current detail opening: `The editable folder field opens a grouped dropdown on focus or ArrowDown:`
  - Proposed detail opening:
    `The editable folder field opens a grouped dropdown when the user moves to it. While it has focus and the list is closed, a click in the field, Up or Down opens it again (R-NE0C2). The list has:`
- **`CONTRACT/launcher-flow.md` `R-NE0C2` (PR 1 — follows directly from settled behavior):**
  - Current summary:
    `Escape closes the folder dropdown before the launcher; Tab, blur, choosing or a submitting Enter close it; typing reopens it.`
  - Proposed summary:
    `Escape closes the folder dropdown before the launcher; Tab, leaving the field, choosing or a submitting Enter close it (app switches leave it as it was); typing, Up/Down or clicking the focused field reopens it.`
  - Current detail sentence: `Tab, blur and choosing close the list; typing reopens it.`
  - Proposed detail sentence:
    `Tab, leaving the field and choosing close the list. Typing, Up, Down or a click in the focused field reopens it. Reopening on a click keeps the text and the filter, leaves the caret where the click put it, and highlights nothing. Switching to another app is not leaving the field: an open list stays open and keeps its highlight unless an update while away may have changed its rows, and a list closed with Escape stays closed. Coming back to another control closes it.`
- **`CONTRACT/checkouts.md` `R-A5CD9` (PR 1 — follows directly from settled behavior):**
  - Current summary: `Selecting managed checkout reveals a repository field and explains the directory's lifetime.`
  - Proposed summary:
    `Selecting managed checkout reveals a repository field and explains the directory's lifetime. Clicking into the focused field or pressing Up or Down reopens its closed suggestions; leaving the field closes them, but switching apps does not (detail).`
  - Proposed detail:
    `The list opens when the user moves to the field and, while focused, on typing, a click, Enter, Up or Down. Reopening keeps the text and chooses nothing, and a click leaves the caret where it landed. Down highlights the first suggestion and Up the last. A held destination or a Restart setup save (R-5BEXS) keeps the list closed. Switching to another app is not leaving the field: an open list stays open (with its highlight unless updates while away clear it), and a list closed with Escape stays closed. Coming back to another control closes it.`
- **`CONTRACT/launcher-composer.md` `R-EYQVX` (PR 2 — follows directly from settled behavior):**
  - Current summary: unchanged (points to detail for what matches).
  - Proposed detail addition: append
    ``A built-in agent also matches its full product name (`claude code`, `muse code`), and both shells match `shell` and `terminal`, only when the query is the whole word or phrase, in any case. Matching a fragment would put a shell ahead of a folder, model or effort the letters were meant for. An exact agent label, custom-agent registration ID or model ID is preselected before a product-name or shell alias. Saved folders and recent setups also match their path with the home folder written as `~`. Under `recent:`, every whitespace-separated word of the query must match something the setup saves or its row shows, in any order: destination (stored or `~`-abbreviated), host with its phase or placement/recipe, agent (label, product name, `shell` for Bash and Zsh, or custom-agent ID and current display name), wrapper prefix, retired container marker, and — for non-shell setups (R-8TXJ4) — model, effort and effective permission (including a default permission). Unlabelled text matches setups only by destination, agent and model, so effort and permission words keep their own rows. Search compares the stored text, never its escaped form.``
- **`CONTRACT/launcher-composer.md` `R-1EK0W` (PR 2 — follows directly from settled behavior):**
  - Current summary:
    ``Bash and Zsh appear in a Shells group after the agent chips and in their own search group; typing `bash` or `zsh` preselects it, Enter picks it, a second Enter launches.``
  - Proposed summary:
    ``Bash and Zsh appear in a Shells group after the agent chips and in their own search group; typing `bash` or `zsh` preselects it, and typing `shell` or `terminal` offers both with Bash preselected (a custom agent or model with exactly that ID comes first); Enter picks it, a second Enter launches.``
- **`CONTRACT/launcher-composer.md` `R-1BKS4` (PR 2 — follows directly from settled behavior):**
  - Current summary:
    `` `name:foo` sets the whole value as the session name; `host:foo` filters hosts and `host:local` picks the helm-local host even if aliased; its default label is `Local (this machine)`. ``
  - Proposed summary:
    `` `name:foo` sets the whole value as the session name; `host:foo` filters hosts and offered new environments, and `host:local` picks the helm-local host even if aliased; its default label is `Local (this machine)`. ``
  - Proposed detail addition:
    `The new environments are the Host picker's (R-W2PMD), found by the names it shows and listed after the hosts. Taking one does what picking it there does.`
- **`CONTRACT/launcher-composer.md` `R-PZ31S` (PR 2 — follows directly from settled behavior):**
  - Current summary:
    `Scoped queries with no results show a live reason (missing name, no match, pending list, folder or setup history not read, or repository owner/repo form); on the Agent tab, an unmatched effort or permission query with no offered row asks for a harness first when none is chosen, and an effort word waits for a model list its agent still needs (detail). On a failed or offline folder read suggest typing a path only when the folder can change.`
  - Proposed summary:
    `Scoped queries with no results show a live reason (missing name, no match, a setting the chosen agent or tab lacks (detail), pending list, folder or setup history not read, or repository owner/repo form); on the Agent tab, an unmatched effort or permission query with no offered row asks for a harness first when none is chosen, and an effort word waits for a model list its agent still needs (detail). On a failed or offline folder read suggest typing a path only when the folder can change.`
  - Proposed detail addition:
    ``When the chosen agent or tab lacks the setting, the reason says so, even while the model list loads: `model:` over an agent that takes no model, `effort:` over an agent or shell that takes none, `perms:` over a shell, and `effort:` on the Command tab. On the Command tab `perms:` points to that tab's own YOLO choice. `model:` over a shell, over an agent no longer offered, or on the Command tab says that no model matches, since it searches every agent's models (R-5N5HH).``
- **`crates/gui/farhelm-gui/src/launcher/search/CONTRACT.md` manifest (PR 2 — follows directly from settled behavior):**
  - Add `"crates/gui/farhelm-gui/src/settings"` to `depends` (unconditional).
- **`CONTRACT/launcher-composer.md` `R-YYJ0Y` (PR 3 — follows directly from settled behavior):**
  - Current summary:
    `The launcher's host picker shows each ordinary host's mark and name in the list's existing order, including unavailable hosts labelled with their phase.`
  - Proposed summary:
    `The launcher's host picker shows each ordinary host's mark and name in the list's existing order, including unavailable hosts labelled with their phase. In New and Clone the closed picker wraps a long name so its phase stays in view.`
  - Proposed detail:
    `For a suspended or stopped host, the phase is what tells the user that a press can wake it (R-MQ2SJ).`

### Concern checklist

- **Root `INTERNALS.md` concern triggers:**
  - `R-3BX7G` (wire messages / framing / hello / stored launches): **No** — pure GUI launcher state/matching/rendering
    and one doc paragraph in `docs/github-checkouts.md`.
  - `R-6D400` (terminal/agent hosts, adoption/replay, snapshots/checkpoints): **No** — no host process or replay
    changes.
  - `R-RDJKN` (outbound fetches to `get.farhelm.io`, `farhelm.io`, or feedback endpoint): **No** — no network calls
    added or changed.
  - `R-ZM4W8` (restart survival, schemas, file formats, stored defaults): **No** — no persisted state or schema changes.
  - `R-QMPWJ` (older session compatibility or moved/deleted runtime paths): **No** — no session or runtime path changes.
  - `R-C5698` (installer, updater, uninstall, release site): **No** — no packaging or release changes.
- **Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):**
  - Older/newer component wire/persisted compatibility: **No** — GUI-only and docs-only changes.
  - Restart survival or running-session upgrade behavior: **No** — transient launcher view state only.
  - Installer/updater/Mac bundle/release site: **No**.
  - Agent CLI surface or terminal view: **No** — `docs/github-checkouts.md` aligns documentation with existing
    `CONTRACT/checkouts.md` (`R-4X34Q`, `R-4F17H`, `R-WX9YP`).
  - Outbound connections, credential flows, trust decisions, or destructive actions: **No** — choosing a new environment
    via `host:` routes through existing `pick_host_choice` / `pick_environment` and keeps all existing sandbox/YOLO
    confirmations intact.
  - Per-harness or per-provider branches outside `AGENTS.md`, "Code rules": **Yes (checked)** — opened
    `crates/farhelm-proto/src/launch.rs`, `crates/gui/farhelm-gui/src/environment_ui.rs`, and
    `crates/gui/farhelm-gui/src/launcher/search/CONTRACT.md`. Search uses existing exhaustive `LaunchHarness` capability
    methods (`display_name()`, `is_shell()`, `offers_model()`, `offers_effort()`, `is_retired()`) and exhaustive
    `ProviderUi` methods; `launcher/search/CONTRACT.md` adds `settings` to `depends` for `environment_ui.rs`.
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):**
  - **No new async operations or overlap introduced.** All changes are synchronous local UI state transitions
    (focus/blur handling, local filtering/matching, hover tooltip construction, button text wrapping, and one Markdown
    guide edit). Existing modal/busy guards (`hook_save_holds_form`, `browse_pending`, `held_by_row`,
    `search_row_refusal`) are preserved on every reopened dropdown and new search row.

### Execution-time spec review

Run one whole-stack spec-compliance review over `<stack-base>..<tip>` at step 11 (`plans/.agents/executing.md`,
"Executing one plan", step 11), and govern any follow-up repairs strictly by `.agents/spec-compliance-review.md`,
"Repeating a review". Any rule change discovered during execution that is not listed in `### Must change` above and
meets `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a block (`plans/.agents/executing.md`,
"Executing one plan", step 10). Verified local text and spec corrections do not restart ordinary code review, scope
reassessment, or unaffected runtime checks.

## Release note

No release note needed.
