# A file dropped into an ended session's terminal uploads, then its path vanishes with no message

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When the program in a terminal has exited and the user drops or pastes a file there, Farhelm uploads it and then types
its path to a program that is gone. Nothing appears: no path, no error, no note of where the file landed. The same
happens to a file whose upload finishes just after the program exits.

## Details

Bucket: `other`. The user's file is untouched and the copy stays in the session's attachments, but nothing says where it
landed.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-terminal-attached-1/f2`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: `trailing-terminal-voice-fails-open-on-ended-status.md` covers only voice uploads, and
only the race where the session list reports the exit before the terminal's stream does. This is every upload, after the
terminal itself knows of the exit. The remedies touch the same functions, so the two can be fixed together.

Location: `crates/gui/farhelm-gui/src/terminal/attached.rs:1892`

offer (attached.rs:1697-1706) admits an upload when is_live() && !inert, and attachment_uploaded (attached.rs:1892-1905)
types the path on the same condition. is_live (attached.rs:795-797) is only about the stream: an ended session's
terminal stays attached and viewable (R-7BF1B), and the exit is in state.exit. The code knows this elsewhere:
voice_destination_status (1715-1730) checks state.exit and says 'a retained exit screen can still have a live stream',
and alt_click (attached.rs:4453) checks it too. The supervisor stages an upload for any listed session whose launch is
active, with no check that a program is running (crates/farhelm-supervisor/src/service/uploads.rs, stage_claimed), so
the upload succeeds. The typed path is then input for an exited program, which the supervisor discards without failing
the attachment (module docs of crates/farhelm-supervisor/src/service/grid_stream.rs, 'Input the program's pty discarded
(a program that exited) is not a failure'). The fallback written for exactly this, not_typed ('uploaded to PATH - the
terminal wasn't ready for input, so the path wasn't inserted', attachments.rs:1040-1049), is never reached.

Violates R-EDBS2 ('an attachment must never disappear silently', CONTRACT/attachments.md).

Verify: a test that applies a state with exit set to a live attachment, then finishes an upload: it would see a paste
group sent and no line in the strip. No attachments test sets an exit on the terminal state (search of
terminal/attachments/tests.rs).

Fix: treat state.exit.is_some() as not able to take input in attachment_uploaded (show the landed path) and refuse in
offer with its own wording, since the not-connected text would be wrong.

Confidence: confirmed from source for the discarded path; not executed. That the attachment stays live after exit rests
on the code comment at attached.rs:1713-1714 and R-7BF1B.

Related queue item: `trailing-terminal-voice-fails-open-on-ended-status.md` has a voice upload that fails open on the
session row's status during an exit race. A shared fix would check both the row's status and `state.exit`.
