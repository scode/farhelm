# The test that an unavailable checkbox ignores presses would pass if `disabled` had no effect

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The test meant to stop an unavailable setting from being changed would not notice if unavailable settings became fully
changeable. Users are not affected today; the safety net is weaker than it says.

## Details

Bucket: `other`. A test that cannot catch the loss it is meant to catch. No user impact today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-components-1/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/components/tests/checkbox.rs:113`

At the end of `a_checkbox_toggles_on_a_click_or_space_and_not_on_enter`
(crates/gui/farhelm-gui/src/components/tests/checkbox.rs, the block after `disabled.set(true)`), the box is on, then the
test clicks it, presses and releases Space, and asserts only once, after both, that it is still on. If the disabled
state were ignored, the click would turn it off and Space would turn it on again, and the assertion would hold. The
frame is redrawn between a click and the next key press without an explicit redraw: the same test's earlier steps depend
on it (the second click turns the box off, and the following Space is asserted to turn it on, which needs a frame drawn
with the new value, since the handler captures `!self.checked` at render, components/checkbox.rs `let toggle = ...`).
The control also already has focus from the earlier clicks, so Space would reach it. Limits: a regression in only one
path is caught. Removing just the `enabled` filter on `toggle` leaves a disabled box untracked by focus, so only the
click would act and the test would fail. The gap is the whole flag being lost, for example the builder not storing it or
`enabled` always being true. How to verify: read the block; or make `Checkbox::disabled` ignore its argument and run the
test, which I did not do. Fix: assert after the click and again after Space, or count toggles instead of reading the
final value. Basis: source reading only.

Reviewer's bucket suggestion: other. A test gap with no present user impact. Confidence: confirmed by source, given that
the test passes today. If `disabled` were ignored, the last block would run the same control through the same steps as
the test's second click and the Space after it, and those two asserted steps already show the value going off and then
on again. Possible cover: none known.

Whether a test of some screen that uses a disabled checkbox would catch the same loss was not checked.
