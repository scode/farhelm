# On Linux, a touchpad or high-resolution wheel scrolls full-screen programs far too fast

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On Linux, scrolling with an X11 touchpad or a high-resolution mouse wheel inside a full-screen program, or any program
that takes the mouse, runs away. Each tiny movement counts as a whole scroll step, so a small swipe can send many arrow
keys or scroll reports.

## Details

Bucket: `high`. Scrolling in full-screen programs is hard to control on the affected devices. How small the steps from
common X11 touchpads and wheels are was not measured.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `grid-model-3/f8`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The input-mapping README says 'A nonzero accumulated amount admits one report'. That
presumes accumulation, which the Lines arm does not do.

Location: `crates/gui/farhelm-input-mapping/src/pointer.rs:189`

`WheelAccumulator::consume` adds up fractions only for `WheelUnit::Pixels`. The `WheelUnit::Lines` arm
(`pointer.rs:189`) returns the raw amount. The caller, wheel in `crates/gui/farhelm-gui/src/terminal/attached.rs:1470`,
sends one wheel message whenever the result is not 0.0, so 0.05 of a line sends one. The protocol says otherwise: 'One
message per wheel event that scrolls at least one line' (`crates/farhelm-proto/src/grid.rs:1545-1548`), and the
handler's own doc says 'one wheel message per event that moves at least a line'. The crate README's looser 'A nonzero
accumulated amount admits one report' presumes accumulation, which the Lines arm does not do.

Route: `vendor/gpui_platform_linux/src/linux/x11/client.rs` delivers every smooth-scroll XinputMotion as
`ScrollDelta::Lines`(valuator change * 3 / increment) (multiplier in `scroll_data_to_axis_state`, event built in
`make_scroll_wheel_event`), with no rounding. Any change under a third of the device's increment is a fraction of a
line. On Wayland, AxisValue120 becomes Lines(value120 / 120 * 3) (`wayland/client.rs`, AxisValue120 arm), so a wheel
reporting less than 40 units per event is also below one line. The terminal registers the handler with `on_scroll`
(`attached.rs:2527`). When mouse reporting is on, or the alternate screen shows, each message becomes one report, or one
Up or Down arrow key (`crates/farhelm-supervisor/src/grid_input.rs:705-711`). Wayland touchpads and precise macOS
devices send Pixels and are accumulated correctly.

Why tests miss it: `pointer_rounding_dedup_wheel_and_focus_contracts` (`src/tests.rs:1066`) feeds Lines only a whole
-1.0, and the attached tests' wheel helper is called only with whole numbers.

Verify: consume(0.1, Lines, 20.0, 24, 0) returns 0.1 by reading, and the caller compares with 0.0.

Fix: accumulate Lines the way Pixels are, without the 0.3 damping, and add a fractional-line test.

Confidence: likely. The code path is confirmed by source. The unverified premise is how small the steps from common X11
touchpad drivers and high-resolution wheels are in practice. Not run.
