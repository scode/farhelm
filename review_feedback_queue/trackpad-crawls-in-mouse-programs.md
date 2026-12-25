# A trackpad scrolls slowly in agents that handle the mouse, such as Claude Code's full-screen mode

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On a Mac the user scrolls back through Claude Code's conversation with the trackpad while Claude runs in its full-screen
mode. The fingers travel about three rows for each step Farhelm reports, and Claude is likely to move less than that per
step. A fast flick is worth at most one step per event. The conversation crawls, while Farhelm's own history scrolls at
a normal pace.

## Details

`WheelAccumulator::consume` (`crates/gui/farhelm-input-mapping/src/pointer.rs:158-193`) divides a pixel movement by the
row height and multiplies movements under 50 pixels by 0.3, so a row of 18 pixels takes about 60 pixels of travel per
step. `wheel` (`crates/gui/farhelm-gui/src/terminal/attached.rs:1500-1530`) uses the result only to decide whether to
send anything, and sends one report even when the event covers many rows. The arithmetic is taken from xterm.js.

A program that moves three lines per report, as vim does, roughly keeps up with slow movement and still loses distance
on fast flicks. Claude Code's documentation of its full-screen mode (https://code.claude.com/docs/en/fullscreen) says
that scrolling can feel slow in terminals that send exactly one event per notch, that the VS Code terminal is one, and
that a scroll speed of 3 matches vim. It also says that newer users start in this mode. The user can change the speed
with Claude's `/scroll-speed`, which nothing in Farhelm mentions.

To verify, scroll Claude's full-screen conversation by a known distance in Farhelm and in another Mac terminal and
compare the lines moved. A fix sends one report per row or per fixed distance covered, with a cap, when the program has
mouse reporting on. Plan it with `wheel-crawls-in-pagers` from this review and with `smooth-scroll-sends-full-steps.md`,
which change the same accumulator.

Confidence: likely. What Farhelm sends is confirmed from source; how far each agent moves per step was not measured.
Suggested bucket: `other`. If a check shows that Claude Code crawls by default, `high` is arguable, since it is an
everyday action.

Possible cover: none. R-CAP7W asks for what works over plain SSH, and the wheel is not among R-PT2FR's accepted
divergences (`CONTRACT/terminal-core.md`).

This came from the whole-product user-experience review. It rests on reading the source and the rules; nothing was built
or run. Main at `f3cacd97a` still behaves this way.
