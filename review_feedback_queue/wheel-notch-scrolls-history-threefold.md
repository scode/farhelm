# On Linux, one wheel notch scrolls the terminal's history three times as far as intended

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On Linux, one click of an ordinary mouse wheel moves the terminal's history by 150 pixels instead of the intended 50,
and Alt+wheel by 750 instead of 250. History jumps about three times too far.

## Details

Bucket: `other`. It affects every Linux wheel user, but history stays readable and reachable, and the scrollbar and page
keys work. A triager who finds the jump disruptive could choose `high`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-3/f9`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-input-mapping/src/pointer.rs:214`

`wheel_pixels` treats one GPUI line as one notch (`WheelUnit::Lines` => delta, then 50 pixels per notch). Its doc says
'a wheel's whole lines are notches' and 'a wheel notch is one line', and gives '50 pixels a notch'; its test
`wheel_pixels_keeps_the_old_distances` calls these 'The old app's scroll distances, which users' hands are tuned to'.
GPUI on Linux sends three lines per notch: `SCROLL_LINES` = 3.0 (`vendor/gpui_platform_linux/src/linux/platform.rs:46`),
used for X11 scroll buttons (`Point::new`(0.0, `SCROLL_LINES`)), for X11 smooth scrolling (`SCROLL_LINES` / increment,
so one full increment is 3 lines) and for Wayland (discrete * `SCROLL_LINES` and value120 / 120 * `SCROLL_LINES`,
`wayland/client.rs`). Nothing between the platform and the handler rescales it: the only other use of the constant, in
`vendor/gpui/src/window.rs:8520`, is the element inspector's. wheel in
`crates/gui/farhelm-gui/src/terminal/attached.rs:1470` passes delta.y through unchanged to `wheel_pixels` and then
`scroll_pixels`.

Why tests miss it: the unit test and the attached tests' wheel helper ('lines notches') both feed 1.0 as a notch, which
Linux never sends for a full notch.

Verify: compare the constant with the doc and test above.

Fix: divide Lines by the platform's lines per notch on Linux before calling `wheel_pixels`, and test with the value the
platform sends.

Confidence: confirmed by source for the factor of three against the function's documented contract. Not run.

Possible cover: none known. No spec rule read states a scroll distance; the intent comes from the code's own doc and
test.
