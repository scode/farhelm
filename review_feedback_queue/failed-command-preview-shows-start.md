# A failed command opens on the start of its output instead of the error

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The work row says `1 failed command`. You open it, and the failed command stands open, because it is what you would look
for. You see 12 lines of `Compiling` and "340 more lines". The error is at the very end. You have to show every line and
scroll to the bottom. While a command still runs, its open row likewise keeps showing the first lines and never the
newest.

## Details

`drawer_into` (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2667-2694`) shows the first 12 lines of whatever
the drawer holds. `default_open` (2470-2480) opens failed and cancelled commands without a click. The further lines of a
command of several lines come first and count toward the 12, so a long script can leave no room for output. The control
that shows fewer lines again stands after the last line, which makes going back another long scroll. The test at
`transcript.rs:6146` pins the first lines.

Fix: for a command that failed, was cancelled or is running, show the last lines, or a few first and more last.

Suggested bucket: `other`. The text is a click and a scroll away. Confidence: confirmed from source.

Possible cover: R-F20D9 sets the 12 lines and gives no reason for the start. `long-output-loses-its-end` from the same
review: past 32 KB the end isn't there even after showing every line.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
