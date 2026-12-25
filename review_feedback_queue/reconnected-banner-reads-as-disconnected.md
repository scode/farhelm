# After reconnecting, a lasting banner says the connection is lost

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The window loses its connection to the part of the app that manages sessions, says "Reconnecting to the helm…", and
recovers. Only then a banner appears: "Lost connection to the helm. Anything you did right before may or may not have
gone through." It stays until dismissed and never says that the connection is back. Someone who looked away sees just
the banner, takes it for the current state, and waits or quits and reopens.

## Details

The notice is posted only when the window has recovered (`crates/gui/farhelm-gui/src/session.rs:248-250`, with
`recovered` set in `set_state` at about line 581), so its first sentence is never the current state. The words are in
`crates/gui/farhelm-gui/src/notices.rs:66-70`. The banner offers only Dismiss and nothing withdraws it (`banner`,
`crates/gui/farhelm-gui/src/main_view.rs`, about line 618).

Fix: name the present state, for example "Farhelm reconnected after losing its connection. Anything you did just before
may not have gone through, and open dialogs were closed."

Suggested bucket: `other`. Confidence: confirmed from source. Unverified: how often an ordinary user's connection
breaks, since the helm runs inside the app.

Possible cover: R-SWM7Z (`CONTRACT/helm-connection.md`) specifies this exact text and does not consider that it can be
read as the present state, so the fix changes that rule. `connection-screens-silent-to-screen-readers.md` covers the
same banner being silent to screen readers.

This comes from the whole-product user-experience review at the reviewed commit, by source reading. Nothing was built or
run.
