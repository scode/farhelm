# The over-long upload test does not check that the extra bytes were never written

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm must refuse upload data past the size the sender announced before saving any of it. The test that promises this
checks only that the upload ends with an error and leaves no file, so a change that saved the extra data first and then
gave up would go unnoticed.

## Details

Bucket: `other`. Test gap only: the product code is correct today, and test defects are `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-agents-2/f6`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/attachment_uploads.rs:506`.

`an_upload_past_its_declared_size_is_aborted_before_the_bytes_land` (its doc starts about line 490) says the sender is
stopped 'before those bytes are written' and that rejecting early keeps acks truthful and the disk bounded. The body
declares 8 bytes, sends 8 and then 56, and asserts UploadAborted, a reason containing '8', and no published or staged
file. It uses the default harness, so no filesystem seam counts or sizes the writes, and it reads the result through
`next_outcome`, which skips every UploadAck, so an ack of 64 against a declared 8 would be ignored too. Moving the
product's check (`crates/farhelm-supervisor/src/service/uploads.rs`, the `would_be` > size test in `upload_transfer`,
about line 547) to after `write_upload_chunk` would still abort and remove the staging file, and the test would pass.
The file is removed on abort either way, so the final directory check cannot tell the two apart. Searches for the abort
text ('sender is past that') and for 'past its declared' under crates/ found no other test of this branch; the ack test
`acks_are_cumulative_and_never_precede_the_write_they_claim` never sends past the declaration. The shipped order is
correct by source.

To verify: read the test body against the check's position.

Fix: use a seam that records written bytes and assert 8 in total, and assert that no ack exceeds 8.

Reviewer's suggested bucket: other. Test gap only; shipped code is correct.

Confidence: confirmed from source; nothing was run.

Possible cover: none known.
