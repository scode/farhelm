# A program that asks for a steady block cursor gets a blinking one

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Someone who finds blinking distracting has set their editor or shell to a steady block cursor. In their usual terminal
it stays still. In Farhelm it blinks whenever the terminal has focus. Changing the editor's settings has no effect, and
nothing explains why. A steady bar or underline works.

## Details

Confidence: confirmed from source, not run. Suggested bucket: `other`, cosmetic but constant for those it affects.

`screen` in `crates/farhelm-supervisor/src/grid_output.rs:428-430` sets the blink when the style equals the emulator's
default or asks for blinking. The emulator reports a requested steady block (`CSI 2 q`) and its own default as the same
value, so both blink. The desktop draws what it is told, and its module docs (`attached.rs:229-232`) say that a cursor
the program asked to keep steady never blinks, which is untrue for this shape.

The module docs (`grid_output.rs:45-52`) call this an accepted difference and name the snapshot format's same blind
spot.

To verify: run `printf '\033[2 q'` in a shell tab and watch the cursor.

Fix: record in the emulator, and in its snapshot, whether a program set the cursor style. Making the default cursor
steady would also honor every request, at the cost of changing the default look.

Possible cover: the code comment only. R-PT2FR (`CONTRACT/terminal-core.md`) says of its list of accepted differences
that it "is the whole set of accepted divergences, not examples", and this is not on it. If the maintainer does accept
it, the rule should say so.

This came from the whole-product user-experience review, by source reading only.
