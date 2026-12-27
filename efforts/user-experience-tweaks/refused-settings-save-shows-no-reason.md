# A refused Settings save can show its reason out of view, so Save seems to do nothing

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A first-time user opens Notifications, turns on Enable ntfy alerts and presses Save in the footer. The save is refused
because there is no topic yet, but that sentence is drawn in the last row of the last card, below the visible part of
the page. The user sees the switch on and Save still offered, and presses it again.

The same happens for a change to the Blocked agents card higher up, for equal quiet hours and for a bad server address.
On Checkouts it is worse: a refused save also throws the edit away, so Save disappears and the page can look as if
nothing was ever typed.

## Details

`SettingsDialog::edit_finished` (`crates/gui/farhelm-gui/src/settings/editing.rs:909`) calls `reveal_edit_failure` for
every refused save, and that only switches to the right section. It scrolls to the refusal only when the save came from
closing Settings (`if close { self.scroll_to_close_refusal(..) }`, 930). The ntfy refusal and the busy line are children
of the `test` row, the last row of the ntfy card (`crates/gui/farhelm-gui/src/settings/ntfy.rs:1474`), and that card
ends the page (`crates/gui/farhelm-gui/src/settings.rs`, the `Section::Notifications` body, about 1960). The dialog is
at most 780 pixels high.

The same defect was already fixed for closing: the test
`a_refused_checkout_command_is_scrolled_into_view_when_it_stops_a_close` says that the refusal "used to be out of view,
and nothing on screen said why Settings stayed open". A refused checkout save discards the edit in `save_answered`
(`settings/checkout_field.rs`, about 534).

Fix: scroll to the refusal for a page Save as well, unless the user has moved on, or draw it in a pinned place above the
footer. `refused-page-save-steals-page-and-focus.md` changes the same function for a user who did move on, so the two
fixes should be made together.

Confidence: confirmed from source for the missing scroll. That the line is below the visible part at the default size is
likely, from the length of the page, and was not rendered. Suggested bucket: `high`, because a common first setup step
fails with no visible reason; borderline, since scrolling reaches the message.

Possible cover: R-FCTN5 (`crates/gui/farhelm-gui/src/settings/INTERNALS.md`) speaks only of closing. The filter "Dialog
explanations out of view but reachable by scrolling" needs an unusually large content or small window, which this does
not. `approval-refusal-reason-below-fold.md` is the same kind of problem in another dialog; the maintainer decided on
2026-12-24 to fix that kind.

This came from the whole-product user-experience review of Farhelm at the reviewed commit, which read source,
specification and docs and ran nothing. Current main at the time of recording still has it.

On Checkouts, a user who mistypes the folder, scrolls down to write a post-clone command and presses Save twice is told
that the second save worked. That one saved only the command, and new checkouts go on using the old folder. The refused
field drops its draft (`crates/gui/farhelm-gui/src/settings/checkout_field.rs:534-541`), so `page_answers`
(`settings/editing.rs:757-770`) finds no edit and removes Discard and Save as after a success. The lost draft itself is
recorded in `refused-checkout-save-erases-typed-text.md`.

## Follow-up

Reveal the error on ordinary Save if the user stayed, and when opening a page marked red. Avoid moving focus or
scrolling a different page after the user moved on. The checkout draft itself needs a separate fix.
