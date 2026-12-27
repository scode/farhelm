# Plan: Show the selected Codex model immediately and confirm it for Restart

**Depends on:** `remove-prompt-strip-exp.md` (must land on `main` first so prompt-strip tests and GUI goldens stay in
sync; marked `(after remove-prompt-strip-exp.md)` in `plans/queue/INDEX.md`).

## Goal

In Codex (Farhelm) sessions, show the user's selected model and effort immediately in the prompt strip (removing the
separate white "Next turn" line under the editor), verify model and effort switches on accepted local turn starts even
when Codex emits no `thread/settings/updated` notification on the stable API so plain Restart keeps the confirmed
choice, and handle routine MCP server startup and root warning notifications by meaning so normal startup stays quiet
while real startup failures surface cleanly.

Source TODO entry (verbatim):

> - **Show the selected Codex model immediately and confirm it for Restart.** In the Farhelm interface, put the selected
>   model and effort in the prompt strip. Verify switches even when Codex sends no settings notification. Keep routine
>   MCP startup quiet and surface failures. Follow “Codex model switches and startup notices” in the brief. Effort:
>   `efforts/direct-agent-experience.md`.

### Acceptance criteria

- Scope is Codex (Farhelm) plus protocol-neutral additive display metadata in `farhelm-proto` and prompt-strip /
  slash-menu rendering in `farhelm-gui` (left absent/no-op for other harnesses). Terminal sessions, Antigravity
  (Farhelm) / ACP, launcher defaults, and the separate `· exp` removal remain untouched.
- Uses only the documented stable Codex app-server protocol (`experimentalApi` stays `false`): `Thread`,
  `ThreadReadParams`, `ThreadSettings`, `McpServerStatusUpdatedNotification`, and `WarningNotification`. No rollout
  files, private APIs, transcript inference, dummy prompts, or experimental opt-in.
- Two consecutive model/effort switches with no `thread/settings/updated` events produce one metadata-only `thread/read`
  (`includeTurns: false`) per accepted local start carrying a switch, show matching prompt-strip state, emit zero
  spurious warnings, and preserve the second confirmed pair across plain Restart.
- Stable `thread/read` never proves permissions: all `R-072SE`, `R-3CZP5`, and `R-2G0T3` Guarded/YOLO opening checks,
  settings-update validation, YOLO latch, turn interruption, and lost-output recovery permission gates stay strictly
  intact.
- The prompt strip displays the host-accepted pick immediately (never optimistically persisting a menu highlight before
  host acceptance), removes the duplicate white "Next turn" line and its 17 px height reservation, renders selections
  atomically, displays muted qualifiers (`Next turn`, `Checking`, `Unconfirmed`, legacy `Pending`, or none when idle
  after a pick or confirmed), exposes confirmed current settings distinctly in the slash menu and accessible description
  during work, and fits down to 320 px at maximum text size with no Antigravity regression and updated light/dark GUI
  goldens.
- Routine root `mcpServer/startupStatus/updated` `starting` and `ready` events (and expected teardown cancellations) are
  consumed silently without consuming the unknown-update notice; unexpected MCP failures/cancellations surface once per
  `(root, environment, server)` with safe guidance and no raw error text (buffered across start, resume, and `/clear`
  and checkpointed in format 12); root `warning` uses a bounded safe notice with fixed fallback; and genuinely unknown
  root updates keep the single compatibility notice and log a sanitized short ASCII protocol identifier via supervisor
  `tracing`.
- Checkpoint format advances to `FORMAT_V12` with frozen format 1–11 readability (format 11 adoption settling
  already-accepted switches with no read as unverified via `settle_restored`) and real-host format 12 adoption goldens.
- Protocol version stays unbumped (`SessionMeta` additions are optional, defaulted, strictly display-only, and tested in
  both directions and against retained snapshots under `R-GHG95` and `R-BHMV9`).
- All planned spec, manifest, and `spec-lore/` history updates land in the PR whose code changes the behavior; the
  covered TODO entry is removed from `TODO.md` in PR 3; changelog fragments are added under `releasing/changelog.d/`.

## Decisions already made

- **Maintainer direction (`efforts/direct-agent-experience.md`, "Codex model switches and startup notices",
  2026-12-27):** Plan one 3-PR stack in this sitting, ordered after `remove-prompt-strip-exp.md`. Supersedes the
  separate "Next turn" line under the editor. Scope strictly to Codex (Farhelm).
- **Pre-completion stale-read retry (settled on planning questions page):** Keep the single completion retry specified
  in the brief (capture the verified pre-switch pair; if a pre-completion read disagrees with the request but exactly
  matches that pre-switch pair, defer mismatch and issue one more `thread/read` at turn completion).
- **Slash-menu selection mark and idle-pick explanation (settled on planning questions page):** Keep the `current` pill
  on the confirmed reported setting, mark any pending or unconfirmed choice distinctly with a muted pill matching its
  phase (`next turn`, `checking`, `unconfirmed`, or `pending`) in a computed-width `flex_none()` slot (`R-44AXK`), and
  show a quiet non-selectable footer note at the bottom of the `/model` and `/effort` choice menu (alongside the strip's
  accessible description) explaining that an idle pick applies to the next new turn and is discarded on Restart or
  successful `/clear`.
- **Execution mode (settled at planning):** No-workhorse mode (the executing session works at its own model, with
  same-model sub-agents allowed at its judgment, and no galaxy-brain).
- **Per-PR review gate (settled on planning questions page):** Option 1 — a single fresh-context agent with the general
  charter below on **opus** at **high** effort.
- **Release note (settled on planning questions page):** `No release note needed.` (recorded in `## Release note`).
- **Effort brief ownership (settled per `plans/.agents/planning.md`):** This is an ordinary code plan; leave
  `efforts/direct-agent-experience.md` untouched (leave `Status:`, direction, existing decisions,
  `## Review of codex-model-confirm-and-notices`, and any new TODOs to plan review). Reassess the effort in the delivery
  report, explaining what was learned and recommending how much to take on next (or stopping).

## Implementation outline and requirement sources

### Requirement sources

1. **User request and settled decisions:** Verbatim TODO entry above; `efforts/direct-agent-experience.md` section
   `## Codex model switches and startup notices` (2026-12-27); planning questions answers (keep single pre-completion
   stale-read retry; distinct muted slash-menu pills + quiet menu footer note; Opus high per-PR reviewer; no release
   note highlight).
