# A launch into a new container or sandbox can succeed with nothing opening and no Started message

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

After a new container or sandbox is made and its session starts, the app asks once for that session. If that one request
fails, the progress pill disappears, the session is not opened and nothing says the launch worked. The user has to
notice the new row in the list, which a filter can hide.

## Details

Bucket: `other`. The session exists and is listed. Only the feedback and the automatic opening are lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-launcher-launch-2/f2`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: The launch.rs module docs describe the silent ending; no rule accepts it.

Location: `crates/gui/farhelm-gui/src/launcher/launch.rs:1161`

read_session (launch.rs, above 1085) turns a failed read or an empty list into None and calls completed, which settles
as Outcome::Done(None). opened then logs a warning and returns before both selection and StartedReport (its first
let-else). R-KYPFG (CONTRACT/launcher-flow.md) says the pill says Started “name” 'whenever nothing navigates, including
when a filter or Hosts hides the new row'. The module docs of launch.rs describe the silent ending as intended, but they
are not a rule, and no rule accepting it was found.

Route: Launch with New container or New sandbox, the run completes, and GET /api/sessions?host=\<new host> is answered
with an error. The existing test helper complete() (environment_launch_tests.rs:279) always answers that read with a
session, and no other test in that file or sandbox_view_tests.rs names that read.

Verify: read read_session, completed and opened.

Fix: show a Started report naming the host when the session is unknown, or retry the read. An ordinary create whose
reply does not parse ends the same way, but I have no route to that.

Confidence: confirmed from source; not observed running.

Possible cover: none known.
