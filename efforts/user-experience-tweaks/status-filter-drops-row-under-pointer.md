# Under a status filter a row leaves at once when its status changes, under the pointer or an open question

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm keeps the list still while the pointer is over it, so that rows do not move under a click. With Running, Waiting
or Idle chosen this fails. A session whose status changes leaves the list at once, the rows below move up, and the click
lands on another session.

Under Waiting, clicking a session whose agent reported itself blocked clears that mark, so its own row disappears under
the pointer. A second click opens the next session and can clear that one as well, and the user loses the list of what
was waiting.

Under Idle, a user opens a session's Delete question, its agent starts a turn, and the question vanishes before they
answer. The missing row suggests that the session was deleted.

## Details

While the order is held, `display` (`crates/gui/farhelm-gui/src/session_list/hold.rs:380-392`) draws only held rows that
the current listing still contains. The helm serves only sessions that match the filter
(`crates/farhelm-helm/src/store.rs:2478-2499`), so a session that merely stopped matching looks like one that was
deleted. `hold.rs`'s docs give the reason for removing rows at once: "a deleted session must not stay clickable".

Clicking a waiting session sends the signal that clears its blocked mark
(`crates/gui/farhelm-gui/src/session_list/selection.rs`, `switch_to` and `attend`). A question that Farhelm detected on
the screen behaves differently and stays under Waiting until it is answered.

A session's menu, and the questions asked from it, hang from the row's menu button
(`crates/gui/farhelm-gui/src/session_list/menu.rs`, `ask_about_row`, about 650-697) and close when that button is no
longer drawn (`crates/gui/farhelm-gui/src/layers.rs`, module docs). The question's subject was meant to survive exactly
this, since a filtered list does not prove that a session is gone, but the anchor closes it anyway. Rename is a centered
dialog and stays.

Verify by pushing a filtered listing without the row, once with the pointer over the list and once with the row's Delete
question open.

A fix keeps a row that only stopped matching in its place until the hold ends or its menu or question closes, and
removes at once only sessions known to be gone. A menu opened from the keyboard has no pointer hold, so it needs to be
covered separately. The app no longer receives such a row from the helm, so it has to keep the last one it had. Keeping
the open session listed under Waiting would be a further step.

Confidence: confirmed from source, not run; how often it happens was not measured. Suggested bucket: `other`. All shows
everything and nothing is lost, although it spoils the Waiting filter's main use for blocked agents.

Possible cover: R-691HH (`CONTRACT/session-list.md`) removes a vanished session at once, for a reason that covers
deleted sessions only. R-2805S (`CONTRACT/keyboard-focus.md`) and R-GQ2XD close an anchored question with its anchor and
do not mention filters. `stop-confirm-silent-when-filter-hides-row.md` is the counterpart in which a centered Stop
question stays open and its answer does nothing.

This comes from the whole-product user-experience review. One reviewer reported the moving rows and another the closing
question.
