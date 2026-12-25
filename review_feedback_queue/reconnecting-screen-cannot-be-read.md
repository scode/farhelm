# While a host is away, its session's last screen is too dark to read and cannot be scrolled or copied

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A remote machine reboots, or the user is on a train without a connection. They open the session to reread or copy the
agent's last message, such as a command to run elsewhere. The text is in the app, but it is dark gray on nearly black
under a card. The wheel does nothing, a drag selects nothing, and Select All and Copy do nothing. They cannot get at an
answer that Farhelm already has.

## Details

Confidence: confirmed from source for the veil and the blocked actions. The contrast is calculated and not observed.
Suggested bucket: `other`. The content is back when the host is.

While the card for an unreachable host shows, the pane makes the terminals inert
(`crates/gui/farhelm-gui/src/session_pane.rs:628-630`). An inert terminal keeps its screen and scrollback
(`crates/gui/farhelm-gui/src/terminal/attached.rs:759-790`), but its grid registers no keys and no actions
(`crates/gui/farhelm-gui/src/terminal/attached.rs:2494-2505`), and `inert_scrim`
(`crates/gui/farhelm-gui/src/terminal/chrome.rs:402-412`) takes every press, hover and wheel turn. The veil is
`0x000000d1`, 82 percent black, in both themes (`crates/gui/farhelm-gui/src/theme.rs`, `scrim`). White text on the
terminal's ground falls to a contrast of about 1.5 to 1 under it.

The card for a dropped stream ("Session unavailable — reconnecting") uses the same veil, so the text is just as dark
there, but its veil lets the pointer through (`crates/gui/farhelm-gui/src/terminal/chrome.rs:299-321`) and scrolling
still works.

The test `an_inert_terminal_is_dimmed_and_sends_nothing` (`attached/tests.rs:8681`) pins that nothing can be selected.
The purpose is that nothing may reach a program the user cannot see answering. Scrolling, selecting and copying send the
program nothing.

A session first opened while its host is away has no terminal at all (R-WHJ9X). That is a separate, specified case.

Fix: lighten the veil so that the text can be read, and keep local scrolling, selection and copying working beneath the
card while program input stays refused.

Possible cover: R-WHJ9X (`CONTRACT/session-view.md`) says that the terminal stays "dimmed and inert beneath the card,
clearly not live". It specifies this without a reason and does not say that losing the text is accepted.

This came from the whole-product user-experience review, by source reading only.
