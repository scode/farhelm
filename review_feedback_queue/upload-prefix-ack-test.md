# The declared-size test can now pass without writing the allowed prefix

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The upload test can miss a failure to handle excess bytes after a successful write. Current production code checks the
cumulative size.

## Details

### Source from `uploads/l4`

Change under review: b5d0e64386c7e21b105004acfb8845b9833a8ced

Location: `crates/farhelm/tests/e2e/attachment_uploads.rs:494-529`

Source only. In crates/farhelm/tests/e2e/attachment_uploads.rs:514-519 the two short frames follow each other without
reading the asserted first acknowledgement. Lines 207-224 send data and skip acks when reading outcomes. Before this
change each frame was processed separately. Now crates/farhelm-proto/src/tcp_relay.rs:78-90 can hand both to
crates/farhelm-supervisor/src/service/uploads.rs:670-685 as one 64-byte write candidate against an 8-byte declaration.
This can pass by rejecting the first write with zero prior bytes, like attachment_uploads.rs:2427-2437. Wait for
UploadAck on channel 1 with received 8 before sending the excess, and check the write seam if asserting that excess
never reaches storage.

Suggested bucket: other, regression coverage only.

Confidence: confirmed by source, schedule-dependent path, no runtime observation.

Possible cover: none

Proposed drop: none Additional verification. crates/farhelm/tests/e2e/harness/raw_peer.rs:69-74 only writes the frame.
To distinguish a cumulative check from checking each write in isolation, use a one-byte excess after receiving the
eight-byte ack. The current 56-byte excess exceeds the entire declaration even in isolation.
