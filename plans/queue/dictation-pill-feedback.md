# Dictation microphone picker, level bar, and held sends

## Goal

Fix three feedback bugs in voice dictation from the `user-experience-tweaks` effort so the dictation pill does not drop
the microphone picker under the user's pointer, the level bar does not read as silence under Reduce Motion or in an
inactive window, and a dictated prompt that Farhelm inserts without sending says so instead of looking sent.

### Acceptance criteria

1. **Microphone picker and actionable errors (`microphone-menu-closes-while-choosing.md`):**
   - Actionable pre-audio microphone and permission errors (errors raised in `Controller::failed` when
     `capture.recording.is_none()`, such as a disconnected pinned microphone, missing macOS microphone permission with
     the System Settings path, restricted access, CoreAudio setup failure, a stuck close with no audio, or the Linux
     macOS-only message) stay on screen with a compact **Dismiss** button until the user clicks Dismiss, chooses a
     replacement microphone, starts a new dictation press, leaves the tab/surface or switches sessions, loses the
     connection, or the agent ends (still clearing immediately when a lone-modifier press is joined by another key or
     grid press per `R-6VHWT`; the 10-minute opening limit still leaves a window notice per `R-2P4J5`). Because these
     errors do not time out, a microphone menu (`voice-input-menu`, opened from `Picker::Recording`) opened from an
     error pill never auto-closes under the user's pointer.
   - Brief pre-open refusals and transient notes (shell tab refusal, host disconnected/suspended, attachment slots full,
     10-minute upload note, and `"No audio recorded. Wait for Listening before speaking."`) keep their existing 8-second
     auto-dismiss (`voice_refusal_stays_after_a_lone_press`, `R-6VHWT`). Clear `status.label` on the
     `"No audio recorded"` message so no timed pill message offers a microphone picker chip (the session details bar's
     Mic button remains available), eliminating the need for separate menu-lifetime timer tracking.
   - Leaving or detaching a surface (`controller::interrupt_target`, invoked from `leave_voice_target` and
     `interrupt_voice`) clears any `state.message` whose `status.target` matches that surface (without touching captures
     or messages on other surfaces), matching session-switch clearing via `controller::interrupt`.
   - Clicking **Dismiss** uses `first_click_only(true)` and notifies the surface's existing `MessagePresses`
     (`terminal/disclosure.rs`) on pointer dismissal so later clicks of a double-click reach nothing the pill uncovered
     (`R-6V6DF`, `R-EDBS2`), and returns focus to the terminal/editor matching upload-strip dismissal (`R-40VYY`,
     `R-DK175`).
   - In `DirectAgentView::editor_busy` (`crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs`), count only an
     open recording (`Phase::Opening | Phase::Listening { .. }`), not `Phase::Error` or `Phase::Note`, so a persistent
     microphone error never stops a blocking question form from opening (`R-YC4WY`). Add `"R-YC4WY"` to
     `implements_rules` in `crates/gui/farhelm-gui/src/voice/CONTRACT.md`.
   - Beside a permission request OR an open question form (`compact_kept = asking || self.dock_open()`), a persistent
     error pill uses the compact kept-bar budget (`kept_room(true)` = 64 px: a two-line `KEPT_TEXT_COMPACT` scrolling
     message box plus one button row where Mic and Dismiss fit at the 320 px pane floor), preserving the full 354 px
     `ASK_CONTROLS` budget in a 420 px pane (`R-F20D9`, `R-51AQN`). Update stale comments on `Controller::message`,
     `never_ready`, `switch`, and `composer_room` that describe every pill message as brief.
   - Update `crates/gui/farhelm-gui/tests/goldens.txt` (and publish updated goldens per `plans/AGENTS.md`, "Trivial
     fixes go in the work, not the report") if the `voice_input` golden scene changes.
   - Update `CONTRACT/voice-dictation.md` (`R-PPJJJ`, `R-EF4P7` error-persistence portion, `R-6VHWT`),
     `CONTRACT/keyboard-focus.md` (`R-6V6DF`), and `spec-lore/HISTORY.md` (dated `R-6V6DF` / `R-EF4P7` line), add
     regression tests in `crates/gui/farhelm-gui/src/session_pane/tests.rs`,
     `crates/gui/farhelm-gui/src/direct_agent/tests.rs`, and
     `crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs`, and add the new test names to `enforced_by` on the
     changed rules (including PR 1's Dismiss double-click test on `R-6V6DF`).
   - Remove `efforts/user-experience-tweaks/microphone-menu-closes-while-choosing.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` (and decrement the Dictation section count in `INDEX.md`) in this PR.

2. **Level bar under Reduce Motion and in inactive windows (`level-bar-empty-under-reduce-motion.md`):**
   - In `crates/gui/farhelm-gui/src/voice/overlay.rs`, when `ticker::reduced_motion(cx)` is true or
     `!ticker::is_active(window, cx)` (hands-free recording while Farhelm is visible behind another app), do not draw an
     empty 0%-fill `voice-level` track or fill that looks like a muted or dead microphone. Pass
     `audio: Option<(u64, Option<f32>)>` to `draw` (updating `crates/gui/farhelm-gui/src/goldens/session_pane.rs`) and,
     when `rms` is `None`, omit the `voice-level` element/track/fill while keeping an unpainted spacer of the bar's
     exact slot width (`20 px` when `beside_meter`, else `52 px`) so activating an inactive window on click never shifts
     `voice-send` or `voice-cancel` under the pointer between press and release (`R-EF4P7`, `R-2P4J5`). Keep
     `Listening — speak now`, the shared one-second elapsed clock (`voice-elapsed`), the microphone picker, and
     Send/Cancel controls visible and static.
   - When motion is allowed and the window is active, keep the existing 10 Hz `Meter` and `voice-level` bar unchanged.
   - Update `CONTRACT/voice-dictation.md` (`R-EF4P7` level-bar portion) in this PR, add regression tests verifying
     Reduce Motion and inactive-window hands-free recording omit `voice-level`, keep `voice-elapsed` advancing once per
     second, keep `voice-send` and `voice-cancel` bounds unchanged across window activation changes, and restore
     `voice-level` when motion returns or the window reactivates, and add the new test names to `enforced_by` on
     `R-EF4P7`.
   - Remove `efforts/user-experience-tweaks/level-bar-empty-under-reduce-motion.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` (updating the Dictation section count) in this PR.

3. **Explain withheld dictation auto-send (`withheld-dictation-send-unexplained.md`):**
   - **Terminal agents (`crates/gui/farhelm-gui/src/terminal/attached.rs`, `voice/controller.rs`, `voice/overlay.rs`):**
     When `AttachedTerminal::recording_input` pastes a dictated prompt into a terminal WITHOUT appending `\r` (because
     session status is `Unknown`, terminal input arrived after Send, a focus-taking layer was open or opened, or IME
     marked text was present), post a dismissible, politely announced status note in the voice pill (`Phase::Note`,
     right where `"Uploading the recording…"` was shown) AFTER pasting the prompt:
     - When `SessionStatus::Unknown` withheld Enter, warn the user to check the terminal first so they do not
       accidentally answer an undetected permission prompt (`R-D30DP`), e.g.:
       `"Dictated prompt added, not sent. Farhelm can't tell if the agent is asking something. Check, then press Enter."`
     - Otherwise (typing, dialog/focus layer, or IME marked text), say:
       `"Dictated prompt added, not sent. Press Enter to send it."`
     - Always post this note even if another recording is kept on the session — under `R-3J7J9`, the note takes the
       bar's place while the kept recording's window notice stands in, and the bar returns as soon as the note clears.
     - Store the note in its own optional `Controller` field (`withheld_send: Option<Status>`) returned by `status()`
       only when neither a live `capture` nor `state.message` is present. That way, a late withheld-send note never
       overwrites an open persistent microphone error (or closes its open microphone menu), and if another recording or
       a microphone message holds that place when delivery completes, the note appears once those controls or that
       message go.
     - `cancel`, `blur` (window deactivation during a hold), `switch` (choosing a microphone in Settings or the session
       bar), `message`, and `failed` leave `withheld_send` alone (`switch` still clears a microphone error in
       `state.message`). `dismiss_message` dismisses whichever message `status()` is currently showing.
     - Reuse PR 1's compact **Dismiss** button (with `MessagePresses` double-click absorption and focus return,
       `R-6V6DF`), and clear `withheld_send` automatically on the next terminal user input
       (`AttachedTerminal::send_user`, excluding buttonless pointer motion and focus reports, `R-KAMR0`, even while
       hidden behind a live capture or microphone message), the next dictation press (`press_shortcut`),
       leaving/detaching/disconnecting/agent ending for that surface (`interrupt_target`), or non-`blur` session-level
       `interrupt` callers (session switch, card, disconnect, quit, reset).
   - **Directly integrated agents (`crates/gui/farhelm-gui/src/direct_agent/view.rs`):** When a dictated recording
     delivers into the active draft (shown in the prompt box or set aside during a history walk) WITHOUT auto-sending —
     excluding IME composition, which already sets `"Audio attached without a preamble. Finish typing."`, excluding
     refusals from `send_prompt` (which already set `self.refusal`), and excluding undelivered recordings kept on the
     saved-recording bar via `recordings::not_sent` — set `self.refusal = Some(ViewRefusal::VoiceHeld)` (a payload-free
     variant rendered in `REFUSAL_ROW_ID` above the editor, already budgeted in `ASK_CONTROLS`, and announced politely
     when it appears and when its wording changes via `.announced(Live::Polite)`, like `offline-stop-row`). Compute its
     sentence from live view state when drawing so wording stays accurate as a waiting question or permission request
     clears (and verify at the 320 px minimum width that the longest sentence does not clip `"Press Enter to send it"`
     behind the two-line ellipsis, tightening wording if needed):
     - When a history walk has set the active draft aside (`self.history.is_some()`): never tell the user to press Enter
       (which would send the recalled history entry and push the dictated draft into history, `R-ATSYP`, `R-F8PMQ`); say
       `"Dictated prompt added to the draft you set aside, not sent. Press Down to return to it."`
     - When a blocking question form waits (`self.blocking_question()`):
       `"Dictated prompt added, not sent. Answer the question, then press Enter to send it."`
     - When a permission request waits (`self.transcript.ask().is_some()`): say `"permission request"` (never
       `"approval"`, which names a different card in Farhelm, `R-WSGMQ`), e.g.
       `"Dictated prompt added, not sent while a permission request waits. Press Enter to send it."`
     - Otherwise (existing text/chips, another upload in flight, focus-taking layer open, `/clear`, or steerable
       conversation/turn/focus/readiness check): `"Dictated prompt added, not sent. Press Enter to send it."`
     - Clear `ViewRefusal::VoiceHeld` on the next prompt send (`send_prompt`, already clears `self.refusal`), slash
       command (`dispatch_command`, already clears `self.refusal`), draft edit (`composer_changed`), chip removal
       (`remove_chip`), any history walk step (alongside `CHOICES_ROOM_TEXT`), Ctrl+C clearing the draft
       (`DirectAgentView::interrupt`, since `state.set_text("", ...)` raises no `composer_changed` edit), or the agent
       ending (`self.closed().is_some()`, alongside `CHOICES_ROOM_TEXT`, because the editor is replaced by the closed
       status line) — without clearing unrelated `ViewRefusal` variants on those actions.
   - Update `CONTRACT/voice-dictation.md` (`R-EF4P7` withheld-send Dismiss reference, `R-D30DP`, `R-27FD6`) in this PR,
     extend existing withheld-send tests and add regression tests covering both surfaces — including unknown-status
     check-first wording, kept-recording coexistence with window notice, Cancel of a later recording B and `blur` during
     a hold revealing A's hidden note, B ending with `"No audio recorded"` revealing A's note once that message goes,
     B's persistent microphone error and open menu staying intact when A lands and revealing A's note after Dismiss,
     choosing a microphone in Settings leaving A's visible note alone, set-aside history-walk Down wording, polite
     announcement on appear and wording change, dynamic wording update after a question or permission request clears,
     open focus layer, agent ending clearing `VoiceHeld`, and every clearing path — and add the new test names to
     `enforced_by` on `R-D30DP` and `R-27FD6`.
   - Remove `efforts/user-experience-tweaks/withheld-dictation-send-unexplained.md` and its entry in
     `efforts/user-experience-tweaks/INDEX.md` (updating the Dictation section count), AND remove this plan's entry from
     `TODO.md` in this final code PR.

## Decisions already made

### Settled decisions from triage and planning

- **Scope:** Keep this plan tightly focused on these three dictation feedback findings from
  `efforts/user-experience-tweaks/`; drop out-of-scope polish (such as naming the System Default device or missing
  microphone UIDs, which are separate findings).
- **Design principles:** Follow `product-council/PRINCIPLES.md` — keep behavior explicit, unambiguous, and honest about
  what happened without inventing speculative recovery machinery.
- **Execution mode:** Explicit `no-workhorse` mode (stops `scode-galaxy-brain` if active).
- **Per-PR review gate:** Option 1 — a single fresh-context agent with the general charter on `opus` at `high` effort
  (unless overridden in `## Decisions`).
- **Routine contract updates:** All six contract edits (`R-6VHWT`, `R-PPJJJ`, `R-EF4P7`, `R-D30DP`, `R-27FD6` in
  `CONTRACT/voice-dictation.md`, plus `R-6V6DF` in `CONTRACT/keyboard-focus.md` with its dated `spec-lore/HISTORY.md`
  line) follow directly from the settled TODO entry, the three kept findings, and existing rules (including `R-EF4P7`'s
  existing static-under-reduced-motion rule and `R-6V6DF`'s 2026-12-24/2026-12-28 double-click guard), with no weakened
  security or consent guards; none requires maintainer confirmation under `.agents/spec-compliance-review.md`, "Rules
  that need the maintainer".

### Binding repository constraints

- `plans/.agents/executing.md`, "Executing one plan": stay on the step-6 base without rebasing onto `main@origin`
  mid-run or before delivery; run no per-PR spec-compliance review at step 8; run one whole-stack spec-compliance review
  and one holistic user-facing text review (`gemini-4-neon`, `high`, `.agents/user-facing-text-review.md`, because all
  three PRs add or modify user-visible wording) at step 11.
- `plans/.agents/planning.md` and `efforts/AGENTS.md`: this is an ordinary code plan linked to
  `efforts/user-experience-tweaks.md`. **Leave `efforts/user-experience-tweaks.md` untouched** (do not edit `Status:`,
  direction, existing decisions, `## Review of dictation-pill-feedback`, or add new TODOs; leave the brief to plan
  review). Reassess the effort in the delivery report, stating what you learned and recommending next steps or stopping.
- `plans/AGENTS.md`, "Editing rules" and `website/AGENTS.md`, "Regular changes do not edit docs pages": never edit
  `plans/`, user-facing docs pages under `website/src/content/docs/`, or `scripts/docs-shots/`. Add a brief factual
  pointer note in `website/docs-notes.d/` only if a subtle gotcha would otherwise be easy to miss from the diff and
  `CONTRACT/`.
- `AGENTS.md`, "Conventional Commits" and "Changelog fragments": each PR uses a Conventional Commit title and carries
  its changelog fragment under `releasing/changelog.d/` (or updates the stack's fragment if a follow-up PR amends the
  same unreleased item).
- `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, `.agents/validation.md`, `.agents/test-authoring.md`,
  and `docs/test-sleep-check.md`: run runtime tests through `python3 scripts/record-test-run.py` (using boats or the SSH
  test worker when configured per `plans/.agents/outside-files.md`, "The maintainer's settings"), apply
  `.agents/test-authoring.md` and supply it verbatim to the PR reviewer, run `python -B scripts/check-test-sleeps.py`,
  and run `python3 -B scripts/spec-for check` on every PR that edits specs or removes files.

### Planner-proposed implementation choices

- **Single persistence mechanism via optional expiry deadline (no menu-lifetime observer):** Because actionable
  pre-audio microphone/permission errors (`Controller::failed` when `capture.recording.is_none()`) have no expiry timer
  (`expire: Option<Task>` / optional deadline is `None`, setting `status.dismissible = true`), they can never auto-close
  an open `voice-input-menu`. Clearing `status.label = None` on the
  `"No audio recorded. Wait for Listening before speaking."` call site (`voice/controller.rs`) removes the sole timed
  message that carried a microphone chip, so no separate `pill_menu_opened`, `layers::when_closed`, or timer-restart
  machinery is needed.
- **Dedicated `withheld_send` slot on `Controller`:** Storing a terminal withheld-send note in its own
  `withheld_send: Option<Status>` field (returned by `status()` only when `capture` and `message` are `None`) avoids
  every collision with `state.message`: a late withheld-send note never overwrites a persistent microphone error or
  closes its open microphone menu, and `cancel`, `blur`, `switch`, `message`, and `failed` leave the withheld-send note
  intact. `dismiss_message` clears whichever message `status()` is showing.
- **Uniform surface-leave clearing in `controller::interrupt_target`:** Have `interrupt_target(id, why, cx)` stop any
  `capture` targeting `id`, clear `state.message` when `status.target == id`, AND clear `state.withheld_send` when
  `status.target == id` (independently, so a background surface leaving never disturbs an active capture or message on
  the shown surface). This fixes tab-switch, detach, disconnect, and agent-end clearing for both persistent microphone
  errors (PR 1) and terminal withheld-send notes (PR 3) without adding an extra hook in `leave_voice_target`.
- **Reuse `kept_room(true)` compact layout and `MessagePresses` for persistent pill errors and notes:** Above a direct
  agent composer, pass `compact_kept = asking || self.dock_open()` into `composer_room` and `Placement::AboveComposer`
  for persistent messages so they reuse the kept bar's 64 px compact height (`3. + KEPT_TEXT_COMPACT + 27.`) instead of
  the 78 px brief-refusal budget. Wire the pill's Dismiss button to `first_click_only(true)` and the owning surface's
  existing `MessagePresses::dismissed_by_pointer` (plus focus return), matching the upload strip (`R-6V6DF`, `R-EDBS2`).
- **Omit `voice-level` track/fill while preserving its slot width:** Passing `audio: Option<(u64, Option<f32>)>` to
  `overlay::draw` keeps `None` rendering an unpainted width-only spacer (`20 px` if `beside_meter`, else `52 px`)
  without a `voice-level` element or track, preventing `voice-send` and `voice-cancel` from shifting under the pointer
  when an inactive window is clicked to activate.
- **Payload-free `ViewRefusal::VoiceHeld` variant for direct-agent withheld-send notes:** Reusing `REFUSAL_ROW_ID`
  preserves `ASK_CONTROLS` layout budgets without a second warning row. Making `ViewRefusal::VoiceHeld` carry no
  embedded string lets the view both compute the exact sentence from live state (`self.history.is_some()`,
  `self.blocking_question()`, `self.transcript.ask().is_some()`) so wording updates automatically when a question or
  permission request clears, and attach `.announced(Live::Polite)` only to `VoiceHeld` (keeping ordinary refusals
  unannounced per `R-EDBS2`), while clearing cleanly on send, slash command, edit, chip removal, history step, Ctrl+C,
  and agent end (`self.closed().is_some()`).
- **Guard withheld-send notices against displaced history uploads:** Queued plan `voice-upload-in-prompt-history.md`
  changes `uploaded.history.is_some()` recordings to call `recordings::not_sent` instead of attaching to history, and
  queued plan `ime-cancel-upload-returned-clear.md` changes `holds_marked_text` to omit `window`. Only set
  `ViewRefusal::VoiceHeld` when a recording actually delivers into the active draft (`voice_prompt` with `!send`, or the
  set-aside active draft `uploaded.history.is_none() && self.history.is_some()`), never when `recordings::not_sent`
  keeps it on the bar.

## Implementation outline and requirement sources

### Existing paths and mechanisms reused

- `crates/gui/farhelm-gui/src/voice/controller.rs`:
  - `Controller::message` (optional expiry deadline instead of unconditional 8-second timer; `Status::dismissible: bool`
    flag set when persistent).
  - Add `withheld_send: Option<Status>` on `Controller`; `status()` returns `capture` (when `intent != Intent::Send`),
    else `message`, else `withheld_send`.
  - `interrupt_target`: stop `capture`, clear `state.message`, and clear `state.withheld_send` independently when their
    `status.target == id`, without touching another surface's capture or message.
  - `blur`: stop an active non-toggle capture and clear `state.message` without clearing `state.withheld_send` (distinct
    from session-switch/card/disconnect/quit/reset `interrupt`, which clears all three).
  - `cancel` and `switch`: leave `state.withheld_send` alone (`switch` still clears a microphone error in
    `state.message`). `press_shortcut` clears `state.withheld_send` alongside `state.message = None`.
  - `"No audio recorded"` site: set `capture.status.label = None` before posting the 8-second transient error.
  - Add `controller::dismiss_message(cx)` (dismisses whichever message `status()` is showing: `state.message` if
    present, else `state.withheld_send`), `controller::note_withheld_send(target: EntityId, text: String, cx: &mut App)`
    (storing the persistent `Phase::Note` in `state.withheld_send`, behind any active `self.capture` or `self.message`),
    and `controller::clear_withheld_send(target: EntityId, cx: &mut App)` (clearing `state.withheld_send` when its
    target matches `target`, even while hidden).
  - Update stale comments on `Controller::message`, `never_ready`, and `switch` (keep `switch`'s doc clear that it
    clears the error only; cite `R-EF4P7` and `R-D30DP` in new comments rather than restating clearing lists).
- `crates/gui/farhelm-gui/src/voice/overlay.rs`:
  - `composer_room` and `draw`: give persistent (`status.dismissible`) error/note pills beside a permission request or
    open question form (`compact`) the compact kept-bar budget (`kept_room(true)` = 64 px, `ScrollBox` capped at
    `KEPT_TEXT_COMPACT`), keeping Mic and Dismiss on one row at 320 px; update `composer_room`'s comment.
  - Render compact **Dismiss** button (`Button::new("voice-dismiss", "Dismiss", ...)` with `compact()`,
    `first_click_only(true)`, `tier(Tier::Neutral)`, `on_dark(!terminal)`) on persistent messages, wired to
    `controller::dismiss_message(cx)`, `MessagePresses::dismissed_by_pointer(cx)` on pointer clicks, and returning focus
    to the surface.
  - `indicator` and `draw`: change `audio` from `Option<(u64, f32)>` to `Option<(u64, Option<f32>)>` (updating
    `crates/gui/farhelm-gui/src/goldens/session_pane.rs`). Render `voice-level` only when `Some(rms)`; when `None`,
    render an unpainted flex-none spacer of the bar's width (`20 px` if `beside_meter`, else `52 px`) so `voice-send`
    and `voice-cancel` never shift on window activation.
- `crates/gui/farhelm-gui/src/voice/CONTRACT.md`:
  - Add `"R-YC4WY"` to `implements_rules`.
- `crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs`:
  - `editor_busy`: replace `overlay::for_surface(cx.entity_id(), cx).is_some()` with a check that matches only active
    capture (`Phase::Opening | Phase::Listening { .. }`).
- `crates/gui/farhelm-gui/src/terminal/attached.rs`:
  - Pass `&self.refusal_line.presses` (the existing `MessagePresses` field on `AttachedTerminal`) to
    `voice::overlay::indicator` so Dismiss absorbs later clicks of a double-click.
  - `recording_input` and `attachment_uploaded`: return both the pasted `Vec<GridInput>` and whether/why `\r` was
    omitted (`Submitted`, `Withheld::UnknownStatus`, `Withheld::Other`). After `self.send_user(attachment, group, cx)`
    and `recordings::delivered(id, cx)`, when Enter was withheld, call `controller::note_withheld_send(...)` with the
    unknown-status check-first wording or the standard withheld-send wording.
  - `send_user`: call `controller::clear_withheld_send(cx.entity_id(), cx)` when real terminal input is sent (buttonless
    pointer motion and focus reports bypass `send_user` already).
- `crates/gui/farhelm-gui/src/direct_agent/view.rs`:
  - Pass `compact_kept` (`asking || self.dock_open()`) into `composer_room` and `Placement::AboveComposer` for
    persistent pill messages, and pass `self.links.message_presses()` for Dismiss click absorption.
  - `ViewRefusal`: add payload-free `VoiceHeld` variant; compute its sentence dynamically from live state
    (`self.history.is_some()`, `self.blocking_question()`, `self.transcript.ask().is_some()`); render its
    `REFUSAL_ROW_ID` `HostSentence` with `.announced(Live::Polite)` and check that its longest sentence fits two lines
    at the 320 px minimum width without truncating `"Press Enter to send it"`.
  - `voice_prompt`: when `!send` (after handling IME marked text), set `self.refusal = Some(ViewRefusal::VoiceHeld)`.
  - `uploaded`: when `uploaded.recording().is_some()` and `uploaded.history.is_none()` and `self.history.is_some()`
    (delivered into the set-aside active draft during a history walk), set
    `self.refusal = Some(ViewRefusal::VoiceHeld)`.
  - Clear `ViewRefusal::VoiceHeld` in `composer_changed`, chip removal (`remove_chip`), every history walk step
    (alongside `CHOICES_ROOM_TEXT`), `interrupt` (Ctrl+C clearing the draft), and `self.closed().is_some()` (alongside
    `CHOICES_ROOM_TEXT`).

### PR slicing and validation

Split into a linear stack of three bite-sized draft PRs (no churn between PRs):

1. **PR 1 (`plan/dictation-pill-feedback/01-keep-mic-menu-and-errors`):**
   - Make actionable pre-audio microphone/permission errors persistent with a compact **Dismiss** button
     (`first_click_only`, `MessagePresses` double-click absorption via `&self.refusal_line.presses` in terminals and
     `self.links.message_presses()` in direct agents, focus return), clear `status.label` on `"No audio recorded"` so no
     timed pill shows a microphone chip, clear surface messages in `controller::interrupt_target`, exclude error/note
     pills from `DirectAgentView::editor_busy` (`question_dock.rs`), give persistent errors the compact
     `kept_room(true)` budget beside permission requests and open question forms (`composer_room`,
     `direct_agent/view.rs`), update stale comments, add `"R-YC4WY"` to `voice/CONTRACT.md`'s `implements_rules`, update
     `R-PPJJJ`, `R-EF4P7` (error persistence & Dismiss click absorption), and `R-6VHWT` in `CONTRACT/voice-dictation.md`
     (including `enforced_by`), update `R-6V6DF` in `CONTRACT/keyboard-focus.md` (including `enforced_by`) and add a
     dated `spec-lore/HISTORY.md` line, update `voice_input` golden if its rendered pixels change, add regression tests,
     add changelog fragment, and remove `efforts/user-experience-tweaks/microphone-menu-closes-while-choosing.md` + its
     `INDEX.md` entry.
2. **PR 2 (`plan/dictation-pill-feedback/02-level-bar-reduced-motion`):**
   - Omit `voice-level` track and fill in `voice/overlay.rs` when Reduce Motion is enabled or the window is inactive
     while keeping its slot width so `voice-send` and `voice-cancel` do not move on window activation (updating
     `goldens/session_pane.rs` for `Option<f32>`), update `R-EF4P7` (level-bar portion and `enforced_by`) in
     `CONTRACT/voice-dictation.md`, add regression tests, add changelog fragment, and remove
     `efforts/user-experience-tweaks/level-bar-empty-under-reduce-motion.md` + its `INDEX.md` entry.
3. **PR 3 (`plan/dictation-pill-feedback/03-explain-withheld-dictation-send`):**
   - Explain withheld dictation auto-send on terminal agents (`terminal/attached.rs`, `voice/controller.rs`,
     `voice/overlay.rs`) — storing the note in its own `withheld_send` slot behind any active capture or microphone
     message, always posting even when a kept recording waits (window notice stands in per `R-3J7J9`), warning to check
     the terminal first for `SessionStatus::Unknown`, leaving it intact on `cancel`, `blur`, `switch`, `message`, and
     `failed`, and clearing it on its own Dismiss, `send_user`, next dictation press, `interrupt_target`, or non-`blur`
     `interrupt` — and on directly integrated agents (`direct_agent/view.rs`, dynamic politely announced
     `ViewRefusal::VoiceHeld` with Down advice for set-aside drafts and clearing on send, command, edit, chip removal,
     history step, Ctrl+C, and agent end). Update `R-EF4P7` (withheld-send Dismiss note), `R-D30DP`, and `R-27FD6`
     (including `enforced_by`) in `CONTRACT/voice-dictation.md`, extend/add regression tests on both surfaces, add
     changelog fragment, remove `efforts/user-experience-tweaks/withheld-dictation-send-unexplained.md` + its `INDEX.md`
     entry, and remove this plan's `TODO.md` entry.

Choose and report validation per `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, and
`.agents/validation.md` (running slow builds/tests on boats or the SSH test worker when configured per
`plans/.agents/outside-files.md`, "The maintainer's settings"):

- Narrow recorded nextest runs via `python3 scripts/record-test-run.py` covering `voice::tests::`,
  `session_pane::tests::voice_`, `terminal::attachments::tests::`, `direct_agent::tests::voice`,
  `direct_agent::tests::wrapped_ask`, and `direct_agent::tests::questions::` (plus any new test names).
- `cargo clippy -p farhelm-gui --all-targets -- -D warnings` and `cargo fmt --check`.
- `python -B scripts/check-test-sleeps.py` (with the isolated interpreter per `docs/test-sleep-check.md`).
- `python3 -B scripts/spec-for check`, `python3 -B scripts/todo-picker.py check`,
  `python3 releasing/check-changelog.py format`, and `dprint check` on touched Markdown files.
- If PR 1 changes the rendered `voice_input` golden scene, update `crates/gui/farhelm-gui/tests/goldens.txt` via
  `scripts/check-gui-goldens.py --update` and `scripts/gui-goldens.py publish` per `plans/AGENTS.md`, "Trivial fixes go
  in the work, not the report".
- Step 11 whole-stack spec-compliance review and step 11 holistic user-facing text review (`gemini-4-neon`, `high`,
  `.agents/user-facing-text-review.md`).

## Scope reassessment

Before implementing any substantial departure from the outline above, run a fresh-context review at the executing
session's own model and effort with this exact charter:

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
necessary, and which simpler alternative was ruled out). A new overlay layer, custom timer loop, menu-tracking observer,
duplicate refusal row, or unplanned generalization signals such a departure (examples, not a blacklist). A close
reuse-versus-duplication call that planning did not foresee is a routine fork when every option stays within agreed
scope: decide it after reassessment and log it as `DECISION`. Repeated corrective reviews of the same component also
require reassessing its necessity before another repair round. Reuse an existing review checkpoint rather than
scheduling periodic swarms or reviewing every helper. Give any same-model sub-agent bounded units within the outline;
unapproved new mechanisms are outside its task, and if discovered mid-unit it leaves that part unimplemented and reports
the dependency honestly.

## The checkout

This goal runs inside a checkout of `scode/farhelm` (never named by path). The checkout is the nearest Git worktree or
jj workspace containing the session's working directory (a `.git` file counts as well as a `.git` directory; never fall
back to an enclosing checkout). Before starting the resume protocol, confirm that at least one remote of that nearest
checkout points to `scode/farhelm` (comparing host, owner, and repository name; SSH and HTTPS URLs with or without
`.git` match). If it does not, stop immediately, write nothing (not even a log), and report that the session must start
from a checkout of `scode/farhelm`. Every repository path in this goal file is relative to the root of the checkout the
executing session runs in.

