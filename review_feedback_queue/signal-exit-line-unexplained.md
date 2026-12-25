# An agent that was stopped or killed ends with a bare signal number

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user stops a session and sees "Process ended by signal 15" under its last screen. That reads like a crash, although
they caused it and the session's row says "stopped by user". When a small host runs out of memory and the system kills
the agent, the line is "Process ended by signal 9", with no hint that something outside the agent ended it. In both
cases the user has to look up a number.

## Details

Confidence: confirmed from source for the words and for the missing cause. Which signal a given agent ends with after a
Stop was not observed, because a program that handles the signal reports an exit status instead. Suggested bucket:
`other`, unclear wording while the row already has the right cause.

`exit_text` (`crates/gui/farhelm-gui/src/terminal/attached.rs:2085-2090`) has two forms, "Process exited with status N"
and "Process ended by signal N". A directly integrated agent's transcript says "The agent ended (signal N)" in the same
way (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2436`). The supervisor records that the user stopped the
session, and the row shows it (`crates/gui/farhelm-gui/src/session_list/status.rs:418-436`), but the terminal's line
does not use it. So one event has two descriptions that do not match.

The module docs of `crates/gui/farhelm-gui/src/session_pane.rs` note that this line can read as a failure during a
Delete and hold it back there. During a Restart it is not held back.

Fix: when the session carries the stop annotation, say that it was stopped. Otherwise name the common signals in words
and keep the number, for example "The process was killed (signal 9). The machine may have run out of memory." Some
signal numbers differ between macOS and Linux, so only those that agree on both can be named from the number alone.
`attached/tests.rs:1313` pins the present wording.

Possible cover: R-ZKTPS and R-RSKP3 word the row only. R-7BF1B and R-DQE5Y say that how the program ended shows below
the last row and do not fix the words.

This came from the whole-product user-experience review, by source reading only.
