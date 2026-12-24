# A Replace's YOLO answer launches the session's settings as they are by then, not the ones it described

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Replacing a session on a host that asks before launching without approvals shows a question that explains this launch.
If a slow Restart with saves new settings for the session while the question is open, the YOLO answers start those
settings, which the question never described. The guarded answer beside them notices the change and refuses with a note.

## Details

Bucket: `other`. Permission-skipping consent is applied to settings the question did not describe. The changed settings
are ones the same user submitted moments earlier through Restart with, so no harm beyond the user's own choices is
shown. It would be highest if a route let someone else's change through.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-list-actions-2/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-WCVME covers only the guarded answer. R-QK6P5 ('Replace copies the stored launch
exactly') describes the copy and does not accept a launch the question never described.
(crates/gui/farhelm-gui/src/session_list/CONTRACT.md R-WCVME)

Location: `crates/gui/farhelm-gui/src/session_list/replace_yolo.rs:212`

`replace_yolo::ask` freezes `asked_launch` (`crates/gui/farhelm-gui/src/session_list/replace_yolo.rs:209`). The Guarded
arm requires `row.host == host && row.info.launch == asked_launch` (223) and otherwise leaves a note. The Yolo arm is
`=> None` (212): it resends the original request with YOLO consent and the original Delete guard (`replace.rs`
`send_after_yolo_question`). ReplaceSessionBody has no launch precondition for a plain Replace, and the helm reads the
source's launch from a live listing when the request arrives and copies it (`crates/farhelm-helm/src/sessions.rs`,
`replace_session_inner`: `manager::drain_sessions`, then `retain_stored_launch_workspace_trust`(&source)), with
`confirm_yolo` applied to whatever it read.

Route, all by source, not observed: (1) Restart with and plain Replace share the session's operation key
(`crates/gui/farhelm-gui/src/launcher/launch.rs:462-472`). The helm answers 504 after 20 seconds and leaves the work
running on its own task (`sessions.rs:3553-3561`, 3979-4060), which settles the app's request and frees the key. (2) In
the supervisor, `restart_session_named` saves the new launch only in relaunch's `begin_relaunch_named`
(`crates/farhelm-supervisor/src/service/core.rs:13880-13910`), after everything slow: the checkout-operation lock and
the session's lifecycle claim, which have no time limit here, the capture pass, the agent version check,
`settle_outstanding_launches` (its own comment: 'may have waited seconds'), stopping the old agent (`sweep.rs`
`KILL_GRACE` 5 s plus confirmation waits) and reading the old terminal's history. (3) Until publication the listing
keeps the old row (`restarting_rows`), so a Replace pressed now is refused for YOLO on the OLD launch and the question
describes that. (4) The restart then publishes the new launch, the user presses a YOLO answer, and the helm copies the
new launch. No step takes the source's lifecycle claim before the create, so nothing orders the Replace behind the
restart. With a Delete guard of NoTabs or Unconditional the restarted source is then deleted; with NothingAlive or
AgentEnded the replacement is already running when the Delete is refused.

The supervisor guards the same race for an agent's Restart: `RestartSession.expected_launch` exists because 'a Restart
with from the GUI while the card waited would otherwise resume a launch the user never saw on it'
(`crates/farhelm-proto/src/lib.rs:4713-4723`). Replace has no counterpart.

R-CYFE7 and R-DT3YT say an answer acts on what the question showed. R-Y0FQK ('If the launch changed before a YOLO answer
could start it, nothing starts') speaks of the launcher; R-WCVME names only the guarded Replace. No test in
`lifecycle_tests.rs` covers a YOLO answer after a launch change.

Fix: apply the Guarded arm's host-and-launch check to all three answers before the permanent answer writes the host
setting, and give Replace an expected launch as Restart has, since the pushed row can lag.

Reviewer's suggested bucket: other. It needs a restart slower than 20 seconds followed by a Replace of the same session,
and the changed settings are ones the user submitted moments earlier.

Confidence: confirmed by source; not executed.

Possible cover: R-WCVME (guarded answer only), R-QK6P5 ('Replace copies the stored launch exactly').
