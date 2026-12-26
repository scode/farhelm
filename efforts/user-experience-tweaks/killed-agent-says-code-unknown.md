# An agent ended by a signal reads "Exited (code unknown)" although Farhelm knows the signal

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user leaves an agent running a heavy build on a small machine. The machine runs out of memory and Linux kills the
agent. The user returns to a row reading "Exited (code unknown)", the same words Farhelm uses when it truly missed an
ending. The hover card and the menu just say "Exited". Only opening the session shows "Process ended by signal 9", a
number that many people cannot read. They are likely to restart into the same shortage.

An ordinary Stop can produce the same words. If the program ends from the stop signal itself, as a shell does, the row
reads "Exited (code unknown)" followed by "stopped by user", which makes a clean Stop look like a fault.

## Details

This came from the whole-product user-experience review. It rests on reading the source; nothing was run.

The terminal host records the signal. The supervisor's `exit_code` turns it into "no code"
(`crates/farhelm-supervisor/src/hosts/terminal.rs:912-917`), and a directly integrated agent takes the same path
(`crates/farhelm-supervisor/src/direct_agent/runtime.rs:2683`, `crates/farhelm-supervisor/src/service/status.rs:190`).
The exited status has room only for a code, and its docs say that a missing one covers both a death by signal and an
exit nobody saw (`crates/farhelm-proto/src/lib.rs:966-975`). The row prints every missing code as "(code unknown)"
(`crates/gui/farhelm-gui/src/session_list/status.rs:426`), and other places print plain "Exited". Meanwhile
`crates/farhelm-supervisor/src/service/grid_stream.rs:911-922` sends the signal to the open terminal, which prints its
number (`crates/gui/farhelm-gui/src/terminal/attached.rs:2088`).

Tests pin the present wording: `crates/gui/farhelm-gui/src/session_list/compact_tests.rs:223` and
`crates/gui/farhelm-gui/src/session_list/row_tests.rs:294-297`.

To verify, read the two paths, or end a test session's program with a signal and compare the row with the terminal's
last line.

Fix: carry the signal beside the exit code in the status and in the stored outcome. Word it for people in the row and
the terminal, for example "Exited (killed, signal 9)" with help saying that the machine may have run out of memory. When
the user stopped the session, leave out the code remark. Keep "code unknown" for exits that nobody saw.

Confidence: confirmed from source for any program that dies from a signal. Not checked: which agents die from Stop's
signal and which exit with a code of their own, so the frequency of the Stop case is unknown. A shell that reports its
child's death would give a code instead.

Suggested bucket: `other`. The words mislead at a moment when the user wants to know what happened, but no work is lost
and Restart works.

Possible cover: R-RSKP3 asks for "an explicit unknown" for an exit that happened while the supervisor was down and whose
code the terminal did not keep. R-CZ0W6 repeats that. Neither speaks of a signal that Farhelm saw.
