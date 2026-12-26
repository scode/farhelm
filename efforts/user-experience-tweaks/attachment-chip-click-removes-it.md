# Clicking an attached file to look at it removes it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You paste three screenshots for a bug report, shown as `pasted-1.png ×`, `pasted-2.png ×` and `pasted-3.png ×`. One was
of the wrong window. You click the second to see it, and it is gone, with nothing to bring it back. If it was only on
the clipboard, you have to take it again. Names longer than the label are cut, and resting the pointer on one says only
that a click removes it. If you look at another session between pastes, the numbering starts again, and two different
pictures can both be called `pasted-1.png`.

## Details

`chip_list` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:8896-8960`) wraps the name and the × in one button whose
click calls `remove_chip` (5953). The name is cut at 224 px, and the hover help is the fixed text "Remove attachment
from the next prompt". The full name reaches only assistive technology.

Generated names are numbered by a counter in the view's upload state that starts at 0 for each new view
(`crates/gui/farhelm-gui/src/terminal/attachments.rs:817` and 875-893), while the kept draft's earlier files come back
when the view is made again.

A fix is to let only the × remove the file, to show the full name on hover and a preview for a picture, and to go on
numbering after the files already attached.

Confidence: confirmed from source, and likely that people click a name to look at it.

Suggested bucket: `other`, at its upper end. The hover help warns those who wait for it, and most files can be attached
again.

Possible cover: `R-1S9PD` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` specifies that attachments are
removable and that the uploaded file stays on the host. It doesn't say that the whole label removes.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
