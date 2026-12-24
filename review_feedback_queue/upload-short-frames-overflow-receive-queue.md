# Uploads of about 4 MB or more can fail when the session host's disk pauses

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Pasting or dropping a file of a few megabytes or more into a session can fail with 'this connection queued more upload
data than it could be credited for', although the app, the network and the disk are all healthy, if the session host's
disk is briefly slower than the sender. Nothing is published; the user has to try again, and on a host whose disk stays
slower than the link it can keep failing.

## Details

Bucket: `other`. The upload fails visibly, nothing is published and it can be retried. It would move to high if a
measurement shows that this is common on ordinary hosts; how often it happens is not established.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-client-2/f1`, `e2e-agents-2/l3`. Source and contract analysis only, unless
the text says otherwise.

Coverage check when recorded: R-WNJAK describes the 129-frame queue but does not accept failing a transfer made of
shorter frames. R-30A29 and R-YX8B6 point the other way. (crates/farhelm-helm/src/client/INTERNALS.md R-WNJAK;
crates/farhelm-proto/CONTRACT.md R-30A29, R-YX8B6)

Location: `crates/farhelm-helm/src/client.rs:4611`.

Sender side: `UploadGuard::wait_for_credit` (`crates/farhelm-helm/src/client.rs:4611-4650`) admits a chunk while sent -
received + chunk <= `UPLOAD_WINDOW_BYTES` (4 MiB). It counts bytes only, not frames. Receiver side: the per-upload queue
holds ceil(4 MiB / 32 KiB) + 1 = 129 frames (`crates/farhelm-supervisor/src/service/uploads.rs:39-54`), and the
connection reader answers a full queue by ending the transfer
(`crates/farhelm-supervisor/src/service/connection.rs:438-452`). The constant's own comment says a sender that respects
the window with small chunks can fill the queue and that this is legal. A chunk is acknowledged only after its disk
write returns (`uploads.rs:601-633`), so frames accumulate for as long as a write is slow.

The shipped relay does send short frames. `upload_attachment` (`crates/farhelm-helm/src/uploads.rs:216-236`) flushes
whatever partial frame it holds whenever `body.next().now_or_never()` returns nothing. hyper 1.12.0's HTTP/1 dispatcher
hands the handler one body item at a time and must be polled again before the next exists (its
`src/proto/h1/dispatch.rs` `poll_read`: body.poll_ready is Pending while the previous item is unconsumed), and the
handler runs inside that same connection task. Its body channel holds one item (`State.item` in its `src/body/chan.rs`
is an Option). So after each item the next poll finds nothing and the remainder is flushed: coalescing across body items
does not happen, and every item whose size is not a multiple of 32 KiB ends in a short frame. Item sizes are socket read
sizes (an adaptive buffer from 8 KiB up to 417,792 bytes), not the client's 64 KiB writes. Arithmetic: a full 4 MiB
window fits the queue only if frames average about 32 KiB. Even at the largest read size (12 full frames plus one of
24,576 bytes) 130 frames can be in flight, which only just fits (129 queued plus one being written); smaller unaligned
reads exceed it, e.g. 48 KiB items give 24 KiB average frames and about 170 in flight.

The helm's own coalescing test (`uploads.rs`, irregular body pieces) uses an always-ready body stream, so it does not
exercise this path. `client.rs` tests for the window
(`send_upload_chunk_stalls_at_the_credit_window_then_progresses_after_an_ack`) send only full-size frames.

Route: attach, paste or drop a file over about 4 MB in the desktop app -> POST /api/sessions/{id}/attachments ->
`begin_upload` and `send_upload_chunk` -> supervisor queue overflow during a slow write -> UploadAborted, whose reason
the helm returns verbatim as a 500.

How to verify: a supervisor upload test whose disk seam holds the first write, fed 130+ frames of a few KiB inside the
byte window, shows the abort; a helm relay test over a real HTTP connection shows the frame sizes.

Fix: bound unacknowledged frames as well as bytes in the sender, or bound the supervisor's queue by bytes, or make the
relay hold a partial frame until a short deadline instead of flushing after every item.

Confidence: likely. Established from source: the byte/frame mismatch, the abort, and the per-item flush. Unverified
premise: the read sizes seen on loopback in practice and how often a disk pause is long enough to queue 129 frames;
nothing was executed.

Possible cover: R-WNJAK (`crates/farhelm-helm/src/client/INTERNALS.md`) sets the queue depth as ceil(window / chunk) + 1
and describes it as 'about 4 MiB of full-sized payload'; it does not accept failing a transfer made of shorter frames.
R-30A29 (`crates/farhelm-proto/CONTRACT.md`) says the opposite in effect: smaller chunks raise the number of frames and
acks per window without changing its byte credit. R-YX8B6 there says uploads are rechunked independent of HTTP body
boundaries, which the per-item flush also fails to do.

Uploads are the only stream with this gap: tunnel relays bound their inbox by bytes whatever the frame count, and their
module says why, 'a byte window must not become a file-transfer frame limit just because file transfers normally fill
their frames' (`crates/farhelm-proto/src/tcp_relay.rs:1-5`, push at 51-73). That is a ready model for the
supervisor-side fix. R-YX8B6's upload half is enforced only by
`send_upload_chunk_rechunks_a_single_buffer_at_upload_chunk_bytes`, which passes one buffer straight to the client, so
no test checks that uploads are independent of HTTP body boundaries.

Nothing else limits the number of outstanding frames. The helm has one frame count, `UPLOAD_ENQUEUE_FRAMES` = 4
(`crates/farhelm-helm/src/client.rs:206-231`), but its permit comes back once the frame is written to the transport, not
once the supervisor has acknowledged it. The supervisor's read loop never waits for the disk, so it doesn't slow the
sender either. The wire rule sets no minimum frame size and no frame count: R-YQ1ZW (`crates/farhelm-proto/CONTRACT.md`)
allows 'at most 32 KiB per frame and a 4 MiB byte-credit window'. The helm follows it, so the supervisor aborts a
transfer that kept the rules. R-61HN9 (`crates/farhelm-supervisor/src/service/CONTRACT.md`) promises that 'a large file
costs time, not memory', which this also contradicts.

The commit has the same problem: `handle_commit_upload` (`crates/farhelm-supervisor/src/service/handlers.rs`,
about 2861) refuses it with the same message when the queue is full. A single chunk write may take up to
`upload_disk_stage` before it counts as failed, so slowness that is meant to be tolerated can fill the queue first.

The helm's burst test (`client.rs:9174`) also sends only full-size frames, and the supervisor test that uses this queue
(`uploads.rs:1607`) doesn't fill it. No test reaches the overflow.

For the fix, the supervisor could also merge small chunks into the queue's last entry. Counting frames only in the helm
would leave older helms exposed, so the supervisor's side is the better place.