## Resume protocol

Right after the checkout check, resolve the plan's working log directory with
`cargo xtask records path plan/dictation-pill-feedback` (`plans/.agents/outside-files.md`, "Files outside the
repository") and invoke the `agent-resumeable` skill on `log.md` in that directory (never create a log file beside the
checkout). If `log.md` already exists or open `plan/dictation-pill-feedback/*` PRs exist, read the whole log, the open
PRs, and any `## Decisions`, write the "where this stands" entry, and run the required sub-agent resume check per
`plans/.agents/executing.md`, "Executing one plan", step 7 before resuming where the previous holder left off. If
`log.md` does not exist and no open PRs exist, treat this as a fresh start and open the claim with an entry naming your
slot and claim id.

## Execution mode

This goal runs in explicit **no-workhorse** mode. Do not send any unit of your own decomposition to a weaker model or a
lower effort than your own, and do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any
point. If `scode-galaxy-brain` is already active when the run starts, this explicit `no-workhorse` choice is the
maintainer's express instruction to stop it.

Sub-agents at your own model and effort are allowed and worth considering when they will finish the work sooner without
costing quality, at your judgment (using separate worktrees or jj workspaces if concurrent writers could otherwise
conflict, merging results back while you own the `jjstack` stack and every PR). The scope reassessment review runs at
your own model and effort, and the per-PR review gate keeps its demanded model and effort (`opus` at `high` effort).
Whenever a needed model is not available as a native sub-agent type, launch it through `scode-harness-shellout`.

