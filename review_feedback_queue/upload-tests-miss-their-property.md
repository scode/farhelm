# Three end-to-end upload tests would pass if the property in their name broke

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing is wrong for users today. Three tests claim to protect upload safety properties but do not observe them, so a
later change could break a property with the suite still green.

## Details

Bucket: `other`. Test coverage only; the shipped code has all three properties by source reading.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-connection-2/f4`. Source and contract analysis only, unless the text says
otherwise.

The code these tests cover is crates/farhelm-supervisor/src/service/uploads.rs.

1. an_upload_past_its_declared_size_is_aborted_before_the_bytes_land (:507). The docs promise the excess chunk is
   stopped 'before those bytes are written'. It reads the result through next_outcome, which skips every UploadAck
   (:218), then checks for UploadAborted, a digit 8 in the reason and an empty directory. If the check at
   uploads.rs:545-565 ran after the write (and even after an ack for 64 bytes), the abort would still arrive and staging
   would still be cleaned. Fix: collect acks and assert none exceeds 8, or count seam writes.
2. a_commit_frees_neither_the_channel_nor_the_slot_until_the_transfer_ends (:1914). It checks the channel is refused and
   a second commit is refused while link is slow. It never opens transfers up to the admission bound of 8, so freeing
   the slot at commit would pass. Neither sibling covers it: the bound tests (:1152, :1996) never commit, and the
   supervisor unit test finished_upload_routes_are_bounded_and_live_ones_are_never_evicted (uploads.rs:2169) is about
   tombstone pruning. Fix: fill the other seven channels, commit one behind the slow link, assert a ninth begin is
   refused.
3. a_delete_cancels_and_waits_for_every_upload_of_its_session (:2141). After Delete returns it waits up to 20 s per
   message for both aborts and checks the session directory is gone. If abort_session_uploads (uploads.rs:1418-1448)
   signalled both and waited for neither, both aborts would still arrive, and the directory would still be gone because
   Delete renames it away. Cancelling every upload is checked; waiting is not. Fix: assert in a unit test that
   abort_session_uploads stays pending until every handle's finished sender drops.

How to verify: read each test against the mutation named above. None of these was run.

Confidence: confirmed by source reading.

Possible cover: none known.
