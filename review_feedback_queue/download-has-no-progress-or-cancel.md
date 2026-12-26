# Copying names no file, and a file read can wait indefinitely

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The status line says "Copying…" without naming the file. A read from a stalled network mount can wait indefinitely while
the connection to the host stays up.

## Details

A contents copy still shows "Copying…" in `crates/gui/farhelm-gui/src/terminal/files/copy.rs`. The user has to remember
which file they clicked. The Downloads list covers saves only.

For both kinds of transfer, the supervisor's `stream` in `crates/farhelm-supervisor/src/service/downloads.rs` waits for
a file read without a deadline. A dead SSH connection ends the transfer. A stalled network mount needn't end it. The
user can cancel a save in Downloads, but there is no automatic timeout.

Confidence: confirmed from source. Suggested bucket: `other`. This came from the whole-product user-experience review at
`a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run in that review.
