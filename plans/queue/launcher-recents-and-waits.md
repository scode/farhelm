# Launcher recent setups, command box, and wait feedback

This goal file instructs an unattended executing session running in a checkout of `scode/farhelm`. It implements six
verified user-experience improvements in the session launcher, sidebar, welcome screen, and template editor from the
`user-experience-tweaks` effort (`efforts/user-experience-tweaks.md`) as a focused linear stack of draft PRs.

Every project file path in this goal file is relative to the root of the checkout the executing session runs in.

## Checkout verification

Your first action is to verify that the nearest Git worktree or jj workspace containing your working directory (a `.git`
file counts as well as a `.git` directory; never fall back to an enclosing checkout) is a checkout of `scode/farhelm`. A
checkout matches when any of its remotes points at `scode/farhelm`, compared by host, owner, and repository name (SSH
and HTTPS URLs both match, with or without `.git`).

If the nearest checkout does not match `scode/farhelm`, stop immediately before the resume protocol, write nothing
(including the working log), and report the mismatch.

## Resume protocol and run files

Right after checkout verification, resolve the plan's working log record with
`cargo xtask records path plan/launcher-recents-and-waits` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is the working log for this run, and its `notes/` directory holds anything a later holder
needs. Never create a working log beside the checkout.

Invoke the `agent-resumeable` skill on that resolved `log.md` path:

- If `log.md` already exists, read it in full and cross-check it against reality (VCS state, open
  `plan/launcher-recents-and-waits/*` PRs on GitHub, and any `## Decisions` section appended to this goal file) before
  resuming where the previous session left off (`plans/.agents/executing.md`, "Executing one plan", step 7).
- If `log.md` does not exist, treat this as a fresh start.

The resource watchdog's status file is not part of the record: place it at
`farhelm-plan-launcher-recents-and-waits-watchdog.json` in the parent directory of the executing checkout (derived per
`scode-build-goal`, "Placing the files"), never inside the `plan/launcher-recents-and-waits` record directory. Resolve
the watchdog script `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath` at run time.

## Execution mode

Run this goal in explicit `no-workhorse` mode:

- Do not send any unit of your own decomposition to a weaker model or a lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. Because `no-workhorse` was
  explicitly chosen, if `scode-galaxy-brain` is already active when the run starts, this goal file is the user's express
  instruction to stop it.
- Same-model, same-effort sub-agents are allowed at your judgment when they are likely to finish the work sooner without
  costing quality (running concurrent writers in separate worktrees or jj workspaces and merging the results back if
  they could otherwise conflict). You own the `jjstack` stack and every PR. Launch sub-agents natively when available,
  or through `scode-harness-shellout` when a demanded model is unavailable natively.
- The per-PR review gate keeps its demanded model and effort (`opus` at `high` effort), and scope reassessment runs at
  your own model and effort.
- The required planning-system sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt from
  any delegation ban and are never routed through galaxy-brain: the resume check, the cold reads of Blocked questions
  and delivery reports, the whole-stack spec-compliance review (`.agents/spec-compliance-review.md`), and the final
  holistic user-facing text review (`.agents/user-facing-text-review.md`, hard-coded to `gemini-4-neon` at `high` effort
  via Antigravity).

## Resource watchdog

Right after the resume protocol and before any delegation or heavy workload, start the `scode-build-goal` watchdog
(`scripts/watchdog` in the `scode-build-goal` skill directory, resolved with `realpath`) writing to
`farhelm-plan-launcher-recents-and-waits-watchdog.json` in the parent directory of the executing checkout:

- **Watched paths and thresholds.** Pass `--path` for the executing checkout root, the user's home directory, the system
  temp directory, the directory holding the status file, your session scratch directory, and any worktree or build
  directory created on another filesystem (restart the sampler with it added). Sample every 60 seconds with the script's
  default alert thresholds (filesystem under 5 GiB free, or under a quarter for filesystems smaller than 20 GiB, or
  under 10% while under 20 GiB; memory including cgroup limit under 10% available while under 4 GiB).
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
  launches, prune owned build caches/worktrees, wait for or stop the responsible workload, and resume only once `check`
  passes (if nothing you own can free enough, log a blocker and keep launches paused). On `STALE`, `ERROR`, a monitor
  exit, or `check` failing on heartbeat age or unreadable sources: pause new launches, stop any hung sampler (via its
  handle or the `pid` in the status file) so two never share the status file, restart, and resume only once `check`
  passes; if a restarted sampler dies again before writing a sample or stays unreadable, log a blocker and hold launches
  until the next natural boundary. Run `watchdog check --status <file>` before every new workload launch and at natural
  boundaries.
- **Fallback and lifecycle.** If the harness lacks both delivery mechanisms or verification fails, record that in
  `log.md`, run the sampler as a plain background process, and rely on `check` at launches and boundaries (never poll on
  a timer or lengthen the interval; missing `deno` is a dead monitor pausing launches). Log the monitor handles, paths,
  and mechanism, and carry watchdog state in handoffs. On resume, if the status file's heartbeat is still fresh, stop
  the earlier session's monitors (via logged handles or the status file's `pid`) before starting yours, ignore callbacks
  from runs you did not arm, and run `check` before the first launch. Stop owned monitors when the plan closes.

## Goal and acceptance criteria

Fix six concrete usability gaps in the session launcher's recent setups, command box, empty-recipes state, and busy/wait
feedback without expanding scope into unrelated polish or breaking existing exclusion and safety guarantees.

### Acceptance criteria

