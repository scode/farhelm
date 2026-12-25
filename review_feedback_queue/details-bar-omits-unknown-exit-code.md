# The open session's bar says only "Exited" where the list says the exit code is unknown

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent is killed, for example because the host ran out of memory. The user opens the session to find out what
happened. The list says "Exited (code unknown)", but the bar under the open session says just "Exited", and hovering it
says the same. Next to it is an age such as "3d". That is the time since the agent's last activity, though it looks like
the time of the exit. The place with the most room says the least.

## Details

Bucket: `other`. The row has the fuller words, and the end of the terminal's output is often still there.

`Status::of` (`crates/gui/farhelm-gui/src/session_pane/details.rs:241-246`) asks for the ended words with `unknown_code`
false, and `ended_words` (`crates/gui/farhelm-gui/src/session_list/status.rs:416-426`) then leaves out "(code unknown)".
The age beside it is the last activity (`activity_age`, `details.rs:251`), and only its hover text says so.

The test `an_exit_without_a_code_reads_plain_exited_in_the_bar` (`details_tests.rs`, about line 258) calls the split
deliberate, because the old app's bar did the same. That is a test's explanation and not a rule. R-RSKP3
(`CONTRACT/session-status-row.md`) asks for "an explicit unknown otherwise, never a guess". The quick switcher and the
menu header use the short form too.

A fix: use the row's words in the bar, and label the age of an ended session as last activity. The supervisor also drops
the signal that ended a program (`crates/farhelm-supervisor/src/hosts/terminal.rs:912-918`), which affects the list as
well. If the signal and the time of the exit are carried to the window, show them here too. Confidence: confirmed from
source.

This came from the whole-product user-experience review. It was read from source and not reproduced.
