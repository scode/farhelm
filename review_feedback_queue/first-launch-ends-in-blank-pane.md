# A new user who touches anything during their first launch ends up with an empty window

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

With no sessions yet, the user presses Start a session, fills in the form and launches. The form closes and the welcome
page returns while the agent starts, which takes minutes for a new container. They click somewhere or press a key. When
the session starts, the welcome page disappears and the main area is empty. A small "Started" note goes after four
seconds, and the session is only a row in the sidebar. Someone new does not know yet that rows open sessions, and may
think that the launch failed. The same happens to anyone who had deleted all their sessions.

## Details

`opened` in `crates/gui/farhelm-gui/src/launcher/launch.rs` selects the new session only if nothing was pressed since
Launch; otherwise it shows a "Started" report for four seconds. The list would normally open a first row by itself.
`kept_empty` (`session_list.rs:607-608`) and `hold_for_launch` (`session_list/selection.rs:200`) stop that for the rest
of the connection, until something is selected. The module docs of `selection.rs` give the reason: a launch that the
user moved on from leaves the selection as it was, "and over an empty fleet that is nothing". `empty_state`
(`session_pane.rs:1279-1287`) then answers `Blank`, because the list is no longer empty, and `Blank` draws nothing.

Fix: when no session is open and the list was empty, open the first session without taking focus, since no other session
is being left. Alternatively, let the empty pane say that the session has started and offer to open it.

To verify, launch over an empty list, press a key, answer the create, and look at the pane.

Confidence: confirmed from source. Suggested bucket: `other`; one click on the only row recovers. `high` is defensible,
because it is a new user's first experience and one stray click is enough.

Possible cover: R-PZA4M and R-C6E1B specify that a launch the user moved on from does not navigate, and R-17JBZ that the
pane is blank when sessions exist and none is open. None of their detail sections mentions or accepts this first-run
result. Opening the session would change R-PZA4M; text in the pane would change only R-17JBZ.

Found by the whole-product user-experience review. Source reading only; nothing was run.
