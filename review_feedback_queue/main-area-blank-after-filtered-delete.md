# Deleting the last session a filter shows leaves the main area completely blank

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user filters the list to one machine or to Idle to clean up, and deletes the sessions one by one. After the last one
the whole main area is an empty background: no text, no button, no hint. The sidebar says that the filter shows no
sessions, but where the user was looking it seems as if everything was deleted or the window broke. When they later
choose All, a session opens by itself, one they did not click.

## Details

When the open session goes, `automatic` (`crates/gui/farhelm-gui/src/session_list/selection.rs:216-232`) looks for the
next one only among the listed rows, which the filter narrows, and `settle` (166-186) then clears the selection. The
pane's `empty_state` (`crates/gui/farhelm-gui/src/session_pane.rs:1279-1287`) answers `Blank` for a list that is not
known to be empty, and `Blank` draws nothing (`session_pane.rs:1249`). As soon as rows are listed again, `settle` picks
one from the visit history.

Verify by choosing Idle with one idle session open and deleting it.

A fix shows a short line in the pane, such as "No session open", with a button that clears the filters and the quick
switcher's shortcut. The alternative is to open the next session from the visit history whatever the filter shows.

Confidence: confirmed from source, not run. Suggested bucket: `other`; the sidebar's sentence and its link are a way out
and nothing is lost.

Possible cover: R-17JBZ (`CONTRACT/session-view.md`) says that the pane stays blank while there are sessions but none is
open, and R-6B2BH that a filter narrows the automatic choice. Neither gives a reason.

This comes from the whole-product user-experience review. Two reviewers reported it.
