# A file path does nothing, without a word, when the host is slow or could not be asked

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent on a remote host says it wrote `out/report.pdf`. The user has clicked such paths before. This time the link to
the host is slow or has just dropped. They point at the path and click it, and nothing happens: no underline, no
preview, no message. That is also what they see when the file does not exist, is a folder or cannot be read. They may
conclude that the agent never wrote the file, or that file links are broken.

## Details

`FileLinks::answered` (`crates/gui/farhelm-gui/src/terminal/files.rs:280-289`) turns every transfer error into
`Check::NotActionable` and drops the reason. That answer is kept for the whole hover, so waiting does not ask again;
only leaving the path and coming back does. While the check runs, `Check::Checking` draws nothing (`disclosure_stat`,
`:303`). `clicked` (`:325`) returns nothing unless the check found a ready file. Terminals and chats share this code.

The comment above `Check::from_stat` (`:191-195`) gives a good reason for silence on hover: a word in prose that only
looks like a path would pop up a card. That reason does not reach a check that failed or is still running, or a
deliberate click on a path.

Fix: keep hovering silent for a path that names no file. When the check failed, say on a click that the host could not
be asked, and ask again. When it is still running on a click, say so. Naming a folder or an unreadable file on a click
would also help. A click that is part of selecting text, or that a program takes, should stay silent.

To verify, answer a stat with an error, then click the path. `unsuccessful_file_checks_stay_silent_and_admit_nothing`
and `a_hover_is_silent_until_the_host_confirms_the_file_is_ready` pin the present behavior.

Confidence: confirmed from source. Suggested bucket: `other`; hovering again later works, and the user can ask the agent
or use a shell.

Possible cover: R-F53V8 (`CONTRACT/file-links.md`) says "all other non-downloadable paths stay silent", with no reason
in its detail, and does not mention a check that failed. R-M5XPE says that a click before the preview is shown does
nothing. R-0GZCQ asks every failed operation for a concrete error.

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.

A file that exists but that the session's account may not read, such as a log written with sudo, deserves a sign on
hover as well. The host found the file, so the reason for silence, that a word in prose names nothing, does not hold.
The limit of 100 MB already gets a display that cannot be clicked. The same display could say "this session's account
can't read this file". R-F53V8 has to change with it.
