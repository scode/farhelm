# A large upload refused partway can blame a lost connection instead of the full disk

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user drops a 200 MB archive on a remote session. The host's disk fills up after 40 MB, and the host says so. Farhelm
may still report "the connection to the helm was lost" and not mention the disk. The helm runs inside the app and is
fine. The user checks the network or restarts Farhelm, tries again, and gets the same answer.

## Details

The helm's upload handler answers as soon as the transfer fails (`crates/farhelm-helm/src/uploads.rs:242`, `:268`,
`:278`, `:339`, `:352`, and the refusals before the first byte at `:185-199`) and drops the rest of the request body
unread. The connection then closes while the client is still sending, and the client can meet the write error before it
reads the answer.

The client documents this: a note at `crates/farhelm-helm-client/src/transfers.rs:149` says that a large upload the helm
refuses early may come back as `TransferError::Lost`, depending on timing. The test
`an_early_refusal_of_a_large_upload_fails_truthfully_either_way` accepts both results.

`plans/queue/files-arrive-whole.md`, PR 6, makes the helm say for certain that a failed upload was not stored. That
message travels in the same answer and would be lost in the same way.

Fix: read and discard the rest of the body, up to a limit in time or size, before the answer is finished; or let the
client look for an early answer before it treats a write error as final. To verify, refuse a large upload partway many
times over loopback and count the lost answers; a single run proves little.

Confidence: likely. The race is confirmed from source and from the project's own note; how often the reason is lost is
not known. Suggested bucket: `other`, or `high` if it proves frequent.

Possible cover: none in the spec. R-0GZCQ asks for a concrete, actionable error. The internal address has since been
removed from this sentence (plan `config-transfer-is-safe`), which does not bring back the host's reason.

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.