1. **Command box names only editable fields and the real action (`command-box-invites-fixed-fields.md`):**
   - In **New** and **Clone**, the command box keeps its current placeholder, accessible name, hover help, and empty
     Return hint (`⏎ launches` / `"Enter on an empty field launches"`).
   - In **Replace with…**, the placeholder, accessible name (including the results listbox's `aria_label`), hover help,
     and empty Return hint name only fields Replace with can edit (agent, model, effort, permission, session name — not
     host or folder) and state that pressing Enter on an empty field replaces the session (`⏎ replaces` /
     `"Enter on an empty field replaces"`).
   - In **Restart with…**, the placeholder, accessible name, hover help, and empty Return hint name only fields Restart
     with can edit (model, effort, permission on the Agent tab — not agent type, host, folder, or session name; on the
     Command tab, do not invite any fixed Agent/host/folder/name field) and state that pressing Enter on an empty field
     restarts the session (`⏎ restarts` / `"Enter on an empty field restarts"`), switching to `⏎ stops & restarts`
     (`"Enter on an empty field stops and restarts"`) whenever the source agent is working and the main button reads
     **Stop and restart** (`R-V600X`).
   - Because Restart with holds tabs fixed (`choose_tab` is held), its placeholder is determined when the launcher opens
     and needs no tab-switch update path; only the Return hint updates live, reading the same `source_working` test
     `Launcher::verb` uses.
   - Update `CONTRACT/launcher-composer.md` (`R-9JKB8`, summary and detail). Remove
     `efforts/user-experience-tweaks/command-box-invites-fixed-fields.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` in the PR that resolves it.

2. **Clicking a recent setup keeps the other recent setups visible (`clicking-recent-setup-hides-the-others.md`):**
   - Clicking a recent setup in the side column fills the draft and marks the chosen row (`R-7Y3X4`), without
     immediately narrowing the side column's Recent list by the choices that came from that recent setup. The other
     recent setups shown before the click stay visible so the user can click a different one directly. A pick from
     `recent:` search clears the pinned filter and filters live, so its marked row can show.
   - Repeated clicks among the visible recent setups carry the same pre-click recent filter forward while updating the
     filled snapshot.
   - Changing a filtered choice (agent, custom agent, model, effort, permission), destination (folder or repository),
     host, or recipe and place away from the filled values returns the side column to filtering live against the current
     draft (`the_strip_shows_matching_setups_only` keeps passing). Unrelated edits (such as session name or prompt)
     leave the pinned pre-click filter active. Applying a template, picking from `recent:` search, or pressing **Reset
     choices** clears the pinned filter explicitly.
   - Permission Undo (`R-7Y3X4`, `R-GCKJP`) restores the pinned pre-click filter together with the previous draft and
     source mark, so clicking a recent setup, switching to an escalating agent, and pressing Undo brings the other
     recent setups back.
   - Live store updates (such as forgetting a container host's setups under `R-28N2Z` / `R-9E7MH`) still withdraw
     removed setups immediately because the pinned state holds filter criteria, never a cached list of rows.
   - Update `CONTRACT/launcher-flow.md` (`R-CHJ9S`, summary and detail). Remove
     `efforts/user-experience-tweaks/clicking-recent-setup-hides-the-others.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` in the PR that resolves it.

3. **Recent setups for deleted recipes or removed container hosts show as unavailable and come after usable setups in
   the side column (`unusable-recent-setups-look-usable.md`):**
   - Once the pushed recipe catalog is available (`Recipes::Listed`) or the hosts collection is available
     (`Availability::Available`), a recent environment setup whose recipe is missing from the catalog or whose container
     host is missing from the container hosts list is classified as unavailable with the same reason Launch would give
     (`Recipe "<name>" is unavailable` or `The container host is unavailable`), sharing the lookup helpers with
     `request::environment_refusal`. While the catalog or host list is still loading or unreadable, do not falsely mark
     setups missing.
   - In the side column (`recents::strip`), setups that cannot be used now (retired container setups, and setups whose
     recipe or container host is gone) come after usable setups before the list is truncated to three (`STRIP_ROWS`),
     preserving frequency-then-recency order within each group so deleted recipes or removed hosts never crowd usable
     setups out of the strip.
   - Leave `recents::ranked` and composer search in their existing order (`R-EYQVX`, `R-F64VS`). In search, missing-
     recipe and removed-container-host setups are disabled in place and excluded from `R-EYQVX`'s usable-setup
     preference boost and default highlight alongside retired container setups.
   - Missing-recipe and removed-container-host recent setups show disabled with their reason in hover help and
     accessible description via `Launcher::row_disabled` (checked after `held_row_reason` so Replace with and Restart
     with still explain which field stays fixed under `R-THAT6`), and clicking or pressing Enter on one refuses with
     that reason without overwriting the draft (`R-RHA5A`, `R-43XN2`). Retired container setups keep their existing
     refusal behavior (`R-TWC9W`) while being demoted in `recents::strip` alongside unavailable setups. An
     already-applied draft (or Clone of a session whose recipe is gone) still keeps its unavailable recipe or container
     host in the form until changed (`R-9Y3T0`, `R-QFTN1`).
   - Update `CONTRACT/environments-containers.md` (`R-9E7MH`, summary and detail) and
     `crates/gui/farhelm-gui/src/launcher/recents/INTERNALS.md` (`R-Z9J65`, including adding the new strip ordering test
     to `enforced_by`). Remove `efforts/user-experience-tweaks/unusable-recent-setups-look-usable.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` in the PR that resolves it.

4. **Empty recipe catalog explains what a recipe is and links to Settings → Recipes
   (`no-recipes-launcher-dead-end.md`):**
   - Pass `Recipes` (instead of `&[RecipeView]`) into `build_placement_controls` in
     `crates/gui/farhelm-gui/src/launcher/destination_rows.rs` so loading and unreadable states are preserved rather
     than flattened to an empty slice. When the Recipe `Select` has no recipe options to offer, populate one
     `SelectOption::unavailable` explanatory row — `"No recipes yet"` with reason
     `"Create a recipe in Settings → Recipes"` when loaded empty, reusing `LOADING_RECIPES` while loading, or
     `"Couldn't load recipes: "` with the escaped error when unreadable — so opening the dropdown by click or keyboard
     (`Space`, `Down`, `Up`) shows an explanation in both the session launcher and the template editor (`R-JWW47`).
   - In the launcher's **New container** and **New sandbox**, keep `launcher-place-note` giving at most the host's
     reason while no recipe is chosen (`R-2D97P`, preserving `without_a_recipe_the_note_gives_only_the_hosts_reason`).
     When the loaded catalog has no recipe the selected provider can run (whose base the selected provider supports, not
     merely lacking a built snapshot), draw a separate inline line in the Destination card explaining what a recipe is
     (using `destination_rows.rs`'s `RECIPE_HELP`, `"Software and credentials for the new container or sandbox."`,
     lifted to module scope — not the sandbox-only constant of the same name in `environment_ui.rs` — and
     `ProviderUi::noun()`; no new `ProviderUi` methods needed) and offering **Open Settings → Recipes**
     (`Link::Recipes`).
   - Add `Link::Recipes` (pointing at `(Section::Recipes, Target::Top)`) in
     `crates/gui/farhelm-gui/src/settings/link.rs` so the empty-recipes line, New sandbox's snapshot section button
     (`launcher-open-recipes`), and the Launch refusal share one route and label. Reuse the existing
     `recipe_builds.open_settings` focus handle so New sandbox's Destination card never draws two **Open Settings →
     Recipes** buttons at the same time (the empty-recipes line and the snapshot section share one, for example when the
     last recipe is deleted while `keep_open_settings` is set). The footer refusal alert keeps its own button and focus
     handle, `open_fix`.
   - The empty-recipes button and the rerouted snapshot button keep `.busy(self.hook_save_holds_form(cx))` and the
     `on_launcher` guard, and call `Link::Recipes.open(...)` from that guarded handler as `setup_line` does; do not use
     `Link::button()` for them (`R-5BEXS`).
   - Track whether the empty-recipes button was drawn and check it in `Launcher::check_settings_buttons` alongside
     `open_setup` and `open_fix` (`R-9BKQW`, `R-X40DV`, `R-FSGZE`) so creating a recipe in Settings and closing Settings
     recovers focus safely (`recipe_builds.open_settings` in New sandbox, **Cancel** in New container — never **Launch**
     or **Build snapshot**).
   - Pressing **Launch** with no recipe when the loaded catalog has no recipe the selected provider can run returns an
     empty-recipes refusal carrying `Link::Recipes`, giving the footer refusal alert an **Open Settings → Recipes**
     button as well (`R-9BKQW`).
   - Update `CONTRACT/launcher-flow.md` (`R-2D97P`, `R-B0KFE`, `R-JWW47`), `CONTRACT/settings-and-preferences.md`
     (`R-9BKQW`, message list and focus-recovery paragraph), `CONTRACT/environments-sandbox-sessions.md` (`R-X40DV`,
     summary and detail), and `crates/gui/farhelm-gui/src/launcher/INTERNALS.md` (`R-FSGZE`, summary and detail). Remove
     `efforts/user-experience-tweaks/no-recipes-launcher-dead-end.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` in the PR that resolves it.

5. **Greyed New, Start a session, and Cmd+N explain what Farhelm is waiting for (`new-button-grey-without-reason.md`):**
   - Keep the existing exclusion contract (`R-0762X`, `R-S5F31`, `R-07QD0`, `R-VM3S6`): **New**, **Start a session**,
     and `Cmd+N` remain unavailable while a launch or host-registry change is in flight.
   - Use `session_list::menu::launcher_wait(cx)` unchanged on **New**, **Start a session**, and `Cmd+N` so every equal
     trigger gives the exact same wait reason (`R-KJ5VF`, matching `R-SETXJ` and `R-NJ651`).
   - When `menu::launcher_wait(cx)` returns `Some(reason)`, draw the sidebar **New** button (`IconButton::busy(true)`)
     and the Welcome **Start a session** button (`Button::busy(true)`) so both stay keyboard-reachable in the Tab order.
     Because sidebar **New** is an icon with no visible label (`R-4J7VJ`), format its hover help and accessible name
     through `components::unavailable_name("New session", reason)` (for example,
     `"New session: wait for the pending launch to finish"` or `"New session: wait for the host change to finish"`, not
     naming `Cmd+N` while unavailable per `R-8CDKF`). Carry the wait reason in **Start a session**'s accessible name via
     `components::unavailable_name("Start a session", reason)` and in its hover help so screen readers announce why it
     is busy (`R-R6TZG`).
   - Let a busy **Start a session** stay home in the empty main pane (`R-R9CNH`, `R-C6Q1P`): it is drawn and focusable,
     swallows Enter and Space safely, puts keyboard focus directly on the control explaining the wait, and requires no
     changes to `session_pane.rs` behavior. Keep the Welcome dialog's starting focus on **Add a remote host** while
     **Start a session** is unavailable (`R-Y8HCE`). Rename and rewrite
     `while_start_is_disabled_focus_rests_on_the_root_and_returns_to_welcome` to cover the new busy-home behavior,
     update its citations in `R-R9CNH` and `R-07QD0`, and run the empty-fleet launch tests in `session_pane/tests.rs`
     that share `launched_over_an_empty_fleet`. In
     `a_first_launch_over_an_empty_fleet_ends_on_the_new_sessions_terminal`, change the first assertion so after Launch
     the busy **Start a session** holds focus and Enter there opens and sends nothing, and keep the assertions that it
     no longer holds focus once the listing arrives and that the new session's terminal holds focus after the reply;
     update the test's docstring and the NOTE on `SessionPane::welcome` in `session_pane.rs` to match (`R-7MQW1`,
     `R-CAC7H`). Rename and rewrite `session_list/order/tests.rs::new_is_disabled_while_a_host_change_is_in_flight` for
     a busy **New** (focusable, naming its wait reason, opening nothing on click, Enter, or Space). In
     `help_menu/tests.rs::welcome_dialog_focuses_add_host_while_start_is_unavailable` (keep its name because `R-Y8HCE`'s
     `enforced_by` cites it), assert that **Start a session** is focusable and busy, and keep the assertion that focus
     starts on **Add a remote host** (`R-Y8HCE`).
   - When `Cmd+N` (macOS) is pressed while no modal is open (`!layers::focus_layer_open`) and `menu::launcher_wait(cx)`
     returns `Some(reason)`, show the wait reason for about four seconds (`STARTED_SHOWS_FOR`) by generalizing
     `StartedReport` in `crates/gui/farhelm-gui/src/launcher/pill.rs` (sharing the `layers::show_launch_pill` slot with
     `Role::Status`, `aria_label`, and `announced(Live::Polite)` per `R-R6TZG` / `R-AMCX3`). Check the held launch
     inside `launcher/launch.rs` (`progress.shown` and `wake.pill`, with no new `layers` query): allow the `Cmd+N`
     reason to replace a `"Started"` report, never an active progress or wake pill, and ensure its expiry hides only its
     own pill ID (`R-8WQ97`).
   - Update `CONTRACT/session-view.md` (`R-07QD0`), `CONTRACT/desktop-chrome-and-ui.md` (`R-VM3S6`, `R-8CDKF`),
     `CONTRACT/keyboard-focus.md` (`R-R9CNH`, summary and detail), `crates/gui/farhelm-gui/src/focus/INTERNALS.md`
     (`R-TQE7R`), and `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (`R-8WQ97`), plus stale comments in
     `session_list.rs`, `session_list/menu.rs` (`launcher_wait`'s docstring), `focus.rs`, `session_pane.rs`,
     `main_view.rs`, `layers.rs` (module docs and `show_launch_pill`), `launcher/entry.rs`, `launcher/entry_tests.rs`,
     and `welcome/content.rs` (citing rule IDs such as `R-VM3S6`, `R-R9CNH`, and `R-8WQ97` rather than restating them).
     Remove `efforts/user-experience-tweaks/new-button-grey-without-reason.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` in the PR that resolves it.

6. **Slow hidden quick-launch preparation shows the progress pill after two seconds
   (`checkout-quick-launch-shows-nothing.md`):**
   - In `launcher/launch.rs::preparing`, capture the press timestamp (`ticker::wall_now(cx)`), store a `Progress` with
     that timestamp on `Held`, and arm the two-second timer (`pill::PROGRESS_SHOWS_AFTER`) via `arm_progress` (extended
     to accept the press time and `Waiting::Preparing`).
   - If the hidden quick launch is still in `Waiting::Preparing` after two seconds (for example waiting on a slow SSH
     host's checkout preview or retry, or folder history), show `ProgressPill` (allowing `host: Option<HostText>`) with
     the preparation step chosen once when the pill appears and elapsed seconds counting from the press that started it:
     once templates have resolved and the draft has no environment target, show `"Preparing checkout on <host>…"` when a
     checkout preview is armed or `"Preparing launch on <host>…"`; otherwise (while templates are still resolving or
     when the draft has an environment target, so a sandbox or container quick launch never names the local host under
     `R-SM6K2` / `R-43XN2`) show `"Preparing checkout…"` when a checkout preview is armed or `"Preparing launch…"`.
   - When `launch::start` sends the create request for a quick launch that stayed out of sight, carry the press
     timestamp forward and arm only the remaining duration of `PROGRESS_SHOWS_AFTER` (with a zero remainder replacing
     the shown pill in place immediately, matching the existing wake-pill handoff pattern so nothing flashes blank and
     elapsed seconds continue uninterrupted). Each status (`Preparing…` and `Launching…`) is announced once via
     `announced(Live::Polite)`, never the seconds (`R-E733N`).
   - The count starts at the press that started it **only** while that quick launch stays out of sight: once New has
     been shown (for example after a refusal, when the user later edits and presses Launch), or after a host wake
     (`R-EZK2T`), the progress pill counts from when the create is sent.
   - A host wake (`wake::start`) already replaces `Held` with `progress: None` (cancelling the preparing deadline) and
     takes the slot with its immediate `WakePill`. `reveal_prepared` and `abandon_prepared` must take any shown
     preparing pill down cleanly (`hide_progress`).
   - Update `CONTRACT/launcher-flow.md` (`R-E733N`, summary and detail) and stale comments in `launcher/launch.rs` and
     `launcher/pill.rs`. Remove `efforts/user-experience-tweaks/checkout-quick-launch-shows-nothing.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` in the PR that resolves it.

7. **Bookkeeping:**
   - Remove this plan's `TODO.md` entry in the last code PR of the stack.
   - Leave `efforts/user-experience-tweaks.md` untouched (ordinary code plan: do not edit `Status:`, direction,
     decisions, `## Review of ...`, or add new TODOs; reassess the effort and recommend next steps in the delivery
     report).
   - Do not edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`,
     "Regular changes do not edit docs pages"). Add a brief factual pointer note under `website/docs-notes.d/` only if a
     non-obvious nuance would otherwise be missed during a future docs refresh.

## Decisions already made

Do not silently reverse any of these settled decisions (any later `## Decisions` entry appended to this file wins over
contradicting text below):

