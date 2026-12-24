# No test would notice if the supervisor ignored a cancelled download

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

when a user cancels a file download, the host is supposed to stop reading the file. The test that says it proves this
only checks that a second download can start, which works whether or not the first one stopped. If cancelling broke,
each cancelled download would keep its file open and its reader parked on the host until the connection ended, and the
tests would stay green.

## Details

Bucket: `other`. Test gap only: the product code is correct today, and test defects are `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-agents-3/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/file_downloads.rs:118`.

`paused_download_allows_control_and_abort_allows_a_fresh_read` documents that 'Abort cancels that parked read and ends
that read, so the same connection can start another read on a fresh channel' (`file_downloads.rs:61-63`). After
AbortDownload for channel 7 (118) it starts channel 8 and expects DownloadStarted (120-128). Admission of a new channel
depends only on that channel being unused: `ConnectionChannels::can_begin_stream`
(`crates/farhelm-supervisor/src/service/channels.rs:122-128`) has no limit on running downloads, and each download is
its own task (`service/downloads.rs` start). So the second start succeeds with channel 7 still parked in stream's
unbounded credit wait. `queued_download_bytes_cannot_enter_a_reused_channel` also cannot tell: reuse of channel 7 is
refused because `download_ids` keeps the reservation, abort or not, and it accepts a DownloadEnded for 7. A search for
AbortDownload and `abort_download` finds no other supervisor-side test; the helm tests only check that the message is
sent. The product code itself looks correct: `abort_download` drops the route, whose Drop aborts the task. Verify by
reading, or by making `abort_download` a no-op in a scratch copy and running the file.

Fix: after the abort, send DownloadAck for channel 7 and assert that no further data or DownloadEnded arrives for it
before a later correlated reply; or unit-test that the route's task finishes after `abort_download`.

Reviewer's suggested bucket: other. Test gap over a cleanup path; no product defect found.

Confidence: confirmed from source; not executed.

Possible cover: R-99B7G (`crates/farhelm-helm/src/client/CONTRACT.md`) cites this test, but for queue priority, which it
does check.
