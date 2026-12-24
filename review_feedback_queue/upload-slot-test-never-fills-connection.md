# The test that a committed upload keeps its admission slot never checks the slot

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm limits how many uploads one connection may have running. The test that says it protects that limit while a
finished upload is still being saved never looks at the limit, so a change that let a client pile up unlimited
unfinished uploads would pass.

## Details

Bucket: `other`. Test gap only: the product code is correct today, and test defects are `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-agents-2/f1`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/attachment_uploads.rs:1911`.

`a_commit_frees_neither_the_channel_nor_the_slot_until_the_transfer_ends` (`attachment_uploads.rs`, doc and body from
about line 1900 to 1987) says 'A slot freed at commit lets a pipelining client hold unbounded transfers open'. Its body
opens ONE transfer, commits it with a slow link, then checks that a begin on the same channel is refused (that refusal
comes from `can_begin_stream`, `handlers.rs` `handle_begin_upload`, before the slot count is consulted), that a second
commit is refused, and that the channel becomes reusable. It never fills the connection to 8 uploads and never asks for
a ninth on a fresh channel while a committed one is publishing. The slot count is `ConnectionChannels::live_uploads`
(`crates/farhelm-supervisor/src/service/channels.rs:146-151`), which counts route.is_live(). Changing it to also exclude
route.answered (exactly the regression the doc describes) leaves this test green. The other two bound tests
(`begin_upload_refuses_a_bad_channel_and_an_over_full_connection`, `the_upload_admission_bound_is_per_connection`) use
only uncommitted transfers, so they stay green too; the unit test
`finished_upload_routes_are_bounded_and_live_ones_are_never_evicted` concerns tombstone eviction. Verified by source
reading; no mutation was run.

Fix: with the gated or slow link seam, commit one of eight open transfers and assert a ninth begin on an unused channel
is refused with the in-flight message until the commit's outcome arrives.

Reviewer's suggested bucket: other (test coverage gap; shipped code is correct today).

Confidence: confirmed from source.

Possible cover: none known.
