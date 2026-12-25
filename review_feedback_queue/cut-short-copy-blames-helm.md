# When a host drops while a file's contents are being copied, the message blames the helm

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When a remote host drops while the contents of a file are being copied, the user reads "Copy failed: the connection to
the helm was lost: ...". The helm runs inside the app and is fine. It was the host that went away.

## Details

Bucket: `other`. A misleading error message on an uncommon failure.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, which added this to
`lost-transfer-error-shows-loopback-url.md`. That finding's own fix has landed since: the message no longer names an
internal address, and it gives the underlying cause. It still blames the wrong connection, so this part stays open under
a name of its own.

A contents copy is relayed as a stream after its headers are sent, so a failure on the host can only end the body early
(`crates/farhelm-helm/src/downloads.rs`, `download_file`). `read_capped` in
`crates/farhelm-helm-client/src/transfers.rs` turns that into `TransferError::Lost`, whose text names the helm, and
`crates/gui/farhelm-gui/src/terminal/files/copy.rs` shows it unchanged. A save is not affected, because the helm
finishes it before answering and passes the host's reason on.

Fix: for a copy whose body ends early after a success status, say that the file could not be read to the end, that the
host may have disconnected, and that the user can try again. Keep the library's text for the log. `R-0GZCQ` asks for a
concrete, actionable error.

Confidence: confirmed from source that a cut-short copy gets this sentence; nothing was run.
