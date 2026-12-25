# A fault in this computer's background service keeps the whole app closed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Many users run most of their agents on remote machines. If the background service on their own computer has a problem
when Farhelm starts, Farhelm shows an alert and quits, and every remote session is out of reach as well. Had the same
service failed a minute later, the window would have stayed open and shown only this computer as unavailable, with the
actions that repair it.

## Details

`DesktopBootstrap::start` waits for this computer's connection and returns its error
(`crates/farhelm-desktop/src/lib.rs:786-791`), which `run` turns into an alert and an exit (`:220`). It gives up at once
on a different protocol version, on mismatched databases and on an unverified identity (`local_supervisor_refusal`,
`:1611-1676`), and after 30 seconds on anything else. The part that talks to remote hosts is already running by then.

The window has words for these states (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:699-716`) and offers Adopt by
state and not by kind of host (`crates/gui/farhelm-gui/src/hosts/offers.rs:345-360`).

Failures before the helm starts (`crates/farhelm-desktop/src/lib.rs:1469-1478`, `:1528-1543`) have the same effect and
would need the helm to start without a local service.

To verify, read that order. The plan `app-starts-and-explains`, PR 4, lets the window open in one such state, when
another Farhelm manages this computer. The others keep refusing.

Fix: once the helm is ready, open the window in every such state, and show this computer as failed with the text that
the alert has today as the reason. Keep the alert for a helm that can't start.

Confidence: confirmed from source that these states end the app and that the window can present them. Whether Adopt
works for this computer was not checked.

Suggested bucket: `high`. Severe when it happens, and rare. The sessions keep running, so it is not `highest`.

Possible cover: R-QG9WJ and R-BXZMA say that the app starts or reuses a local service, not that it must refuse without
one. The comment above `local_supervisor_refusal` records that the maintainer chose a clear message over more machinery
for mismatched databases. It does not discuss losing the remote hosts.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
