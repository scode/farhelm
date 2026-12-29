# Show higher launcher permissions in view before Enter can launch

This goal file instructs an unattended executing session running in a checkout of `scode/farhelm`. It executes two
closely related `TRIAGE_OUTCOMES.md` entries as a two-PR linear stack per
`review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes":

1. `trailing-enter-launch-agent-higher-permissions.md` (`fix spec+code`)
2. `trailing-first-enter-leave-higher-mode.md` (`fix spec+code`)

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
`cargo xtask records path plan/launcher-yolo-visible-before-enter` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is the working log for this run, and its `notes/` directory holds anything a later holder
needs. Never create a working log beside the checkout.

Invoke the `agent-resumeable` skill on that resolved `log.md` path:

- If `log.md` already exists, read it in full and cross-check it against reality (VCS state, open
  `plan/launcher-yolo-visible-before-enter/*` PRs on GitHub, and any `## Decisions` section appended to this goal file)
  before resuming where the previous session left off (`plans/.agents/executing.md`, "Executing one plan", step 7).
- If `log.md` does not exist, treat this as a fresh start.

The resource watchdog's status file is not part of the record: place it at
`farhelm-plan-launcher-yolo-visible-before-enter-watchdog.json` in the parent directory of the executing checkout
(derived per `scode-build-goal`, "Placing the files"), never inside the `plan/launcher-yolo-visible-before-enter` record
directory. Resolve the watchdog script `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
at run time.

## Execution mode

Run this goal in explicit `no-workhorse` mode (settled on the 2026-12-29 planning page):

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
`farhelm-plan-launcher-yolo-visible-before-enter-watchdog.json` in the parent directory of the executing checkout:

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

Ensure that picking an agent on the session launcher's Agent tab whose effective permission mode is in a higher danger
group than what was displayed (such as a YOLO-default agent or registered custom agent) always presents the updated
permission mode on screen before `Enter` or **Launch** can start the session — whether the user picked the agent with
Space, a click, `Enter`, a cross-agent model pick, or a tab switch — and keeps YOLO and Custom permission modes visible
in the fixed footer even when the form body scrolls the Permissions row below the fold.

### Acceptance criteria

1. **Wait for presentation on any agent pick that raises permissions (PR 1 —
   `trailing-enter-launch-agent-higher-permissions.md`):**
   - Selecting any agent (built-in or custom) via Space, click, `Enter`, or a cross-agent model pick (`search.rs` /
     `model_field.rs`) that automatically raises the effective permission mode to a higher danger group than what was
     displayed (`R-5RZZ4`, treating `Guarded` as the baseline before the first agent pick unless `YOLO` is already
     displayed — preserving `choices.rs`'s `permissions != Some(Yolo)` rule so a hidden remembered mode like `Approve`
     compares against `Guarded` while an already-shown `YOLO` stays `YOLO` — after a shell, or when switching from a
     non-YOLO Command tab), as well as switching to an inactive Agent or Command tab via Enter, Space, or click
     (`hook_question.rs::switch_tab`), increments `launch_revision` immediately.
   - Any `Enter` press or **Launch** click arriving before a frame with that new `launch_revision` has been presented
     (`R-TS3VJ`) is ignored and launches nothing — across all launcher modes (`New`, `Clone`, `Replace with…`,
     `Restart with…`), even on hosts configured to skip YOLO confirmation.
   - Once the updated frame is presented, a fresh `Enter` or **Launch** click launches normally.
   - Picking an agent whose effective permission is in the same or safer danger group continues to launch immediately on
     `Enter`.
   - Direct `Enter` on an explicit focused `YOLO` permission segment still applies `YOLO` and launches in one press
     (`R-YPHS5`); `choose_permissions` does not bump `launch_revision`.
2. **Compact red permission label in the fixed launcher footer (PR 2 — `trailing-first-enter-leave-higher-mode.md`):**
   - On the **Agent tab only** (never on the Command tab, and never for plain shells `Bash` / `Zsh`), whenever launching
     would use **YOLO** or **Custom** permissions (including built-in YOLO-default agents, explicit YOLO/Custom picks,
     and registered custom agents), the launcher's fixed footer shows a compact red permission label
     (`Permissions: YOLO` or `Permissions: Custom`) placed **left of Cancel** inside the existing
     `DialogFrame::footer_actions` slot alongside any `Host: <words>` wake-phase label (`launcher-wake-phase`), with
     zero changes to `crates/gui/farhelm-gui/src/components/dialog.rs`.
   - Group 0 → Group 1 raises (`Approve`/`Chat` → `Guarded`) still wait for presentation under PR 1, and show **no**
     footer permission label.
   - The label uses `id("launcher-footer-permission")`, `.role(Role::Label)`, and `.aria_label(label)` matching the
     exact displayed text (`R-R6TZG`), uses red danger theme tokens (`R-QXVGM`, `R-ZXHK1`), is not a Tab stop
     (`R-E3V4R`), never scrolls the focused agent chip offscreen or moves focus (`R-BW0PR`), and never calls
     `reveal_footer` or `footer_band` (`R-GN61V`, `R-A373P`).
   - Because `Launcher::render` captures `self.launch_revision` into `self.launch_frame` on the same pass that renders
     the footer label, PR 1's `launch_revision` bump guarantees that the frame drawing the footer label is presented
     before `Enter` or **Launch** starts the session — including in a short window (`720 x 560`, `R-A373P`) or scrolled
     form with many custom agent registrations where the Permissions row sits below the fold.
3. **Spec alignment, goldens, history entry, and triage bookkeeping:**
   - Refresh and inspect affected Agent-tab YOLO/Custom launcher golden hashes in
     `crates/gui/farhelm-gui/tests/goldens.txt` in PR 2 (`R-ZXHK1`).
   - Update `CONTRACT/launcher-composer.md` (`R-YPHS5` in PR 1 and PR 2; `R-A646P` in PR 2) and record the 2026-12-28
     triage decisions and 2026-12-29 planning-page confirmations in `spec-lore/HISTORY.md` (`R-SMCM7`).
   - Each PR removes its `review_feedback_queue/` file and `review_feedback_queue/INDEX.md` entry, moves its
     `TRIAGE_OUTCOMES.md` entry (with final `Execution` recording change ID, bookmark, and PR URL) to the end of
     `TRIAGE_OUTCOMES_ARCHIVE.md`, and adds a changelog fragment under `releasing/changelog.d/`.

## Decisions already made

Do not silently reverse any of these settled decisions:

1. **`trailing-enter-launch-agent-higher-permissions.md` (`TRIAGE_OUTCOMES.md`, 2026-12-28, `fix spec+code`):**
   - Decision: One question settled 2 findings: "Picking a YOLO-default agent in New session: should Farhelm always show
     the higher permission mode in view before Enter can launch?" The maintainer chose "Fix both — wait for display on
     any pick, and show a compact permission label beside Launch" on 2026-12-28.
   - Completion criteria: Bump the presentation guard whenever any agent selection (Space, click, or Enter)
     automatically raises permissions to a higher danger group, ignoring Enter and Launch clicks until the updated
     permission mode has been presented on screen. Update R-YPHS5 and add a test for Space/click + immediate
     pre-presentation Enter.
2. **`trailing-first-enter-leave-higher-mode.md` (`TRIAGE_OUTCOMES.md`, 2026-12-28, `fix spec+code`):**
   - Decision: Same 2026-12-28 maintainer choice ("Fix both — wait for display on any pick, and show a compact
     permission label beside Launch").
   - Completion criteria: Show a compact permission label (e.g. `Permissions: YOLO` or the matching custom-flags label)
     beside **Launch** in the launcher's fixed footer whenever launching would use YOLO or custom permissions (covering
     custom agents as well, without scrolling the focused agent chip offscreen), and require that footer label to be
     presented before Enter/Launch starts the session. Update R-YPHS5 and add tests (including short window / scrolled
     form).
3. **Footer label placement (planning questions page, 2026-12-29 — Option A, confirmed for `R-A646P`):**
   - Place the compact red permission label **left of Cancel** inside the existing `DialogFrame::footer_actions` slot
     alongside any `Host: <words>` wake-phase label (`launcher-wake-phase`), keeping all footer action buttons
     contiguous on the right and making zero changes to `crates/gui/farhelm-gui/src/components/dialog.rs`.
4. **Tab scope (planning questions page, 2026-12-29 — Option A, confirmed for `R-YPHS5` and `R-A646P`):**
   - **Agent tab only.** The compact footer permission label and the new agent-pick presentation guard apply to the
     Agent tab only (never the Command tab, and never plain shells).
5. **Execution mode, review gate, and release note (planning questions page, 2026-12-29):**
   - `no-workhorse` mode (explicitly stopping `scode-galaxy-brain` if active); per-PR review gate Option 1 (single
     fresh-context `opus` agent at `high` effort with the general charter; no per-PR spec-compliance review); release
     note `No release note needed.`.

## Implementation outline and requirement sources

### Requirement sources

- **User request and settled decisions:** The two `TRIAGE_OUTCOMES.md` entries above and the 2026-12-29 planning-page
  confirmations (Option A placement left of Cancel in `DialogFrame::footer_actions`, Option A Agent tab only for
  `R-YPHS5` and `R-A646P`).
- **Binding repository constraints:** `AGENTS.md` (Code rules, Conventional Commits, Changelog fragments, Tests and
  validation), `plans/AGENTS.md`, `plans/.agents/executing.md`, `review_feedback_queue/.agents/execute-outcomes.md` (one
  PR per outcome; do not split `fix spec+code`), `website/AGENTS.md` ("Regular changes do not edit docs pages"), and the
  rules in `## Spec compliance` (notably `R-YPHS5` preserving single-`Enter` launch on an explicit `YOLO` permission
  segment, `R-5RZZ4` danger-group ordering and banner independence, `R-A646P` footer layout, `R-QXVGM` / `R-ZXHK1` theme
  tokens, `R-R6TZG` `.role(Role::Label).aria_label(...)`, `R-TS3VJ` frame presentation, `R-GN61V` / `R-A373P` no
  `reveal_footer`, and `R-SMCM7` `spec-lore/HISTORY.md` record).
- **Planner-proposed implementation choices (with reasons and reuse analysis):**
  - **Compute the pre-edit displayed permission baseline inside `crates/gui/farhelm-gui/src/launcher/draft.rs` (`Edit`)
    and bump `launch_revision` in `choices.rs::chose` + `hook_question.rs::switch_tab`:**
    - `choose_harness`, `choose_custom_agent`, and cross-agent model picks (`search.rs`
      `Row::Model`/`Row::HistoryModel`, `model_field.rs` `pick_model`/`resolve_typed_model`) all route through
      `LaunchDraft` edits into `Launcher::chose` (`crates/gui/farhelm-gui/src/launcher/view/choices.rs`). Computing the
      pre-edit baseline in `draft.rs` (preserving `choices.rs`'s `permissions != Some(Yolo)` rule before the first agent
      pick, treating `Tab::Command` as `Yolo` only when `command.effective_yolo() == Some(true)` and `Guarded`
      otherwise, and checking `before.tab != Tab::Agent` as well as `switched_agent` in `switch_agent`) and returning
      whether an automatic agent/model pick raised permissions on `Edit` covers Space, click, `Enter`, and cross-agent
      model picks in one place without touching `components/radio_group.rs` or `model_field.rs` (editing
      `crates/gui/farhelm-gui/src/launcher/view/search.rs` only to remove its pre-edit
      `self.draft.choose_tab(Tab::Agent)` on the `same_agent` branch so `draft.rs::choose_catalog_model` /
      `choose_history_model` switch `self.tab = Tab::Agent` after capturing `before.tab`; this keeps the 5 launcher
      source paths in 1 shard at 164.3 KB, and 2 shards at 188.2 KB once `tests/goldens.txt` is included).
    - Keep this `R-YPHS5` baseline separate from `LaunchDraft::escalation_since`: `escalation_since` intentionally
      returns `None` on a first unchosen-default agent pick and after a shell (`R-5RZZ4` top banner), whereas `R-YPHS5`
      requires waiting for presentation in both cases; merging them would blur two contracts.
    - Also bump `launch_revision` in `switch_tab` (`crates/gui/farhelm-gui/src/launcher/view/hook_question.rs`) whenever
      switching tabs reveals a different tab (covering click/Space switches from Command tab into an Agent tab holding
      YOLO/Custom).
    - In `harness_choices`'s `.on_enter` closure, check `!launcher.last_frame_shows_launch()` directly rather than
      passing a transient flag between `on_change` and `on_enter`.
    - Never bump `launch_revision` in `choose_permissions` so direct `Enter` on an explicit `YOLO` segment keeps its
      single-press launch under `R-YPHS5` (and `Custom` continues focusing its flags editor).
  - **Reuse `DialogFrame::footer_actions` and `displayed_permission()` + `permission_display()` for the footer label:**
    - In `crates/gui/farhelm-gui/src/launcher/view.rs`, compute `footer_permission_label(&self) -> Option<&'static str>`
      on `Tab::Agent` only from `self.displayed_permission()` (excluding shells via
      `!harness.is_some_and(LaunchHarness::is_shell)`) and `permission::words::permission_display`, returning
      `Some("Permissions: YOLO")` or `Some("Permissions: Custom")` for `Yolo` / `Custom` and `None` otherwise (including
      `Guarded`, `Approve`, `Chat`, and shells).
    - Combine any `launcher-wake-phase` (`Host: <words>`) and `launcher-footer-permission` in one
      `div().flex().flex_wrap().items_center().gap(px(8.))` passed to `DialogFrame::footer_actions(...)`. Zero changes
      to `components/dialog.rs`.
    - Style `launcher-footer-permission` with red danger theme tokens (`R-QXVGM`, `R-ZXHK1`, matching the launcher's
      compact danger pill styling in Light and Dark themes) and set `.role(Role::Label).aria_label(label)`.
    - Do not use `footer_band` or `reveal_footer` (`R-GN61V`, `R-A373P`): `DialogFrame` already pins the footer row
      while the body scrolls at `MIN_WINDOW_SIZE` (`720 x 560`), whereas `reveal_footer` scrolls the whole card to the
      bottom and would push the focused agent chip offscreen.
    - PR 2 adds no new presentation-gating logic; it relies on PR 1's `launch_revision` bump (and existing bumps)
      captured in `Launcher::render` on the same frame that paints the footer label.

### PR slicing and steps

#### PR 1: `plan/launcher-yolo-visible-before-enter/01-wait-for-presentation-on-any-pick`

Executes `trailing-enter-launch-agent-higher-permissions.md`.

1. **Unified permission-raise presentation guard:**
   - In `crates/gui/farhelm-gui/src/launcher/draft.rs`, compute the pre-edit displayed permission baseline before
     switching `self.tab = Tab::Agent` in `switch_agent`, `choose_catalog_model`, and `choose_history_model` — treating
     `Guarded` as the baseline before the first agent pick unless `YOLO` is already displayed (preserving `choices.rs`'s
     `permissions != Some(Yolo)` rule so a hidden remembered mode like `Approve` compares against `Guarded` while an
     already-shown `YOLO` stays `YOLO`), after a shell, or when switching from a non-YOLO Command tab — check
     `before.tab != Tab::Agent` as well as `switched_agent` in `switch_agent`, and expose on `Edit` whether an
     agent/model choice raised permissions to a higher danger group (`R-5RZZ4`), keeping `LaunchDraft::escalation_since`
     untouched.
   - In `crates/gui/farhelm-gui/src/launcher/view/search.rs`, remove the pre-edit `self.draft.choose_tab(Tab::Agent)` on
     the `same_agent` branch (`search.rs:641-643`) so `draft.rs::choose_catalog_model` and `choose_history_model` switch
     tabs after capturing `before.tab`.
   - In `crates/gui/farhelm-gui/src/launcher/view/choices.rs`, bump `self.launch_revision += 1` inside `Launcher::chose`
     when `edit` raised permissions (covering `choose_harness`, `choose_custom_agent`, and cross-agent model picks from
     `search.rs` and `model_field.rs`), without bumping in `choose_permissions`. Simplify `harness_choices`'s
     `.on_enter` to return early when `!launcher.last_frame_shows_launch()`.
   - In `crates/gui/farhelm-gui/src/launcher/view/hook_question.rs`, bump `self.launch_revision += 1` in `switch_tab`
     when switching to a different tab so Enter, Space, and click switches to an inactive Agent or Command tab all wait
     for presentation (`TabStrip::on_enter` in `view.rs` can check
     `launcher.draft.tab != shown_tab || !launcher.last_frame_shows_launch()` without redundantly re-bumping
     `launch_revision`).
2. **Spec and history updates (PR 1):**
   - Update `CONTRACT/launcher-composer.md` (`R-YPHS5` summary and detail for switching to an inactive Agent or Command
     tab by Enter, Space, or click and for any agent pick — Enter, Space, click, or cross-agent model pick, including
     custom agents — waiting for presentation after raising permissions, without promising a footer label for Group 0 →
     Group 1 raises).
   - Add a dated `## Maintainer-confirmed decisions` entry in `spec-lore/HISTORY.md` (`R-SMCM7`) citing `R-YPHS5` for
     `trailing-enter-launch-agent-higher-permissions.md`.
3. **Tests, triage bookkeeping, and changelog fragment (PR 1):**
   - Add deterministic tests in `crates/gui/farhelm-gui/src/launcher/view_tests.rs` (and `search_view_tests.rs` for the
     search path) using raw key/click dispatch without presenting in between: Space/click on a built-in YOLO-default
     agent and on a custom agent followed by immediate pre-presentation `Enter` or **Launch** click launches nothing,
     and post-presentation `Enter` launches; cross-agent model pick targeting a YOLO-default agent followed by immediate
     pre-presentation `Enter` launches nothing and post-presentation `Enter` launches; with `OpenCode` already selected
     on the hidden Agent tab and the launcher on `Tab::Command` (`Runs in YOLO mode: No`), picking an OpenCode model
     (`Row::Model` / `Row::HistoryModel`) via search ignores an immediate pre-presentation `Enter` or **Launch** click
     and launches on post-presentation `Enter`; when `YOLO` is already displayed before the first agent pick (remembered
     `YOLO` or `yolo` picked via search), pressing `Enter` on `OpenCode` still launches immediately in one press;
     switching from `Goose` `Approve` (Group 0) to `Claude` `Guarded` (Group 1) waits for presentation; switching from
     `Command` tab (`Runs in YOLO mode: No`) to an `Agent` tab holding `OpenCode` via click/Space or search waits for
     presentation; direct `Enter` on the focused `YOLO` permission segment still launches in one press (`R-YPHS5`).
   - Remove `review_feedback_queue/trailing-enter-launch-agent-higher-permissions.md` and its
     `review_feedback_queue/INDEX.md` entry; graduate the `TRIAGE_OUTCOMES.md` entry (recording change ID, bookmark, and
     PR URL) to the end of `TRIAGE_OUTCOMES_ARCHIVE.md`; add a changelog fragment under `releasing/changelog.d/`.

#### PR 2: `plan/launcher-yolo-visible-before-enter/02-footer-permission-label`

Executes `trailing-first-enter-leave-higher-mode.md`.

1. **Fixed-footer permission label (Agent tab only, left of Cancel):**
   - In `crates/gui/farhelm-gui/src/launcher/view.rs`, add `footer_permission_label(&self) -> Option<&'static str>`
     returning `Some("Permissions: YOLO")` or `Some("Permissions: Custom")` on `Tab::Agent` only (never `Tab::Command`,
     never shells, never `Guarded`/`Approve`/`Chat`), derived from `self.displayed_permission()` and
     `permission::words::permission_display`.
   - Render `id("launcher-footer-permission")` with `.role(Role::Label).aria_label(label)` and red danger theme tokens
     (`R-QXVGM`, `R-ZXHK1`) inside `DialogFrame::footer_actions` alongside any `launcher-wake-phase` (`Host: <words>`)
     label in a wrapping flex container (left of **Cancel**; zero changes to `components/dialog.rs`; no `reveal_footer`
     or `footer_band`).
   - Do not add presentation-gating bumps to `choose_permissions`; rely on PR 1's `launch_revision` / `launch_frame`
     presentation gating.
2. **Spec and history updates (PR 2):**
   - Update `CONTRACT/launcher-composer.md` (`R-YPHS5` summary and detail adding
     `"— keeping YOLO and Custom visible in the fixed footer (R-A646P) —"` without promising a footer label for Group 0
     → Group 1 raises; `R-A646P` summary and detail specifying the compact red permission label placed left of Cancel in
     the fixed footer on the Agent tab whenever launching would use YOLO or Custom permissions).
   - Update the dated `spec-lore/HISTORY.md` entry (`R-SMCM7`) to cite both `R-YPHS5` and `R-A646P`, recording
     `trailing-first-enter-leave-higher-mode.md` and the 2026-12-29 planning-page confirmations (Agent tab only, left of
     Cancel in `footer_actions`).
3. **Tests, golden refresh, triage bookkeeping, and changelog fragment (PR 2):**
   - Add deterministic tests in `crates/gui/farhelm-gui/src/launcher/view_tests.rs`: short window (`720 x 560`,
     `R-A373P`) with many custom agent registrations so the Permissions row sits below the fold — verify picking a
     YOLO/custom agent draws `launcher-footer-permission` within visible window bounds with `Role::Label` and exact
     `aria_label` `"Permissions: YOLO"` while keeping the focused agent chip in view, first `Enter` reveals without
     launching, and second `Enter` after presentation launches; verify `"Permissions: Custom"` for Custom flags; verify
     no footer label on `Goose` `Approve` → `Claude` `Guarded`, on `Bash`/`Zsh` shells, or on `Tab::Command`; verify
     coexistence with `Host: <words>` (`launcher-wake-phase`).
   - Run `python3 scripts/check-gui-lints.py` and `python3 scripts/check-gui-goldens.py`, inspect every changed
     Agent-tab YOLO/Custom launcher golden image in Light and Dark themes to verify the red footer permission label and
     contrast, and refresh and publish the affected hashes in `crates/gui/farhelm-gui/tests/goldens.txt`
     (`scripts/check-gui-goldens.py --update` and `scripts/gui-goldens.py publish`, `R-ZXHK1`).
   - Remove `review_feedback_queue/trailing-first-enter-leave-higher-mode.md` and its `review_feedback_queue/INDEX.md`
     entry; graduate the `TRIAGE_OUTCOMES.md` entry (recording change ID, bookmark, and PR URL) to the end of
     `TRIAGE_OUTCOMES_ARCHIVE.md`; add or amend the changelog fragment under `releasing/changelog.d/`.

### Validation checks

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, `.agents/validation.md`, and
`.agents/test-authoring.md` (supplying `.agents/test-authoring.md` verbatim to the per-PR reviewer when tests change):

- `cargo fmt --all -- --check`
- `cargo clippy --all-targets -- -D warnings`
- `python3 scripts/record-test-run.py --runner nextest --kind development --selection 'launcher view, search, escalation, checkout, and template dispatch tests' --concurrency '4 nextest slots; retries 0' -- cargo nextest run -p farhelm-gui --lib -E 'test(/^launcher::view_tests::/) | test(/^launcher::search_view_tests::/) | test(/^launcher::escalation_tests::/) | test(/^launcher::checkout_tests::/) | test(/^launcher::replace_with_tests::/) | test(/^launcher::restart_with_tests::/) | test(/^templates::dispatch_tests::/)'`
- `python3 scripts/check-gui-lints.py`
- `python3 scripts/record-test-run.py --runner custom --kind development --selection 'GUI golden check for launcher footer permission label' -- python3 scripts/check-gui-goldens.py`
- `python -B scripts/check-test-sleeps.py` (with the isolated interpreter per `docs/test-sleep-check.md`)
- `python3 -B scripts/spec-for check`
- `python3 releasing/check-changelog.py format`
- `dprint check` on touched Markdown/JSON files

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, modifying `components/dialog.rs` or
`components/radio_group.rs`, expanding into the Command tab, or adding presentation gating to direct permission picks),
run a fresh-context review at your own model and effort using this exact charter:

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
necessary, and what simpler alternative was ruled out). A close reuse-versus-duplication call that stays within agreed
scope is a routine fork: decide it after reassessment and log it as `DECISION`. Repeated corrective reviews of the same
component also require reassessing its necessity before another repair round. Give any same-model sub-agents bounded
units within the outline; unapproved new mechanisms are outside their task, and if discovered mid-unit they leave that
part unimplemented and report the dependency honestly at their checkpoint rather than building it.

## PR discipline and repository rules

- Use the `jjstack` skill to build the two-PR linear stack on `main@origin` (or on this plan's own open PRs when
  resuming — never another plan's PRs, and never rebase mid-run onto `main@origin`; see `plans/.agents/executing.md`,
  "Executing one plan", steps 6, 8, and 11).
- Use bookmarks `plan/launcher-yolo-visible-before-enter/01-wait-for-presentation-on-any-pick` and
  `plan/launcher-yolo-visible-before-enter/02-footer-permission-label`.
- Keep PRs as drafts; never mark ready and never merge. Restructure a PR in place rather than stacking a fixup PR on top
  (including open PRs from earlier runs of this plan).
- Keep each outcome's `fix spec+code` and triage bookkeeping together in its own PR
  (`review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes").
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments".
- Never edit anything under `plans/` (`plans/AGENTS.md`, "Editing rules").
- Do not edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`,
  "Regular changes do not edit docs pages"); an optional factual pointer note in `website/docs-notes.d/` is fine for the
  next docs refresh.

## Review gate

Before finishing each PR, run a single fresh-context code review on **`opus`** at **`high`** effort (explicit demand:
Option 1, launched natively or through `scode-harness-shellout`; do not embed harness launch commands here). Supply the
reviewer with this full charter, the executing checkout root (filled in at run time), the commit range or bookmark to
review, the goal's acceptance criteria and settled decisions, `.agents/test-authoring.md` verbatim when tests change,
and the private findings file path:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address what the reviewer finds before moving on. Do not commission a per-PR spec-compliance review
(`plans/.agents/executing.md`, "Executing one plan", step 8); the unit of spec-compliance review is the whole finished
stack at step 11.

## Decision logging

Log every major design or implementation decision in `log.md` (inside the `plan/launcher-yolo-visible-before-enter`
record) as it happens, prefixed with a scannable `DECISION` label and stating the alternatives considered, so the
maintainer can inspect and revisit them later.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation — no direct question, no harness question
tool, no approval prompt, no optional "want me to…?" offer (`plans/AGENTS.md`, "Unattended means no questions").

- Resolve routine implementation forks within agreed scope using the option that best fits the plan, its settled
  decisions, and the specs; log consequential choices as `DECISION`. Remove unnecessary planner-invented machinery if
  the agreed behavior and repository constraints still hold.
- Any material scope expansion, weakened guarantee, omitted required behavior, or unlisted rule change that needs the
  maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") cannot be authorized by a review
  finding or decision log: block via `plans/.agents/executing.md`, "Executing one plan", step 10 (`queue block`).
- Things the maintainer should know and optional follow-ups go into the delivery report as statements.

## Done criterion

The goal is achieved when both draft PRs (`plan/launcher-yolo-visible-before-enter/01-wait-for-presentation-on-any-pick`
and `plan/launcher-yolo-visible-before-enter/02-footer-permission-label`) exist on GitHub, have passed their `opus`
(`high`) review gate and targeted checks, and satisfy the latest `## Decisions` entry (if any). Whole-stack
spec-compliance review, holistic user-facing text review, and delivering the report are the executor's closing step
(`plans/.agents/executing.md`, "Executing one plan", step 11).

## Spec compliance

### Routing commands

- **Planned paths** (2 shards when `tests/goldens.txt` is included — 188.2 KB must-read, 0 KB legacy; 1 shard at 164.3
  KB for the 5 launcher source paths):
  ```sh
  python3 -B scripts/spec-for crates/gui/farhelm-gui/src/launcher/view.rs crates/gui/farhelm-gui/src/launcher/view/choices.rs crates/gui/farhelm-gui/src/launcher/view/search.rs crates/gui/farhelm-gui/src/launcher/draft.rs crates/gui/farhelm-gui/src/launcher/view/hook_question.rs crates/gui/farhelm-gui/tests/goldens.txt
  ```
- **Affected product parts:** `launcher-composer`, `launch-agent-options`, `destructive-consent`, `keyboard-focus`,
  `harness-custom` (each via `python3 -B scripts/spec-for --part <part>`).

### Planning checklist of concerns

- **Root `INTERNALS.md` concern triggers:** `R-3BX7G` (supervisor wire) No; `R-6D400` (terminal/agent host wire) No;
  `R-RDJKN` (release site/web) No; `R-ZM4W8` (persisted state) No; `R-QMPWJ` (running sessions) No; `R-C5698`
  (installer/updater) No.
- **Path-independent concerns (`.agents/spec-compliance-review.md`):**
  1. Wire/persisted compatibility or snapshot fixtures: No wire or persisted format changes; affected Agent-tab
     YOLO/Custom launcher golden hashes in `crates/gui/farhelm-gui/tests/goldens.txt` are refreshed and inspected in PR
     2 (`R-ZXHK1`).
  2. Surviving restart / running session after update: No.
  3. Installer/updater/Mac bundle/release site: No.
  4. CLI surface agents are taught / terminal output: No.
  5. Outbound connection, credential flow, trust decision, or destructive action: **Yes** — strengthens
     permission-escalation visibility and pre-launch presentation gating for YOLO and Custom agent launches. Opened
     `CONTRACT/launcher-composer.md`, `CONTRACT/launch-agent-options.md`, `CONTRACT/destructive-consent.md`,
     `CONTRACT/helm-connection.md`, `CONTRACT/harness-custom.md`, `CONTRACT/keyboard-focus.md`, and
     `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (all already routed by `launcher/CONTRACT.md`).
  6. Per-harness or per-provider branch outside `AGENTS.md` Code rules: No (uses exhaustive `LaunchHarness` permission
     methods and `danger(...)`).
- **Short UI operations:** Selecting an agent chip, updating `launch_revision`, and painting the footer permission label
  are synchronous local UI updates inside the modal launcher dialog (`DialogFrame`), while `launch_revision` /
  `launch_frame` (`R-TS3VJ`) prevents rapid input from racing ahead of the rendered frame.

### Must honor

- `CONTRACT/launcher-composer.md` (`R-QXVGM`, `R-E3V4R`, `R-169ME`): Permission danger stays red using theme tokens
  only; Tab order and starting focus stay unchanged (footer label is not a Tab stop); refusals, warnings, and inline
  YOLO questions stay in their bounded scroll region without displacing the fixed footer.
- `CONTRACT/launch-agent-options.md` (`R-5RZZ4`, `R-2456G`, `R-BCYZQ`, `R-5F6PH`) & `CONTRACT/harness-shells.md`
  (`R-8TXJ4`): Keep danger-group ordering, top red escalation banner trigger rules (including omitting the banner on
  first unchosen-default agent pick and direct permission picks), canonical permission words (`YOLO`, `Custom`), and no
  footer label for shells (`Bash`, `Zsh`).
- `CONTRACT/harness-custom.md` (`R-MNKMN`, `R-XR5J9`) & `CONTRACT/session-creation.md` (`R-TFMRJ`): Custom agents count
  as YOLO; Command-tab YOLO classification stays untouched.
- `CONTRACT/destructive-consent.md` (`R-MSEN9`) & `CONTRACT/helm-connection.md` (`R-G9KB0`, `R-YT23K`, `R-XRNS6`):
  Enforce presentation gating across `New`, `Clone`, `Replace with…`, and `Restart with…` for both keyboard `Enter` and
  **Launch** clicks.
- `CONTRACT/keyboard-focus.md` (`R-R6TZG`): Expose `launcher-footer-permission` via
  `.role(Role::Label).aria_label(label)` matching the exact visible text.
- `CONTRACT/desktop-chrome-and-ui.md` (`R-A373P`, `R-4J7VJ`): Keep both the focused agent chip and the fixed footer
  permission label visible at `MIN_WINDOW_SIZE` (`720 x 560`) without scrolling the focused chip offscreen.
- `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (`R-TS3VJ`): Gate on actual frame presentation (`when_shown` /
  `launch_frame`), not GPUI's pre-key dirty draw.
- `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-ZXHK1`, `R-GN61V`, `R-PPBCM`, `R-FD7CR`, `R-YPT41`): Use theme
  tokens only (`scripts/check-gui-lints.py`; verify Light/Dark contrast) and keep
  `crates/gui/farhelm-gui/tests/goldens.txt` green under `scripts/check-gui-goldens.py` by refreshing and inspecting
  affected Agent-tab YOLO/Custom launcher goldens; never call `reveal_footer` / `footer_band` to scroll the whole card;
  preserve `RadioGroup`'s `on_change` / `on_enter` contract and single-`Enter` launch on an explicit focused `YOLO`
  permission segment (`R-YPHS5`).
- `crates/gui/farhelm-gui/src/focus/CONTRACT.md` (`R-BW0PR`): Selecting an agent chip scrolls nothing.
- `crates/gui/farhelm-gui/src/launcher/INTERNALS.md` (`R-84YN8`) & `crates/gui/farhelm-gui/src/templates/INTERNALS.md`
  (`R-TZDNA`): Keep Launch's accessible name carrying operation and target without reintroducing old target/choices
  summaries, and keep template-batch presentation gating working on `launch_revision`.
- `INTERNALS.md` (`R-48XTJ`, `R-4DGJ9`, `R-SMCM7`, `R-F64VS`): Dispatch exhaustively across harnesses with no
  per-harness branching in shared code.

### Must change

Every edit below is an explicit step in its owning PR above:

1. **`R-YPHS5` (`CONTRACT/launcher-composer.md`)** — _Agent-tab-only scope confirmed with the maintainer on the
   2026-12-29 planning questions page (Option A); core presentation wait and footer visibility follow directly from the
   2026-12-28 settled decision_ (PR 1 updates the any-pick presentation wait; PR 2 adds the `R-A646P` fixed-footer
   cross-reference):
   - **Current summary:** "Enter on a choice button applies it then launches through the ordinary path (or shows the
     refusal). Enter on an inactive Agent or Command tab only selects it. Wait for the new tab to appear and a fresh
     launch action, even on a host that skips YOLO confirmation. An agent choice that raises permissions above the
     displayed mode (R-5RZZ4), including YOLO after a shell, waits for a fresh launch action after the new mode appears,
     even if the host would not ask. Dropping a waiting template launches nothing (R-4VP47). Custom instead focuses its
     flags editor (other controls in detail)."
   - **Planned new summary (after PR 2):** "Enter on a choice button applies it then launches through the ordinary path
     (or shows the refusal). Switching to an inactive Agent or Command tab (by Enter, Space, or click) only selects it
     and waits for the new tab to appear before a fresh launch action, even on a host that skips YOLO confirmation. Any
     agent choice (Enter, Space, click, or cross-agent model pick, including custom agents) that raises permissions
     above the displayed mode (R-5RZZ4), including YOLO after a shell, shows the new mode — keeping YOLO and Custom
     visible in the fixed footer (R-A646P) — and waits for a fresh launch action after that frame appears, even if the
     host would not ask. Dropping a waiting template launches nothing (R-4VP47). Custom instead focuses its flags editor
     (other controls in detail)."
   - **Planned detail update:** Align the detail paragraph to cover switching to an inactive Agent or Command tab (by
     Enter, Space, or click) and any agent choice (Enter, Space, click, or cross-agent model pick, including custom
     agents), preserve `Guarded` as the baseline before the first pick unless `YOLO` is already displayed, state that
     YOLO and Custom stay visible in the Agent tab's fixed footer (`R-A646P`) without scrolling the focused agent chip
     offscreen (never promising a footer label for Group 0 → Group 1 raises like `Approve`/`Chat` → `Guarded`), require
     a presented frame showing the new mode before `Enter` or **Launch** starts the session, and keep direct `Enter` on
     an explicit `YOLO` permission segment launching in one press.
2. **`R-A646P` (`CONTRACT/launcher-composer.md`)** — _Option A placement (left of Cancel in `footer_actions`) and
   Agent-tab-only scope confirmed with the maintainer on the 2026-12-29 planning questions page_ (PR 2):
   - **Current summary:** "Footer actions sit right: Cancel, quiet Reset and Save as template, then the main action with
     a Return key cap and an operation-and-target name."
   - **Planned new summary:** "Footer actions sit right: Cancel, quiet Reset and Save as template, then the main action
     with a Return key cap and an operation-and-target name; on the Agent tab, when launching would use YOLO or custom
     permissions, the fixed footer also shows a compact red permission label to the left of Cancel so the mode stays in
     view while the body scrolls."
   - **Planned detail update:** Mirror the Agent-tab-only scope, left-of-Cancel placement beside any host wake-phase
     label, canonical wording (`Permissions: YOLO` / `Permissions: Custom`), accessible `Role::Label` name (`R-R6TZG`),
     and exclusion of shells and Group 0/1 modes.
3. **`spec-lore/HISTORY.md` (`R-SMCM7`)** — _follows directly from settled decisions_ (PR 1 adds entry for `R-YPHS5`; PR
   2 adds `R-A646P` and the 2026-12-29 confirmations):
   - Add a dated `## Maintainer-confirmed decisions` entry citing `R-YPHS5` and `R-A646P`, recording the 2026-12-28
     triage decisions (`trailing-enter-launch-agent-higher-permissions.md`, `trailing-first-enter-leave-higher-mode.md`)
     and the 2026-12-29 planning-page confirmations (Agent tab only, left of Cancel inside
     `DialogFrame::footer_actions`).

### Execution-time spec review

Run the whole-stack spec-compliance review once at `plans/.agents/executing.md`, "Executing one plan", step 11, and
handle follow-up edits under `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed above
that needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a block
(`plans/.agents/executing.md`, step 10). Verified local text and spec corrections do not restart ordinary code review,
scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
