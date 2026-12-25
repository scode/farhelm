# A failed update check doesn't say why it failed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user presses Check for updates and sees `Check failed`. The hover says that Farhelm couldn't check get.farhelm.io
for the latest release. It says the same for no network, a proxy that refuses the address, a certificate problem and a
broken answer. The user's browser works, so they don't know whether to look at Farhelm, the site or their network.

## Details

The request's error carries the cause, but the updater writes it only to its log and returns one fixed sentence
(`crates/farhelm-desktop/src/updater.rs:1127-1132`). An app opened from the Dock has no log that the user could open. A
failed install, by contrast, does show its cause.

To verify, read that block.

Fix: add a short form of the cause and what to try, for example that the site could not be found, so check your
connection, or that it answered HTTP 403, possibly from a proxy. The cause can contain text from outside, so escape and
shorten it as the other messages do.

Confidence: confirmed from source.

Suggested bucket: `other`. Being offline is easy to guess, and automatic checks try again.

Possible cover: R-0GZCQ asks for concrete, actionable errors. R-M0TFZ says that the reason is in the hover, which today
is only that the check failed.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