The required planning-system sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt from
any delegation restriction and are never routed through galaxy-brain: the resume check (step 7), cold reads of Blocked
questions and delivery reports (steps 10 and 11), the whole-stack spec-compliance review (step 11,
`.agents/spec-compliance-review.md`, on your own model), and the holistic user-facing text review (step 11,
`.agents/user-facing-text-review.md`, hard-coded to `gemini-4-neon` at `high` effort via Antigravity).

## PR discipline

- Build a linear stack of draft PRs using the `jjstack` skill, starting from the step-6 base (`main@origin`, or this
  plan's own open PRs on resume — never another plan's PRs; do not rebase onto `main@origin` mid-run or before delivery
  per `plans/.agents/executing.md`, "Executing one plan", steps 6, 8, and 11).
- Use bookmarks `plan/dictation-pill-feedback/01-keep-mic-menu-and-errors`,
  `plan/dictation-pill-feedback/02-level-bar-reduced-motion`, and
  `plan/dictation-pill-feedback/03-explain-withheld-dictation-send` (`plan/<slug>/<nn>-<short-name>`).
- PRs stay drafts: never mark a PR ready and never merge.
- Restructure a PR in place rather than stacking a corrective commit on top (including across resumed runs).
- Never edit `plans/` in code PRs.
- Follow `AGENTS.md`, "Conventional Commits" and `AGENTS.md`, "Changelog fragments".
- Never edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`,
  "Regular changes do not edit docs pages"). Leave a brief factual pointer note in `website/docs-notes.d/` only if a
  subtle gotcha would otherwise be missed from the diff and `CONTRACT/`.

## Review gate

Before finishing any PR in the stack, delegate a review of its changes to a single fresh-context agent on **`opus`** at
**`high`** reasoning effort (no skill), launched natively if available or through `scode-harness-shellout` (never copy a
launch command into the plan or invent custom shell-out flags; follow `scode-harness-shellout`). Supply the full charter
below, the root of the executing checkout (filled in at run time), the commit range or bookmark to review,
`.agents/test-authoring.md` verbatim (since tests change), and a private findings file path inside your scratch
directory:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved. Report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix. Edit nothing and touch no VCS state.

Address all valid findings in the PR before moving on. Do **not** run a per-PR spec-compliance review at step 8
(`plans/.agents/executing.md`, "Executing one plan", step 8); run the single whole-stack spec-compliance review and the
holistic user-facing text review (`gemini-4-neon` at `high` effort via Antigravity) at step 11.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog to monitor
memory and disk for the rest of the run:

- **Paths and thresholds:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath` at
  run time. Put the status file at `farhelm-plan-dictation-pill-feedback-watchdog.json` in the parent directory of the
  executing checkout (derived per `scode-build-goal`, "Placing the files"; never inside the `plan/<slug>` record
  directory, per `plans/.agents/outside-files.md`). Pass `--path` for: the executing checkout root (added at run time),
  the user's home directory, the system temporary directory, the directory holding the status file, the executing
  session's own scratch directory (added at run time), and any worktree or build directory created later on another
  filesystem (restart the sampler with it added). Use the 60-second interval and default alert levels (filesystem under
  5 GiB free — or under a quarter of its size for one smaller than 20 GiB — or under 10% free while under 20 GiB; memory
  including any cgroup limit under 10% available while under 4 GiB).
