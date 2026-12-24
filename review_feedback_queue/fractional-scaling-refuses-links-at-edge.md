# With fractional scaling on Linux, links whose preview touches the window's right edge can't be opened

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On a Linux desktop at 125% or 150% scaling, in an ordinary (not maximized) window whose frame Farhelm draws itself,
clicking many links whose preview reaches the right side of the window does nothing but say 'Can't open link: the full
link preview isn't visible. Enlarge the window and hover again.' The preview is in plain view, and hovering again gives
the same refusal, because the outcome depends only on the preview's and window's widths. File links are refused the same
way for download and copy.

## Details

Bucket: `high`. At common Linux scaling settings, following many links fails every time while the preview is in plain
view. Resizing or maximizing works around it, which argues for other. The arithmetic was not observed in a running
window.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-layers-focus-1/l3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/layers.rs:2990`

popover_origin (layers.rs:2857-2904) clamps the popover flush inside content_area, then PlacedPopover::prepaint rounds
the offset to a whole logical pixel (layers.rs:2990-2997; 2999-3003 for the other branch) with no clamp afterwards.
Window::layout_bounds (vendor/gpui/src/window.rs:6475-6488) then snaps that offset to a device pixel. Either rounding
can move the right edge past area.right(). terminal/disclosure.rs:177-184 `fits` compares strictly (bounds.right() <=
area.right()) with no tolerance, and visibility (disclosure.rs:152-163) returns Hidden::NotVisible, which refuses the
click; witnessed (disclosure.rs:228-262) also never ends its wait for such a panel. The panel recorder's box is the
popover's own box, so the overshoot is exactly what is tested. Worked example (scale 1.25, client-decorated window 1200
logical px wide, Kit shadow 20 + border 1): area.right = 1179 = 1473.75 device px; the overlay starts at 26 device px
(20 px shadow = 25, 1 px border = 1), i.e. 20.8. A preview 502 device px wide (401.6) gets offset 1179-401.6-20.8 =
756.6, rounded to 757, snapped to 946 device px, so its right edge is 26+946+502 = 1474 > 1473.75. By the same
arithmetic 3 of every 5 device widths overshoot at 125% (remainders 0, 3 and 4 of (1447-N) mod 5) and 1 of 3 at 150%. A
preview at its maximum width (surface's max_w, content width less 8, disclosure.rs:191-196) in this window is 1437
device px wide and overshoots too, so every long wrapped address is refused at that window size. With a compositor-drawn
frame or a maximized window the area falls on device pixels and 125% and 150% do not overshoot by a whole pixel; 175%
does for 1 width in 7. At 100% and 200% widths are whole logical pixels (vendor/gpui/src/elements/text.rs:858) and
nothing overshoots. Why it is wrong: R-7RPY1 defines fully visible as inside the window and uncovered; popover_origin's
own doc says popovers moved into the content area so that this check passes. No test covers it: layers_tests.rs passes
areas to popover_origin before the rounding, and its docs note no test window reports client decorations. Verify: call
the prepaint path (or a pure helper with the rounding included) with scale 1.25 and area right 1179 and compare the
resulting right edge with the area. Fix: after rounding, clamp again toward the inside on a device-pixel grid (floor the
offset when the clamp was what set it), or give `fits` a one-device-pixel tolerance. Reviewer's bucket suggestion: high:
a supported desktop's common scaling setting makes a core action fail repeatedly with advice that is only accidentally
right (resizing changes the remainder). Could be argued down to other, since resizing or maximizing works around it.
Confidence: likely: arithmetic and source are confirmed; unverified premise is that a running client-decorated window
reports the inset and scale used here (Kit's window_border.rs:14-15,195 and GPUI's fractional scale support say so). Not
observed in execution. Possible cover: none known.

At 150% in the same 1200 px client-decorated window the overlay starts at 31 device px and the area ends at 1768.5, and
1 device width in 3 overshoots, as stated. Link previews use the first prepaint branch (layers.rs:2990-2998). The second
(2999-3003) serves only width-matched and height-capped layers, which nothing tests with `fits`.
