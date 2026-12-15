# Triage outcomes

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
