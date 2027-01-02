# History: crates/farhelm-supervisor/src/service/status

Read before changing or removing a cited rule; nothing here is a current rule.

## The previous agent's conversation

- 2027-01-01 (R-09ZDC, R-DDMCR, R-2Q321) A replaced agent's last conversation belongs in a notification. Showing it as
  the new agent's unsaved conversation would suggest resuming it. Even an unrelated reload could show the notification
  before undo or hide a warning undo restored, so a reload has to respect the published launch.

## Manual compaction

- 2026-12-31 (R-R1Z4Y) A manual summary is work even when the agent never opens a turn. Date the command result
  independently of the optional usage reading so a late estimate cannot make a seen session look new.

## OMP reporter notices

- 2026-12-27 (R-KK4K6, R-KX083, R-EZETZ) Restoring an older database can lose the record of a newer launch's reporter.
  That leaves the same gap as an upgrade from a build that never wrote the record. Both prevent tracking conversation
  changes, but only a recorded older asset justifies telling the user that the reporter is old.

## Last activity

- 2026-12-26 (R-R1Z4Y, R-RRR6Z, R-2Y4WV, R-3YG7J, R-N51NF, R-88N50) A dispatched prompt dates its turn, and a run found
  dead on return keeps the last known activity time. The minute limit applies only to periodic writes during ongoing
  work. Otherwise dating the prompt would hide quick answers and questions. This follows the away-death and turn-start
  TODOs (pf-109, pf-111) and `quick-answer-never-marked-unread.md` in the `session-activity-and-status-follow-ups` plan.
  The accepted gap for questions inside the minute is gone.

retired: R-G369D

- 2026-12-26 (R-R1Z4Y, R-54KKX) Terminal redraws and conversation replay could date old sessions to the time of a
  Restart. A run now distinguishes startup from work so the app can silence that first transition to idle while the
  session still reads Running during startup. This follows the restart TODO (pf-108) and
  `restart-startup-marks-session-unread.md` in the `session-activity-and-status-follow-ups` plan.
- 2026-12-26 (R-R1Z4Y) The supervisor records a resize on request so keyboard or paste input can end the redraw window
  even before a sample sees the new size. Otherwise that sample could hide the command's entire output. This is the
  post-resize activity TODO (pf-107) in the `session-activity-and-status-follow-ups` plan, following
  `viewer-resize-counts-as-agent-activity.md`.
- 2026-12-24 (R-R1Z4Y): only what a directly integrated agent does dates its activity. Until then every line of its
  protocol did, so the reply to a changed model made an idle session read as just active, and all output read after a
  supervisor restart got the time of the restart. The maintainer decided that work which finished while the supervisor
  was away turns the session unseen, its age counting from when Farhelm read it, and that a question keeps the saved
  time. Adding times to the agent host's records, which would have made both right, was left out as twice the work.
  Source: triage outcome `direct-agent-activity-dated-by-any-line.md`, planning question `finished-while-away` of
  `status-follows-the-agent`.
- 2026-12-24 (R-R1Z4Y, R-XBHY2, R-GPJJR, R-523YG, R-9PXZ6): text that differs in the first two samples after a
  terminal's size changed is no longer output. Until then change counting took a resize's redraw for work, so opening or
  resizing an idle session made it read running, moved it up the list and could turn it unread. A frame that the agent's
  own reader does not recognize then keeps the previous reading: falling back to change counting would call an idle
  agent running again. Source: triage outcome `viewer-resize-counts-as-agent-activity.md`, plan
  `status-follows-the-agent`.
- undated (R-XK4BD, R-3YG7J): before activity advances were held for the once-per-quantum flush, the reloaded stamp
  could trail the last observed activity by up to about one quantum; holding added one more; source: I0436.12.

## Session notifications

- undated (R-8CRM9) The cold read introduced for `direct-agent-codex` can fail even for a thread whose first turn was
  accepted. Codex gives no persistence barrier there and a refused read doesn't establish deletion. This is why the
  warning asks the user to check the saved conversation and the supervisor keeps the capture.
- undated (R-JP0N2, R-9Q1JR): the old-terminal kind (`old_terminal`) was recorded by earlier releases while something in
  the session ran in an old terminal; source: I0558.11.
- 2026-12-17 (R-JP0N2, R-9Q1JR, R-2Q321): the startup resolution of every `old_terminal` warning and the
  `old_terminal_ended` notice went with the step that ended old terminals, once the upgrade floor reached v0.39.0, whose
  starts resolved those warnings. Rows of both kinds already recorded stay as history and still decode; source: the
  maintainer's planning answers for the `remove-remaining-tmux-remnants` plan.
- undated (R-X3CFR, R-JPCEW, R-JZAHN): supervisor schema 28 added `resolved_at` on the forward ladder, preserving old
  unresolved history; older supervisors refuse the upgraded database on downgrade, as accepted for this change; source:
  I0558.22.

retired: R-JP0N2

retired: R-9Q1JR

## Direct agents

- 2026-12-11 (R-BDDCN): a directly integrated agent's conversation clear was added; a run that fails because the new
  conversation cannot be guarded had opened its session, so its failure report ranks as usual rather than yielding to a
  Stop as the never-opened one does, and the runtime reads idle while a clear runs; source: plan acp-slash-commands,
  PR 2.
- 2026-12-22 (R-BDDCN): a host refused for good became the second direct-agent exception to the precedence, below Error
  and above every other outcome, durable ones included; source: the maintainer's triage of
  `trailing-exited-unusable-direct-agent-delete-deadlock` and planning answers of 2026-12-22 for the
  `exited-unusable-direct-agent-unknown` plan.
- 2026-12-24 (R-BDDCN): a recorded exit that an open runtime has yet to confirm became the third exception. Until then
  the record spoke whenever the host could not be read, so after a supervisor restart Uninstall passed over a process
  nobody had checked. Saving the refusal in the database was the alternative and was not taken. The maintainer approved
  the rule's new wording the same day; the exception for an exit from before a restart of the computer was added while
  the change was made (see R-N0Z5E's entry). Source: triage outcome
  `trailing-refused-host-exited-after-supervisor-restart.md`, plan `status-follows-the-agent`.

## IDs in session notifications

- 2026-12-26 (R-DDMCR, R-X3CFR, R-NEB0H, R-1E79V): the maintainer asked to copy a dropped Claude conversation's ID and
  the IDs of just the containers named in a Podman warning. Supervisor schema 46 keeps them separate from the prose, and
  the wire fields are optional so older warnings still display. Source: the TODO entry on copying the conversation ID
  and plan `delete-trash-and-bell-notices`.

## Launch ordering

- 2026-12-30 (R-FFRWB, R-CB51Q): Rename can reach the helm before or after a Restart. Only direct agents used to
  identify the launch. The landing monitor accepted the product council's recommendation to include terminal launches
  too. This requires a host update, but lets the helm use the newest known settings for both the shield and the next
  launch while keeping warnings from the same run. Source: the decision in plan `rename-keeps-session-warnings`.