- **Verification:** Before starting the real monitors in each session, prove the delivery mechanism on throwaway status
  files in your scratch directory with `--interval 5` (`--synthetic-alert` delivers `ALERT`; killing the sampler via its
  status-file `pid` reports an exit; `--stall-after 2` with an observer armed first delivers `STALE` within two
  intervals), then stop the throwaway runs.
- **Harness wiring:**
  - **Claude Code:** Run `watchdog observe --status <file>` under one `Monitor` tool and
    `watchdog sample --status <file> --path <dir>...` under a second `Monitor` (both at the 30-minute maximum timeout),
    observer first, keeping both in step whenever either is restarted or re-armed, then run
    `watchdog check --status <file>`.
  - **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first and then `watchdog sample ...` as two
    separate runs via `skillette-codex-wake-on-exit`, then run `watchdog check --status <file>`. On an observer exit 10,
    acknowledge it and arm a fresh observer; on `STALE`, also stop the hung sampler via `wake-on-exit stop`, inspect its
    `stdout.log`, and re-arm both.
  - **Fallback:** If the harness has neither mechanism or verification fails, log that fact, run the sampler as a plain
    background process, and run `watchdog check --status <file>` before every new workload launch and at natural
    boundaries (never poll on a timer or lengthen the interval). Missing `deno` is a dead monitor: pause launches until
    it is installed.
