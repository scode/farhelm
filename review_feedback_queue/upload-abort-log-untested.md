# No test checks the log line for an aborted upload, though one says it does

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Someone diagnosing a failed paste relies on the log line written when an upload is aborted. The test that promises to
protect that line exercises a different failure, so the line could lose its identifiers or disappear unnoticed.

## Details

Bucket: `other`. Test gap only: the product code is correct today, and test defects are `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-agents-2/f3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/attachment_uploads.rs:2371`.

`the_transfer_trail_carries_identifiers_and_byte_counts` documents 'begin, publish, and abort events carrying the
session, the transfer id, the channel, and byte counts' and says in the body that its second transfer covers
begin/abort. That transfer declares 4096 bytes, sends 8 and COMMITS, so it logs 'attachment upload failed at commit'
(`commit_upload` in `crates/farhelm-supervisor/src/service/uploads.rs`), not 'attachment upload aborted'
(`uploads.rs:777`, `fail_upload`), which every stall, disk failure, oversize and Delete goes through. A search for the
string 'attachment upload aborted' under crates/ finds only the product line, so no test pins it. For the published
event the test does not check channel, and for the commit failure it checks neither transfer nor channel, though the doc
names all of them. The content check covers only events whose message starts with 'attachment upload', while the comment
above it says 'any event'; a leak in another event's field (the staging-cleanup warnings, for example) would pass.

Fix: add a transfer ended by a stall or an over-long chunk and check the aborted event's session, transfer, channel,
`received_bytes` and `declared_bytes`; check the content against all events of the snapshot.

Reviewer's suggested bucket: other (test gap; the shipped log lines carry the fields today).

Confidence: confirmed from source.

Possible cover: R-X0VQ2 (`enforced_by`: review) does not name this test, so the spec does not depend on it.
