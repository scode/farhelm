# When a template save is refused, the reason can appear below the visible part of the dialog

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user edits a template with four or five fields, or has seven or more templates, in a window of the default size. The
dialog scrolls, and Save is at the bottom. They press Save with a value that is refused, such as an empty command or a
name another template has.

The reason is added under everything else, just past the bottom edge, and the view does not move. The user sees the same
Save button and the same "Unsaved changes", with no explanation. Save looks broken.

A refused quick-launch mark or number key puts its reason in the same place, further from the row that was clicked.

## Details

Confidence: likely. That the lines are drawn last in the scrolling body and that nothing scrolls to them is confirmed
from source. That they fall out of view is computed from the layout constants and was not observed.

`crates/gui/farhelm-gui/src/templates/dialog.rs:1461-1503` appends the refused write, the editor's status and "Templates
unavailable" to the body after the two panes. The frame is built with no notices and no footer (about `dialog.rs:1548`),
so all of it scrolls. The body's bottom padding is 20 px (`theme.rs`, `DIALOG_PAD`) and the gap above a new line is 14
px (`dialog.rs:100`). For someone already scrolled to the end, about 6 px of the new line shows. The templates module
has no scroll call, and focus stays on Save, so no control is revealed either.

A field that is incompatible with the agent also shows a reason in its own row. An empty field, a refused name and the
helm's own refusals appear only in this line.

To verify: in a layout test with the real text system, open a template with five fields at 1100x760, scroll to the end,
press Save with a taken name, and compare the bounds of the status line with those of the body.

Fix: draw these lines in the frame's pinned notices. `DialogFrame::notices` in
`crates/gui/farhelm-gui/src/components/dialog.rs` is documented as "pinned with the answers rather than scrolling with
the body, so a refusal is always seen beside the action that caused it". Drawing them beside Save would also do. The
same place can hold the Undo offer described in `template-undo-offer-out-of-view.md`.

Bucket: `high`. An ordinary mistake in an ordinary window looks like a dead button. Nothing is lost.

Coverage: `R-KRDZQ` says the editor scrolls inside the dialog and does not mention hidden refusals. `R-0GZCQ` requires a
failed operation to surface an error. The filter "Dialog explanations out of view but reachable by scrolling" needs
unusually large content or an unusually small window, which this does not.
`refused-template-undo-hidden-by-old-message.md` is about one message replacing another, not about position.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
