# Session tracking skips recordings in progress and misses renames and deletion evidence

Reviewed commit: 184406a42e4f68bcf4e44d484be29855c9f8370c

## TLDR

A recording can name an old title after its session is deleted. When deletion happens during upload, the option to send
elsewhere may be missing.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `speech-2/l3` at `crates/gui/farhelm-gui/src/voice/notice.rs:334-350`.

Under crates/gui/farhelm-gui/src/, voice/controller.rs:513-547,860-867 snapshots the title on press.
voice/notice.rs:334-350 follows only waiting entries. voice/recordings.rs:97-102,596-614 excludes open recordings and,
since #6217, uploading ones. Compare R-37E83 and R-3J7J9. Trace a rename while talking followed by deletion before
stopping. The row is gone before the title can refresh. Likewise a complete list removing a session during an upload
followed by a filtered list before failure drops the proof. sending at :297-305 only refreshes title for a new
destination. Track metadata for all undelivered recordings independently of banner eligibility, including the pending
capture subject. Check by extending the deletion test to move rename before stopping and removal before upload settles.

Suggested bucket: other, misleading identification or delayed recovery until the next complete listing.

Confidence: confirmed by source only.

Possible cover: none

Proposed drop: none
