# Switching sessions while a file's contents are being copied drops the copy without a word

Reviewed commit: 5fb7c4acd1cc918b52ef17057b21a7127ee8b30c

## TLDR

The user copies the contents of a file on a host, and Farhelm shows "Copying…". If they switch to another session before
it finishes, the copy is dropped and nothing says so. The clipboard still holds whatever was there before, so the next
paste puts in the wrong thing.

## Details

Bucket: `other`. The copy can be repeated in a moment, the window is short for most files, and nothing is lost. The same
problem with downloads was `high` (fixed since: a download now goes on and reports in a notice), and this could be too:
a wrong paste is easy to miss.

Found while planning the triage outcomes at `5fb7c4acd1cc918b52ef17057b21a7127ee8b30c` and recorded at the maintainer's
request on 2026-12-24. Source and contract reading only; nothing was executed.

Coverage check when recorded: not covered. The plan `files-arrive-whole` fixes downloads and lists the contents copy as
not built, so it still ends with its terminal. R-X7G70 (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`) says that a
file check ends with its terminal and a save doesn't, and doesn't name a copy. No accepted gap, TODO.md entry or BUGS.md
entry covers it.

Location: `crates/gui/farhelm-gui/src/terminal/files/copy.rs:225`

`FileLinks::copy` keeps the running read as a task in its own `copying` field. The file links belong to the terminal,
and dropping them abandons the read. On a session switch, `SessionPane::park`
(`crates/gui/farhelm-gui/src/session_pane.rs:674`) keeps the old session's terminals only when its main tab is a chat
whose `parks_on_switch()` (`direct_agent/view.rs:2727`) says it holds submitted or unsent work. It doesn't look at
running copies. So the copy is dropped for every terminal session and for an idle chat. The "Copying…" line goes with
the terminal, and nothing is posted anywhere else. A copy may read up to 10 MB, so on a slow connection the window is
real.

A copy that fails because its host dropped away has the same trouble without a switch: the card about the unreachable
host covers the line that says why. A download's failure moves to a notice then (`FileLinks::dimmed` in
`terminal/files/download.rs`, R-9XT34), and a copy's stays on the hidden line.

What the rules say: R-97RYH (`CONTRACT/helm-connection.md`) says "An action the user started is never lost silently: it
completes and reports its outcome". R-NY7J3, R-1JGRX and R-6WGM2 (`CONTRACT/file-links.md`) describe a copy's status
words and how a newer copy replaces it, and none of them mentions a session switch.

Verify: a GUI test that starts a contents copy, holds the read, switches sessions, then releases it and checks for
either a finished copy or a notice. The existing `a_save_outlives_the_hover_and_the_terminal` covers saves only.

Fix: either post a notice naming the file whose copy was dropped, or let the copy finish and report in the notices. If
it finishes, it still has to give way to anything copied since (R-1JGRX), or it would overwrite a newer clipboard. The
outcome recorded for the download points the same way: what was dropped is reported where the user acted, or in the
notifications if they have moved on. Its fix runs saves through the operation store and posts `Notice::DownloadEnded`
when the terminal isn't shown (`terminal/files/download.rs`), which a copy can follow.

Confidence: confirmed from source; not executed. I did not trace whether a copy that survives in a kept chat reports its
result while the user is in another session.

Possible cover: R-X7G70, read broadly. It doesn't name the copy and doesn't say the loss is silent.
