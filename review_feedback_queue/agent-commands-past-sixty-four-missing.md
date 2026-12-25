# The slash menu silently leaves out commands past the 64th

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You have many custom commands. You type the start of one's name after a slash, and the menu doesn't list it, or closes
because nothing else matches. You conclude that the agent didn't pick the command up. In fact Farhelm keeps only the
first 64 commands an agent offers, and says nothing about the rest. Typing the whole name and pressing Enter does work,
but nothing tells you that.

## Details

`commands_of` (`crates/farhelm-supervisor/src/direct_agent/acp.rs:6361-6376`) keeps the first `MAX_KEPT_LIST` commands,
which is 64 (`crates/farhelm-supervisor/src/direct_agent/transcript.rs:80`), and raises no notice. The menu filters only
what it was given, so no filter finds the others. When a session's state is too large for one message, all commands are
dropped the same way (`shed_commands`, transcript.rs:397). The menu itself is built for up to 512 entries (`R-51AQN`).

A fix is to keep more commands, whose entries are small, or to end the list with a line that says how many are not shown
and that they can be typed.

Confidence: confirmed from source for the cut and the silence. How many commands Antigravity advertises, and whether it
includes the user's own, wasn't checked.

Suggested bucket: `other`. The command still works when typed in full.

Possible cover: none. No rule was found that names the limit.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