- **Focused scope from UX triage:** Implement only the six verified findings assigned to this plan; drop out-of-scope
  polish and keep changes minimal, clear, and unambiguous.
- **Product Council principles (`product-council/PRINCIPLES.md`):** Prioritize keyboard reachability, honest feedback
  ("don't fail silently", "do what the user would expect from what they saw"), fixing patterns in shared helpers rather
  than one-off workarounds, and avoiding new concurrent-state complexity (`.agents/spec-compliance-review.md`, "Short UI
  operations").
- **Reconciled design decisions:**
  - Keep **New**, **Start a session**, and `Cmd+N` unavailable during a pending launch or host-registry change, reuse
    `menu::launcher_wait` unchanged across all three (`R-KJ5VF`), let busy **Start a session** stay home in the empty
    pane (`R-R9CNH`, `R-C6Q1P`), and allow the `Cmd+N` wait capsule to replace a `"Started"` report while yielding to an
    active progress or wake pill (`R-8WQ97`).
  - Disable recent setups whose recipe was deleted or whose container host was removed via `Launcher::row_disabled`,
    demote unavailable setups (including retired container setups) only in `recents::strip` before truncating to three,
    and keep `recents::ranked` and composer search in their existing order (`R-EYQVX`, `R-F64VS`).
  - Use a self-validating pinned recent filter (before-snapshot + after-snapshot `(filter, destination, host, target)`)
    pinned on side-column clicks only (cleared on `recent:` search picks, template picks, and Reset choices) and
    restored on Permission Undo (`R-7Y3X4`, `R-CHJ9S`).
  - Keep empty-recipes wording provider-neutral via `destination_rows.rs`'s `RECIPE_HELP` and `ProviderUi::noun()`,
    reuse `recipe_builds.open_settings` and `Link::Recipes` (with `.busy(self.hook_save_holds_form(cx))` and the
    `on_launcher` guard under `R-5BEXS`) so New sandbox's Destination card never renders two **Open Settings → Recipes**
    buttons while the footer refusal alert keeps its own `open_fix` button.
- **Execution mode and review gate:** Explicit `no-workhorse` mode; per-PR review gate Option 1 (single fresh-context
  `opus` reviewer at `high` effort with the general charter).

## Implementation outline and requirement sources

### Requirement sources

- **User request and settled decisions:** The six findings in `efforts/user-experience-tweaks/` assigned to this plan,
  the effort brief's scope boundaries (`efforts/user-experience-tweaks.md`), and any `## Decisions` entries appended to
  this file.
- **Binding repository constraints:**
  - `AGENTS.md` ("Code rules", "Conventional Commits", "Changelog fragments", "TODO.md and FLAKES.md", "Tests and
    validation"), `plans/AGENTS.md`, `plans/.agents/executing.md`, `.agents/spec-compliance-review.md` ("Short UI
    operations"), `website/AGENTS.md` ("Regular changes do not edit docs pages"), and `INTERNALS.md` (`R-48XTJ`,
    `R-F64VS`).
  - Governing spec rules listed in `## Spec compliance` below.
- **Planner-proposed implementation choices (with reuse analysis):**
  - **PR 1 — Command box mode copy + Recent setups:**
    - Centralize command-box mode wording (placeholder, accessible label, hover help, return chip text, and return chip
      accessible label) in one helper in `crates/gui/farhelm-gui/src/launcher/view/search.rs` so `launcher/view.rs`
      (`set_placeholder`) and `launcher/view/search.rs` (`command_header`, results listbox `aria_label`) stay in sync.
      Restart with holds tabs fixed, so only the Return hint updates live from the same `source_working` test
      `Launcher::verb` uses.
    - Store a self-validating `PinnedRecentFilter` (holding the pre-click `(filter, destination)` and the filled
      `(filter, destination, host, target)`, where `target` is the draft's recipe and place) in
      `crates/gui/farhelm-gui/src/launcher/view/recents.rs` / `view.rs`. Set the pin in `take_recent` only for
      `RecentSurface::CommandPane`, and clear any pin on `RecentSurface::Search` so a search pick filters live and can
      show its marked row (`R-7Y3X4`). In `recent_rows`, apply the pre-click pair only while the current draft's
      `(filter, destination, host, target)` matches the filled snapshot, otherwise filter live; clear
      `PinnedRecentFilter` explicitly on template application and **Reset choices**, and save/restore it beside
      `source_before` in `crates/gui/farhelm-gui/src/launcher/view/escalation.rs` so Permission Undo restores the pinned
      list together with the mark (`R-7Y3X4`).
    - Extract the missing-recipe (`Recipe "<name>" is unavailable`) and missing-container-host
      (`CONTAINER_HOST_UNAVAILABLE`) lookup helpers in `crates/gui/farhelm-gui/src/launcher/request.rs`, calling them
      from both `environment_refusal` (preserving recipe -> provider remedy -> host order) and the recent-setup check.
      Apply the refusal in `Launcher::row_disabled` (`launcher/view/search.rs`) after `held_row_reason` (so Replace with
      and Restart with still explain held fields first under `R-THAT6`) — no new `RecentRefusal` variant. Demote
      unavailable setups (retired, missing recipe, removed container host) only inside `recents::strip` before
      truncating to three (`R-Z9J65`), leaving `recents::ranked` unchanged (`R-EYQVX`), and widen the usable check in
      `launcher/search.rs` alongside `!retired_setup(...)`.
  - **PR 2 — Empty recipes guidance:**
    - Pass `Recipes` instead of `&[RecipeView]` to `build_placement_controls` in
      `crates/gui/farhelm-gui/src/launcher/destination_rows.rs` (updating `launcher/view/placement.rs` and
      `templates/editor/rows.rs`) and emit a single `SelectOption::unavailable` explanatory row when there are no recipe
      options (empty catalog, loading via `LOADING_RECIPES`, or unreadable via `"Couldn't load recipes: "` with escaped
      error). `SelectList::start` already focuses the first row when none can be chosen, so `components/select.rs` needs
      no change.
    - Lift `destination_rows.rs`'s `RECIPE_HELP` (`"Software and credentials for the new container or sandbox."`) to
      module scope (do not import the sandbox-only `RECIPE_HELP` from `environment_ui.rs`). Add `Link::Recipes` pointing
      at `(Section::Recipes, Target::Top)` in `crates/gui/farhelm-gui/src/settings/link.rs`, and route `recipe_builds`'s
      existing **Open Settings → Recipes** button (`launcher/view/recipe_build.rs`), the separate empty-recipes inline
      line (`launcher/view/placement.rs`, keeping `launcher-place-note` untouched and using
      `destination_rows::RECIPE_HELP` + `ProviderUi::noun()`), and `launcher/request.rs::environment_refusal` through
      it. For both Destination-card buttons, call `Link::Recipes.open(...)` behind
      `.busy(self.hook_save_holds_form(cx))` and the `on_launcher` guard (never `Link::button()`) so Settings cannot
      cover a hook-setup save error (`R-5BEXS`). Reuse `recipe_builds.open_settings` as the focus handle so New
      sandbox's Destination card never renders two **Open Settings → Recipes** buttons (the footer refusal alert keeps
      its own button and `open_fix`), track when the empty-recipes button was drawn, and check it in
      `Launcher::check_settings_buttons` (`R-9BKQW`, `R-X40DV`, `R-FSGZE`).
  - **PR 3 — Wait feedback for New / Start a session / Cmd+N and hidden quick-launch preparation:**
    - Reuse `IconButton::busy`, `Button::busy`, `components::unavailable_name`, and `session_list::menu::launcher_wait`
      unchanged for sidebar **New** (`session_list.rs`) and Welcome **Start a session** (`welcome/content.rs`). Let busy
      **Start a session** remain home in the empty main pane (`R-R9CNH`, `R-C6Q1P`) without touching `session_pane.rs`
      behavior.
    - Generalize `StartedReport` in `crates/gui/farhelm-gui/src/launcher/pill.rs` to accept a sentence (with
      `Role::Status`, `aria_label`, and `announced(Live::Polite)`) and reuse it for the four-second `Cmd+N` wait refusal
      in `layers::show_launch_pill`, checking `held`'s `progress.shown` and `wake.pill` inside `launcher/launch.rs` so
      it can replace a `"Started"` report without ever displacing an active progress or wake pill (`R-8WQ97`).
    - Extend `launcher/launch.rs` (`preparing`, `arm_progress`, `start`, `reveal_prepared`, `abandon_prepared`) and
      `ProgressPill` (`host: Option<HostText>`) so hidden quick launches arm `pill::PROGRESS_SHOWS_AFTER` from the press
      that started them (naming the host only once templates resolve and the draft has no environment target), replace
      the shown pill in place when `launch::start` sends the create (only while the launch stayed out of sight;
      resetting to send time after New is shown or after a host wake), and hide the preparing pill on `reveal_prepared`
      / `abandon_prepared`.

### PR slicing (3 bite-sized draft PRs, linear stack)

1. **`plan/launcher-recents-and-waits/01-launcher-recents-and-command-box`**: Command box mode copy
   (`command-box-invites-fixed-fields.md`), self-validating side-column recent-setup filter retention + Permission Undo
   (`clicking-recent-setup-hides-the-others.md`), and missing-recipe/removed-host disabling + `recents::strip` demotion
   keeping `recents::ranked` / search order intact (`unusable-recent-setups-look-usable.md`), with tests, spec edits
   (`R-9JKB8`, `R-CHJ9S`, `R-9E7MH`, `R-Z9J65`), finding removals, and changelog fragment.
2. **`plan/launcher-recents-and-waits/02-empty-recipes-launcher-guidance`**: Empty/loading/unreadable unavailable option
   in the shared Recipe `Select` (launcher + template editor), separate inline launcher empty-recipes note reusing
   `destination_rows::RECIPE_HELP`, `ProviderUi::noun()`, `Link::Recipes` (with `hook_save_holds_form` / `on_launcher`
   guards), and `recipe_builds.open_settings`, refusal link, and focus-recovery tracking
   (`no-recipes-launcher-dead-end.md`), with tests, spec edits (`R-2D97P`, `R-B0KFE`, `R-JWW47`, `R-9BKQW`, `R-X40DV`,
   `R-FSGZE`), finding removal, and changelog fragment.
3. **`plan/launcher-recents-and-waits/03-launcher-wait-feedback`**: Busy keyboard-reachable **New** and **Start a
   session** with `unavailable_name` + `launcher_wait` help (busy Start staying home in the empty pane), `Cmd+N` refusal
   capsule via generalized `StartedReport` (`new-button-grey-without-reason.md`), and two-second progress pill for
   hidden quick-launch preparation (`checkout-quick-launch-shows-nothing.md`), with tests, stale comment updates, spec
   edits (`R-07QD0`, `R-VM3S6`, `R-8CDKF`, `R-R9CNH`, `R-TQE7R`, `R-8WQ97`, `R-E733N`), finding removals, `TODO.md`
   entry removal, and changelog fragment.

### Validation

Choose and record validation per `.agents/test-evidence.md` and `.agents/validation.md` (using the slot's boats or SSH
test worker when configured per `plans/.agents/outside-files.md`, "The maintainer's settings"):

- Targeted `farhelm-gui` unit and GPUI view tests covering every changed surface and regression case (run through
  `python3 scripts/record-test-run.py` when running runtime tests locally or on a worker), including:
  - `strip`: a usable setup used once stays in the three rows ahead of three more-used setups whose recipe is gone
    (`R-Z9J65`, `R-9E7MH`), while existing search-order tests
    (`the_first_usable_match_beyond_the_suffix_wins_without_reordering_history`,
    `fixed_folder_prefers_the_first_usable_matching_setup`,
    `a_retired_setup_keeps_its_place_but_never_takes_the_default_in_a_new_environment`) stay intact and extended for
    missing-recipe / removed-host setups (`R-EYQVX`).
  - Pinned recent filter: clicking a recent setup keeps sibling setups visible; repeated clicks keep the pre-click
    filter; a `recent:` search pick outside the current filter clears the pin and shows its marked row (`R-7Y3X4`);
    manual edit — including changing Recipe, Container host, or placement after applying a recent container setup —
    returns the side column to live filtering (`R-CHJ9S`, `R-RHA5A`); clicking a recent setup -> escalating agent switch
    -> Permission Undo restores the other setups (`R-CHJ9S`, `R-7Y3X4`).
  - Empty recipes: opening empty/loading/unreadable Recipe select in launcher and template editor (`R-JWW47`);
    `without_a_recipe_the_note_gives_only_the_hosts_reason` keeps passing (`R-2D97P`); creating a recipe under Settings
    from the empty-recipes notice returns focus to **Cancel** in New container and **Open Settings → Recipes** in New
    sandbox without duplicating the Destination-card button or landing on Launch (`R-9BKQW`, `R-X40DV`, `R-FSGZE`);
    during a hook-setup save, the empty-recipes button does not open Settings (`R-5BEXS`).
  - Busy triggers and `Cmd+N`: renamed/rewritten empty-pane busy-home test plus empty-fleet launch tests in
    `session_pane/tests.rs` sharing `launched_over_an_empty_fleet`, including the updated
    `a_first_launch_over_an_empty_fleet_ends_on_the_new_sessions_terminal` (`R-R9CNH`, `R-07QD0`, `R-7MQW1`, `R-CAC7H`);
    renamed/rewritten `session_list/order/tests.rs::new_is_disabled_while_a_host_change_is_in_flight` and updated
    `help_menu/tests.rs::welcome_dialog_focuses_add_host_while_start_is_unavailable` (`R-07QD0`, `R-Y8HCE`); `Cmd+N`
    during a host change shows the reason, replaces a `"Started"` report, and leaves an active progress or wake pill
    untouched (`R-VM3S6`, `R-8WQ97`).
  - Hidden quick-launch progress pill: hidden quick launch with held checkout preview shows nothing at 1.9 s,
    `Preparing…` at 2.1 s, then `Launching…` with seconds continuing; a hidden quick launch that woke a host shows no
    progress pill until two seconds after the create is sent (`R-E733N`, `R-EZK2T`); the preparing pill for a hidden
    sandbox or container quick launch names no local host (`R-SM6K2`, `R-43XN2`); a quick launch that was refused and
    edited in New past two seconds shows no pill for two seconds after pressing Launch (`R-E733N`).
- `cargo clippy` on affected targets, `dprint check`, `python3 -B scripts/spec-for check`,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`, and
  `python -B scripts/check-test-sleeps.py` (when changing Rust tests).
- If any rendered golden scene changes (for example, Restart with / Replace with command box or New container/sandbox
  empty-recipes state), update and inspect `crates/gui/farhelm-gui/tests/goldens.txt` via `scripts/check-gui-goldens.py`
  and `scripts/gui-goldens.py publish` (`plans/AGENTS.md`, "Trivial fixes go in the work, not the report").

## Scope reassessment

Before implementing a substantial departure from the outline above, run a fresh-context review at your own model and
effort with the charter below. Supply the original request, settled decisions, outline, current diff, and proposed
departure (what changed, why it is necessary, and which simpler alternative was ruled out). A new parser, installation
registry, recovery protocol, or compatibility layer can signal such a departure, and so can a new mechanism that does
the job of an existing one or a generalization the outline did not plan. A close reuse-versus-duplication call that
planning did not foresee is a routine fork when every option stays within the agreed scope: decide it after the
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

- **PR stack (`jjstack`):** Build a linear stack of draft PRs on `main@origin` (or on this plan's own open PRs when
  resuming per `plans/.agents/executing.md`, "Executing one plan", step 6) with bookmarks
  `plan/launcher-recents-and-waits/<nn>-<short-name>`. Never rebase onto `main@origin` mid-stack or before delivery;
  never mark PRs ready or merge; never edit files under `plans/`. Restructure a PR in place rather than stacking a
  correction on top. Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments".
- **Per-PR review gate:** Before finishing each PR, run a single fresh-context reviewer on **`opus` at `high` effort**
  (via native sub-agent when available, or through `$scode-harness-shellout`). Supply the checkout root, the commit
  range or bookmark to review, the private findings file path, and this complete charter: review the PR's changes for
  general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the goal's acceptance criteria),
  design (whether the shape of the change fits the codebase and the goal, and whether a simpler shape would), and
  idiomatic code for the languages involved; report findings to the named file, most severe first, with the file, the
  quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state. Address every valid finding
  before moving on. Do NOT run a spec-compliance review or user-facing text review per PR.
- **Whole-stack reviews before delivery:** At step 11 (`plans/.agents/executing.md`, "Executing one plan"), run ONE
  whole-stack spec-compliance review over `<stack-base>..<tip>`, followed by ONE holistic user-facing text review
  (`.agents/user-facing-text-review.md`, hard-coded to `gemini-4-neon` at `high` effort via Antigravity) since this
  stack changes user-visible in-app wording.
- **Decision logging and unattended fallback:** Log consequential design choices in `log.md` with a scannable `DECISION`
  label and the alternatives considered. Follow `plans/AGENTS.md`, "Unattended means no questions": never ask the
  maintainer anything in conversation (no question tool, no optional follow-up prompt). Decide routine implementation
  forks within the agreed scope and log them as `DECISION`; block per `plans/.agents/executing.md`, step 10 (Blocking)
  only when remaining work waits on a decision only the maintainer can make (including any unlisted rule change that
  qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer").
- **Dependencies:** None. (Note: `launcher-yolo-visible-before-enter.md` and `held-click-consent-changes.md` also edit
  `crates/gui/farhelm-gui/src/launcher/view.rs` in orthogonal areas; they do not share user actions, state transitions,
  or spec rules with this plan, so no `(after ...)` ordering is needed.)
- **Done criterion:** Every PR in the linear stack exists as a draft PR and has passed its per-PR `opus` `high` review
  gate, all six findings are removed from `efforts/user-experience-tweaks/` and its `INDEX.md`, this plan's `TODO.md`
  entry is removed in the last code PR, all validation and step 11 reviews pass, and any `## Decisions` entry is
  satisfied.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Must honor

- `CONTRACT/global.md` `R-KJ5VF`: Controls that perform the same operation on the same target behave identically and
  explain themselves with the same wait reason (`menu::launcher_wait`).
- `CONTRACT/global.md` `R-0GZCQ`: Refusals are visible and say what to do (including `Cmd+N` while busy and unavailable
  recent setups).
- `INTERNALS.md` `R-48XTJ`: Provider wording is dispatched exhaustively with no provider comparisons or wildcard arms in
  shared code.
- `INTERNALS.md` `R-F64VS`: Do not override a confirmed maintainer decision without the maintainer (preserving
  `R-EYQVX`'s search order).
- `CONTRACT/agent-integration.md` `R-5BEXS`: While a hook-setup save runs, keep the launcher open and block Settings
  buttons from covering a save error (`.busy(self.hook_save_holds_form(cx))` and `on_launcher`).
- `CONTRACT/launcher-composer.md` `R-EYQVX`: Composer search keeps setup order; unavailable and retired setups never
  count as usable for preference boosts or the default highlight.
- `CONTRACT/launcher-composer.md` `R-7Y3X4` and `crates/gui/farhelm-gui/src/launcher/search/CONTRACT.md` `R-GCKJP`: The
  applied-setup mark survives hand edits, Reset clears it, another fill sets it, and permission Undo restores the
  previous mark (alongside the pinned recent filter).
- `CONTRACT/launcher-composer.md` `R-NY78N` and `CONTRACT/sessions-lifecycle.md` `R-THAT6`: Replace with and Restart
  with still show held search results and recent setups disabled with their reason and refuse them if reached.
- `CONTRACT/launcher-composer.md` `R-ZVB57`, `R-YPHS5`: Enter's behavior does not change; only the copy describing Enter
  matches the mode.
- `CONTRACT/launcher-composer.md` `R-QXVGM` and `crates/gui/farhelm-gui/src/components/CONTRACT.md` `R-ZXHK1`: Colors
  come only from theme tokens; refusals/errors use warning colors, loading/hints use ordinary text, permission danger
  stays red.
- `CONTRACT/launcher-flow.md` `R-Q6GC6`: Clicking a recent setup fills the form; Enter on its highlight in the empty
  command pane launches unless filling drops a waiting template or fails `R-MQ2SJ`.
- `CONTRACT/launcher-flow.md` `R-RHA5A` and `CONTRACT/environments-containers.md` `R-TWC9W`: Recipe and place travel
  together; disabled rows apply nothing and give a reason; retired container selections stay refused with an
  explanation.
- `CONTRACT/launcher-flow.md` `R-0762X`, `R-S5F31` and `crates/gui/farhelm-gui/src/store/CONTRACT.md` `R-XTSRJ`:
  Launches and host-registry changes exclude each other; a busy launcher never accepts a second launch.
- `CONTRACT/launcher-flow.md` `R-MQ2SJ`, `R-KYPFG`, `R-G2CDR`, `CONTRACT/checkouts.md` `R-QHP63`,
  `CONTRACT/templates-quick-launch.md` `R-NJ651`, and `crates/gui/farhelm-gui/src/templates/INTERNALS.md` `R-SETXJ`:
  Dropped quick launches and host wakes keep their own reports; the `"Started"` report keeps nothing busy; `Cmd+N` still
  brings back a waiting New form once the launcher is free; the quick switcher and sequence pill share `launcher_wait`.
- `CONTRACT/sessions-lifecycle.md` `R-V600X` and `CONTRACT/sessions-restart.md` `R-ZHVGQ`: The Restart with Return hint
  follows **Restart** vs **Stop and restart** when work starts or ends; consent is unchanged.
- `CONTRACT/environments-recipes.md` `R-88WM4`, `R-BVTTT` and `crates/gui/farhelm-gui/src/templates/INTERNALS.md`
  `R-6E2MM`: Unsupported recipes stay visible and disabled, snapshot building stays explicit, and the template editor
  shares placement controls without checking launch readiness.
- `CONTRACT/environments-sandbox-sessions.md` `R-DHHS2`, `R-43XN2`, `R-SM6K2`, `R-9Y3T0`, `R-QFTN1`, `R-G5A4N`,
  `R-CTE70`, `R-XVXMX`: Tensorlake setup line keeps its first-missing-step ordering (separate from the empty-recipes
  line); missing recipes and place hosts make a setup inapplicable; recent setups restore recipe and place rather than
  the old host; New beside a sandbox and Clone keep a missing recipe unavailable in the form; a new sandbox's Folder
  stays fixed to home and the destination note stays; environment launch steps and announcements are unchanged.
- `CONTRACT/hosts-connection.md` `R-505C2` and `crates/gui/farhelm-gui/src/launcher/recents/CONTRACT.md` `R-28N2Z`:
  Recent setups stay tied to the install the user saw; forgotten container setups withdraw immediately from open
  launcher lists without mutating an already-applied draft.
- `CONTRACT/tensorlake-hosts.md` `R-6J06Y`, `R-EZK2T` and `CONTRACT/session-status-row.md` `R-4WW0S`: Host wake pill
  precedence, timing, and failures are unchanged; spinners step and rest on the shared clock.
- `CONTRACT/session-list.md` `R-E2SJQ`: **New** stays the sidebar's one filled control.
- `CONTRACT/desktop-chrome-and-ui.md` `R-4J7VJ` and `crates/gui/farhelm-gui/src/layers/CONTRACT.md` `R-FQ0R9`,
  `R-TP5EW`: Every clickable control and icon has hover text saying what it is or does; pills take no input or focus and
  open no layer.
- `CONTRACT/feedback-announcements-help.md` `R-Y8HCE`, `R-B54V2`: Welcome dialog keeps its starting focus on **Add a
  remote host** while **Start a session** is unavailable and keeps its actions.
- `CONTRACT/settings-and-preferences.md` `R-JAXZF`, `CONTRACT/keyboard-focus.md` `R-AMCX3`, `R-R6TZG`, `R-8E0C9`,
  `R-DK175`, `R-KR9GC`, `R-QTNR6`, `R-FSJA7`, `R-7MQW1`, `R-CAC7H`, and `crates/gui/farhelm-gui/src/focus/CONTRACT.md`
  `R-C6Q1P`, `R-RW94D`: Wait reasons, status/warning text, and unavailable/busy states reach assistive technology via
  polite live announcements; closing Settings returns focus safely; a newer focus move wins over an older one; focus
  rests on the drawn home control, home never steals focus from a control, and a first launch over an empty fleet still
  ends with focus on the new session's terminal.
- `crates/gui/farhelm-gui/src/components/CONTRACT.md` `R-NJES0`, `R-N9C6S`, `R-95RYK`, `R-665XY`, `R-SCPF4`: Required
  label/help/role, host text escaped in `HostSentence`, busy controls stop taking clicks, and live second counts use the
  shared one-second ticker clock.

### Must change

Each edit below is a routine alignment following directly from the six UX findings and is carried out in the PR whose
code makes the old rule incomplete or false. Where a rule's existing text has unquoted sentences beyond the excerpt
shown, keep those unchanged sentences intact:

1. **`CONTRACT/launcher-composer.md` `R-9JKB8`** (PR 1):
   - Current: Summary: "…with mark, mode placeholder, Close, Return hint and per-mode help (details in detail)." Detail:
     "The command field starts with the launcher mark and a placeholder naming its mode, with Close alongside it. While
     empty, it shows the Return shortcut for launching."
   - Planned: Summary: "…with mark, Close, and a placeholder, help and Return hint that match what the mode can change
     and what Enter does (details in detail)." Detail: "The command field starts with the launcher mark and a
     placeholder naming its mode, with Close alongside it. The placeholder, accessible name and hover help invite only
     what the mode can change. While empty, the field shows the Return shortcut with what Enter does there: launches in
     New and Clone, replaces in Replace with, and restarts, or stops and restarts while the agent is working, in Restart
     with (R-V600X)." (Keep the rest of the rule intact.)
2. **`CONTRACT/launcher-flow.md` `R-CHJ9S`** (PR 1):
   - Current: "The Recent group appears in launcher results only when it has matches for the current filter."
   - Planned: Summary: "The Recent group appears in launcher results only when it has matches for the current filter.
     Applying a recent setup from the side column does not narrow that column's filter (detail)." Detail: "Applying a
     recent setup from the side column keeps the column's filter as it was before, so the other setups stay in reach. A
     pick from search filters by the form instead, so its marked row can show (R-7Y3X4). Editing a choice the filter
     uses, the host or the destination away from the filled setup, applying a template or Reset choices also returns to
     filtering by the form. Permission Undo brings back the filter together with the mark (R-7Y3X4)."
3. **`CONTRACT/environments-containers.md` `R-9E7MH`** (PR 1):
   - Current: "Applying one creates a fresh environment. A missing recipe or container host stays unavailable until the
     user changes that choice."
   - Planned: Add to summary: "one whose recipe or container host is gone is disabled with the reason". In detail, keep
     "Applying one creates a fresh environment." and the remaining adoption/identity-check sentences, replacing "A
     missing recipe or container host stays unavailable until the user changes that choice." with: "Once the recipe list
     or host list it depends on has loaded, a setup whose recipe or container host is gone shows disabled with the
     reason Launch would give, can't be applied, and comes after usable setups in the side column. A setup already
     applied keeps the missing choice, unavailable, until the user changes it."
4. **`crates/gui/farhelm-gui/src/launcher/recents/INTERNALS.md` `R-Z9J65`** (PR 1):
   - Current: "Recent setups sort by frequency, descending, the newest retained occurrence breaking ties."
   - Planned: "Recent setups sort by frequency, descending, the newest retained occurrence breaking ties. The side
     column puts setups that can't be used now (retired, or whose recipe or container host is gone) after the usable
     ones, each group in that order (R-9E7MH). Search keeps the plain order (R-EYQVX)." Add the new strip ordering test
     to `enforced_by`.
5. **`CONTRACT/launcher-flow.md` `R-2D97P`** (PR 2):
   - Current detail: "While no recipe is chosen, the note gives at most the host's reason."
   - Planned: Add to summary: "When the loaded catalog has no recipe a container can run, explain what a recipe is and
     link to Settings → Recipes." Replace that detail sentence with: "While no recipe is chosen, that note gives at most
     the host's reason. When the loaded catalog has no recipe this provider can run, a separate line says so, explains
     what a recipe is and offers **Open Settings → Recipes** (R-9BKQW)."
6. **`CONTRACT/launcher-flow.md` `R-B0KFE`** (PR 2):
   - Current: No empty-catalog sentence.
   - Planned: Add to summary and detail: "When the loaded catalog has no recipe a sandbox can run, a separate line says
     so, explains what a recipe is and offers **Open Settings → Recipes** (R-9BKQW)."
7. **`CONTRACT/launcher-flow.md` `R-JWW47`** (PR 2):
   - Current: No empty-list sentence.
   - Planned: Add to summary: "A Recipe list with nothing to offer, here or in the launcher, opens on one unavailable
     row that says why." Add to detail (for both launcher and template editor): "A Recipe list with nothing to offer
     opens on one unavailable row that says there are no recipes and where to create one, or that they are loading or
     couldn't be loaded."
8. **`CONTRACT/settings-and-preferences.md` `R-9BKQW`** (PR 2):
   - Current: Lists the messages that carry a Settings button without the empty-recipes notice or refusal, and its
     focus-recovery paragraph covers only "the launcher's setup line or refusal alert".
   - Planned: After New sandbox's setup line in the message list, add "New container's and New sandbox's line that no
     recipe can run there, and the refusal after Launch for the same reason;". Update the focus paragraph: "If the
     launcher's setup line, no-recipes line or refusal alert loses its Settings button while it has focus or focus would
     return to it, use **Open Settings → Recipes** in New sandbox (R-X40DV) and **Cancel** elsewhere."
9. **`CONTRACT/environments-sandbox-sessions.md` `R-X40DV`** (PR 2):
   - Current: Summary: "removes a Settings button on the setup line or a refusal"; Detail: "a Settings button
     disappearing from the setup line or a refusal alert".
   - Planned: Summary: "removes a Settings button on the setup line, the empty-recipes notice or a refusal"; Detail: "a
     Settings button disappearing from the setup line, the empty-recipes notice or a refusal alert".
10. **`crates/gui/farhelm-gui/src/launcher/INTERNALS.md` `R-FSGZE`** (PR 2):
    - Current: Summary: "check the setup and refusal buttons last drawn"; Detail: "Only render records which of
      `open_setup` and `open_fix` it drew."
    - Planned: Summary: "check the setup, no-recipes and refusal buttons last drawn"; Detail: "Only render records which
      of the setup, no-recipes and refusal buttons it drew."
11. **`CONTRACT/session-view.md` `R-07QD0`** (PR 3):
    - Current: "**Start a session** opens the same launcher as New and is disabled whenever New is unavailable."
    - Planned: "**Start a session** opens the same launcher as New and is unavailable whenever New is. Both then stay in
      the Tab order and say what Farhelm is waiting for." Update the cited `while_start_is_disabled...` test reference.
12. **`CONTRACT/desktop-chrome-and-ui.md` `R-VM3S6`** (PR 3):
    - Current summary: "Cmd+N in the Mac desktop app opens New with the same prefill, even from a focused terminal,
      unless a modal is open or New is disabled. These key actions apply only to presses and repeats that dictation has
      not consumed under R-6VHWT."
    - Planned summary: "Cmd+N in the Mac desktop app opens New with the same prefill, even from a focused terminal,
      unless a modal is open or New is unavailable. With no modal open, a press while New is unavailable shows the
      reason for about four seconds, except over a launch's own progress or wake pill. These key actions apply only to
      presses and repeats that dictation has not consumed under R-6VHWT." In detail, keep both existing sentences (the
      `R-6VHWT` dictation condition and the prefill sentence) and add the unavailability/exception sentence after them.
13. **`CONTRACT/desktop-chrome-and-ui.md` `R-8CDKF`** (PR 3):
    - Current: "New's hover text names the Cmd+N shortcut in the Mac desktop app only."
    - Planned: "New's hover text names the Cmd+N shortcut in the Mac desktop app only; the Linux app has no New
      shortcut. While New is unavailable, the hover text says what it is and gives the wait reason instead (R-4J7VJ,
      R-07QD0)."
14. **`CONTRACT/keyboard-focus.md` `R-R9CNH`** (PR 3):
    - Current: Summary ends with "While Start a session is disabled, the window has no home control." Detail: same.
    - Planned: Summary: "With no terminal on screen and an empty fleet, focus rests on Welcome's Start a session in the
      main pane, also while it is unavailable, when it says what it waits for and Enter there does nothing." Detail:
      "With no terminal on screen and an empty fleet, focus rests on **Start a session** in the main pane. Enter there
      opens the launcher and Tab reaches the three links below it. While Start a session is unavailable (R-07QD0) it
      stays home and keeps its place in the Tab order. Its help gives the wait reason, and Enter and Space do nothing."
      Update the cited `while_start_is_disabled...` test reference.
15. **`crates/gui/farhelm-gui/src/focus/INTERNALS.md` `R-TQE7R`** (PR 3):
    - Current detail: "Homes go undrawn in ordinary use when the interrupted card is made home before its first frame,
      or when Welcome's Start a session is disabled during a launch or a host change."
    - Planned detail: "Homes go undrawn in ordinary use when the interrupted card is made home before its first frame."
      (Summary stays.)
16. **`crates/gui/farhelm-gui/src/layers/CONTRACT.md` `R-8WQ97`** (PR 3):
    - Current detail: the launch pill "is for the product's launch progress pill and the 'Started' report after it (one
      slot for both; the launcher decides which shows)".
    - Planned detail: keep the sequence-pill and per-slot replace/hide sentences intact, updating the launch-pill
      description to: "The launch pill (`layers::show_launch_pill`) is for the launch progress and wake pills, the
      'Started' report and the brief reason `Cmd+N` can't open New (R-VM3S6). They share one slot and the launcher
      decides which shows. The `Cmd+N` reason may replace a 'Started' report, never a progress or wake pill, and its
      timer hides only its own pill id. It can show while a sequence is armed."
