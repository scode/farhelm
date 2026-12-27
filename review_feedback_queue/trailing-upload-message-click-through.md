# A click on a still-visible upload message can reach the program between upload completion and redraw

Reviewed commit: 0453899382f7cfe1bcecb03e20dda8b3d715eb0b

## TLDR

As an upload finishes, clicking its message can click the program behind it.

## Details

R-5NHH8 may allow an early click as delivered. Unclear whether that permits converting a visible strip click to a
program press despite R-QGTVP. Underlying program input is not necessarily reversible. See `CONTRACT/helm-connection.md`
(R-G9KB0: Input acts on the frame shown), `CONTRACT/helm-connection.md` (R-5NHH8: Sub-second early input).

### Evidence at the reviewed revision

R-5NHH8 may allow an early click as delivered. Unclear whether that permits converting a visible strip click to a
program press despite R-QGTVP. Underlying program input is not necessarily reversible. See `CONTRACT/helm-connection.md`
(R-G9KB0: Input acts on the frame shown), `CONTRACT/helm-connection.md` (R-5NHH8: Sub-second early input).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `upload-1/l5` at `crates/gui/farhelm-gui/src/terminal/attachments.rs:1423`.

Commit `0453899382f7cfe1bcecb03e20dda8b3d715eb0b` (wheel check introduced in 9f9821bbf192ceaf5eb75d2958ed029890ee7557).

Source only. In crates/gui/farhelm-gui/src/terminal/attachments.rs:1405-23 covers mixes live busy/line state with the
last layout. When a successful upload clears the last lines and busy item, shown becomes false before repaint.
vendor/gpui/src/window.rs:6960-61,7169-7203 dispatches mouse events against rendered_frame without forcing a dirty draw.
crates/gui/farhelm-gui/src/terminal/attached.rs:4315-19 therefore enters grid_press and :4430-46 can send a real mouse
down under the visible strip. Likewise an overflowing strip can pass a wheel to the terminal. Check this ordering
without settling a frame between completion and input. Bind presence, bounds and overflow to the frame handling input,
clearing the hit region on a frame that omits the strip.

Suggested bucket: other, narrow timing window for unintended input.

Confidence: confirmed by source.

Possible cover: R-QGTVP, R-DT3YT.

Proposed drop: none.
