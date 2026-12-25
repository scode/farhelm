# When a file transfer's connection breaks, the error shows an internal address and no cause

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a file transfer's connection breaks, the message reads like 'the connection to the helm was lost: error sending
request for url (http://127.0.0.1:51234/api/sessions/...)'. It shows an internal address and never says what went wrong,
such as a refused or reset connection.

## Details

Bucket: `other`. A poor error message on an uncommon failure.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-client-crate-2/f3`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: The consequence is an imprecise error message, but a transfer that a host's failed read
cuts short is not clearly one of the filter's rare triggers, so it is kept. (review_feedback_queue/FILTER.md, "Rare,
self-correcting glitches and imprecise diagnostics")

Location: `crates/farhelm-helm-client/src/transfers.rs:595`.

`send_failed` (`transfers.rs:592-600`) and `read_capped` (`transfers.rs:666-670`) keep only `reqwest::Error`'s
`to_string()`. In the locked reqwest 0.13.5 (`src/error.rs:257-305`) Display prints a fixed phrase per kind plus
`for url (...)` with the URL and does not print the source error, so the cause is dropped and the URL is kept. The GUI
shows that text: `crates/gui/farhelm-gui/src/terminal/attachments.rs` `failure_line` ('other => other.to_string()'),
`crates/gui/farhelm-gui/src/terminal/files.rs:375-381` (hover, download, copy),
`crates/gui/farhelm-gui/src/settings/transfer.rs` reason() (export, inspect, import). Routes: the helm ends a relayed
copy early when the host read fails (documented at `transfers.rs:211-212`), which arrives as Lost through `read_capped`;
an upload the helm refuses before reading its body may arrive as Lost (NOTE at `transfers.rs:149-152`).
`CONTRACT/global.md` R-0GZCQ requires 'a concrete, actionable error'. The helm's own HTTP callers already do this
correctly with `error.without_url()` and the source chain (`crates/farhelm-helm/src/ntfy.rs:1078`,
`provisioning/release_payloads.rs:237`, `tensorlake/http.rs:154`). Every GUI test feeds invented text such as
'connection reset' (`attachments/tests.rs:1110`, `files/tests.rs:783`), and the client's own tests only match the
variant, so nothing checks the real words. No credential is in the URL (it travels in a header).

Verify: read the two functions and reqwest's Display.

Fix: strip the URL and join the source chain in one helper; assert in `transfers/tests.rs` that the text has no
'http://' and names the cause.

Confidence: confirmed from source; the exact shown text was not observed at runtime.

Possible cover: none.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds this. The same sentence also
blames the wrong connection. When a remote host drops while the contents of a file are being copied, the user reads
"Copy failed: the connection to the helm was lost: error decoding response body". The helm runs inside the app and is
fine; it was the host that went away. Removing the address and adding the underlying causes leaves that part wrong.

A contents copy is relayed as a stream after its headers are sent, so a failure on the host can only end the body early
(`crates/farhelm-helm/src/downloads.rs`, `download_file`). `read_capped`
(`crates/farhelm-helm-client/src/transfers.rs:669`) turns that into `TransferError::Lost`, whose text (`:114`) names the
helm, and `crates/gui/farhelm-gui/src/terminal/files/copy.rs:285` shows it unchanged. A save is not affected, because
the helm finishes it before answering and passes the host's reason on.

Fix: for a copy whose body ends early after a success status, say that the file could not be read to the end, that the
host may have disconnected, and that the user can try again. Keep the library's text for the log. R-0GZCQ asks for a
concrete, actionable error. Confirmed from source that a cut-short copy gets this sentence; nothing was run.
