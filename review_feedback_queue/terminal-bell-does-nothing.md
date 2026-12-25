# A program that rings the terminal bell gets no sound, flash or mark

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In a shell tab the user runs a long build that ends by ringing the terminal bell, as they do in their usual terminal,
and turns to other work. The build ends and nothing happens: no sound, no flash, no mark on the tab or the session. They
assume it is still running, or that their own setup is broken. The same goes for editors and tools that ring when they
want attention.

## Details

The emulator reports the bell for live output (`crates/farhelm-terminal-emulator/src/effects.rs:206`), and the
supervisor drops it: `Notice::Bell | Notice::Title => {}` in `deliver_notices`
(`crates/farhelm-supervisor/src/hosts/terminal.rs:3473`). The module docs there say that a viewer has no use for a bell.
Nothing in the terminal stream carries one, so the app cannot react.

Agents' own waits reach the user through Farhelm's status, so this mostly affects shell tabs and ordinary programs, and
agents whose waits Farhelm cannot read.

Fix: pass a live bell on to the viewer, rate limited and kept out of the backlog that protects clipboard writes
(R-0FBN9), and show it as a mark on the tab or session, with a sound that can be turned off. The smallest step is to
document that bells are ignored.

Confidence: confirmed from source, not run. Suggested bucket: `other`: a signal people expect is missing, and no work is
lost.

Possible cover: none accepts it. R-CAP7W (`CONTRACT/terminal-core.md`) says that what works over plain SSH must work
here within R-PT2FR's limits, and R-PT2FR's list, which calls itself the whole set of accepted divergences, does not
name the bell. The TODO.md entry "Investigate harness-native notifications" (Maybe later) is related: it considers what
to do with agents' own notification codes and names the `terminal_bell` channel.

This came from the whole-product user-experience review of Farhelm at the reviewed commit, which read source,
specification and docs and ran nothing. Current main at the time of recording still has it.