2. **Binding repository constraints:**
   - `CONTRACT/direct-agents.md` (`R-QHC43`, `R-P2FZ3`, `R-0STE1`, `R-3VV6W`, `R-Q52B9`, `R-ATSYP`, `R-3WY57`,
     `R-TVR0D`, `R-RRTQ6`, `R-VVYHG`, `R-0HQSX`, `R-N40W8`, `R-YC4WY`)
   - `CONTRACT/harness-codex.md` (`R-H7VBZ`, `R-072SE`, `R-FWH6F`, `R-JQ5EK`, `R-04E0J`, `R-ADNGT`, `R-D2MYX`,
     `R-93YG7`, `R-D5TWK`)
   - `crates/farhelm-proto/CONTRACT.md` (`R-GHG95`, `R-BHMV9`, `R-62WE3`) and
     `crates/farhelm-proto/src/direct_agent/CONTRACT.md` (`R-MG4R6`, `R-6A50T`, `R-77XBE`, `R-W3HK1`, `R-7KWMV`,
     `R-MQ6EB`)
   - `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-A6JEC`, `R-AE47K`, `R-PS4ZX`, `R-ACCKR`, `R-BWGME`,
     `R-ZE9PQ`, `R-GB1W8`, `R-3CZP5`, `R-2G0T3`, `R-650Q4`, `R-HCKBW`, `R-S4ME6`, `R-HADPJ`, `R-FW5K0`, `R-N0Z5E`) and
     `INTERNALS.md` (`R-K32D7`, `R-KMFRF`, `R-QNCX4`, `R-05KGH`, `R-FTVTY`, `R-BQ832`)
   - `crates/farhelm-supervisor/src/store/CONTRACT.md` (`R-ZRWZT`)
   - `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`R-F20D9`, `R-A70GF`, `R-P8XKC`, `R-67S0N`, `R-MVNCQ`),
     `INTERNALS.md` (`R-51AQN`, `R-DBDAA`, `R-7Q1B1`), and `crates/gui/farhelm-gui/INTERNALS.md` (`R-44AXK`, `R-VE9DD`,
     `R-RQX27`)
   - `CONTRACT/security.md` (`R-07RYQ`), `CONTRACT/keyboard-focus.md` (`R-R6TZG`, `R-AMCX3`), `CONTRACT/global.md`
     (`R-0GZCQ`, `R-BN9KY`), `INTERNALS.md` (`R-K9N6P`, `R-Y8JWQ`, `R-48XTJ`, `R-YNDD0`, `R-AC1JV`)
   - `website/AGENTS.md`, "Regular changes do not edit docs pages" (never edit `website/src/content/docs/` or
     `scripts/docs-shots/`; optional pointer note in `website/docs-notes.d/` only for non-obvious gotchas)
   - `plans/AGENTS.md`, "Editing rules" (code PRs never touch `plans/`) and "Trivial fixes go in the work, not the
     report" (GUI goldens update and publish belong in PR 2)
3. **Planner-proposed implementation choices (reusing existing mechanisms and incorporating planning reviews):**
   - **Format 11 adoption settlement:** Reuse
     `DirectAgentDriver::{on_restored, has_unsettled_restored, settle_restored}` (`codex.rs` + `runtime.rs`) so an
     already-accepted format 11 switch with no read settles unverified at the first admitted step after replay unless a
     journaled report settled it, without adding a new runtime hook.
   - **Existing `codex` primitives:** Reuse `Pending.deadline_ms` for the 60 s RPC deadline (persisting only the
     separate 2 s post-completion deadline on switch-check state, chained into `next_deadline_ms` / `on_deadline` like
     `Recovery::settings_deadline`); reuse monotonic `input::Turn.number` for local start identity; reuse
     `codex::root_id` and `settings::Pair::reported(thread, "reasoningEffort")` inside the dedicated `Call::SwitchRead`
     handler (keeping it strictly separate from `Call::ChildRead` and `Call::Recovery(Read::Root)`).
   - **Truthful `/clear` refusal during the ≤2 s post-turn check (`R-BWGME`, `R-0GZCQ`):** Add a non-wire
     `ClearObstacle::ConfirmingSetting` variant (returning
     `"the agent is still confirming a model or effort change. Try again in a moment."`) for
     `codex/open.rs::start_clear` when `self.settings.awaiting_confirmation()` is true, so Codex never emits
     `ClearObstacle::Setting`'s untrue `"press Escape to stop waiting"` instruction while
     `CodexDriver::pending_change()` exposes no `PendingKind::Settings` stop target.
   - **Single verification-failure notice:** Emit the once-per-failure explanation ("may have applied; choosing again
     retries it") from the supervisor's `NoticeKind::Warning` in `codex/settings.rs` rather than adding a second
     GUI-side dedup tracker (`R-AMCX3`).
   - **Clean `FORMAT_V12` layering across PR 1 and PR 3:** Add `codex::state_fits_format` (mirroring
     `acp::state_fits_format`) in PR 1 strictly for PR 1's switch-confirmation state (no dead PR 3 placeholder fields in
     PR 1). In PR 3, add the two MCP startup-failure sets (with `#[serde(default, ...)]`), extend `state_fits_format`
     for `< FORMAT_V12`, and add/update the unreleased `v12/` goldens (advancing to `FORMAT_V13` with new goldens only
     if `FORMAT_V12` has already shipped before PR 3 lands).
   - **PR 2 `SessionMeta` and `fit_meta`:** Keep `ConfigOption.current` at the existing `"Unknown"` sentinel on
     verification failure (`""` fails `check_id` under `R-77XBE`), with `ConfigOption.pending` empty unless a newer pick
     exists, and place the unverified attempt in a separate optional bounded display pair on `SessionMeta` alongside an
     optional `selection_phase` (`next_start` / `checking`). Update
     `crates/farhelm-supervisor/src/direct_agent/transcript.rs` (`fit_meta`) so shedding non-current choices falls back
     to exact IDs on the strip and truncating `config_options` clears `selection_phase` and the unverified display pair
     whenever the selection they qualify is dropped. Keep GUI strip labels (`Model`, `Effort`, `Permissions`) uncut
     (`R-QHC43`).
   - **PR 3 separation & reuse:** Keep the early MCP failure buffer strictly separate from frozen
     `CodexDriver.early_failures` (which guards fatal Guarded containment under Format 11). Share one small private
     `VecDeque`-backed 64-entry FIFO helper between PR 3's active dedup set and candidate buffer, reuse
     `farhelm_proto::text` (`R-99X1Y`) and `transcript::clamp_text` for safe server labels and warning fallbacks, and
     rely on existing `self.failed`, `on_end`, root filtering, and `self.warned` without extra teardown tracking or log
     rate-limiters. Emit ordinary `NoticeKind::Warning` / `NoticeKind::Info` (never `NoticeKind::CheckoutPrep`) so
     `R-F20D9` never hides MCP failures on Ready.

### PR breakdown (3-PR stack)

#### PR 1 (`plan/codex-model-confirm-and-notices/01-confirm-codex-switch`): Confirm Codex switches on accepted start

