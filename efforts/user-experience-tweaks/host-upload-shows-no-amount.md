# Uploading Farhelm to a slow host shows no amount, although Farhelm knows it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Copying Farhelm to a host moves tens of megabytes. On a slow link that takes many minutes, during which the row shows
the step's name and a clock. The user cannot tell whether it is nearly done or barely moving, and may quit, after which
the copy starts from the beginning.

## Details

`capture_transfer_child` (`crates/farhelm-helm/src/provisioning/backend.rs:2536-2616`) receives the size of the file on
the host at short intervals and knows the total, but uses both only to notice a stall. The pushed step has a status and
a message and no amount, and `crates/gui/farhelm-gui/src/hosts/progress.rs` draws the count, the step's name and the
elapsed time.

Verify: follow `observed_bytes`; it never leaves the function. Fix: put the received and total sizes into the running
step's message, for example '12 of 48 MB', at a bounded rate.

Suggested bucket: `other`, because it is an annoyance of slow links only.

Confidence: Confirmed from source.

Possible cover: R-CTVMY makes the upload its own step so that the user can tell a transfer is under way, and R-0JGEP
lists what the row shows. Neither mentions an amount. `release-download-shows-no-progress.md` covers the download to the
user's own computer, and its plan adds only a name.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
