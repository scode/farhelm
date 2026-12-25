# Long file paths in replies are shortened even with room to spare, and copy broken

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The agent writes "I changed crates/gui/farhelm-gui/src/direct_agent/transcript.rs". The window is wide and there is
room, yet the path is shown with its middle replaced by an ellipsis. You copy the line and paste it into an editor or a
shell, and the file does not exist, because the ellipsis was copied too. Copy table does the same to every long path in
a table. You first have to click the path so that the line opens, and copy then.

## Details

`WRAPPING` is 38 characters (`crates/gui/farhelm-gui/src/direct_agent/view.rs:6544`) and on purpose does not depend on
how wide the pane is. `sentence` (`view.rs:6558-6626`) and `row_sentence` (`view.rs:6524-6542`, for table cells) pass it
to the link code while the line is closed. `copy_selection` (`view.rs:6118`) and `copy_table` (`view.rs:8013`) both copy
the text as shown. Paths inside code blocks are not shortened.

Verify by following a 60-character path in a reply through those functions. Fix: shorten only when the path does not
fit, and always copy the full path. The full path is already known to the row, since a click reveals it.

Suggested bucket: `other`, because opening the line first gives the whole path and a broken path fails visibly. `high`
could be argued if copying paths out of replies is common. Confidence: confirmed from source.

Possible cover: R-Z6HX9 and R-NZ6AQ say a copy keeps the ellipsis. `spec-lore/HISTORY.md` (2026-12-21, R-Z6HX9) records
"Copying a folded row keeps the shortened paths even when the copy includes text past the pane's edge" as the
maintainer's confirmation of the behavior, without a reason that weighs the unusable path. Triage may decide that this
settles the copying half; the shortening in a wide window is not mentioned there.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