17. **`CONTRACT/launcher-flow.md` `R-E733N`** (PR 3):
    - Current: Summary begins "After about two seconds pending…"; Detail: "Once the launch request has waited about two
      seconds, a small pill at the bottom of the window shows a spinner and a status: Launching, Restarting or
      Replacing, the captured host's name and elapsed seconds…"
    - Planned: Summary begins: "After about two seconds pending (for a quick launch still out of sight, from the press
      that started it, unless it woke a host), a non-interactive pill shows Preparing/Launching/Restarting/Replacing,
      the host once known, …" (keep the rest of the summary intact). Detail (after first sentence): "A quick launch
      prepared out of sight counts the two seconds, and the elapsed time shown, from the press that started it only
      while that launch stays out of sight. Once New has been shown, or after a host wake (R-EZK2T), it counts from when
      the create is sent. Until its request goes out the status says what is being prepared, such as **Preparing
      checkout on** the host (naming the host only once templates have resolved and the draft has no environment
      target). It then changes to Launching without starting the seconds again. Each status is announced once, never the
      seconds. While a host wake shows its own pill, that pill stays instead."

### Concern checklist

- **`R-3BX7G` (supervisor wire):** No — GUI-only changes; no helm–supervisor protocol messages, framing, hello,
  grid/direct-agent streams, or stored launches change.
