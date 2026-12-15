# Triage outcomes

## trailing-launch-settings-description.md

- Outcome: `fix spec+code`.
- Assessment: Confirmed on main (`04a8d5a68`). `CONTRACT/session-status-row.md` `R-SEM24` (lines 28-29, 235-236) and
  `R-X68AF` (lines 53-54, 330-331) say the agent mark, permission hovers, and details-bar command field name the model,
  effort, and mode "Farhelm applied at launch" / "that Farhelm applied through the agent's protocol at launch". In the
  GUI, `crates/gui/farhelm-gui/src/permission.rs:49-61` (`ProtocolSettings::of`) reads only the requested launch
  `selection` from `SessionLaunch::Agent`, and `crates/gui/farhelm-gui/src/session_list/row_marks.rs:226` ("Set through
  the agent's protocol: model ...") and `crates/gui/farhelm-gui/src/session_pane/details.rs:507` ("Set through the
  agent's protocol, not this command: model ...") present those requested choices as set. However, in
  `crates/farhelm-supervisor/src/direct_agent/acp.rs:921-943`, if the agent does not offer the requested model or effort
  (or refuses it), Farhelm emits a warning ("the agent does not offer {what} ...; it keeps its own") and continues to
  `Ready` per `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` `R-ZE9PQ` (lines 591-592). (Note: Guarded
  permission mode DOES fail the run if not applied per `R-3CZP5`, so the inaccuracy is specifically for model and
  effort.) Not covered by queued plans, `BUGS.md`, or `review_feedback_queue/FILTER.md`. Note `TODO.md` "Plan decisions
  to revisit" has an unrelated entry about `/model` and `/effort` slash changes not updating these launch hovers; this
  finding is about launch-time fallback before any slash command.
- Decision: Accepted Q2 per-item recommendation (`fix spec+code`: Changing the spec and two hover phrases from
  "applied"/"Set" to "requested" is tiny, truthful, and avoids adding new protocol/storage state just to echo what the
  live status line already displays.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Reword `CONTRACT/session-status-row.md` (`R-SEM24` and `R-X68AF`) and the corresponding GUI hover
  text in `crates/gui/farhelm-gui/src/session_list/row_marks.rs` and
  `crates/gui/farhelm-gui/src/session_pane/details.rs` so they describe the stored launch choices as
  requested/configured at launch (e.g., "Requested through the agent's protocol" / "Launch settings sent through the
  agent's protocol") rather than promising they were applied, and update the associated unit tests. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: planned in `plans/queue/direct-agent-surface-and-composer.md`.

## trailing-clear-discard-covered.md

- Outcome: `fix code`.
- Assessment: Confirmed in source on main (04a8d5a6), including after commit bcc99b7af (#5301, `acp-attachment-limit`).
  In crates/gui/farhelm-gui/src/direct_agent/view.rs:3754-3797,4003-4020, the transcript scroller has no bottom
  clearance, and `strip` (`self.attachments.read(cx).strip(cx)`) is drawn as an
  `.absolute().right_0().bottom_0().max_w(relative(0.8))` opaque overlay
  (crates/gui/farhelm-gui/src/terminal/attachments.rs:283-328) directly over the bottom-right corner of the transcript
  container, with no dismiss control on upload failures. Local `/clear` discard counts (`self.discard`) are rendered in
  `prompt_area` below the transcript container (view.rs:3889-3891,3912-3918) and are therefore protected from `strip`
  (verified by `clear_counts_and_an_uncertain_send_stay_visible_beside_an_upload_failure` at
  direct_agent/tests.rs:5027-5067, which attaches an empty snapshot). However, host-side discard warnings ("Discarded N
  queued prompt(s) at the agent (M attachment(s))..." from acp.rs:582-594,1274-1282) are emitted as
  `DirectAgentOutput::Notice` inside the transcript itself. When a long transcript is NOT replaced (e.g., `/clear`
  discards prompts queued at the agent while a turn or another clear is in progress, or `session/new` fails) and an
  upload failure persists in `strip`, that host discard warning is the bottom row of the transcript, directly beneath
  the opaque bottom-right overlay—and scrolling up only moves that last row down out of the viewport, so the obscured
  right 80% (attachment counts and reason the conversation stayed open) cannot be scrolled into view until more output
  arrives or another upload clears the strip. Note: `attachments.rs:286-290` explains the overlay exists for PTY
  terminals so adding a line does not resize/reflow the terminal grid—a constraint that does not apply to a direct-agent
  transcript. Governing rules: R-QHC43 (CONTRACT/direct-agents.md:232-233) and R-F20D9
  (crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:242-243: "Report discard counts separately from warnings about
  uploads and uncertain sends"). Not covered_plan (queued-prompt-delivery.md PR 04 covers refusal vs unsent notes beside
  the editor, not the upload strip over the transcript), not covered_filter (reachable in ordinary long sessions, cannot
  be scrolled into view), and not clearly_settled (multiple reasonable UI fixes: adding bottom clearance to the
  direct-agent scroller when `strip` is shown vs placing the direct-agent upload strip outside the transcript overlay).
- Decision: Accepted Q2 per-item recommendation (`fix code`: The overlay only exists to avoid resizing a PTY terminal
  grid, which does not apply to the direct-agent transcript; giving the direct-agent surface non-overlapping upload
  status (or bottom scroll clearance) is a small, clean fix that prevents unreadable bottom lines during upload errors.)
  on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Ensure host-side `/clear` discard notices at the bottom of a long direct-agent transcript cannot
  be covered by the upload status strip in crates/gui/farhelm-gui/src/direct_agent/view.rs (either by rendering the
  direct-agent upload strip in flow outside the transcript scroller, or by reserving matching bottom clearance inside
  the transcript scroller while the strip is visible). Add a real-layout regression test in
  `crates/gui/farhelm-gui/src/direct_agent/tests.rs` with a long transcript, a trailing host discard warning, and a
  persistent upload failure verifying their bounds do not overlap. If execution reveals significant complexity the plan
  didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: planned in `plans/queue/direct-agent-surface-and-composer.md`.

## trailing-startup-completed-upload.md

- Outcome: `fix spec+code`.
- Assessment: Confirmed in crates/gui/farhelm-gui/src/direct_agent/view.rs:2152-2165,2175-2179,3075-3077,3130 and
  crates/gui/farhelm-gui/src/terminal/attachments.rs:770-797. DirectAgentView::offer() admits files while starting
  (self.closed() is None). If setup fails, the agent exits, or the protocol session is lost before the upload finishes,
  composer() returns None at line 3075 (hiding chip_list() at line 3130). When the upload then succeeds,
  Attachments::finished() clears self.running (hiding the progress strip) and emits Uploaded with no strip line, and
  DirectAgentView::uploaded() adds the chip and persists it via keep_draft() without checking self.closed() or calling
  Attachments::not_typed(). Neither a chip nor a completion notice is drawn while the closed surface remains open, even
  though the file landed on the host and remains attached to the session's kept draft for a future restart.
  CONTRACT/attachments.md R-FSQB0 states "the chip appears when it completes" and R-EDBS2 states "an attachment must
  never disappear silently"; GUI INTERNALS.md R-1S9PD explicitly covers refusing new offers on a closed surface (noting
  in view.rs:2171-2172 that chips are gone so nobody could see or remove them), but does not specify what happens to an
  already-admitted upload completing after closure. Not covered by plans/queue/prompt-history-drafts.md PR 04 (which
  only prevents a late upload during a history walk from overwriting the underlying draft text).
- Decision: Accepted Q2 per-item recommendation (`fix spec+code`: Attachments should not silently vanish when an upload
  finishes right after startup fails or the agent exits, and picking between a landed-path notice and showing removable
  chips on a closed surface belongs in the attachment rule alongside the code fix.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Specify in crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md (R-1S9PD) what happens when an
  already-admitted upload completes after the direct-agent surface closes (either showing a completion notice with the
  host path and whether it remains on the draft, or keeping removable chips visible beside the closed line), implement
  that behavior in crates/gui/farhelm-gui/src/direct_agent/view.rs, and add a regression test with a drop before setup
  failure and upload completion afterward. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: planned in `plans/queue/direct-agent-surface-and-composer.md`.