- **Acting and lifecycle:** An `ALERT`/`WORSE` or failing `check` pauses new launches until owned worktrees/caches or
  offending delegates are cleaned up and `check` passes (or logs a blocker if nothing owned can free enough). A
  `STALE`/`ERROR` or monitor exit pauses launches until monitoring is restored and `check` passes (stopping any hung
  sampler before restarting). Record monitor handles, paths, and mechanism in `log.md`; on resume, stop any still-fresh
  earlier sampler before starting yours and run `check` before the first launch. Stop owned monitors when the run ends.

## Decision logging

Log major design decisions in the plan's working log (`log.md` in `plan/dictation-pill-feedback`) as they happen, tagged
with `DECISION`, naming the alternatives considered and why the chosen path won.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation — not a direct question, not a harness
question tool prompt, not an optional offer, and not a menu of next steps (`plans/AGENTS.md`, "Unattended means no
questions"). Resolve routine implementation forks within agreed scope, log consequential choices as `DECISION`, and drop
unnecessary planner-invented machinery whenever agreed behavior and repository constraints still hold.

Every fork that only the maintainer can decide — a material scope expansion, weakened guarantee, omitted required
behavior without an agreed fallback, or an unlisted spec rule change requiring the maintainer under
`.agents/spec-compliance-review.md`, "Rules that need the maintainer" — is a block per `plans/.agents/executing.md`,
"Executing one plan", step 10 (push consistent work, write and cold-read the Blocked question, push records, run
`queue block`, and close). Things the maintainer should know and possible follow-ups go into the delivery report, not
conversation.

## Dependencies

None. (Note for landing/rebasing: queued plans `voice-upload-in-prompt-history.md` and
`ime-cancel-upload-returned-clear.md` also touch `DirectAgentView::uploaded` / `voice_prompt` and nearby sentences in
`CONTRACT/voice-dictation.md` `R-27FD6`; whichever lands later preserves both edits. If this plan lands before
`voice-upload-in-prompt-history.md`, a recording whose owning draft has already moved into prompt history
(`uploaded.history.is_some()`) temporarily still attaches there without a `VoiceHeld` note until
`voice-upload-in-prompt-history.md` lands and routes it to `recordings::not_sent`; `R-27FD6` is scoped to the active
draft so it remains true in either landing order.)

## Done criterion

The goal is achieved when all three draft PRs in the stack exist on GitHub, satisfy every acceptance criterion and any
latest `## Decisions` entry, remove all three kept findings from `efforts/user-experience-tweaks/` and its `INDEX.md`,
remove this plan's `TODO.md` entry in the last code PR, pass all required validation checks, and have passed their
`opus` (`high`) review gate. Running step 11's whole-stack spec-compliance review, running step 11's holistic
user-facing text review, and delivering the report are the executor's closing steps (`plans/.agents/executing.md`,
"Executing one plan", steps 11–12), not part of the goal itself.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Planning routing commands