- **`R-6D400` (terminal and agent host wire):** No — no changes to `terminal-host`, `agent-host`, client tags,
  adoption/replay, or snapshots/checkpoints.
- **`R-RDJKN` (release site and web):** No — no changes to `get.farhelm.io`, `farhelm.io`, or feedback endpoints.
- **`R-ZM4W8` (persisted state):** No — no changes to database schemas, file formats, state-directory layouts, stored
  preferences, or persisted defaults (pinned recent filter and press time live in memory).
- **`R-QMPWJ` (running sessions):** No — no changes to running session paths, resumed conversations, or cross-build
  handoff.
- **`R-C5698` (installer and updater layout):** No — no changes to installer, updater, uninstall, Mac bundle, or release
  artifacts.
- **Path-independent concerns:**
  - Wire/persisted format, default meaning, or snapshot fixture? No. (GUI golden hashes in
    `crates/gui/farhelm-gui/tests/goldens.txt` are checked and updated if rendered launcher scenes change.)
  - Survives restart of helm/supervisor/desktop app or running session after update? No.
  - Installer/updater layout, Mac bundle, or release site? No.
  - CLI surface agents are taught or what an agent sees in its terminal? No.
  - Outbound connection, credential flow, trust decision, or destructive action? No — Restart with and Replace with
    command-box copy more accurately labels existing destructive/interrupting actions without altering consent guards
    (`CONTRACT/destructive-consent.md` and `R-ZHVGQ` honored).
  - Per-harness or per-provider branch outside `AGENTS.md`, "Code rules"? No — reuses existing `ProviderUi::noun()` and
    provider-neutral `destination_rows::RECIPE_HELP` without adding any provider comparison, `matches!`, or wildcard arm
    in shared code (`R-48XTJ` honored).
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):** Checked — no new unapproved
  overlap or concurrent-action machinery is added. Keeping **New** / **Start a session** / `Cmd+N` unavailable while a
  launch or host change is in flight preserves existing exclusion; opening Settings → Recipes uses the existing modal
  Settings layer over the launcher while respecting `R-5BEXS` during a hook-setup save; hidden quick-launch checkout
  preview is an existing bounded host round trip (up to 20s per attempt) that already holds the launcher busy, and this
  plan only surfaces progress after 2 seconds.

### Execution-time review

Follow `plans/.agents/executing.md`, "Executing one plan", step 11 (one whole-stack spec-compliance review over
`<stack-base>..<tip>`, never per-PR) and `.agents/spec-compliance-review.md`, "Repeating a review". Any unlisted rule
change discovered during execution that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the
maintainer", is a block (step 10). Verified local text and spec corrections do not restart ordinary code review, scope
reassessment, or unaffected runtime checks.

## Release note

No release note needed.
