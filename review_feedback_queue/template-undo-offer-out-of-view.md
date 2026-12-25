# After deleting a template, the ten-second Undo can be below the visible part of the dialog

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Deleting a template asks nothing, because Undo is offered for ten seconds. With about seven templates in a window of the
default size, the offer is out of sight. The user presses Delete, perhaps meaning Duplicate beside it. The template
goes, the dialog jumps to the top of the list, and "Deleted" with its Undo button is under the end of the list, past the
bottom edge.

Ten seconds later the offer is gone and the template cannot be recovered. In the smallest window Farhelm allows, this
happens with any number of templates. The offer can also end sooner than promised: closing the dialog, or deleting a
second template, ends it at once, and nothing says so.

## Details

Confidence: likely. The order of drawing and the move of focus are confirmed from source. The positions are computed
from the layout constants and were not observed.

When a deletion succeeds, `crates/gui/farhelm-gui/src/templates/dialog.rs:533-538` stores the undo copy and focuses "+
New template", which scrolls that control into view at the top. The notice is the last child of the scrolling body
(`dialog.rs:1505-1540`). `UNDO_FOR` is ten seconds (`dialog.rs:132`) and nothing pauses it. The Delete button's help
mentions the ten seconds but not where Undo appears. By keyboard, Undo comes after every control in the list.

The arithmetic: a 760 px window leaves about 600 px for the body. Its padding, help text and gaps, plus a list of about
68 px and 68 px more for each template, put the notice wholly below the edge from seven templates. At 560 px the panes'
minimum height of 340 px (`dialog.rs:95`) is enough to do it.

The offer also ends early. The Delete button asks nothing, and its help is all it says: "Delete this template. You can
undo this for about 10 seconds." (`crates/gui/farhelm-gui/src/templates/editor.rs:1389-1392`). The notice belongs to the
dialog and holds one template, so Escape or Close within the ten seconds ends the offer, and reopening the dialog shows
none. Deleting a second template replaces the first one's offer.
`undo_lasts_ten_seconds_a_later_delete_replaces_it_and_closing_ends_it`
(`crates/gui/farhelm-gui/src/templates/leave_tests.rs:692`) pins both. The website does say "before you close the
dialog" (`website/src/content/docs/docs/using/launch-templates.mdx:79-80`).

To verify: in a layout test with eight templates, delete one and compare the bounds of `templates-undo-notice` with
those of `templates-body`.

Fix: pin the notice in the dialog frame's notices, or draw it in the empty editor pane where the template was.
`refused-template-save-reason-hidden.md` has the same cause for refusals, and one pinned region can hold both. For the
early end, say in the Delete help and in the notice that closing the dialog ends the undo, or keep the offer when the
dialog is opened again, and keep one offer for each deleted template.

Bucket: `highest`, uncertain. A template can hold a long prompt or command that is not quickly rebuilt. The user agreed
to a deletion they could take back for about ten seconds, so losing it for good goes beyond that. The hidden position
follows from the drawing order and the layout constants and was not observed. A small template is quickly made again,
and the user did ask for the deletion. If triage gives those points more weight, this is `high`.

Coverage: `R-F116A` specifies about ten seconds of undo in the dialog and that "closing ends the undo". It gives no
reason, does not mention a second deletion, and says nothing of the offer being out of view.
`refused-template-undo-hidden-by-old-message.md` is about a refused Undo, a different failure.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