- **Supervisor (`crates/farhelm-supervisor/src/direct_agent/codex.rs`, `codex/input.rs`, `codex/settings.rs`,
  `codex/open.rs`, `checkpoint.rs`, `crates/farhelm-proto/src/direct_agent.rs` for non-wire `ClearObstacle`):**
  - Keep unsent (`pending`), sent (`sent`), reported (`active`), verified pre-switch pair, unverified display attempt,
    and saved (`saved`) choices distinct in `codex/settings.rs`.
  - At the existing local-start acceptance point in `codex/input.rs` (matching reply or echo, once), if a validated root
    `thread/settings/updated` already settled the switch, do nothing. Otherwise, only for an accepted local start
    carrying a model/effort switch, issue `thread/read` with `{ threadId: root, includeTurns: false }`. Never poll, load
    history, resume, or read on ordinary prompts, steers, child turns, or autonomous turns.
  - Add a dedicated `Call::SwitchRead` variant correlated by numeric request ID, root thread ID, and local start
    identity (`Turn.number`). Verify returned `threadId`, provider, and root identity via `codex::root_id`; parse
    `result.thread.model` and `reasoningEffort` via `Pair::reported` (missing field differs from explicit `null` effort;
    wire IDs only, never display labels; keep `model/rerouted` as a separate turn-only override).
  - Feed the complete pair through the existing comparison and persistence path: require a match on every requested
    field and save the whole reported pair once with the confirming reply's output offset (`R-ZRWZT`, `R-K32D7`). On a
    valid mismatch, show what Codex reports, warn once, and keep the last saved pair. A validated settings notification
    can win in either order with acceptance; retire a redundant read and ignore its late reply. Always validate
    subsequent permission updates. A newer unsent pick survives settlement unless it now equals the reported pair.
  - **Pre-completion stale-read retry:** Capture the verified pre-switch pair. If a first read issued before turn
    completion disagrees with the request but exactly matches that old pair, defer the mismatch and issue one more read
    at turn completion (immediately if already finished). Settle the second answer even if unchanged. A validated
    settings notification cancels the retry. Maximum two reads, one outstanding. A first read issued after completion is
    final.
  - **Deadlines and turn retirement:** Retire the turn, clock, and reroute normally. Give each read the 60 s `RPC_MS`
    deadline via `Pending.deadline_ms`. Between a stale reply and completion require the original live turn and no
    outstanding read. Once the turn has ended and a local start is waiting, arm at most 2 seconds (`2_000` ms)
    post-completion deadline in either arrival order (not extended by retraction or retry; persist absolute deadline and
    replay journaled replies before firing timers on adoption; a correlated answer processed before retirement wins;
    first expiry retires the check as unverified).
  - **Queue gating, `/clear` refusal, and capacity:** Gate only the idle branch of `can_send` (covering intake and
    dequeue) while a switch check is unresolved. Keep the `/clear` guard, using non-wire
    `ClearObstacle::ConfirmingSetting` (wait-a-moment text without an Escape hint). Explicitly call `release` after
    settlement by reply, notification, or expiry even on a silent stream; respect other holds, recheck attachments, and
    process deferred Stop first. Reserve three pending slots against child lookups (`MAX_PENDING - 3` for child reads:
    read, prompt/steer, interrupt) and skip the settings check if it would use either of the last two slots
    (`MAX_PENDING - 2`). Raise `CodexDriver::step_bound().messages` from `19` (`3 + ...`) to `20` (`4 + ...`), budgeting
    the extra write alongside an echo that also releases a steer and schedules a child lookup.
  - **Successor, failure, and unverified handling:** If a successor turn is observed before settlement (including a goal
    continuation already known at acceptance), settle unverified before handing over (keeping any already-confirmed
    pair; no read on the successor's behalf). Rejected starts get no read. On unsupported read, missing evidence,
    ordinary RPC error, no spare slot, or timeout, retire the check, warn once (explaining that the pick may have
    applied and choosing again retries it), retain the last saved pair, mark the whole pair unverified (even for
    effort-only), retain the attempted pair for display only, never drop a retry as redundant, never infer media support
    or carry stale effort into a new pick. For an effort-only retry on a previously known unchanged model, send that
    model explicitly with the requested effort; otherwise require a model pick first. `/clear` uses the saved pair or
    omits overrides. Never resubmit a prompt. Ignore duplicate, stale, and post-clear replies. Preserve protocol failure
    and lost-output handling for invalid envelopes or gaps.
  - **Checkpoints (`FORMAT_V12`), gap invalidation, and manifests:** Advance checkpoint format to `FORMAT_V12` with
    `codex::state_fits_format` rejecting format 12 fields/variants under older headers (checking raw JSON key presence
    so format 12 fields fail under `< 12` headers even when null, false, zero, or empty, per `R-HADPJ`). Keep formats
    1–11 readable. On format 11 adoption, wire
    `DirectAgentDriver::{on_restored, has_unsettled_restored, settle_restored}` so an already-accepted switch with no
    read settles unverified at the first admitted step after replay unless a report settled it (never holding the queue
    for a nonexistent RPC; unaccepted format 11 starts follow normal acceptance). Require one matching pending ID per
    outstanding read or the live pre-completion retry state. Invalidate any outstanding `Call::SwitchRead` and settle an
    unsettled switch check unverified on a journal gap (`R-2G0T3`), retaining the last saved pair. Add real-host format
    12 adoption goldens under `crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v12/` alongside the
    frozen goldens. Never backfill older sessions from a stored `thread/read`.
  - **Specs, manifests, and history (explicit co-change steps):**
    - Add permanent `[[owns]]` claim for `crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v12/` in
      `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`.
    - Add `"R-H7VBZ"` to `implements_rules` in `crates/farhelm-supervisor/src/store/CONTRACT.md`.
    - Reconcile `R-A6JEC`, `R-AE47K`, `R-PS4ZX` (summary & detail), `R-ACCKR`, `R-BWGME`, `R-ZE9PQ` (`PendingChanged`
      clarification), `R-3CZP5`/`R-2G0T3` (alignment + gap invalidation)
      (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`), `R-K32D7`
      (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`), `R-ZRWZT`
      (`crates/farhelm-supervisor/src/store/CONTRACT.md`), `R-H7VBZ` detail (`CONTRACT/harness-codex.md`), and `R-QHC43`
      detail paragraph 1 (`CONTRACT/direct-agents.md`).
    - Update `spec-lore/HISTORY.md` (`R-H7VBZ, R-QHC43`),
      `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`, and
      `spec-lore/crates/farhelm-supervisor/src/store/HISTORY.md`. Run `python3 -B scripts/spec-for check`.
  - **Tests:** Fake app-server and runtime/checkpoint tests covering every PR 1 scenario in
    `efforts/direct-agent-experience.md` ("Evidence to require before landing"): two consecutive switches without
    settings events (outbound overrides, one read each, no warnings, second saved pair on Restart), effort-only, null vs
    absent, mismatch, unsupported read, newer pick, queued and retracted messages, echo-before-reply,
    finish-before-reply, same-pair cancellation, delayed stale reads (stale→current and stale twice), reroute, rejected
    start, both notification orders, controlled-clock timeout and re-adoption on both sides of the confirming reply,
    proof that a model read cannot satisfy recovery or mask a permission change, journal-gap invalidation of an
    in-flight `Call::SwitchRead` or pre-completion stale-read retry (`R-2G0T3`, `R-A6JEC`), queue release on every
    terminal check outcome (including read failure and attachment eligibility changes), format 11 adoption with accepted
    switch and queued input (plus backpressure holding new viewer input via `has_unsettled_restored()` until
    `settle_restored` runs and unaccepted format 11 start following normal acceptance), slow read during a long turn,
    silent host after completion, successor, Low → High → failed verification → explicit Low retry, `/clear`
    wait-a-moment refusal during the ≤2 s check (`R-BWGME`), and `step_bound` = 20 echo + steer + child lookup test
    (`R-PS4ZX`).

#### PR 2 (`plan/codex-model-confirm-and-notices/02-show-codex-pick-in-strip`): Show the Codex pick directly in the prompt strip

- **Protocol (`crates/farhelm-proto/src/direct_agent.rs`, `direct_agent/tests.rs`):**
  - Add two additive, display-only optional fields on tolerant `SessionMeta` (no `PROTOCOL_VERSION` bump; verified in
    both directions and against retained snapshots under `R-GHG95` and `R-BHMV9`):
    - Optional selection phase enum (`next_start` / `checking`), omitted for adapters that do not use it.
    - Optional unverified display pair of bounded IDs (model required non-empty, optional effort; both validated with
      `check_id` under `R-77XBE`, forbidding an empty pair with no model).
  - Never base permissions, dispatch, media eligibility, or persistence on these display-only fields.
- **Supervisor (`crates/farhelm-supervisor/src/direct_agent/codex/settings.rs`, `transcript.rs`):**
  - Publish `selection_phase` (`next_start` for an unsent pick, `checking` while a sent switch awaits confirmation) and
    the unverified display pair (keeping `ConfigOption.current` at `"Unknown"` and `ConfigOption.pending` empty unless a
    newer pick exists, so older viewers and reconnect acknowledgements never mistake an unverified attempt for a pending
    or confirmed selection) in snapshots and live metadata updates. Clear the unverified display pair on a fresh
    verified report.
  - Update `fit_meta` in `crates/farhelm-supervisor/src/direct_agent/transcript.rs` (`R-ZE9PQ`): when shedding
    non-current choices leaves only IDs, the GUI falls back to exact IDs; when truncating `config_options` drops a
    selection, clear `selection_phase` and the unverified display pair too so no orphaned qualifier is drawn (keeping
    `SessionMeta::validate` and `R-77XBE` aligned on field-level bounds).
- **GUI (`crates/gui/farhelm-gui/src/direct_agent/view.rs`, `view/prompt_strip.rs`, `slash.rs`):**
  - Remove the duplicate white "Next turn" line under the editor (`next_turn_settings` and its 17 px height
    reservation); deduplicate choice-label lookup into one helper.
  - Drive all strip and menu display strictly from protocol-neutral `SessionMeta` fields with zero harness-name
    branching (`R-48XTJ`, `R-MVNCQ`).
  - Show the host-accepted pick immediately in the prompt strip (never optimistically persisting a menu highlight before
    host acceptance), resolving labels through existing choice lookup (falling back to exact IDs when choices were
    shed), using one row of settings with the normal stacked compact layout when narrow (and keeping `Model`, `Effort`,
    and `Permissions` labels uncut per `R-QHC43`).
  - Precedence: newer pending pick > unverified display pair > confirmed current. Render atomically: a pending model
    with no pending effort omits the Effort segment rather than borrowing the previous model's effort.
  - Strip states (Model stays green; muted qualifier at control/small label size beside the pair, including for
    effort-only changes; omitted if no selection is shown):
    - Idle after a pick: `Model B · Effort High · Permissions Guarded`
    - A still running, B selected for next start: `Model B · Effort High · Next turn · Permissions Guarded`
    - B sent, confirmation outstanding: `Model B · Effort High · Checking · Permissions Guarded`
    - B confirmed: `Model B · Effort High · Permissions Guarded`
    - B refused, A still confirmed: `Model A · Effort Low · Permissions Guarded`
    - Requested B, Codex reports C: `Model C · Effort Low · Permissions Guarded`
    - B accepted, verification failed: `Model B · Effort High · Unconfirmed · Permissions Guarded`
    - Older supervisor sending `pending` with no `selection_phase`: neutral `Pending` qualifier.
  - Escape and direction-isolate all displayed IDs/labels and accessible descriptions through `HostText` /
    `HostSentence` (`R-TVR0D`, `R-67S0N`, `R-07RYQ`).
  - During work, expose the confirmed reported pair in the strip's accessible description and in the slash menu. In
    `slash.rs`, freeze pending/unconfirmed selection marks per opening alongside `current`, keep `current` on confirmed
    reported settings, show a distinct muted pill (`next turn`, `checking`, `unconfirmed`, or `pending`) in a
    computed-width `flex_none()` pill slot (`R-44AXK`, including the pill status in the choice row's accessible name per
    `R-R6TZG`), and show a quiet non-selectable footer note at the bottom of the `/model` and `/effort` menu (never
    highlighted, no Tab stop, accounted for in layout without disrupting `child_indexes` or `MENU_MIN_ROOM`) plus in the
    strip's accessible description explaining that an idle pick applies to the next new turn and is discarded on Restart
    or successful `/clear` — gated strictly via protocol-neutral `SessionMeta` (`selection_phase == Some(NextStart)` or
    `ConfigOption.pending` present while idle on an older supervisor), so Antigravity (Farhelm) never displays it with
    zero harness-name branching (`R-48XTJ`, `R-QHC43` paragraph 10). Confirm `action_notes.rs` never counts an
    unverified display pair as pending or confirmed across reconnects (`R-A70GF`, `R-51AQN`).
  - Preserve fit priorities for queue count, context meter, and shortcuts; keep the strip within 2 rows at 320 px and
    maximum text size without cutting labels or displacing `N queued` or `Permissions` (verifying the worst-case 320 px
    - `TextSize::MAX` + `16 queued` + picked-command pill + `Unconfirmed` qualifier combination with the real text
      system per `R-VE9DD`, letting the qualifier yield before uncut labels, `N queued`, or `Permissions` while keeping
      its full status in the accessible description).
  - **Specs and history (explicit co-change steps):**
    - Reconcile `CONTRACT/direct-agents.md` (`R-QHC43`, `R-Q52B9` detail), `CONTRACT/harness-codex.md` (`R-H7VBZ`
      summary & detail), `crates/farhelm-proto/src/direct_agent/CONTRACT.md` (`R-MG4R6`, `R-77XBE`),
      `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-A6JEC`, `R-ZE9PQ`),
      `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`R-F20D9`), and
      `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-51AQN`).
    - Update `spec-lore/HISTORY.md` (`R-QHC43, R-Q52B9, R-H7VBZ`), `spec-lore/crates/farhelm-proto/HISTORY.md`,
      `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`, and
      `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`. Run `python3 -B scripts/spec-for check`.
  - **Tests and GUI goldens:**
    - Bidirectional proto round-trip and retained-snapshot tests (`R-GHG95`, `R-BHMV9`, `R-77XBE`) plus `transcript.rs`
      `fit_meta` test for label shedding and dropping `selection_phase` / unverified pair when `config_options`
      truncates (`R-ZE9PQ`).
    - Replace the GUI assertion expecting the extra line (`direct-agent-next-settings`); test idle, busy (`Next turn`),
      `Checking`, confirmed, refused, mismatch, `Unconfirmed`, legacy `Pending`, keyboard and pointer picks, menu marks
      (including real-text fit of every pill inside its `flex_none()` slot and accessible names), idle-pick footer note
      present on Codex idle picks and explicitly absent in Antigravity (Farhelm) `/model` and `/effort` menus,
      accessibility, reconnect (`action_notes.rs` unverified non-settlement), narrow 320 px / max zoom layout (including
      `16 queued` + picked-command pill + `Unconfirmed`), exact-ID fallback when choices are shed, and unchanged draft
      height. Inspect and publish updated light and dark GUI goldens (`scripts/check-gui-goldens.py --update`,
      `scripts/gui-goldens.py publish`) with no regression to Antigravity.

#### PR 3 (`plan/codex-model-confirm-and-notices/03-codex-startup-notices`): Handle Codex MCP startup and warning notifications by meaning

- **Supervisor (`crates/farhelm-supervisor/src/direct_agent/codex.rs`, `checkpoint.rs`):**
  - Hook early candidate-thread MCP failure buffering right beside `opening_settings` / `observe_resume_turn` (before
    the `self.root` early return and root filter) so start, resume, and `/clear` candidates are buffered while the
    current root continues to be handled normally during `/clear`.
  - After root filtering, consume `mcpServer/startupStatus/updated` for `starting` and `ready` silently (no activity
    change, does not consume `self.warned`, no work row).
  - Ignore MCP cancellation on expected teardown (session shutdown, after protocol failure `self.failed.is_some()`, or
    for a retired root; stopping one turn does NOT shut down a server).
  - Surface unexpected cancellation or failure once per `(root, environment, server)` key (never keyed by a truncated
    label). Forget that key on `starting` or `ready`. Use one small private `VecDeque`-backed 64-entry oldest-first
    evicting helper for both the active-root dedup set and the pre-opening candidate buffer (kept separate from frozen
    `CodexDriver.early_failures`). Reset the active dedup set on a fresh conversation; after committing a candidate root
    and resetting dedup, publish only its remaining buffered failures; drop candidates on refusal. Preserve both sets in
    checkpoint `FORMAT_V12` (extending `codex::state_fits_format` for `< FORMAT_V12` and updating the unreleased `v12/`
    adoption goldens — or advancing to `FORMAT_V13` if `FORMAT_V12` has shipped by then).
  - Present MCP failures with ordinary `NoticeKind::Warning` (never `NoticeKind::CheckoutPrep`), a bounded plain-text
    server label (using `farhelm_proto::text` + `transcript::clamp_text`), and a safe fixed reason: suggest signing in
    again for `reauthenticationRequired`, otherwise suggest checking that server's configuration. Never echo raw errors.
    A failed optional server never fails a healthy conversation.
  - Handle root `warning` (`WarningNotification`) separately with a bounded safe notice (`NoticeKind::Warning`) using
    `farhelm_proto::text` + `transcript::clamp_text` and a fixed fallback for untrusted free text that cannot be safely
    presented; never log raw warning text. Keep unrelated, child, and global notifications out of the root transcript.
  - For genuinely unknown root updates (including unknown MCP startup states), retain the single compatibility notice
    (`self.warned`) and emit a `tracing` diagnostic inside that once-per-run notice site accepting only short ASCII
    protocol identifiers (substituting a fixed label otherwise; no params, messages, settings, paths, tokens, or raw
    JSON in logs; replay may repeat the diagnostic).
  - Keep request refusal, malformed-message handling, and permission checks strictly independent of notification
    suppression.
  - **Specs and history (explicit co-change steps):**
    - Reconcile `R-GB1W8`, `R-AE47K`, and `R-PS4ZX` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) and
      append to `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`. Run
      `python3 -B scripts/spec-for check`.
  - **Tests:** Deterministic fake app-server, runtime, and checkpoint tests covering two interleaved MCP `starting` +
    `ready` updates before first prompt (zero notices), deduplicated actionable failure, fresh failure after retry,
    independent root warning, one unknown notice, malformed and private strings, unrelated thread, unsupported request,
    tracing log inspection, and early failures before opening reply on start, resume, and `/clear` (including rejected
    candidate), plus updated `v12/` adoption goldens. No paid vendor turns needed. (An optional real-binary timing check
    recipe with an isolated Codex home and local simulated provider on stable capabilities may be noted in the delivery
    report for future version checks, without spending live account turns.)
  - **Bookkeeping (last code PR):**
    - Remove the covered TODO entry from `TODO.md` in PR 3.
    - Add/update changelog fragments under `releasing/changelog.d/` per `AGENTS.md`, "Changelog fragments"
      (`python3 releasing/check-changelog.py format`).
    - Do not edit `efforts/direct-agent-experience.md` or `plans/`.

## Scope reassessment

Before implementing any substantial departure from the outline above (for example, adding a protocol version bump,
merging MCP failure buffering into `early_failures`, adding a new runtime hook instead of `settle_restored`, or
inventing a new label-shedding layout tier in `prompt_strip.rs`), run a fresh-context review at the executing session's
own model and effort using this charter verbatim, writing findings to a private file in the executor's scratch
directory:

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

Supply the original request, decisions, outline, current diff, and proposed departure (what changed, why it is
necessary, and which simpler alternative was ruled out). Repeated corrective reviews of the same component also require
reassessing its necessity before another repair round. A close reuse-versus-duplication call within agreed scope is
decided and logged as `DECISION`. Any same-model sub-agent runs bounded units within the outline and reports unapproved
new mechanisms back instead of building them.

## The checkout

This goal runs inside the checkout the executing session runs in: the nearest Git worktree or jj workspace containing
the session's working directory (a `.git` file counts as well as a `.git` directory). Confirm before doing anything else
that at least one remote of that nearest checkout points at GitHub repository `scode/farhelm` (comparing host, owner,
and repo name across SSH or HTTPS URLs with or without `.git`). Never try an enclosing checkout if the nearest one
fails. If it does not match `scode/farhelm`, stop before the resume protocol, write nothing (including the log), and
report the mismatch. All project paths in this goal are relative to the executing checkout's root.

## Resume protocol

Immediately after confirming the checkout, resolve this plan's record directory by running
`cargo xtask records path plan/codex-model-confirm-and-notices` from the checkout root
(`plans/.agents/outside-files.md`, "Files outside the repository"). Invoke the `agent-resumeable` skill anchored at
`<record-dir>/log.md`. If `log.md` already exists, read it in full and resume from where the prior session stopped —
cross-checking against GitHub and VCS state per `plans/.agents/executing.md`, "Executing one plan", step 7 — rather than
starting over. If it does not exist, start fresh.

## Execution mode

This goal explicitly requires **no-workhorse mode**:

- Do not send any unit of the executing agent's own decomposition to a weaker model or a lower effort than the executing
  session's own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when the run starts, this explicit no-workhorse choice is the user's instruction to stop it.
- Same-model, same-effort sub-agents are allowed at the executing agent's judgment when likely to finish sooner without
  costing quality (using separate worktrees or jj workspaces if concurrent writers might conflict; the executing agent
  owns the `jjstack` stack and every PR).
- Launch sub-agents natively when the required model is available natively, or through `scode-harness-shellout` when it
  is not.
- **Required exempt sub-agents (`plans/AGENTS.md`, "Sub-agents this file requires"):** The resume check, cold reads of
  Blocked questions and delivery reports, the whole-stack spec-compliance review (`plans/.agents/executing.md`, step
  11), the per-PR review gate below, scope reassessment, and the holistic user-facing text review (hard-coded to
  `gemini-4-neon` at `high` effort via Antigravity per `.agents/user-facing-text-review.md`) are required by the
  planning system or this goal and are exempt from any delegation restriction.

## PR discipline and review gate

- Set up the base from `main@origin` (once `remove-prompt-strip-exp.md` has landed on `main`, or this plan's own open
  `plan/codex-model-confirm-and-notices/*` PRs on resume, never another plan's PRs) per `plans/.agents/executing.md`,
  "Executing one plan", step 6. Stay on that base for the rest of the run: do not rebase onto `main@origin` mid-stack or
  before delivery.
- Split the work into the 3-PR linear stack above using `jjstack`, with bookmarks
  `plan/codex-model-confirm-and-notices/01-confirm-codex-switch`,
  `plan/codex-model-confirm-and-notices/02-show-codex-pick-in-strip`, and
  `plan/codex-model-confirm-and-notices/03-codex-startup-notices`. Keep PRs as drafts; never mark one ready and never
  merge. Restructure commits cleanly rather than stacking corrections on top (including across earlier runs' open PRs).
- Follow `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Tests and validation"),
  `.agents/test-evidence.md`, and `.agents/validation.md` for commit/PR prose, fragments, and validation (including
  `.agents/test-authoring.md` and `python -B scripts/check-test-sleeps.py` on Rust test changes). Never edit `plans/` in
  code PRs.
- **Per-PR review gate (explicit demand):** Before finishing each PR, launch a fresh-context reviewer on **opus** at
  **high** effort (natively if available, otherwise through `scode-harness-shellout`; no skill; never write a launch
  command into this goal) with:
  - the repo root of the executing checkout, the PR's commit range or bookmark, and a findings file path in the
    executor's scratch directory;
  - the full text of `.agents/test-authoring.md` verbatim whenever tests or fixtures change; and
  - this complete charter: review the PR's changes for general correctness (bugs, unhandled cases, broken invariants,
    wrong behavior against this goal's acceptance criteria), design (whether the shape of the change fits the codebase
    and the goal, and whether a simpler shape would), and idiomatic code for the languages involved; report findings to
    the named file, most severe first, with the file, quoted code, what is wrong, and the smallest fix; edit nothing and
    touch no VCS state.
  - Address every valid finding before moving on (restructuring the PR rather than stacking fixups).

## Resource watchdog

Right after the resume protocol and before the first delegation or heavy build, start the `scode-build-goal` resource
watchdog per the `scode-build-goal` skill ("Resource watchdog"):

- **Script:** `scripts/watchdog` inside the `scode-build-goal` skill directory, resolved with `realpath` at run time.
- **Status file:** `farhelm-plan-codex-model-confirm-and-notices-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files"), **never** inside the
  `plan/codex-model-confirm-and-notices` record directory (`plans/.agents/outside-files.md`).
- **Watched paths (`--path`):** the executing checkout root, `$HOME`, `/tmp`, the parent directory holding the status
  file, the executing session's scratch directory under `/tmp/farhelm-tmp/<id>/`, and any worktree/build directory on
  another filesystem. Interval: 60 seconds, default alert levels.
- Follow the `scode-build-goal` skill's verification, harness-specific launch (Claude Code Monitor, Codex
  `skillette-codex-wake-on-exit`, or plain background fallback), shortage/monitoring-failure action rules, and lifecycle
  recording in the plan log. Stop the watchdog on close (`plans/.agents/executing.md`, step 12).

## Decision logging and unattended fallback

- Log consequential implementation decisions in the plan log with a scannable `DECISION` label and the alternatives
  considered.
- **Unattended means no questions (`plans/AGENTS.md`, "Unattended means no questions"):** Never ask the maintainer
  anything in conversation — no direct questions, no harness question tool, no approval/plan-mode prompts, no closing
  offers of optional next steps. Resolve routine implementation forks within agreed scope, log them as `DECISION`, and
  continue. Things the maintainer should know and possible follow-ups go into the delivery report (fixing trivial,
  unambiguous details directly in the owning PR per `plans/AGENTS.md`, "Trivial fixes go in the work, not the report").
- If a genuine decision only the maintainer can make arises — a material scope expansion, weakened guarantee, omitted
  required behavior, or an unlisted spec rule change that qualifies under `.agents/spec-compliance-review.md`, "Rules
  that need the maintainer" — block per `plans/.agents/executing.md`, "Executing one plan", step 10 (push consistent
  work, write the Blocked question per `plans/.agents/maintainer-writing.md`, cold-read it, push records, run
  `queue block`, and close without notifying).

## Done criterion

The goal is achieved when all three draft PRs (`01-confirm-codex-switch`, `02-show-codex-pick-in-strip`,
`03-codex-startup-notices`) exist as a linear stack, each has passed its Opus high review gate, all acceptance criteria,
planned spec and manifest edits, format 12 adoption goldens, GUI golden updates, validation checks, and any latest
`## Decisions` entry are satisfied, and PR 3 removes the covered entry from `TODO.md`. Whole-stack spec-compliance
review, holistic user-facing text review (when in-app wording changed), and delivering the report happen as the
executor's closing steps (`plans/.agents/executing.md`, "Executing one plan", step 11), not as part of this goal.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

Reviewed at planning across all routed shards and product parts (`scripts/spec-for` 16 planned paths in 3 shards +
`--part direct-agents` + `--part harness-codex`). Every rule change below follows directly from the maintainer's
2026-12-27 decision in `efforts/direct-agent-experience.md`, the selected Immediate TODO entry, and the planning
questions answers; none meets the bar for a maintainer-gated rule question under `.agents/spec-compliance-review.md`,
"Rules that need the maintainer" (no security-critical permission boundary or root cross-cutting principle is weakened
or changed). Each spec and manifest edit below is an explicit step in the PR whose code changes the behavior.

Execution-time spec-compliance review runs once on the whole stack before delivery per `plans/.agents/executing.md`,
"Executing one plan", step 11, governed by `.agents/spec-compliance-review.md`, "Repeating a review". An unlisted rule
change discovered during execution that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the
maintainer", is a block (`plans/.agents/executing.md`, step 10). Verified local text and spec corrections do not restart
ordinary code review, scope reassessment, or unaffected runtime checks.

### Must honor

- `R-072SE` (`CONTRACT/harness-codex.md`), `R-3CZP5`, `R-2G0T3`
  (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`): Keep `experimentalApi` off; never treat stable
  `thread/read` as proof of permissions; preserve Guarded/YOLO opening checks, `thread/settings/updated` validation,
  YOLO latch, containment turn interrupts, and recovery's requirement for fresh verified permission evidence after lost
  output.
- `R-FWH6F`, `R-JQ5EK`, `R-04E0J`, `R-ADNGT`, `R-D2MYX`, `R-93YG7`, `R-D5TWK` (`CONTRACT/harness-codex.md`): Preserve
  Codex `/clear` commit and capture withdrawal, launch/endpoint limits, gateway auth check, request/form refusal
  independence, subagent isolation and pending-slot reservations, captured-root resume checks (never backfilling older
  sessions), and successor/goal safety.
- `R-P2FZ3`, `R-0STE1`, `R-3VV6W`, `R-Q52B9`, `R-ATSYP`, `R-3WY57`, `R-TVR0D`, `R-RRTQ6`, `R-VVYHG`, `R-0HQSX`,
  `R-N40W8`, `R-YC4WY`, `R-X7A0R` (`CONTRACT/direct-agents.md`): Keep single-strip + elbow geometry, draft height,
  Antigravity context meter fit priorities, terminal/secondary/control text sizing (with `R-Q52B9` detail updated in PR
  2 to name selection qualifiers), bounded ≤2 s post-turn hold with explicit queue release, normal turn/clock/reroute
  retirement, host-text escaping, checkpoint durability, lost-output handling, standalone closed/form strip, and `· exp`
  removal left to prerequisite `remove-prompt-strip-exp.md`.
- `R-GHG95`, `R-BHMV9`, `R-62WE3` (`crates/farhelm-proto/CONTRACT.md`), `R-6A50T`, `R-W3HK1`, `R-7KWMV`, `R-MQ6EB`
  (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`), `R-Y8JWQ` (`INTERNALS.md`): Keep `SessionMeta` additions
  optional, defaulted, and strictly display-only on tolerant `SessionMeta` with no `PROTOCOL_VERSION` bump and
  bidirectional compatibility tests; keep snapshots and live metadata updates identical and within bounds.
- `R-650Q4`, `R-HCKBW`, `R-S4ME6`, `R-HADPJ`, `R-FW5K0`, `R-N0Z5E`
  (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`), `R-CR9TC`, `R-KMFRF`, `R-QNCX4`, `R-05KGH`, `R-FTVTY`,
  `R-BQ832` (`INTERNALS.md`), `R-5519D`, `R-4EKRW`, `R-0776A`, `R-JS9B1`, `R-14F9Q`, `R-FZ8NX`, `R-W79B6`
  (`CONTRACT/durability-and-upgrades.md`): Checkpoint-before-send for pending confirmation reads, deadline wakeups on a
  silent stream after replay without renewing deadlines on adoption (`R-CR9TC`), deferred Stop priority, steers ungated
  during open turns, frozen format 12 fields (`deny_unknown_fields`), replay before timers on adoption, formats 1–11
  readable without state loss, and Restart using only confirmed saved overrides.
- `R-A70GF`, `R-P8XKC`, `R-67S0N`, `R-MVNCQ` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`), `R-DBDAA`,
  `R-7Q1B1` (`INTERNALS.md`), `R-44AXK`, `R-VE9DD`, `R-RQX27` (`crates/gui/farhelm-gui/INTERNALS.md`), `R-7KPFS`,
  `R-BHA03`, `R-V21EK`, `R-95RYK`, `R-ZXHK1` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`), `R-XK5ZE`
  (`crates/gui/farhelm-gui/src/harness/CONTRACT.md`), `R-27FD6` (`CONTRACT/voice-dictation.md`), `R-07RYQ`
  (`CONTRACT/security.md`), `R-R6TZG`, `R-AMCX3` (`CONTRACT/keyboard-focus.md`), `R-0GZCQ`, `R-BN9KY`
  (`CONTRACT/global.md`), `R-K9N6P`, `R-48XTJ`, `R-YNDD0`, `R-AC1JV` (`INTERNALS.md`), `R-02TNB`, `R-7ZG3F`, `R-00SKY`,
  `R-44FSA`, `R-D5JYH` (`crates/agent-host/CONTRACT.md`): Escape and direction-isolate all host/agent strings; never
  echo raw MCP errors or log raw warning/payload text; keep reconnect action notes ignoring unverified display pairs;
  never infer audio/media support from display-only fields; drive GUI strictly from protocol-neutral `SessionMeta`
  fields; use computed-width `flex_none()` menu pill slots and real-text layout tests; keep `agent-host` untouched and
  `FORMAT_V12` bounded well within `MAX_CHECKPOINT`.

### Must change

All changes below follow directly from settled behavior (2026-12-27 brief, TODO entry, and planning questions answers):

1. **`R-A6JEC`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, detail — PR 1 & PR 2):
   - **Current:** Saves a Codex switch for plain Restart only on accepted start + validated root
     `thread/settings/updated`; warns on mismatch or turn end without confirmation; shows pending choices separately
     from thread settings.
   - **Planned:** In PR 1, add post-acceptance metadata-only `thread/read` (`includeTurns: false`) confirmation on
     accepted local switch starts when no settings update already settled it; single completion retry when a
     pre-completion read matches the verified pre-switch pair (max 2 reads, 1 outstanding); 60 s RPC and ≤2 s
     post-completion absolute deadlines (replayed before timers); skipping the read if it would use either of the last 2
     pending slots; settling unverified on successor turn, unsupported read, missing evidence, RPC error, no spare slot,
     timeout, or journal gap (whole pair unverified even for effort-only, display-only retention, never dropping a retry
     as redundant or silently carrying stale effort into a new pick, explicit-model effort-only retry or
     model-pick-first otherwise, no media inference); saving the confirmed pair once with the confirming report or
     reply's output offset (`R-ZRWZT`). In PR 2, replace `"Show pending choices separately from the thread settings."`
     with publishing `selection_phase` (`next_start` / `checking`) and the optional unverified display pair on
     `SessionMeta` (keeping `current` unknown and `pending` empty unless a newer pick exists) for direct prompt-strip
     display.
2. **`R-AE47K`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, summary & detail — PR 1 & PR 3):
   - **Current:** Writes format 11; only format 11 can name `codex`; historical checks list `formats X–11`.
   - **Planned:** Write format 12 (formats 11 and 12 name `codex`), persisting the switch-confirmation pending call,
     switch states, absolute deadlines, pre-switch pair, unverified display attempt (PR 1), and the two 64-entry MCP
     startup-failure dedup/candidate-buffer sets (PR 3); check raw JSON key presence so format 12 fields/variants are
     rejected under `< 12` headers even when null, false, zero, or empty (`R-HADPJ`); update the `formats X–11` bounds
     in detail to `formats X–12`; keep formats 1–11 readable, settling an already-accepted format 11 switch without a
     read as unverified at the first admitted step after replay unless a report settled it (while unaccepted format 11
     starts follow normal acceptance); require one matching pending ID per outstanding read or the live pre-completion
     retry state; add `v12/` real-host adoption goldens (and permanent `[[owns]]` claim in `direct_agent/CONTRACT.md`).
3. **`R-PS4ZX`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, summary & detail — PR 1 & PR 3):
   - **Current:** Reserves 19 messages per Codex step (`3 + 8 + 8`) and 32 pending client calls; no MCP failure sets;
     refuses new viewer input only until restored permission requests with unusable choices are settled (`R-2G0T3`).
   - **Planned:** Reserve 20 messages per Codex step (`4 + 8 + 8`, budgeting the switch-confirmation `thread/read`);
     reserve 3 pending slots against child lookups and skip the settings read if it would use either of the last 2
     slots; update the summary and detail unsettled-restored input-refusal clause to cover both restored permission
     requests with unusable choices (`R-2G0T3`) and adopted format-11 Codex switches awaiting unverified settlement via
     `settle_restored` (`R-AE47K`); bound Codex surfaced MCP startup-failure deduplication and candidate-thread
     early-failure buffers to 64 entries each with bounded keys/labels and oldest-first eviction.
4. **`R-ACCKR`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, detail — PR 1):
   - **Current:** Lists queue-holding conditions without an unresolved post-turn Codex switch check.
   - **Planned:** Add that an unresolved post-turn Codex switch check gates idle new-turn prompts (intake and dequeue,
     leaving steers during an open turn ungated) until settled by reply, notification, or expiry, then explicitly
     releases eligible queued prompts (rechecking attachments and other holds, processing deferred Stop first).
5. **`R-BWGME`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, detail — PR 1):
   - **Current:** Lists Escape exceptions for `/clear` without a post-turn Codex switch check; Codex `/clear` falls back
     to saved pair only when active model is unknown.
   - **Planned:** Add the bounded (≤2 s) post-turn Codex switch confirmation check as an exception where `/clear`
     refuses with a wait-a-moment message without telling the user to press Escape, and state that after an unverified
     switch (including effort-only) `/clear` falls back to the saved pair or omits overrides.
6. **`R-3CZP5` and `R-2G0T3`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, detail alignment — PR 1):
   - **Current:** Require fresh verified root `thread/settings/updated` after lost output and state thread metadata
     cannot prove permissions; `R-2G0T3` (`**Lost Codex output.**`) retires running tool observations and invalidates
     child lookups.
   - **Planned:** Add one clarifying sentence noting that the switch-confirmation `thread/read` likewise supplies no
     proof of permissions and that stable connections cannot promise a `thread/settings/updated` notification for every
     change, so a gap can still end a session (zero security-boundary change); in `R-2G0T3` (`**Lost Codex output.**`),
     also invalidate any outstanding switch-confirmation read/check on a journal gap (settling unverified and retaining
     the last saved pair).
7. **`R-K32D7`** (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`, detail — PR 1):
   - **Current:** Codex saved-pair acceptance position uses only the root settings update's output offset.
   - **Planned:** Use the confirming root settings update's position (even when acceptance of the associated start came
     later) or the confirming `thread/read` reply's position.
8. **`R-ZRWZT`** (`crates/farhelm-supervisor/src/store/CONTRACT.md`, summary & detail, plus `implements_rules` adding
   `"R-H7VBZ"` — PR 1):
   - **Current:** Codex mid-session pick requires accepted turn start + matching root settings update and uses the
     update's position.
   - **Planned:** Require accepted turn start + matching root settings update or confirming metadata-only `thread/read`
     reply, using the confirming report or reply's output offset.
9. **`R-H7VBZ`** (`CONTRACT/harness-codex.md`, summary & detail — PR 1 & PR 2):
   - **Current:** Summary says
     `"Show pending model and effort separately and keep only confirmed choices across Restart"`; detail omits
     `thread/read` switch verification, ≤2 s post-turn hold, strip display, and `Unconfirmed` retry/media semantics.
   - **Planned:** Update summary (PR 2) and detail paragraph 3 (PR 1 & PR 2) so Codex (Farhelm) shows the host-accepted
     pick directly on the prompt strip with muted qualifiers (`Next turn`, `Checking`, `Unconfirmed`, legacy `Pending`,
     or none when idle/confirmed), verifies switches via metadata-only `thread/read` (with single completion retry and
     ≤2 s post-turn hold for queued starts), retains only confirmed pairs across Restart, and marks verification failure
     or pre-settlement successor as `Unconfirmed` (display-only, no media inference, explicit-model effort-only retry on
     a known unchanged model or model pick first otherwise).
10. **`R-QHC43`** (`CONTRACT/direct-agents.md`, summary & detail — PR 1 & PR 2):
    - **Current:** Detail paragraph 1 names only Antigravity (Farhelm)'s Guarded `/clear` setup as an exception where
      Escape does not give up on an unanswered setting change or `/clear`; summary says strip Model, Effort, and
      Permissions are what the agent reports and Codex shows pending next-turn choices separately; detail puts Codex
      pending choices under the editor.
    - **Planned:** In PR 1, add Codex (Farhelm)'s bounded (≤2 s) post-turn switch confirmation check to detail paragraph
      1 beside Antigravity's Guarded-clear setup as a wait where `/clear` refuses briefly without Escape giving up on it
      (reconciling with `R-BWGME`). In PR 2, update summary and detail paragraphs 7–8 so Permissions stays strictly
      agent-reported while Codex (Farhelm) Model and Effort show the host-accepted pick immediately (precedence: newer
      pending pick > unverified attempt > confirmed current, rendered atomically) with muted qualifiers (`Next turn`,
      `Checking`, `Unconfirmed`, legacy `Pending`, or none when idle/confirmed), removing the separate under-editor line
      while exposing confirmed values in the menu and accessible description during work, explaining Codex idle-pick
      lifetime and one-time verification failure guidance, and preserving
      `"Keep the menu's current marks on the reported settings."`,
      `"A choice for the next turn counts as accepted for persistence below only once Codex confirms it (R-H7VBZ)."`,
      and `"Queue never runs a built-in command."`.
11. **`R-Q52B9`** (`CONTRACT/direct-agents.md`, detail — PR 2):
    - **Current:** Detail paragraph 2 says `the prompt strip's labels keep the size of the app's controls` (summary
      unchanged: `Labels and controls keep the size of the app's controls (detail)`).
    - **Planned:** Update detail paragraph 2 to
      `the prompt strip's labels and selection qualifiers keep the size of the app's controls`.
12. **`R-MG4R6` and `R-77XBE`** (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`, summary & detail — PR 2):
    - **Current:** `SessionMeta` carries `ConfigOption.current` and optional `pending` without selection phase or
      unverified display pair.
    - **Planned:** Add additive, display-only optional `selection_phase` (`next_start` / `checking`) and optional
      bounded unverified display pair (required non-empty model ID + optional effort ID, bounded like
      `current`/`pending`, rejecting an empty pair with no model) on tolerant `SessionMeta`, stating permissions,
      dispatch, media eligibility, and persistence never read them.
13. **`R-ZE9PQ`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, detail — PR 1 & PR 2):
    - **Current:** `PendingChanged` covers unanswered between-turn mode/setting changes; `fit_meta` lists `SessionMeta`
      shedding order without mentioning `selection_phase` or the unverified display pair.
    - **Planned:** In PR 1, clarify in `PendingChanged` that unanswered mode/setting changes there are ACP's stoppable
      ones, whereas Codex's bounded (≤2 s) post-turn switch check is not a stoppable `PendingChange`. In PR 2, state
      that non-current `choices` shedding falls back to exact IDs for pending and unverified selections, and when
      `config_options`'s tail gives way and drops a selection, `fit_meta` clears `selection_phase` and the unverified
      display pair too.
14. **`R-F20D9`** (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, summary & detail — PR 2, layered onto
    `remove-prompt-strip-exp.md`):
    - **Current:** Prompt strip describes only picked command, reported settings, context reading, and queue count
      without muted selection qualifier or atomic pending/unverified selection rendering.
    - **Planned:** Add atomic pending/unverified Model & Effort rendering with exact-ID fallback when wire fitting sheds
      choice labels, muted control/small-size qualifier beside the pair (omitted when no selection is shown),
      confirmed-pair + idle-pick accessible description, removal of the 17 px under-editor reservation, and 320 px /
      max-zoom fitting without cutting labels, adding a third row, or displacing `N queued` / `Permissions`.
15. **`R-51AQN`** (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, summary & detail — PR 2):
    - **Current:** Shows pending model and effort separately from active settings as next-turn choices, leaving current
      marks on confirmed settings.
    - **Planned:** Show host-accepted pending/unconfirmed choices directly on the prompt strip; freeze and mark
      pending/unconfirmed choices distinctly from `current` in a computed-width `flex_none()` pill slot (`R-44AXK`,
      including pill status in choice-row accessible names per `R-R6TZG`) in the menu, expose confirmed values during
      work, show the quiet non-selectable idle-pick footer note (never highlighted, no Tab stop, preserving
      `child_indexes` and `MENU_MIN_ROOM`, gated strictly via protocol-neutral `SessionMeta`
      `selection_phase == Some(NextStart)` or idle `pending` so Antigravity never shows it), never optimistically
      persist a highlight before host acceptance, and count pending (but not unverified display pairs) as displayed
      across reconnects (`R-A70GF`).
16. **`R-GB1W8`** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, summary & detail — PR 3):
    - **Current:** Codex quietly consumes status, name, and token-usage reports and warns once on unhandled root
      updates.
    - **Planned:** Silently consume root `mcpServer/startupStatus/updated` `starting`/`ready` and expected teardown
      cancellations; surface unexpected failure/cancellation once per `(root, environment, server)` key (64-entry cap,
      candidate-buffered across start/resume/`/clear`, safe label and guidance, no raw error echo; failed optional
      server never fails a healthy conversation); handle root `warning` with a bounded safe notice and fixed fallback
      (explicitly placed alongside `"Never quote raw messages, error data or settings in diagnostics"`, never logging
      raw warning text); log the first genuinely unknown root update method (including unknown MCP startup states) via
      supervisor `tracing` at the once-per-run notice site using only a short ASCII protocol identifier or fixed
      fallback label with no payload/raw text.
17. **History records** (`spec-lore/HISTORY.md` in PR 1 & PR 2, `spec-lore/crates/farhelm-proto/HISTORY.md`,
    `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md` in PR 1, PR 2 & PR 3,
    `spec-lore/crates/farhelm-supervisor/src/store/HISTORY.md`,
    `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md` — PR 1–PR 3): Record the 2026-12-27 decisions
    alongside each PR's spec edits.

### Concern checklist

- `R-3BX7G` (helm–supervisor / direct-agent stream wire): **Yes** — opened `crates/farhelm-proto/CONTRACT.md`
  (`R-GHG95`, `R-BHMV9`, `R-62WE3`) and `crates/farhelm-proto/src/direct_agent/CONTRACT.md` (`R-MG4R6`, `R-6A50T`,
  `R-77XBE`). Additive display-only optional fields on tolerant `SessionMeta` need no protocol version bump; `fit_meta`
  (`R-ZE9PQ`) keeps `SessionMeta` consistent with `R-77XBE`.
- `R-6D400` (running terminal/agent hosts, adoption/replay, checkpoints): **Yes** — opened
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-AE47K`, `R-PS4ZX`, `R-HADPJ`), `INTERNALS.md` (`R-KMFRF`,
  `R-FTVTY`), and `crates/agent-host/CONTRACT.md`. Advances checkpoint format to 12 with `v12/` adoption goldens and
  `[[owns]]` claim; `agent-host` wire framing unchanged.
- `R-RDJKN` (outbound fetches / feedback endpoint): No.
- `R-ZM4W8` (what survives restart / schema / file format / stored data): **Yes** — opened
  `crates/farhelm-supervisor/src/store/CONTRACT.md` (`R-ZRWZT`),
  `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` (`R-K32D7`), and `CONTRACT/durability-and-upgrades.md`.
  Schema 43 unchanged; confirmation offset source expands to verified `thread/read` replies.
- `R-QMPWJ` (older session compatibility / resumed conversations): **Yes** — opened `R-AE47K`, `R-A6JEC`, `R-ZRWZT`,
  `SHARED/running-sessions.md`. Formats 1–11 stay readable; format 11 adoption settles already-accepted unconfirmed
  switches as unverified via `settle_restored`; no backfill of older sessions.
- `R-C5698` (installer / updater / Mac bundle / release site): No.
- CLI surface / terminal output: No.
- Outbound connections / credentials / trust / destructive actions: **Yes** (permission/trust invariants) — opened
  `CONTRACT/harness-codex.md` (`R-072SE`), `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-3CZP5`,
  `R-2G0T3`), `INTERNALS.md` (`R-K9N6P`), and `CONTRACT/global.md` (`R-BN9KY`). No new outbound connections,
  credentials, or destructive actions; stable `thread/read` supplies no proof of permissions and leaves all Guarded/YOLO
  checks, latches, interrupts, and recovery gates intact.
- Per-harness / per-provider branch outside maps (`R-48XTJ`): No.

## Release note

No release note needed.