- `python3 -B scripts/spec-for crates/gui/farhelm-gui/src/voice/controller.rs crates/gui/farhelm-gui/src/voice/overlay.rs crates/gui/farhelm-gui/src/voice/CONTRACT.md crates/gui/farhelm-gui/src/terminal/attached.rs crates/gui/farhelm-gui/src/direct_agent/view.rs crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs crates/gui/farhelm-gui/src/goldens/session_pane.rs crates/gui/farhelm-gui/src/session_pane/tests.rs crates/gui/farhelm-gui/src/terminal/attachments/tests.rs crates/gui/farhelm-gui/src/direct_agent/tests.rs crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs CONTRACT/voice-dictation.md CONTRACT/keyboard-focus.md spec-lore/HISTORY.md efforts/user-experience-tweaks/INDEX.md efforts/user-experience-tweaks/microphone-menu-closes-while-choosing.md efforts/user-experience-tweaks/level-bar-empty-under-reduce-motion.md efforts/user-experience-tweaks/withheld-dictation-send-unexplained.md TODO.md`
- `python3 -B scripts/spec-for --part voice-dictation`
- `python3 -B scripts/spec-for --part direct-agents`
- `python3 -B scripts/spec-for --part attachments`

### Must honor

- `R-6VHWT`, `R-QSGV2` (`CONTRACT/voice-dictation.md`, `voice/CONTRACT.md`): Preserve hold/tap gesture semantics and
  immediate clearing of lone-modifier refusals or pre-audio microphone errors when another key or terminal grid press
  joins.
