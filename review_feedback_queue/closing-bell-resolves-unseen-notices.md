# Closing the notifications panel marks entries the user never scrolled to as read, and Clear resolved then deletes them

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Several deleted sessions left checkouts on disk, and the bell is red. The user opens the panel, where a few long entries
fill the space, reads the top ones and closes it. The bell goes grey, and the entries further down now count as read and
dealt with. The next Clear resolved removes them. The files are still on disk, but the app no longer says where.

## Details

`NoticesPanel::render` collects every notice for the mark, not only the visible ones
(`crates/gui/farhelm-gui/src/rail_notices.rs:529` and 534), and closing the panel sends it (415). For a late Delete, the
helm's read mark also sets the notice resolved (`MarkAction::Read`, `crates/farhelm-helm/src/notices.rs`, about 675),
and `ClearResolved` deletes the row.

Fix: mark as read only entries that were scrolled into view, or keep a late Delete's notice unresolved until its entry
was in view.

Confidence: confirmed from source, not run. Suggested bucket: `other`: it takes more notices than fit, and the files
themselves are not touched. What is lost is the note of where they are, and the user presses Clear resolved for it.

Possible cover: R-K4XZ4 and R-Q48J6 (`CONTRACT/notifications-notices.md`) say that items outside the viewport are
included. They give no reason, and their known gaps are about a failed mark and an update drawn but not yet shown.
R-T383X and R-FN8KY explain why reading resolves this notice, not why an entry out of view counts as read.
`notifications-panel-not-keyboard-scrollable.md` is a neighbor: by keyboard such entries cannot be reached at all.

This came from the whole-product user-experience review of Farhelm at the reviewed commit, which read source,
specification and docs and ran nothing. Current main at the time of recording still has it.
