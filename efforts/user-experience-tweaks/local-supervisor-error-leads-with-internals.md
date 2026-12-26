# When Farhelm's own background process is down, the row opens with raw error text above the useful sentence

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When the background process on the user's own computer has died, the computer's row in Hosts opens by itself to explain.
The first thing it shows is a string in quotation marks that says three times that a supervisor is not running, with a
socket path and "Connection refused (os error 111)". Below that comes the only useful sentence, which is to quit and
reopen Farhelm. The status beside the name says "Unreachable, retrying", which suggests that waiting will help, although
retrying never starts the process.

## Details

Suggested bucket: `other`. The remedy is on the screen. It is slow to find.

The evidence for the local cause is drawn at `crates/gui/farhelm-gui/src/hosts/identity/phase.rs:507-513`. It prints the
helm's error text and falls back to the plain sentence "No supervisor is running on this machine" only when that text is
blank. The quotation marks come from the Debug formatting in `peer_text` (`crates/farhelm-helm/src/manager.rs:828-851`).
The remedy is at `crates/gui/farhelm-gui/src/hosts/identity/phase.rs:699-701`. A GUI test named
`the_local_host_without_a_supervisor_opens_its_row_to_say_what_to_do` pins the text and its order.

Fix: for this known cause, use a plain sentence in place of the raw text, put the remedy first, and leave the raw error
to the Details view and Copy. Consider status words that do not promise a retry will help.

Confidence: confirmed from source and its test.

Possible cover: R-8E43S says that any detail the helm gives "is shown as evidence, never as the instruction". It
requires evidence and does not ask for the raw form or for its place above the remedy. The quoting of remote SSH errors
is a separate item from the same review.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