- `R-2P4J5` (`CONTRACT/voice-dictation.md`): Only Cancel, plain Escape while recording, Discard, or a held modifier's
  cancel gesture discards speech; a persistent message holds neither the microphone nor the sandbox activity hold.
- `R-3J7J9` (`CONTRACT/voice-dictation.md`): A kept recording always has either its session bar or its window notice
  (including while a persistent error or withheld-send note has the bar's place), and its buttons ignore later clicks of
  a double-click.
- `R-MC1DX` (`CONTRACT/voice-dictation.md`): A microphone that fails to close after Send sends nothing, and anything
  heard is kept.
- `R-D30DP`, `R-27FD6`, `R-P8XKC` (`CONTRACT/voice-dictation.md`, `direct_agent/CONTRACT.md`): Preserve every condition
  that withholds Enter or auto-send; keep dictated prompts literal (never dispatching `/clear` as a built-in).
- `R-22S1P`, `R-WJQ5D`, `R-37E83`, `R-06NS4` (`voice/CONTRACT.md`, `voice/INTERNALS.md`): Preserve first-buffer
  readiness, atomic RMS publishing without per-buffer redraws, 10-minute opening and 10-second closing deadlines,
  on-demand device enumeration, and private on-disk recording persistence.
- `R-YHQG8`, `R-XNP4W`, `R-2HHWP`, `R-43P5B`, `R-S3PJN`, `R-4WW0S` (`components/CONTRACT.md`,
  `CONTRACT/session-status-row.md`): Animate at most 10 times a second only in active windows, keep animation stopped
  under reduced motion and in inactive windows, drive elapsed seconds from the shared one-second clock, and add no
  private timers.
- `R-MRDFC`, `R-SH3DN`, `R-X7RG1`, `R-7W585` (`layers/CONTRACT.md`): Keep the microphone menu anchored to its pill
  button, closing via normal menu dismissal or anchor removal, without altering Escape precedence.
- `R-GP73S`, `R-MX3GK`, `R-ZAXXN`, `R-9VCZC`, `R-KJ5VF` (`CONTRACT/global.md`, `CONTRACT/settings-and-preferences.md`):
  All three microphone pickers share one save and switch path with no automatic retry; a choice clears an error only
  once saved, and a refused save leaves the error visible beside the window notice.
- `R-YC4WY` (`CONTRACT/direct-agents.md`): Only an open recording counts as the editor being in use; a persistent
  microphone error or note never stops a blocking question form from opening.
- `R-ATSYP`, `R-F8PMQ` (`CONTRACT/direct-agents.md`, `direct_agent/INTERNALS.md`): A history walk's set-aside draft is
  separate from the recalled entry shown in the editor, which is what Enter sends.
- `R-F20D9`, `R-51AQN`, `R-K1HWE`, `R-N40W8`, `R-A70GF`, `R-1S9PD` (`direct_agent/CONTRACT.md`,
  `direct_agent/INTERNALS.md`, `CONTRACT/direct-agents.md`): Keep full `ASK_CONTROLS` room for the draft, slash menu,
  and permission/question answers beside any persistent bar above the composer, keep prompt notes and attachment
  refusals readable, and leave unrelated refusals intact across edits.
- `R-6V6DF`, `R-DK175`, `R-40VYY`, `R-EDBS2` (`CONTRACT/keyboard-focus.md`, `direct_agent/INTERNALS.md`,
  `CONTRACT/attachments.md`): Later clicks in the same click sequence on Dismiss reach nothing the pill uncovered, focus
  returns safely to the editor or terminal, and attachment messages keep their own lifetime and unannounced refusal
  behavior.
- `R-E29QB`, `R-KAMR0`, `R-3N5WK`, `R-NDD3T`, `R-76E2N`, `R-FV73M`, `R-S4ME6`, `R-H7VBZ`, `R-7SXR6`
  (`CONTRACT/terminal-core.md`, `CONTRACT/session-status-row.md`, supervisor modules): Keep no composer over a terminal,
  ignore buttonless pointer motion as input, preserve status meanings, keep terminal paste bytes grouped, and send
  withheld prompts only through the ordinary send path.
- `R-0GZCQ`, `R-R6TZG`, `R-NJES0`, `R-7KPFS`, `R-N9C6S` (`CONTRACT/global.md`, `CONTRACT/keyboard-focus.md`,
  `components/CONTRACT.md`): Surface clear, actionable, accessible error and status text, labelled controls with hover
  help, and host-escaped device names.
- `R-STXSN`, `R-SMCM7`, `R-F64VS`, `R-48XTJ`, `R-7NVTN` (`INTERNALS.md`): Keep product parts and module specs aligned,
  honor maintainer-confirmed decisions, add no per-harness or per-provider branches, and add no startup sweeps or
  inter-process locks.

### Must change

All six entries are routine product-part updates (`CONTRACT/voice-dictation.md` and `CONTRACT/keyboard-focus.md`, plus a
dated `spec-lore/HISTORY.md` line for `R-6V6DF`) that follow directly from the settled TODO entry, the three kept
findings, and existing rules; none needs maintainer confirmation. Each PR updates `enforced_by` on the rules it edits
with its new regression test names.

1. **`R-6VHWT`** (`CONTRACT/voice-dictation.md`, PR 1)
   - **Current detail (fifth paragraph, final sentence):**
     `A modifier pressed and released alone leaves the message up for its usual time.`
   - **Planned detail (fifth paragraph, final sentence):**
     `A modifier pressed and released alone leaves the message up as R-EF4P7 says.`

2. **`R-PPJJJ`** (`CONTRACT/voice-dictation.md`, PR 1)
   - **Current summary (third sentence):** `Report a missing input without falling back.`
   - **Planned summary (third sentence):**
     `Report a missing input without falling back, and offer the other microphones there for as long as the message stays (R-EF4P7).`
   - **Current detail (second paragraph, opening sentence):**
     `If the pinned device is missing or disconnects, report it in the recording pill and offer System Default and the other connected microphones right there.`
   - **Planned detail (second paragraph, opening sentences):**
     `If the pinned device is missing or disconnects, report it in the recording pill and offer System Default and the other connected microphones right there. A microphone list opened there never closes because its message timed out. R-EF4P7 says how long the message stays.`

3. **`R-EF4P7`** (`CONTRACT/voice-dictation.md`, PR 1 for errors & Dismiss, PR 2 for level bar, PR 3 for withheld-send
   reference)
   - **Current summary (second sentence):** `Show the live level and elapsed time without resizing the terminal.`
   - **Planned summary (after PR 1 + PR 2):**
     `Show the elapsed time without resizing the terminal, and the live level only while the window is active and motion isn't reduced, without moving the controls. Keep an error from a microphone that couldn't be opened or closed when nothing was recorded until the user dismisses it, chooses a microphone, dictates again or leaves (detail). Refusals from before the microphone opens, and "no audio recorded", go by themselves.`
     _(PR 1 adds the error-persistence sentences; PR 2 updates the level-bar sentence.)_
   - **Current detail (fourth paragraph, fourth sentence):**
     `Show the input, elapsed seconds and RMS level, plus Send and Cancel in hands-free mode.`
   - **Planned detail (fourth paragraph, PR 2):**
     `Show the input and elapsed seconds, plus Send and Cancel in hands-free mode. Show the RMS level only while the window is active and motion isn't reduced. Leave out the track and fill otherwise without moving the controls, since an empty bar looks like a dead microphone.`
   - **Planned detail (new paragraph after the second paragraph ending `Wrap the hint when needed.`):**
     - **PR 1:**
       `If the microphone can't be opened or closed before any audio arrives, keep the error with a Dismiss button until the user dismisses it, chooses a microphone, dictates again, leaves the tab or session, loses the connection or the agent ends. This includes the message that dictation requires macOS. The ten-minute opening limit leaves a window notice instead (R-2P4J5). Later clicks in the same sequence on Dismiss reach nothing it uncovered (R-6V6DF). Another key joining a lone modifier still clears it at once (R-6VHWT). Refusals from before the microphone opens, and "no audio recorded", go by themselves.`
     - **PR 3 (appended to that paragraph):**
       `R-D30DP covers the note about an unsent prompt, which shares the Dismiss button.`

4. **`R-6V6DF`** (`CONTRACT/keyboard-focus.md` and `spec-lore/HISTORY.md`, PR 1)
   - **Current summary (end of first sentence):**
     `the upload messages it dismissed in a terminal or chat (R-EDBS2) or a prompt setting menu.`
   - **Planned summary (end of first sentence):**
     `the upload messages it dismissed in a terminal or chat (R-EDBS2), a dictation message it dismissed (R-EF4P7) or a prompt setting menu.`
   - **Detail:** Unchanged; add PR 1's Dismiss double-click test to `enforced_by`, and append a dated
     `(R-6V6DF, R-EF4P7)` line in `spec-lore/HISTORY.md` matching the 2026-12-28 `(R-6V6DF, R-EDBS2)` entry.

5. **`R-D30DP`** (`CONTRACT/voice-dictation.md`, PR 3)
   - **Current summary (fifth sentence, unchanged):**
     `Skip Enter for unknown status, or if from Send through upload any terminal input but buttonless pointer motion arrives, a focus-taking layer is ever open, or marked text is present at either end or when the audio is handed over for upload.`
   - **Planned summary (new sentence added immediately after):**
     `When Enter is skipped, say where the upload appeared that the prompt was pasted but not sent, until dismissed or cleared by terminal input, another dictation press or leaving.`
   - **Current detail (third paragraph ends with `Only the next Send counts.`):** _(Existing third paragraph stays
     unchanged.)_
   - **Planned detail (new paragraph immediately after the third paragraph):**
     `Whenever the prompt is pasted without Enter, show a dismissible note where the upload appeared (R-EF4P7). Tell the user to press Enter to send it; for unknown status, tell them to check the terminal first, since Enter could answer a question. Announce it like any other note there. It takes the bar's place like any message about recording, while a kept recording has its window notice (R-3J7J9). If another recording or a message about the microphone has that place, it appears once that goes. Cancelling the other recording doesn't clear it. The next terminal input (buttonless pointer motion excepted, including while the note is hidden), the next dictation press, a lost connection, the agent ending or leaving the terminal clears it. Choosing a microphone doesn't.`

6. **`R-27FD6`** (`CONTRACT/voice-dictation.md`, PR 3)
   - **Current summary (sixth sentence, unchanged):**
     ``Auto-send only into an otherwise empty draft on the same visible live surface with no history walk, other upload, permission request, blocking form (open or put away) or focus-taking layer, and no `/clear` since Send.``
   - **Planned summary (new sentence added immediately after):**
     `If the prompt stays in the active draft instead, say above the editor that it wasn't sent and what to do next, and announce it (during composition the note about the omission stands instead).`
   - **Current detail (seventh sentence):** `Otherwise, while that surface is still shown, keep the prompt as a draft.`
   - **Planned detail (replacing that sentence):**
     `Otherwise, while that surface is still shown, keep the prompt as a draft. If it joined the active draft, shown or set aside, say above the editor that it wasn't sent, and announce that politely when it appears and when its wording changes. Name a blocking question (which the user has to answer first) or a permission request while it waits, updating once it clears. If a history walk had set the draft aside, say how to return to it instead of offering Enter, since Enter would send the entry shown. Clear the note on the next prompt send, slash command, draft edit, chip removal, Ctrl+C or step through history, or when the agent ends. During composition the note about the missing preamble stands instead.`

### Concern checklist

- **Root `INTERNALS.md` concern triggers:**
  - `R-3BX7G` (supervisor wire): No — purely client-side GUI pill, overlay, and editor notice changes.
  - `R-6D400` (terminal and agent host wire): No.
  - `R-RDJKN` (release site and web): No.
  - `R-ZM4W8` (persisted state): No — messages live in memory; no change to `voice-recordings` on-disk descriptions
    (`files.rs`), helm/supervisor databases, or preference schemas.
  - `R-QMPWJ` (running sessions): No.
  - `R-C5698` (installer and updater layout): No.
- **Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):**
  - Older/newer component compatibility (wire, protocol, persisted rows/files, defaults): No.
  - Restart survival or running sessions after update: No.
  - Installer/updater layout, Mac bundle, or release site: No.
  - CLI surface agents are taught or what an agent sees in its terminal: No — terminal paste bytes and Enter suppression
    conditions (`R-D30DP`) are unchanged; only GUI overlay/notice feedback changes.
  - Outbound connection, credential flow, trust decision, or destructive action: **Yes (guard preservation and safe
    guidance)** — opened `CONTRACT/voice-dictation.md` (`R-D30DP`, `R-27FD6`), `CONTRACT/direct-agents.md` (`R-N40W8`),
    and `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`R-P8XKC`). All consent and auto-send withholding guards
    stay intact; for unknown terminal status the note tells the user to check the terminal before pressing Enter so they
    do not accidentally answer an undetected permission prompt (`R-D30DP`).
  - Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": No (`R-48XTJ`).
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):** Complies. Microphone preference
  saves from `Picker` already share `OpKey::preferences()` and close the menu while reporting failure in a notice
  (`voice/CONTRACT.md`, `R-GP73S`), and voice uploads are already specified as asynchronous background transfers
  (`R-FSQB0`, `R-MC1DX`, `R-D30DP`, `R-27FD6`). Dismissing a pill message is a synchronous local UI state update with no
  round trip or overlap.

### Execution-time review rule

Run the execution-time spec-compliance review once for the whole stack at step 11 (`plans/.agents/executing.md`,
"Executing one plan", step 11), governed by `.agents/spec-compliance-review.md`, "Repeating a review". Any rule change
not listed under `### Must change` above that needs the maintainer under `.agents/spec-compliance-review.md`, "Rules
that need the maintainer", is a block (step 10). Verified local text and spec corrections do not restart ordinary code
review, scope reassessment or unaffected runtime checks.

## Release note

No release note needed.
