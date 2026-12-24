# Opening another session cancels a running file download, and the user is never told

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user clicks a file to download it, sees "Downloading…", and switches to another session or closes the tab while it
runs. The download is cancelled and its partial file removed. Nothing says so, then or on returning, so the user
believes the file is in Downloads when it is not.

## Details

Bucket: `high`. An ordinary gesture silently undoes something the user asked for, and they are left believing the file
is in Downloads. The original is untouched and can be downloaded again, so it is not data loss. The reviewer suggested
`other`, near `high`; the higher of the two is recorded.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-terminal-files-1/l7`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `R-X7G70` states that the download is abandoned with its terminal, but not that the user
is not told. `R-97RYH` says "An action the user started is never lost silently".

Location: `crates/gui/farhelm-gui/src/terminal/files/download.rs:140`

A save's task is held in FileLinks::downloads (files.rs:92, download.rs:140-152), owned by one terminal. Opening another
session replaces the pane's mounted terminals and drops the old set with its streams (session_pane.rs:544-568; only a
directly integrated agent with submitted work is parked).
switching_sessions_drops_the_old_stream_and_attaches_the_new_one in session_pane/tests.rs pins that the old terminal's
stream closes. Dropping the task abandons the request, and the helm removes the staged file. AttachedTerminal::retire
(attached.rs:1986) hands over interrupted uploads but nothing about downloads or the status line, and notices.rs has an
InterruptedUpload notice and none for downloads. The status line dies with the terminal, and a new terminal starts with
none. Files may be up to 100 MB, so a slow host can keep one running for minutes. The same loss hits a save that
finished or failed just before the switch: its message is gone, though a finished file is in Downloads.

Spec: R-X7G70 (crates/gui/farhelm-gui/src/terminal/INTERNALS.md) requires the abandonment: 'closing it abandons a check
or an unfinished save, and the helm removes what that save staged'. It does not say the user is not told, nor why that
would be acceptable. The product rule R-97RYH (CONTRACT/helm-connection.md) says 'An action the user started is never
lost silently: it completes and reports its outcome', except for a connection break, which this is not. R-DYVZK requires
a notice for an upload cut off the same way. So the module rule and the product rule meet here, and the code follows
only the first.

Tests: a_save_outlives_the_hover_but_not_the_terminal pins the abandonment and checks nothing about telling the user.

Verify: start a save and leave it unanswered, open another session, and see that the request is abandoned with no notice
posted.

Fix: post a notice naming the file, as for uploads, or let the save outlive the terminal and report in the notice
center.

Conclusion from source, not executed.

Confidence: confirmed from source.

Possible cover: R-X7G70 covers the cancellation, not the silence.
