# If the window reconnects to its helm, text typed in an open dialog is lost without a word

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user is writing a long first prompt in New session, a template or a feedback message when the window loses its
connection to the part of the app that manages sessions. The dialog closes and the window says "Reconnecting to the
helm…". When it returns, a banner says that anything done right before may not have gone through. It does not say that
the text is gone, and opening the dialog again shows it empty. How often this happens in ordinary use is not known.

## Details

Each break retires the window's state and calls `layers::close_all` (`crates/gui/farhelm-gui/src/session.rs:243`), which
closes dialogs without their unsaved-changes question. Nothing keeps the typed text. The banner's words are in
`crates/gui/farhelm-gui/src/notices.rs:66-70`. The code closes dialogs because they would cover the window's Take back
and Retry buttons. That explains the closing and leaves open why the text is discarded. The test is
`a_reset_closes_open_dialogs_so_take_back_stays_reachable` (`crates/gui/farhelm-gui/src/session_tests.rs`).

Unverified premise: an ordinary cause. The helm runs inside the app, so a network drop does not break this connection.
The client gives up after 30 seconds without an answer (`crates/farhelm-helm-client/src/channel.rs:75`) and the helm
after 10 seconds of a stuck write (`crates/farhelm-helm/src/ui_channel.rs:103`), which a stalled or overloaded machine
could reach. R-PT9X1 names "a machine that slept" as a cause, but both ends sleep together and their timers may pause,
so that needs a trial. The log line "the UI channel's watchdog fired" would show it.

Fix: keep the launcher's, the template editor's and the feedback form's text across the reset and offer it again. At the
least, say in the notice that an open dialog was closed and its text lost.

Suggested bucket: `other`. It would be `high` if sleep or load proves to trigger it. Unsaved form input does not count
as user-owned work. Confidence: the loss is confirmed from source and a test; its frequency is not known.

Possible cover: R-KD04V (`CONTRACT/helm-connection.md`) says that half-typed launcher drafts "are lost and never
replayed, restored or merged back", with "The user redoes what was lost" as its whole explanation. The filter "Harm
whose route is not established in shipped code" may also apply. The banner's own wording is recorded in
`reconnected-banner-reads-as-disconnected.md`.

This comes from the whole-product user-experience review at the reviewed commit, by source reading. Nothing was built or
run.
