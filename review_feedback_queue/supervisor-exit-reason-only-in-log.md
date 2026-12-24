# When Farhelm's background process refuses to start, the app shows only an exit status

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the background process Farhelm needs stops with an error while Farhelm opens, the user sees only that it 'exited
during desktop startup' with a status number. The real reason was written to a log file that the message does not
mention.

## Details

Bucket: `other`. The missing part is the explanation; the refusal to open has its own cause. `high` is arguable because
the app then doesn't open on any launch and doesn't say why.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `desktop-1/f5`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: R-X436N says downgrades are not proven safe for local databases. That covers the failure
in the example route, not the missing reason.

Location: `crates/farhelm-desktop/src/lib.rs:1530`

`ensure_managed_supervisor_running` (`crates/farhelm-desktop/src/lib.rs:1466-1475`) and
`await_managed_supervisor_serving` (`lib.rs:1525-1531`) report just the child's status. `SpawnInputs::spawn` sends the
child's stderr to supervisor.log in the state directory, and no message in crates/farhelm-desktop/src names that file
(its name appears only in the constants at `lib.rs:1219-1222` and in tests). An established route: a Terminal install of
an older release over a newer one, which R-W63AJ allows. At the next start the app replaces its own newer supervisor
(another program file, `lib.rs:959-962`), and the older one refuses the newer database with a clear sentence
(`crates/farhelm-supervisor/src/store.rs:2831-2834`) that only the log receives. Every launch then shows the bare
status. R-0GZCQ requires a concrete, actionable error for every failed operation, and its listed exceptions do not
include this. `waiting_for_the_managed_supervisor_reports_its_exit` (`lib.rs:3373`) pins only the 'exited during desktop
startup' wording.

Fix: add the log's path to both messages, and preferably its last line, escaped and bounded.

Confidence: confirmed (source only).

Possible cover: R-X436N says downgrades are not proven safe for local databases; that covers the failure, not the
missing reason.
