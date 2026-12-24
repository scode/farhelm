# The empty-chunk flood test sends too slowly to catch a starved upload deadline

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm must give up on an upload that only sends empty messages. The test claims to cover a sender that keeps the queue
permanently busy, but it sends slowly enough that the queue is idle almost all the time, so an upload that such a sender
could keep open forever would not be noticed.

## Details

Bucket: `other`. Test gap only: the product code is correct today, and test defects are `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-agents-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/attachment_uploads.rs:2027`.

`an_empty_chunk_flood_does_not_defeat_the_stall_timeout` documents the defect as 'a select that served whatever command
was ready before checking an expired deadline would serve them forever'. The product protects against it by polling the
deadline before commands.recv() in a biased select (`crates/farhelm-supervisor/src/service/uploads.rs`,
`upload_transfer`, the comment beginning 'The order of these three branches is the stall contract'). The test's sender
writes one empty chunk and then sleeps 50 ms, 60 times. Handling an empty chunk takes far less than 50 ms, so the
transfer task is normally parked in the select with no command ready; when the 300 ms deadline expires the `sleep_until`
branch fires whichever order the branches are in. Swapping the branches therefore leaves the test green. What it does
catch is the separate regression of an empty chunk re-arming the deadline (the abort must arrive while chunks are still
being sent), so it is not vacuous, only short of its stated claim. A search of `uploads.rs` found no unit test for the
ordering (the only UPLOAD_ABORT_REASON_STALLED uses under crates/farhelm-supervisor/src/service are the product line
itself). Verified by source reading; no mutation was run.

Fix: drive `upload_transfer` directly with a command queue kept non-empty past the deadline (paused time), or send the
empty chunks without pacing from a task that keeps the queue full.

Reviewer's suggested bucket: other (test cannot fail for its stated reason; shipped ordering is correct).

Confidence: confirmed from source for the ordering argument.

Possible cover: none known.
