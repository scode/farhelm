# Keep chat prompt box read-only while Replace runs or awaits YOLO confirmation

This goal file instructs an unattended executing session running in a checkout of `scode/farhelm`. It executes two
closely related `TRIAGE_OUTCOMES.md` entries as a two-PR linear stack per
`review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes":

1. `trailing-replace-silently-strand-writing-added.md` (`fix spec+code`)
2. `trailing-earlier-draft-consent-covers-completely.md` (`fix spec+code`)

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
`cargo xtask records path plan/replace-readonly-prompt-box` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is the working log for this run, and its `notes/` directory holds anything a later holder
needs. Never create a working log beside the checkout.

Invoke the `agent-resumeable` skill on that resolved `log.md` path:

- If `log.md` already exists, read it in full and cross-check it against reality (VCS state, open
  `plan/replace-readonly-prompt-box/*` PRs on GitHub, and any `## Decisions` section appended to this goal file) before
  resuming where the previous session left off (`plans/.agents/executing.md`, "Executing one plan", step 7).
- If `log.md` does not exist, treat this as a fresh start.

The resource watchdog's status file is not part of the record: place it at
`farhelm-plan-replace-readonly-prompt-box-watchdog.json` in the parent directory of the executing checkout (derived per
`scode-build-goal`, "Placing the files"), never inside the `plan/replace-readonly-prompt-box` record directory. Resolve
the watchdog script `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath` at run time.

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
`farhelm-plan-replace-readonly-prompt-box-watchdog.json` in the parent directory of the executing checkout:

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

Prevent users from writing new messages into a directly integrated agent's chat prompt box while that session is being
replaced (plain Replace, launcher `Replace with…`, or bulk Replace), timed out waiting for the host
(`504 HostReplyBound`), or waiting on Replace's inline YOLO confirmation, so new writing can never be silently stranded
or discarded without warning when Replace completes. Keep existing draft text visible, selectable, and copyable inside
the mounted read-only prompt box, explain why in a calm status bar directly above the box, and offer an inline compact
**Cancel** button beside the box while Replace's inline YOLO confirmation waits.

### Acceptance criteria

1. **In-flight and timed-out Replace lock (PR 1 — `trailing-replace-silently-strand-writing-added.md`):**
   - From the moment Replace is confirmed (plain Replace from row/header/card, launcher `Replace with…`, or bulk Replace
     queued/dispatched on the session's key), the chat session's prompt box becomes read-only immediately.
   - Typing, pasting (synchronous text pastes, in-flight Wayland async pastes, and file/image pastes via
     `Cmd+V`/`Ctrl+V` or Edit → Paste, keeping `TextInput`'s `on_paste` active while read-only so file/image pastes
     reach `DirectAgentView::composer_paste` for a visible refusal per `R-EDBS2` / `R-1S9PD`), dictation (starting
     dictation, continuing or sending a kept recording, sending a gone-session kept recording to the locked open chat
     via the window notice per `R-3J7J9` / `R-KJ5VF`, an open or post-Send closing recording — stopped with recorded
     speech kept locally for a new Send without uploading per `R-2P4J5` / `R-27FD6` — and an already-uploading voice
     recording finishing in `DirectAgentView::uploaded` per `R-27FD6`), drag/drop or file-upload attachments, sending
     (`Enter`, `Ctrl+Enter`, Queue button, slash commands), `Ctrl+C` clearing the draft (returning early as a no-op with
     a non-empty draft and no selection rather than falling through to stop the running turn, `R-ATSYP`, `R-DBDAA`),
     prompt-history walking (`R-F8PMQ`), returned prompts and refused `/clear` responses (`put_back` and
     `put_clear_back`) writing into an empty editor (`R-A70GF`, `R-51AQN`), automatic blocking-form opening (`R-YC4WY`),
     and chip removal are blocked while locked. Existing attachment chips stay visible and non-removable in
     `DirectAgentView::chip_list` using `.busy(true)` with `.discards(false)`, without `"×"`, and with accurate
     Replace-lock hover/accessible wording so keyboard scrollability past 3 rows stays intact (`R-R6TZG`, `R-4J7VJ`,
     `R-XY93X`, `R-W4PPP`, `R-A06TZ`).
   - Entering the lock during an active prompt-history walk steps back out to the user's set-aside draft (without adding
     anything to history) so the real unsent draft is visible and copyable (`R-F8PMQ`).
   - Existing draft text stays visible, selectable, and copyable inside the mounted read-only prompt box (dimmed
     read-only styling, muted caret, no send/steering/menu hints, Queue button hidden, and read-only copyable-draft
     hover help on the editor instead of send/steer shortcut wording per `R-4J7VJ`, `R-01W00`, `R-P8XKC`). No separate
     Copy draft button is added.
   - A calm status bar directly above the prompt box (rendered outside `if let Some(composer)` so open forms do not hide
     it, exposed with `Role::Status` per `R-R6TZG`) explains why editing is locked: one clear message while Replace is
     in flight, and a distinct timeout message if Replace hits the 20-second host reply bound (`504 HostReplyBound`).
   - On timeout (`504 HostReplyBound`), the prompt box stays read-only with the timeout note until Replace settles (late
     failure, session removal, or another operation) or the session resets. No "Unlock anyway" override button is added.
   - Switching away and back (including remounting `DirectAgentView`) preserves the read-only lock and status bar.
     Navigating to and acting on other sessions stays unaffected (`R-NJQ00`, `R-S5F31`).
   - When Replace fails or settles without removing the session, the prompt box unlocks immediately without losing
     existing draft text.
2. **Inline YOLO confirmation lock and recovery guard (PR 2 — `trailing-earlier-draft-consent-covers-completely.md`):**
   - While Replace's inline YOLO confirmation question (`replace_yolo::open`) is open for the session (whether drawn on
     the row, header, or card), the chat prompt box stays read-only with all of PR 1's input, paste, dictation,
     attachment, send, history, `Ctrl+C`, form-auto-open, and chip guards.
   - The status bar directly above the prompt box explains that Replace is waiting for YOLO confirmation and includes an
     inline compact **Cancel** button (`Button::first_click_only(true)` per `R-45WFZ`,
     `.busy(replace_yolo::in_flight(&self.target.session, cx))` per `R-GYPW2` / `R-R6TZG` / `R-KJ5VF` / `R-665XY`, hover
     help per `R-4J7VJ`, standard label/role per `R-NJES0`) in the Tab order in `prompt_area` before the draft's
     attachment chips and read-only prompt editor (or after an engaged form when `composer()` is `None`, `R-7Q1B1`).
   - Clicking or activating **Cancel** beside the prompt box cancels the waiting YOLO question (`replace_yolo::cancel`),
     unlocks editing immediately with no refusal note (`R-WCVME`), and returns keyboard focus via
     `DirectAgentView::forward_focus` (focusing the unlocked prompt editor when drawn, or the engaged form when a form
     stands in the editor's place per `R-S0XCJ`, `R-40VYY`). Cancelling or answering the YOLO question on the row,
     header, or card also notifies `DirectAgentView` (and `voice::notice::Presenter`) immediately to unlock editing and
     re-enable gone-session Send (and toggling `in_flight` on a permanent YOLO host-setting write updates the Cancel
     button's busy state immediately). Whenever the prompt-box **Cancel** button is omitted while holding focus (lock
     leaves `YoloQuestion`, session closes, or view goes inert), rescue keyboard focus via
     `if self.replace_cancel_focus.is_focused(window) { self.forward_focus(window, cx); }` (matching
     `steering_controls`'s `queue_focus` rescue) so focus never strands on an unmounted control (`R-8GH0R`).
   - Answering the YOLO question (one-time, permanent, or guarded) continues to check for newly arrived failed-message
     recovery text (e.g., an already-sent message failing while the YOLO question waits) using a baseline
     snapshot/fingerprint in `drafts.rs` — not a boolean — so new unwarned recovery text refuses Replace with
     `source_changed` even when the original Replace warning already covered an earlier draft or earlier recovery copy
     (`R-WCVME`).
3. **Spec alignment, manifest honesty, and triage bookkeeping:**
   - Every spec edit listed in `## Spec compliance` is applied in its owning PR, `direct_agent/CONTRACT.md` pins
     `R-DEXZZ`, `R-FYHV7` (PR 1), and `R-1QBY8` (PR 2) in `implements_rules`, `voice/CONTRACT.md` pins `R-DEXZZ` (PR 1)
     in `implements_rules`, and `spec-lore/HISTORY.md` records the 2026-12-28 triage decision and 2026-12-29 timeout
     confirmation (`R-SMCM7`).
   - Each PR removes its `review_feedback_queue/` file and `review_feedback_queue/INDEX.md` entry, moves its
     `TRIAGE_OUTCOMES.md` entry (with final `Execution` recording change ID, bookmark, and PR URL) to the end of
     `TRIAGE_OUTCOMES_ARCHIVE.md`, and adds a changelog fragment under `releasing/changelog.d/`.

## Decisions already made

Do not silently reverse any of these settled decisions:

1. **`trailing-replace-silently-strand-writing-added.md` (`TRIAGE_OUTCOMES.md`, 2026-12-28, `fix spec+code`):**
   - Decision: One question settled 2 findings: "Typing a new message in a chat session while Replace is running or
     waiting on its YOLO question: should Farhelm block editing or warn again?" The maintainer chose "Make the old
     prompt box read-only through both Replace and its waiting YOLO question" on 2026-12-28.
   - Completion criteria: Make a chat session's prompt box read-only from the moment Replace (plain, launcher, or bulk)
     is confirmed until it finishes, fails, or is cancelled — blocking typing, pasting, dictation, attachments, and
     sending while keeping existing text selectable/copyable and showing a short status note explaining why (preserving
     the lock across session switches and showing a clear note if Replace times out). Update the spec and add tests.
2. **`trailing-earlier-draft-consent-covers-completely.md` (`TRIAGE_OUTCOMES.md`, 2026-12-28, `fix spec+code`):**
   - Decision: Same 2026-12-28 maintainer choice ("Make the old prompt box read-only through both Replace and its
     waiting YOLO question").
   - Completion criteria: Keep the old chat prompt box read-only while Replace's inline YOLO confirmation question is
     open as well (blocking typing, pasting, dictation, attachments, and sending while keeping existing text copyable),
     show a short note beside the box with a **Cancel** action that cancels the waiting YOLO question and unlocks
     editing immediately, and keep checking for newly arrived failed-message recovery text before completing a YOLO
     answer. Update the spec and add tests.
3. **Layout and chrome (planning questions page, 2026-12-29):**
   - Approved mockup: keep the prompt box mounted and read-only (existing text visible, selectable, and copyable; dimmed
     styling, muted caret, send/steering hints hidden), place a calm status bar directly above the prompt box (rendered
     outside `if let Some(composer)` so open forms do not hide it), and show an inline compact **Cancel** button on that
     row during a waiting YOLO confirmation.
   - Do not add a separate **Copy draft** button or a manual **Unlock anyway** button.
4. **Timed-out Replace (`504 HostReplyBound`) behavior (planning questions page, 2026-12-29 — Option A, confirmed for
   `R-DEXZZ` and `R-0HQSX`):**
   - Keep the prompt box read-only with a clear timeout note while the timed-out Replace waiting line
     (`Tone::ReplyBound` for `LateAction::Replace`) is active, until Replace settles (late failure, session removal, or
     another operation) or the session resets.
5. **Execution mode, review gate, and release note (planning questions page, 2026-12-29):**
   - `no-workhorse` mode (explicitly stopping `scode-galaxy-brain` if active); per-PR review gate Option 1 (single
     fresh-context `opus` agent at `high` effort with the general charter; no per-PR spec-compliance review); release
     note `No release note needed.`.

## Implementation outline and requirement sources

### Requirement sources

- **User request and settled decisions:** The two `TRIAGE_OUTCOMES.md` entries above and the 2026-12-29 planning-page
  confirmations (mockup layout, Option A timed-out lock on `R-DEXZZ` / `R-0HQSX`, no Copy draft or Unlock anyway
  extras).
- **Binding repository constraints:** `AGENTS.md` (Code rules, Conventional Commits, Changelog fragments, Tests and
  validation), `plans/AGENTS.md`, `plans/.agents/executing.md`, `review_feedback_queue/.agents/execute-outcomes.md` (one
  PR per outcome; do not split `fix spec+code`), `website/AGENTS.md` ("Regular changes do not edit docs pages"), and all
  spec rules listed in `## Spec compliance` (notably `R-ZM4W8` persisted-format compatibility in `voice/files.rs`,
  `R-KJ5VF` / `R-GYPW2` / `R-45WFZ` / `R-R6TZG` for the Cancel control, `R-EDBS2` / `R-ZQQ17` for file/image pastes,
  `R-27FD6` / `R-3J7J9` / `R-6VHWT` / `R-2P4J5` for voice dictation, `R-ATSYP` / `R-DBDAA` / `R-A70GF` / `R-F8PMQ` /
  `R-YC4WY` / `R-7Q1B1` for direct-agent editor behavior, and `R-WCVME` for Replace YOLO recovery checks).
- **Planner-proposed implementation choices (with reasons and reuse analysis):**
  - **Reuse `UiSession::operations(&self)` instead of adding resubscription machinery:** `DirectAgentView` is bound to a
    single `UiSession` and retires when that session retires. Add a 3-line
    `pub(crate) fn operations(&self) -> &Entity<Operations>` accessor in `crates/gui/farhelm-gui/src/session.rs` (beside
    `UiSession::store`) and observe it once in `DirectAgentView::new` — do not build a `PerSession`-style resubscription
    helper.
  - **Derive lock state purely from existing state (`replace::lock_state`):** Add `ReplaceLock` (`InFlight`, `TimedOut`
    in PR 1; extended with `YoloQuestion { busy: bool }` in PR 2) in
    `crates/gui/farhelm-gui/src/session_list/replace.rs` reading existing
    `outcome::in_flight(key, cx) == Some(Work::Replace)` (which already covers plain Replace, launcher `Replace with…`,
    and bulk Replace holds), `outcome::current_line(key, cx)` for `Tone::ReplyBound` with `LateAction::Replace`, and
    `replace_yolo::open` / `replace_yolo::in_flight`. No duplicate lock state or optimistic store writes (`R-H800G`).
    (`launcher::launch::wake_owns_source` is not needed because a suspended host already shows the suspended/unavailable
    card instead of a live prompt box.)
  - **Reuse `close_editor` / `reopen_editor` via an `editor_locked(cx)` transition helper:** Drive editor write-lock and
    Wayland async paste-cutoff transitions in `crates/gui/farhelm-gui/src/direct_agent/view.rs` from a combined
    `editor_locked(cx) -> bool` (`self.closed().is_some() || self.replace_locked(cx)`) tracking the previous boolean on
    `DirectAgentView`, instead of duplicating the async paste-cutoff state machine. Keep `closed()` and `replace_locked`
    separate where their contracts genuinely differ:
    1. _Rendering and chips:_ `closed()` unmounts the composer and draws `ended_draft` with removable `closed_chips`;
       `replace_locked` keeps the composer mounted read-only (`TextInputState::set_read_only(true, cx)`) with existing
       chips visible and non-removable in `DirectAgentView::chip_list` using `.busy(true)` with `.discards(false)`,
       without `"×"`, and with accurate Replace-lock hover/accessible wording (preserving keyboard scrollability past 3
       rows via Tab stops per `R-R6TZG`, `R-4J7VJ`, `R-XY93X`, `R-W4PPP`, `R-A06TZ`).
    2. _Paste handling (`components/text_input.rs`, `composer_paste` / `composer_pasted`):_ Update
       `crates/gui/farhelm-gui/src/components/text_input.rs` so `on_paste` stays active while `TextInput` is read-only
       (`direct_agent/view.rs` is the sole caller of `TextInput::on_paste`), while keeping `PasteTarget::paste_via_kit`
       blocked against read-only insertion. That lets `Cmd+V`/`Ctrl+V` and Edit → Paste file/image payloads reach
       `DirectAgentView::composer_paste` so `Paste::Attach(offered)` routes to `self.offer(offered, cx)` for a visible
       `AttachmentRefusal::Replacing` (`R-EDBS2`, `R-ZQQ17`, `R-1S9PD`), cleared on unlock alongside
       `AttachmentRefusal::Closed`. Drop `Paste::Text(_)` silently while already locked (do not fire the late-paste
       warning on a deliberate Ctrl+V after lock engaged); show the `R-5W6NH` late-paste note only for a text paste that
       was already in flight when the lock engaged (adjusting `LATE_PASTE_TEXT` wording if shared so it fits both closed
       and read-only).
  - **Honor `R-ZM4W8`, `R-0GZCQ`, `R-06NS4`, `R-3J7J9`, and `R-KJ5VF` across `voice/`:** `voice::files::Stopped` and
    `voice::files::Undelivered` serialize verbatim to `<id>.json` on disk with no serde catch-all fallback, and
    `Undelivered` has only fixed unit variants whose rendered reasons do not describe Replace. Keep `R-ZM4W8: No` while
    still recording accurate Replace reasons:
    1. Define stable string constants `Stopped::REPLACING` (interrupted active mic capture) and
       `Stopped::NOT_SENT_REPLACING` (kept recording not attached because Replace locked the prompt box) in
       `crates/gui/farhelm-gui/src/voice/files.rs`, carried inside `Stopped::Microphone(String)` (matching
       `Stopped::LIMIT`'s on-disk precedent), and exclude **both** constants in `Stopped::microphone(&self)` right
       beside `Self::LIMIT` so choosing a microphone on the kept bar never opens the mic (`R-3J7J9`, `R-06NS4`).
    2. Keep `Refusal::Replacing` in-memory in `crates/gui/farhelm-gui/src/voice/overlay.rs`, replace
       `Refusal::undelivered(self) -> Undelivered` with `Refusal::stopped(self) -> Stopped` (mapping existing variants
       to `Stopped::NotSent(...)` and `Refusal::Replacing` to `Stopped::Microphone(Stopped::NOT_SENT_REPLACING.into())`,
       updating `crates/gui/farhelm-gui/src/voice/controller.rs`), and add a `recordings::not_sent_stopped(id, why, cx)`
       helper in `crates/gui/farhelm-gui/src/voice/recordings.rs` (gated on `uploading(id, cx)` like `not_sent`,
       preserving `description.uploaded`) for `DirectAgentView::uploaded` instead of overloading an unrelated
       `Undelivered` unit variant (`R-0GZCQ`, `R-27FD6`).
    3. On Replace lock entry in `direct_agent/view.rs`, interrupt **only** active microphone capture
       (`voice::controller::interrupt_target(cx.entity_id(), Stopped::Microphone(Stopped::REPLACING.into()), cx)` plus
       bumping `self.voice_generation`) instead of calling `interrupt_voice` (whose
       `queue.leave(Undelivered::after_leaving(&why))` would stamp in-flight uploads `Undelivered::Switched` / "because
       you switched away"). Already-uploading recordings continue into `DirectAgentView::uploaded` and are kept with
       `Stopped::NOT_SENT_REPLACING` if still locked, or delivered if Replace failed and unlocked before upload ended.
    4. Update `voice::controller::open_agent` (or return a Replace-locked state/reason on `Place::Gone`) and
       `crates/gui/farhelm-gui/src/voice/notice.rs` (`Presenter` observing the current UI session's `Operations` in PR 1
       and `replace_yolo::observe` in PR 2) so a gone-session voice notice disables "Send to `<open session>`" with an
       accurate Replace-lock explanation rather than `"Open a session with a running agent first"` while the open chat
       is Replace-locked (`R-3J7J9`, `R-KJ5VF`).
  - **Observe `Inline<YoloAsk>` from `replace_yolo::Questions`:** In `crates/gui/farhelm-gui/src/prompt.rs`, promote
    `Inline::cancel` to `pub(crate)` and reuse existing `pub fn Inline::in_flight` and `Inline::on_answered`. In
    `crates/gui/farhelm-gui/src/session_list/replace_yolo.rs`, subscribe `Questions` to each inserted
    `Inline<YoloAsk>`'s prompt entity (so closing the prompt from row/header/card or toggling `in_flight` during a
    permanent YOLO host-setting write immediately prunes closed entries and notifies `Questions`), expose
    `replace_yolo::in_flight(key, cx) -> bool`, `replace_yolo::cancel(key, window, cx) -> bool`, and
    `replace_yolo::observe(cx, callback)` modeled on `launcher::launch::observe_slot` (lazy global init + callback, not
    a redraw-only `watch`).
  - **Keep recovery-text baseline tracking inside `crates/gui/farhelm-gui/src/drafts.rs`:** Add an opaque
    `drafts::ReplacementLoss` snapshot/fingerprint beside `PromptDrafts::loss` / `PromptDrafts::recovery` /
    `replacement_loss` (capturing the three recovery sources: outbox entry IDs, initial launch copy, and interrupted
    queue prompt IDs, plus draft presence), carried through `replace::Sent` -> `replace_yolo::ShownSource` and checked
    in `replace_yolo::as_asked` via `drafts::has_unwarned_replacement_loss(key, &baseline, cx)`. Do not duplicate
    recovery internals into `session_list/`, and do not over-generalize `bulk.rs` or `launcher/view.rs` (neither is
    covered by these two outcomes).

### PR slicing and steps

#### PR 1: `plan/replace-readonly-prompt-box/01-in-flight-replace-lock`

Executes `trailing-replace-silently-strand-writing-added.md`.

1. **Replace lock derivation & observation:**
   - Add `pub(crate) fn operations(&self) -> &Entity<Operations>` in `crates/gui/farhelm-gui/src/session.rs`.
   - Add `ReplaceLock::{InFlight, TimedOut}` and `replace::lock_state(key, cx) -> Option<ReplaceLock>` in
     `crates/gui/farhelm-gui/src/session_list/replace.rs` (reading `outcome::in_flight` and `outcome::current_line` for
     `Tone::ReplyBound` + `LateAction::Replace`, extending `outcome.rs` with a small helper if helpful).
   - Observe `session.read(cx).operations()` once in `DirectAgentView::new`
     (`crates/gui/farhelm-gui/src/direct_agent/view.rs`) and initialize read-only state in `ensure_composer` so
     switching sessions / remounting preserves the lock.
2. **Read-only lock enforcement in `DirectAgentView`, `TextInput`, and `voice/`:**
   - In `crates/gui/farhelm-gui/src/components/text_input.rs`, keep `on_paste` active when `TextInput` is read-only
     (while `PasteTarget::paste_via_kit` stays blocked against read-only insertion) so `Cmd+V`/`Ctrl+V` and Edit → Paste
     file/image payloads reach `DirectAgentView::composer_paste` -> `self.offer` (`R-EDBS2`, `R-1S9PD`).
   - Drive `close_editor` / `reopen_editor` from `editor_locked(cx)`
     (`self.closed().is_some() || self.replace_locked(cx)`).
   - On entering Replace lock: step out of any active history walk (`self.history.is_some()`) back to the user's
     set-aside draft without adding to history (`R-F8PMQ`), close the slash menu keeping picks, interrupt **only**
     active microphone capture via
     `voice::controller::interrupt_target(cx.entity_id(), Stopped::Microphone(Stopped::REPLACING.into()), cx)` and bump
     `self.voice_generation` (do **not** call `interrupt_voice`, so in-flight voice uploads are not stamped
     `Undelivered::Switched`), abandon in-flight async pastes (cutting them off for the `R-5W6NH` late-paste note), and
     set `composer.state.set_read_only(true, cx)`.
   - While locked:
     - Render the calm Replace status bar directly above the prompt box in `prompt_area` **outside
       `if let Some(composer)`** whenever `self.closed().is_none() && !self.inert && self.replace_lock(cx).is_some()`,
       with `Role::Status` (`R-R6TZG`) and distinct wording for `InFlight` vs `TimedOut`.
     - Keep `TextInput` mounted read-only (existing text selectable/copyable, muted/dimmed styling, no
       send/steering/menu hints, Queue button hidden), and switch `DirectAgentView::composer`'s `HoverHelp::tooltip` to
       read-only copyable-draft wording instead of send/steer shortcut wording (`R-4J7VJ`, `R-01W00`, `R-P8XKC`).
     - In `DirectAgentView::chip_list`, render locked attachment chips with `.busy(true)` (keeping them focusable Tab
       stops so `chip_list`'s `overflow_y_scroll()` container remains keyboard-scrollable past 3 rows per `R-W4PPP` /
       `R-A06TZ` while exposed unavailable per `R-R6TZG`), `.discards(false)` (`R-XY93X`), without `"×"`, and with
       accurate Replace-lock accessible name and hover help explaining attachment removal is unavailable while Replace
       runs or waits (`R-4J7VJ`).
     - Guard `submit` / `submit_as` / `steering_controls`, `browse` (Up/Down), `remove_chip`, `interrupt` (`Ctrl+C` with
       a non-empty draft and no selection returns early as a no-op — never clearing the draft and never falling through
       to `stop_shown` — while `Ctrl+C` with a selection copies via Kit and `Ctrl+C` in an empty editor keeps its
       existing turn-stop behavior unless a blocking form waits, `R-ATSYP`, `R-DBDAA`), `put_back` (route returned
       prompts to `Place::History` and use `HistoryHint::Location` without `(Up)` while locked, restoring `(Up)` on
       unlock), `put_clear_back` (add `|| self.replace_locked(cx)` to its history-fallback guard so `ClearRefused`
       routes `/clear` to prompt history instead of mutating an empty read-only editor, `R-DEXZZ`, `R-0HQSX`, `R-WCVME`,
       `R-A70GF`, `R-51AQN`), `question_dock` auto-open (suppress automatic opening while locked so arriving blocking
       forms wait on the activity line per `R-YC4WY`), `offer` (visible `AttachmentRefusal::Replacing` before upload),
       `composer_paste` / `composer_pasted` (route `Paste::Attach` to `self.offer` for visible refusal per `R-EDBS2`,
       drop new `Paste::Text` silently, show late-paste note only for pastes cut off on lock entry), and
       `DirectAgentView::uploaded` (keep finishing voice recordings locally via
       `recordings::not_sent_stopped(id, Stopped::Microphone(Stopped::NOT_SENT_REPLACING.into()), cx)` per `R-27FD6`
       while preserving `description.uploaded`; keep already-admitted ordinary file uploads visible and non-removable
       per `R-1S9PD`).
   - In `crates/gui/farhelm-gui/src/voice/{files.rs,overlay.rs,recordings.rs,controller.rs,notice.rs}`:
     - Define `Stopped::REPLACING` and `Stopped::NOT_SENT_REPLACING` in `voice/files.rs` and exclude both in
       `Stopped::microphone(&self)` beside `Self::LIMIT` (`R-ZM4W8`, `R-3J7J9`, `R-06NS4`).
     - Keep `Refusal::Replacing` in `voice/overlay.rs`, switch `Refusal::undelivered()` to `Refusal::stopped()` (used in
       `voice/controller.rs`), and add `recordings::not_sent_stopped` in `voice/recordings.rs` (preserving
       `description.uploaded`).
     - Update `controller::open_agent` and `voice::notice::Presenter` (observing the current UI session's `Operations`)
       so a gone-session notice disables "Send to `<open session>`" with an accurate Replace-lock explanation while the
       open chat is Replace-locked and re-enables live on unlock (`R-3J7J9`, `R-KJ5VF`).
   - On leaving lock (when `self.closed().is_none()`): restore `set_read_only(false, cx)`, clear
     `AttachmentRefusal::Replacing`, and restore `(Up)` hints without losing draft text.
3. **Spec and manifest updates (PR 1):**
   - Update `CONTRACT/sessions-lifecycle.md` (`R-DEXZZ` — in-flight and timed-out clauses), `CONTRACT/direct-agents.md`
     (`R-0HQSX` — in-flight and timed-out clauses; `R-ATSYP`; `R-YC4WY` summary + detail), `CONTRACT/terminal-links.md`
     (`R-5W6NH`), `CONTRACT/voice-dictation.md` (`R-27FD6`, `R-2P4J5` detail, `R-3J7J9`, `R-6VHWT`),
     `CONTRACT/attachments.md` (`R-ZQQ17`), `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`R-P8XKC`, `R-A70GF`,
     and pin `"R-DEXZZ"`, `"R-FYHV7"` in `implements_rules`), `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`
     (`R-1S9PD`, `R-DBDAA`, `R-F8PMQ` summary + detail, `R-51AQN` detail),
     `crates/gui/farhelm-gui/src/voice/CONTRACT.md` (pin `"R-DEXZZ"` in `implements_rules`), and `spec-lore/HISTORY.md`
     (dated `R-SMCM7` entry for `R-DEXZZ, R-0HQSX`).
4. **Tests, triage bookkeeping, and changelog fragment (PR 1):**
   - Add deterministic GPUI and unit tests in `crates/gui/farhelm-gui/src/direct_agent/tests/`,
     `crates/gui/farhelm-gui/src/voice/` (`files.rs` + notice/controller tests), and
     `crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs` covering plain Replace, `Replace with…`, bulk Replace,
     copyability of existing draft text and read-only editor hover help (`R-4J7VJ`, `R-01W00`), locked attachment chips
     in `DirectAgentView::chip_list` (`.busy(true)` / unavailable, `.discards(false)`, no `"×"`, Replace-lock
     hover/accessible wording, and keyboard scrollability past 3 rows per `R-R6TZG`, `R-4J7VJ`, `R-XY93X`, `R-W4PPP`,
     `R-A06TZ`), refusal of text paste/drop and `Cmd+V`/`Ctrl+V` file-image paste into a mounted read-only box
     (`R-EDBS2`, `R-1S9PD`), `Stopped::microphone() == false` for `REPLACING` and `NOT_SENT_REPLACING` (`R-06NS4`,
     `R-3J7J9`), entering Replace lock while a voice recording is open or closing after Send (kept locally with
     `Stopped::REPLACING` without uploading, `R-2P4J5`, `R-27FD6`) and during an active upload (not stamping
     `Undelivered::Switched` and instead keeping with `NOT_SENT_REPLACING` if still locked on `uploaded`, `R-27FD6`,
     `R-0GZCQ`), gone-session notice disabling "Send to `<open session>`" with the Replace explanation while locked and
     re-enabling on failure (`R-3J7J9`, `R-KJ5VF`), dictation start/kept refusal, `Ctrl+C` (no selection) over a
     non-empty draft neither clearing the draft nor stopping the turn (`R-ATSYP`, `R-DBDAA`), `put_back` and
     `ClearRefused` (`put_clear_back`) going to history without mutating the editor or showing `(Up)` (`R-A70GF`,
     `R-51AQN`), entering lock mid-history-walk stepping back to set-aside draft (`R-F8PMQ`), `question_dock` auto-open
     suppression & status visibility over an already-open form (`R-YC4WY`), session-switch persistence,
     `504 HostReplyBound` timeout lock + note, and immediate unlock (including clearing `AttachmentRefusal::Replacing`)
     on failure.
   - Remove `review_feedback_queue/trailing-replace-silently-strand-writing-added.md` and its
     `review_feedback_queue/INDEX.md` entry; graduate the `TRIAGE_OUTCOMES.md` entry (recording change ID, bookmark, and
     PR URL) to the end of `TRIAGE_OUTCOMES_ARCHIVE.md`; add a changelog fragment under `releasing/changelog.d/`.

#### PR 2: `plan/replace-readonly-prompt-box/02-yolo-question-lock-and-recovery`

Executes `trailing-earlier-draft-consent-covers-completely.md`.

1. **Inline YOLO prompt observation and Cancel control:**
   - Promote `Inline::cancel` to `pub(crate)` in `crates/gui/farhelm-gui/src/prompt.rs` (reusing `Inline::in_flight` and
     `Inline::on_answered`).
   - In `crates/gui/farhelm-gui/src/session_list/replace_yolo.rs`, observe each inserted `Inline<YoloAsk>`'s prompt
     entity from `Questions` so both prompt closure (from row, header, card, or prompt-box Cancel) and `in_flight`
     transitions notify `Questions` and prune closed entries; expose `replace_yolo::in_flight(key, cx) -> bool`,
     `replace_yolo::cancel(key, window, cx) -> bool`, and `replace_yolo::observe(cx, callback)` (lazy init + callback,
     matching `launcher::launch::observe_slot`).
   - Extend `ReplaceLock` with `ReplaceLock::YoloQuestion { busy: bool }`; subscribe `DirectAgentView` and
     `voice::notice::Presenter` (`crates/gui/farhelm-gui/src/voice/notice.rs`) via `replace_yolo::observe` so
     transitions immediately sync the lock, the gone-session notice's Send state, and the Cancel button's busy state.
   - Render the YOLO-wait status message with the inline compact **Cancel** button on the status bar directly above the
     prompt box (still outside `if let Some(composer)`), using `Button::first_click_only(true)` (`R-45WFZ`),
     `.busy(busy)` (`R-GYPW2`, `R-R6TZG`, `R-KJ5VF`, `R-665XY`), hover help (`R-4J7VJ`), and standard label/role
     (`R-NJES0`), placed in Tab order in `prompt_area` before the draft's locked `.busy(true)` attachment chips and
     read-only prompt editor, or after an engaged form when `composer()` is `None` (`R-7Q1B1`). Activating Cancel calls
     `replace_yolo::cancel`, unlocks editing immediately with no refusal note, and moves focus via
     `DirectAgentView::forward_focus` (focusing the unlocked prompt editor when drawn, or the engaged form when a form
     stands in the editor's place per `R-S0XCJ`, `R-40VYY`). Whenever the prompt-box YOLO-wait **Cancel** button is
     omitted (lock leaves `YoloQuestion`, session closes, or view goes inert) while its `FocusHandle` holds focus,
     rescue focus via `if self.replace_cancel_focus.is_focused(window) { self.forward_focus(window, cx); }` (matching
     `steering_controls`'s `queue_focus` rescue at `direct_agent/view.rs:11593`) so focus never strands on an unmounted
     control (`R-8GH0R`).
2. **Recovery-text baseline snapshot in `drafts.rs`:**
   - Add `drafts::ReplacementLoss` baseline snapshot/fingerprint and
     `drafts::has_unwarned_replacement_loss(key, &baseline, cx)` in `crates/gui/farhelm-gui/src/drafts.rs` covering all
     three recovery sources (`PromptDrafts::recovery`: outbox entries, initial launch copy, interrupted queue) alongside
     draft text.
   - Capture the baseline at `replace::send` / `replace::start`, carry it through `Sent` -> `ShownSource`, and check it
     in `replace_yolo::as_asked` so newly arrived failed-message recovery text (e.g., a second message failing while the
     YOLO question waits) still refuses Replace with `source_changed` even when an earlier draft or earlier recovery
     copy was already warned (`R-WCVME`). Leave `bulk.rs` and `launcher/view.rs` untouched.
3. **Spec and manifest updates (PR 2):**
   - Update `CONTRACT/sessions-lifecycle.md` (`R-DEXZZ` — waiting inline YOLO confirmation + Cancel clause),
     `CONTRACT/direct-agents.md` (`R-0HQSX` — waiting inline YOLO confirmation + Cancel clause),
     `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` (`R-WCVME`),
     `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (pin `"R-1QBY8"` in `implements_rules`),
     `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-7Q1B1` summary + detail), and `spec-lore/HISTORY.md`
     (note `R-WCVME` alongside `R-DEXZZ, R-0HQSX` for the 2026-12-28 decision).
4. **Tests, triage bookkeeping, and changelog fragment (PR 2):**
   - Add deterministic GPUI tests covering: read-only lock while the inline YOLO question waits (on row, header, or
     card); Tab order of the prompt-box **Cancel** button before locked `.busy(true)` attachment chips and the read-only
     editor, and after an engaged form when `composer()` is `None` (`R-7Q1B1`); clicking **Cancel** beside the prompt
     box cancels the question, unlocks editing immediately with no refusal note, and returns focus via `forward_focus`
     (to the editor when drawn, and to an engaged form when a form stands in the editor's place per `R-40VYY`);
     cancelling from the row/header/card immediately unlocks the prompt box (and re-enables a gone-session voice
     notice's Send button) without switching sessions; rescuing keyboard focus via `forward_focus` whenever the
     prompt-box **Cancel** button is omitted while holding focus (such as cancelling or answering from the
     row/header/card, a permanent YOLO answer settling while focus sits on prompt-box Cancel, or the session closing /
     view going inert) so `focus::invariant_violation` stays `None` (`R-8GH0R`); while a permanent YOLO answer's
     host-setting write is in flight, the prompt-box **Cancel** button is busy/unavailable and rejects clicks
     (re-enabling on failure); a second click of a double-click on the prompt-box **Cancel** button does not cancel
     (`R-45WFZ`); and a newly failed message arriving during YOLO wait refuses the YOLO answer with `source_changed`
     even when an earlier draft or earlier recovery copy was already warned (`R-WCVME`).
   - Remove `review_feedback_queue/trailing-earlier-draft-consent-covers-completely.md` and its
     `review_feedback_queue/INDEX.md` entry; graduate the `TRIAGE_OUTCOMES.md` entry (recording change ID, bookmark, and
     PR URL) to the end of `TRIAGE_OUTCOMES_ARCHIVE.md`; add or amend the changelog fragment under
     `releasing/changelog.d/`.

### Validation checks

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, `.agents/validation.md`, and
`.agents/test-authoring.md` (supplying `.agents/test-authoring.md` verbatim to the per-PR reviewer when tests change):

- `cargo fmt --all -- --check`
- `cargo clippy --all-targets -- -D warnings`
- `python3 scripts/record-test-run.py --runner nextest --kind development --selection 'direct_agent, voice, and session_list replace lock tests' --concurrency '4 nextest slots; retries 0' -- cargo nextest run -p farhelm-gui --lib -E 'test(/^direct_agent::/) | test(/^voice::/) | test(/^session_list::lifecycle_tests::/) | test(/^session_list::bulk_start_tests::/) | test(/^launcher::replace_with_tests::/)'`
- `python -B scripts/check-test-sleeps.py` (with the isolated interpreter per `docs/test-sleep-check.md`)
- `python3 -B scripts/spec-for check`
- `python3 releasing/check-changelog.py format`
- `dprint check` on touched Markdown/JSON files

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, adding a new persisted format or
`R-ZM4W8` migration, a new observer framework, or generalizing `bulk.rs` / `launcher/view.rs`), run a fresh-context
review at your own model and effort using this exact charter:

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
- Use bookmarks `plan/replace-readonly-prompt-box/01-in-flight-replace-lock` and
  `plan/replace-readonly-prompt-box/02-yolo-question-lock-and-recovery`.
- Keep PRs as drafts; never mark ready and never merge. Restructure a PR in place rather than stacking a fixup PR on top
  (including open PRs from earlier runs of this plan).
- Keep each outcome's `fix spec+code` and triage bookkeeping together in its own PR
  (`review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes").
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments".
- Never edit anything under `plans/` (`plans/AGENTS.md`, "Editing rules").
- Do not edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`,
  "Regular changes do not edit docs pages"); an optional factual pointer note in `website/docs-notes.d/` is fine if a
  non-obvious nuance could otherwise be missed.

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

Log every major design or implementation decision in `log.md` (inside the `plan/replace-readonly-prompt-box` record) as
it happens, prefixed with a scannable `DECISION` label and stating the alternatives considered, so the maintainer can
inspect and revisit them later.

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

The goal is achieved when both draft PRs (`plan/replace-readonly-prompt-box/01-in-flight-replace-lock` and
`plan/replace-readonly-prompt-box/02-yolo-question-lock-and-recovery`) exist on GitHub, have passed their `opus`
(`high`) review gate and targeted checks, and satisfy the latest `## Decisions` entry (if any). Whole-stack
spec-compliance review, holistic user-facing text review, and delivering the report are the executor's closing step
(`plans/.agents/executing.md`, "Executing one plan", step 11).

## Spec compliance

### Routing commands

- **Planned paths** (2 shards, 279.2 KB must-read, 0 KB legacy):
  ```sh
  python3 -B scripts/spec-for crates/gui/farhelm-gui/src/direct_agent/view.rs crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md crates/gui/farhelm-gui/src/components/text_input.rs crates/gui/farhelm-gui/src/session_list/replace.rs crates/gui/farhelm-gui/src/session_list/replace_yolo.rs crates/gui/farhelm-gui/src/session_list/outcome.rs crates/gui/farhelm-gui/src/prompt.rs crates/gui/farhelm-gui/src/drafts.rs crates/gui/farhelm-gui/src/session.rs crates/gui/farhelm-gui/src/voice/overlay.rs crates/gui/farhelm-gui/src/voice/files.rs crates/gui/farhelm-gui/src/voice/controller.rs crates/gui/farhelm-gui/src/voice/recordings.rs crates/gui/farhelm-gui/src/voice/notice.rs crates/gui/farhelm-gui/src/voice/CONTRACT.md
  ```
- **Affected product parts:** `sessions-lifecycle`, `direct-agents`, `destructive-consent`, `launch-agent-options`,
  `voice-dictation`, `attachments`, `terminal-links`, `keyboard-focus` (each via
  `python3 -B scripts/spec-for --part <part>`).

### Planning checklist of concerns

- **Root `INTERNALS.md` concern triggers:** `R-3BX7G` (supervisor wire) No; `R-6D400` (terminal/agent host wire) No;
  `R-RDJKN` (release site/web) No; `R-ZM4W8` (persisted state) No (carry `Stopped::REPLACING` and
  `Stopped::NOT_SENT_REPLACING` in `voice/files.rs` inside `Stopped::Microphone(String)` following `Stopped::LIMIT`'s
  precedent, excluding both constants in `Stopped::microphone(&self)`, keep `Refusal::Replacing` in-memory in
  `voice/overlay.rs`, and keep persisted enum tags unchanged; lock state is transient in-memory per UI session);
  `R-QMPWJ` (running sessions) No; `R-C5698` (installer/updater) No.
- **Path-independent concerns (`.agents/spec-compliance-review.md`):**
  1. Wire/persisted compatibility: No.
  2. Surviving restart / running session after update: No.
  3. Installer/updater/Mac bundle/release site: No.
  4. CLI surface agents are taught / terminal output: No.
  5. Outbound connection, credential flow, trust decision, or destructive action: **Yes** — tightens destructive-consent
     protection during Replace and its YOLO confirmation. Opened `CONTRACT/destructive-consent.md`,
     `CONTRACT/sessions-lifecycle.md`, `CONTRACT/direct-agents.md`, `CONTRACT/attachments.md`,
     `CONTRACT/launch-agent-options.md`, `CONTRACT/voice-dictation.md`,
     `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`
     (pinning `R-DEXZZ`, `R-FYHV7`, `R-1QBY8` in `implements_rules`), and `crates/gui/farhelm-gui/src/voice/CONTRACT.md`
     (pinning `R-DEXZZ` in `implements_rules`).
  6. Per-harness or per-provider branch outside `AGENTS.md` Code rules: No (applies uniformly to all direct-agent chat
     sessions).
- **Short UI operations:** Replace is explicitly non-modal across sessions (`R-NJQ00`, `R-S5F31`, `R-DEXZZ`); locking
  only the affected source chat's prompt box prevents conflicting edits on that session while keeping other sessions
  usable. The prompt-box **Cancel** button shares `Inline<YoloAsk>`'s busy state (`replace_yolo::in_flight`) during a
  permanent YOLO host-setting write (`R-GYPW2`, `R-KJ5VF`).

### Must honor

- `CONTRACT/sessions-lifecycle.md` (`R-NJQ00`, `R-FYHV7`, `R-WPQ75`, `R-5ET5A`, `R-4WWSV`, `R-FZD2N`, `R-2PHC8`) &
  `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` (`R-0AM7N`): Locking one replacing chat never blocks navigating
  to or acting on other sessions; `ReplyBound` waiting-line lifetimes and Replace semantics survive session switches and
  settle on the same evidence.
- `CONTRACT/destructive-consent.md` (`R-MSEN9`, `R-CR7XB`, `R-9BG71`, `R-G7ACS`): Destructive-consent preconditions,
  Skip exceptions, and bulk guards stay intact.
- `CONTRACT/launch-agent-options.md` (`R-1QBY8`, `R-V6G9Y`, `R-W3WBW`, `R-Y0FQK`, `R-W7PNN`): Full YOLO confirmation
  stays in one place at a time with existing answers, focus rules, and setting-saved reporting.
- `CONTRACT/voice-dictation.md` (`R-EF4P7`, `R-MC1DX`), `crates/gui/farhelm-gui/src/voice/CONTRACT.md` (`R-22S1P`,
  `R-37E83`), & `crates/gui/farhelm-gui/src/voice/INTERNALS.md` (`R-06NS4`): Interrupting active dictation on Replace
  lock closes the mic, releases the idle hold, and preserves recorded speech on disk without breaking persisted JSON
  compatibility (`R-ZM4W8`); choosing a microphone on a Replace-stopped or kept recording never opens the mic
  (`Stopped::microphone()` excludes `REPLACING` and `NOT_SENT_REPLACING`); in-flight uploads are not stamped
  `Undelivered::Switched`.
- `CONTRACT/attachments.md` (`R-EDBS2`, `R-FSQB0`, `R-DYVZK`, `R-PRYFD`, `R-WP6AH`): No attachment disappears silently
  (including file/image pastes via `Cmd+V`/`Ctrl+V` while `TextInput` is read-only), already-admitted file uploads
  continue until Replace removes the session, and exit/Replace warnings stay accurate.
- `CONTRACT/global.md` (`R-KJ5VF`, `R-0GZCQ`, `R-569FE`) & `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (`R-GYPW2`,
  `R-45WFZ`, `R-VMEW7`, `R-4F46F`, `R-KB8RG`): The prompt-box **Cancel** button shares `Inline<YoloAsk>`'s state and
  behavior — busy/unavailable during a permanent host-setting write, `Button::first_click_only(true)` double-click
  guard, live updates on close/busy transitions from any surface; gone-session voice notices share Replace-lock disabled
  state with kept-recording bars; every refusal and kept-recording reason is concrete and truthful; and failed Replace
  unlocks immediately without losing draft text.
- `CONTRACT/keyboard-focus.md` (`R-R6TZG`, `R-AMCX3`, `R-1AA63`, `R-8E0C9`, `R-S0XCJ`, `R-RBT5F`, `R-DK175`, `R-W4PPP`,
  `R-A06TZ`), `CONTRACT/desktop-chrome-and-ui.md` (`R-4J7VJ`, `R-01W00`, `R-SWD0C`),
  `crates/gui/farhelm-gui/src/focus/CONTRACT.md` (`R-8GH0R`), & `crates/gui/farhelm-gui/src/components/CONTRACT.md`
  (`R-NJES0`, `R-XY93X`, `R-665XY`, `R-CEG08`, `R-3K9DF`): Status bar exposes `Role::Status`, busy Cancel is exposed as
  unavailable, locked attachment chips render with `.busy(true)`, `.discards(false)`, no `"×"`, and accurate
  Replace-lock hover/accessible wording so keyboard scrollability past 3 rows stays intact, the read-only editor's hover
  help accurately states read-only copyable-draft behavior, focus is never stolen when locking (returns via
  `DirectAgentView::forward_focus` when cancelled from the prompt-box Cancel button, honoring `R-40VYY` when an engaged
  form replaces the editor, and is rescued via `forward_focus` whenever the prompt-box Cancel button is omitted while
  holding focus per `R-8GH0R`), existing draft text/caret are preserved, and standard button constructors supply label,
  hover help, and role.
- `crates/gui/farhelm-gui/src/store/CONTRACT.md` (`R-TA0MY`, `R-XC6EG`, `R-J76YW`, `R-1ASHS`, `R-H800G`) &
  `crates/farhelm-helm/src/ui_channel/CONTRACT.md` (`R-6XCCZ`, `R-898GY`, `R-4J40Y`): Lock state derives directly from
  per-UI-session `Operations` and `replace_yolo::Questions` with no optimistic store writes, preserving `as_asked`
  checks for filtered open sessions.
- `CONTRACT/session-list.md` (`R-4B1FS`, `R-HEN3Y`, `R-E517W`, `R-JB2D0`), `CONTRACT/launcher-flow.md` (`R-S5F31`,
  `R-04C7G`, `R-AVZ5E`), `CONTRACT/sessions-restart.md` (`R-9H18Q`, `R-S3ZQR`), `CONTRACT/host-operation-waits.md`
  (`R-N7GHQ`, `R-R9RPJ`, `R-1QVQG`, `R-AHFM9`), `CONTRACT/agent-cli-approvals.md` (`R-WSGMQ`),
  `CONTRACT/environments-sandbox-sessions.md` (`R-9XTR3`, `R-MSM0D`, `R-SQ92G`),
  `crates/farhelm-helm/src/sessions/CONTRACT.md` (`R-JEEEJ`, `R-WBB7X`, `R-43TD4`, `R-2ET33`),
  `crates/farhelm-helm/src/notices/CONTRACT.md` (`R-068V0`), `CONTRACT/sessions-delete.md` (`R-CP3RF`, `R-BBMQG`),
  `CONTRACT/notifications-notices.md` (`R-W9SPS`), `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-ACCKR`,
  `R-HCKBW`), `crates/gui/farhelm-gui/src/direct_agent/{CONTRACT,INTERNALS}.md` (`R-F20D9`, `R-CZFGC`, `R-40VYY`,
  `R-K1HWE`), `CONTRACT/direct-agents.md` (`R-QHC43`, `R-N40W8`), and `INTERNALS.md` (`R-48XTJ`, `R-S6GA7`, `R-CWTPV`,
  `R-7NVTN`, `R-4DGJ9`): Keep timed-out lock scoped strictly to `HelmMarker::HostReplyBound` (`Tone::ReplyBound`,
  `LateAction::Replace`), keep Replace server-owned, keep approval cards usable over a locked prompt box, keep slash
  menu picks intact when closing (`R-F20D9`), keep undelivered returns tracked for `as_asked`, and keep lock handling
  harness-uniform.

### Must change

Every edit below is an explicit step in its owning PR above:

1. **`R-DEXZZ` (`CONTRACT/sessions-lifecycle.md`)** — _timed-out lock clause confirmed with the maintainer on the
   2026-12-29 planning questions page (Option A); in-flight and YOLO clauses follow directly from the 2026-12-28 settled
   decision_ (PR 1 adds in-flight + timed-out; PR 2 adds waiting inline YOLO confirmation + Cancel):
   - **Current summary:** "While a session has an open lifecycle confirmation or pending request, another lifecycle
     action, New terminal or Clone on it is refused; opening it stays possible, even while its Delete is pending."
   - **Planned new summary (after PR 2):** "While a session has an open lifecycle confirmation or pending request,
     another lifecycle action, New terminal or Clone on it is refused; opening it stays possible, even while its Delete
     is pending. While a chat session has a Replace in flight, timed out waiting for the host, or waiting on its inline
     YOLO confirmation, its prompt box stays read-only with existing text copyable, a short status note explains why,
     and a waiting YOLO confirmation offers Cancel beside the box to unlock editing (busy while an answer is in flight,
     R-GYPW2)."
   - **Planned detail addition:** State that while a directly integrated agent session has a Replace in flight (plain,
     Replace with, or bulk), timed out waiting for the host (`R-FYHV7`), or waiting on its inline YOLO confirmation
     (`R-1QBY8`), opening the session stays possible and its prompt box stays visible and read-only — blocking typing,
     pasting, dictation, attachments, history walk, `Ctrl+C` clear, and sending while keeping existing draft text
     selectable and copyable — with a calm status note directly above the box (and a Cancel action beside the box during
     a waiting YOLO confirmation, busy while an answer is in flight per `R-GYPW2`, that cancels the question and unlocks
     editing).
2. **`R-0HQSX` (`CONTRACT/direct-agents.md`)** — _timed-out lock clause confirmed with the maintainer on the 2026-12-29
   planning questions page (Option A); in-flight and YOLO clauses follow directly from the 2026-12-28 settled decision_
   (PR 1 adds in-flight + timed-out; PR 2 adds waiting inline YOLO confirmation + Cancel):
   - **Current summary:** "After the agent exits, is stopped, or fails to open or keep its protocol session, its
     transcript stays viewable in the session and a calm status line replaces the prompt editor. Keep unsent draft text
     copyable in memory on that session, retain the draft on Restart and warn before Replace strands text covered by
     R-WP6AH."
   - **Planned new summary (after PR 2):** "After the agent exits, is stopped, or fails to open or keep its protocol
     session, its transcript stays viewable in the session and a calm status line replaces the prompt editor. Keep
     unsent draft text copyable in memory on that session, retain the draft on Restart and warn before Replace strands
     text covered by R-WP6AH; while Replace runs, times out waiting for the host, or waits on its inline YOLO
     confirmation, keep the prompt editor mounted and read-only with existing text copyable, a short status note
     explaining why, and a Cancel action beside the box during a waiting YOLO confirmation (busy while an answer is in
     flight, R-GYPW2)."
   - **Planned detail addition:** Mirror `R-DEXZZ`, noting the lock survives switching sessions and lifts immediately if
     Replace fails, settles without removing the session, or is cancelled.
3. **`R-WCVME` (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`)** — _follows directly from the 2026-12-28 settled
   decision_ (PR 2):
   - **Current summary:** "If, before a one-time, permanent or guarded answer to Replace's YOLO question, the helm no
     longer lists or carries the source (a filter alone does not remove the open session, R-4J40Y), the source moves to
     another host, its saved launch changes or it gains draft or recovery text covered by R-WP6AH that the user was not
     warned about, the desktop sends no Replace and records the note asking the user to choose Replace again; a
     permanent answer checks this before it saves the host setting (accepted gap for a source that is no longer listed
     in detail)."
   - **Planned new summary:** Prepend: "While Replace's inline YOLO question is open on a chat session, its prompt box
     stays read-only with a Cancel action beside it that cancels the question and unlocks editing (busy while an
     answer's host write is in flight, R-GYPW2)." Keep the rest unchanged, specifying "draft or failed-message recovery
     text covered by R-WP6AH".
   - **Planned detail addition:** State that keeping the source chat's prompt box read-only prevents new typed drafts
     while the YOLO question waits, and newly arrived failed-message recovery text (for example, an already-sent message
     failing while the question is open) is still checked even when the original Replace warning already covered an
     earlier draft or earlier recovery text.
4. **`R-P8XKC` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`)** — _follows directly from settled behavior_ (PR
   1):
   - **Current:** Enter sends / runs commands; Queue button and send/steering/menu hints shown.
   - **Planned addition (summary + detail):** While Replace holds the prompt editor read-only (`R-DEXZZ`, `R-0HQSX`),
     Enter, Ctrl+Enter, and Queue do not send or run commands, Queue is hidden, send, steering, and menu hints are
     hidden, and the editor's hover help reflects read-only copyable-draft behavior rather than send/steer shortcuts.
5. **`R-1S9PD` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`)** — _follows directly from settled behavior_ (PR
   1):
   - **Current:** Refuses new attachment offers on closed surfaces while chips remain removable.
   - **Planned addition (summary + detail):** While Replace holds a live prompt editor read-only (`R-DEXZZ`), refuse new
     attachment offers (drops, Paste via file upload, and ordinary file/image pastes) before upload, keep existing chips
     (plus already-admitted file uploads that finish meanwhile) visible and non-removable — rendered in
     `DirectAgentView::chip_list` as unavailable `.busy(true)` controls with `.discards(false)`, without `"×"`, and with
     accurate Replace-lock hover/accessible wording so keyboard scrollability past 3 rows stays intact (`R-R6TZG`,
     `R-4J7VJ`, `R-XY93X`, `R-W4PPP`, `R-A06TZ`) — and keep finishing dictated recordings locally (`R-27FD6`).
6. **`R-5W6NH` (`CONTRACT/terminal-links.md`)** — _follows directly from settled behavior_ (PR 1):
   - **Current:** Drops in-flight Wayland text paste with a note when a direct-agent session closes.
   - **Planned update (summary + detail):** Extend the cut-off paste drop and note to when Replace makes the prompt box
     read-only (`R-DEXZZ`).
7. **`R-27FD6` (`CONTRACT/voice-dictation.md`)** — _follows directly from settled behavior_ (PR 1):
   - **Current:** Keeps a finishing voice recording locally if the agent ended, chat is hidden/inert, or no slot is
     left; a fresh conversation stops an open or closing recording and keeps it for a new Send.
   - **Planned update (summary + detail):** Include a prompt editor held read-only by Replace (`R-DEXZZ`): entering
     Replace lock stops a recording whose microphone is still open or closing after Send and keeps what was recorded
     locally for a new Send without uploading it (`R-2P4J5`, `R-3J7J9`), while an upload already under way continues and
     adds nothing to the draft — keeping the recording locally with the reason — if the prompt editor is still locked
     when it finishes.
8. **`R-2P4J5` (`CONTRACT/voice-dictation.md`)** — _follows directly from settled behavior_ (PR 1):
   - **Current:** Lists events that end an open recording (closing the microphone and keeping what was recorded) and
     post-Send drain rules (uploading unattended when the user left or the agent ended; keeping for a new Send on lost
     connection or suspended host).
   - **Planned update (detail):** Include `"a chat prompt box locked by Replace (R-DEXZZ, R-27FD6)"` in the
     open-recording interruption list and beside `"A lost connection or a suspended host"` in the post-Send
     keep-for-new-Send sentence so an open or post-Send closing recording interrupted by Replace lock stays local for a
     new Send without uploading.
9. **`R-3J7J9` (`CONTRACT/voice-dictation.md`)** — _follows directly from settled behavior_ (PR 1):
   - **Current:** Kept-recording Send/Continue (and gone-session Send to open session) require a running agent on a
     connected host.
   - **Planned update (detail):** Also require the target chat's prompt box not to be read-only for Replace (`R-DEXZZ`),
     disabling those controls with a clear explanation while locked.
10. **`R-6VHWT` (`CONTRACT/voice-dictation.md`)** — _follows directly from settled behavior_ (PR 1):
    - **Current:** Voice shortcut works in the focused live chat prompt editor; refuses shell tabs.
    - **Planned update (summary + detail):** Also refuse starting dictation visibly while Replace holds the chat prompt
      editor read-only (`R-DEXZZ`).
11. **`R-ZQQ17` (`CONTRACT/attachments.md`)** — _follows directly from settled behavior_ (PR 1):
    - **Current:** Disconnected or ended chat surface refuses Paste via file upload visibly.
    - **Planned update (summary):** Include a live chat surface whose prompt editor Replace holds read-only (`R-DEXZZ`).
12. **`R-ATSYP` (`CONTRACT/direct-agents.md`) & `R-DBDAA` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`)** —
    _follow directly from settled behavior_ (PR 1):
    - **Current:** `Ctrl+C` clears draft text first and otherwise stops the turn; Up/Down walk prompt history.
    - **Planned update (summary + detail):** While Replace holds the prompt editor read-only (`R-DEXZZ`), `Ctrl+C` with
      a non-empty draft (and no selection) is a no-op — neither clearing the draft nor falling through to stop the
      running turn (while `Ctrl+C` with a selection copies via Kit, and `Ctrl+C` in an empty editor keeps its existing
      turn-stop behavior unless a blocking form waits) — and Up/Down do not walk prompt history.
13. **`R-YC4WY` (`CONTRACT/direct-agents.md`)** — _follows directly from settled behavior_ (PR 1):
    - **Current:** Blocking form opens automatically over an empty idle editor or on switch.
    - **Planned update (summary + detail — summary update required):** Qualify the summary's `"empty editor"` /
      `"whose editor is empty"` clauses with `"not held read-only by Replace (R-DEXZZ)"` (or equivalent), and suppress
      automatic opening in detail while Replace holds the prompt editor read-only (`R-DEXZZ`), leaving the form waiting
      on the activity line.
14. **`R-A70GF` (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`)** — _follows directly from settled behavior_ (PR
    1):
    - **Current:** Returned prompt goes into an empty editor, else history; offers `(Up)` when arrows are free.
    - **Planned update (summary + detail):** While Replace holds the prompt editor read-only (`R-DEXZZ`), returned
      prompts and refused `/clear` responses (`put_clear_back`) go to prompt history (never mutating the read-only
      editor) and notes omit `(Up)` until the lock lifts.
15. **`R-F8PMQ` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`)** — _follows directly from settled behavior_
    (PR 1):
    - **Current:** History walk keeps the set-aside draft until stepped out or edited.
    - **Planned update (summary + detail — summary update required):** Append to the summary:
      `"Entering Replace lock (R-DEXZZ) steps back out of an active walk to the set-aside draft without adding to history and disables walking until unlocked."`
      Mirror in detail so the user's real draft is visible and copyable while locked.
16. **`R-51AQN` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`)** — _follows directly from settled behavior_
    (PR 1):
    - **Current:** Lists events that close the slash menu while keeping picks (`R-F20D9`), and says refused `/clear`
      restores the command beside chips (under Up only if walking history or text is present).
    - **Planned update (detail):** Add a Replace-locked editor (`R-DEXZZ`) to the menu-close list
      (`"Outside presses, Ctrl+C, history, a new attachment's snapshot or an inert, hidden, closed or Replace-locked (R-DEXZZ) editor close the menu but keep picks (R-F20D9)."`)
      and to the refused `/clear` history-fallback clause
      (`"On host refusal return held prompts first (R-A70GF), then restore the typed or picked command beside chips (under Up if walking history, text is present, or Replace holds the editor read-only, R-DEXZZ)."`).
17. **`R-7Q1B1` (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`)** — _follows directly from settled behavior_
    (PR 2):
    - **Current:** Enumerates Tab/Shift+Tab order around the prompt editor without the Replace YOLO status row.
    - **Planned update (summary + detail — summary update required):** Append to the summary:
      `"While Replace's inline YOLO confirmation waits, its status row's Cancel button adds one stop in the prompt area before the draft's attachment chips and read-only editor (or after an open form when a form stands in the editor's place, R-DEXZZ)."`
      Mirror both layouts in detail: Cancel sits in `prompt_area` before the draft's locked `.busy(true)` attachment
      chips and the read-only editor (with locked `.busy(true)` chips keeping their Tab stops so `chip_list` stays
      keyboard-scrollable), or after an engaged form when `composer()` is `None`.
18. **Manifests & history (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`,
    `crates/gui/farhelm-gui/src/voice/CONTRACT.md`, `spec-lore/HISTORY.md`)** — _follow directly from settled behavior_:
    - Pin `"R-DEXZZ"` and `"R-FYHV7"` (PR 1) and `"R-1QBY8"` (PR 2) in `direct_agent/CONTRACT.md` `implements_rules`.
    - Pin `"R-DEXZZ"` (PR 1) in `voice/CONTRACT.md` `implements_rules`.
    - Add a dated `## Maintainer-confirmed decisions` entry in `spec-lore/HISTORY.md` (`R-SMCM7`) citing `R-DEXZZ`,
      `R-0HQSX`, and `R-WCVME`, recording the 2026-12-28 triage decisions and the 2026-12-29 timeout confirmation.

### Execution-time spec review

Run the whole-stack spec-compliance review once at `plans/.agents/executing.md`, "Executing one plan", step 11, and
handle follow-up edits under `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change not listed above
that needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a block
(`plans/.agents/executing.md`, step 10). Verified local text and spec corrections do not restart ordinary code review,
scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
