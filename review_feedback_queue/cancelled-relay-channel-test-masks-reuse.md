# The test that a cancelled tunnel channel is never reused passes without that protection

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing is wrong for users today. The test meant to prove that a closed tunnel's leftover data can never be mistaken for
a file transfer or terminal traffic would still pass if that protection stopped working, so a later mistake there could
go unnoticed by this test.

## Details

Bucket: `other`. Test gap only: the product code is correct today, and test defects are `other`. A unit test covers the
shared check in part.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-agents-3/f5`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/tcp_relays.rs:307`.

`cancelled_tcp_channel_cannot_become_a_file_or_terminal_stream` (`tcp_relays.rs`, loop from about 298) closes relay
channel 7, then sends BeginTcpRelay, BeginDownload, BeginUpload and Attach on channel 7, in that order. Each must answer
an Error of kind InvalidRequest; the message is not checked.

Suppose the relay reservation no longer applied to non-relay streams, meaning both the reader's check
(`crates/farhelm-supervisor/src/service/connection.rs:697-706`) and the one in `can_begin_stream`
(`service/channels.rs:121-128`) were gone:

- BeginTcpRelay is still refused, by `can_begin_relay`, which reads the relay ids directly (`channels.rs:50-53`).
- BeginDownload names the path 'unused', which the test never creates in the session's fresh work directory.
  downloads::start answers a missing file with InvalidRequest, 'file is not downloadable' (`service/downloads.rs`,
  start), so the assertion passes.
- That attempt first adds 7 to the download ids (`channels.rs:98-101`), which are kept until disconnect. BeginUpload and
  Attach are therefore refused with InvalidRequest as 'reserved for a download' (`connection.rs:744-749`), so those
  assertions pass too.

The three non-relay cases, which are what the test's name and doc comment claim, cannot fail for the stated reason.

Other coverage: the unit test `a_refused_relay_channel_cannot_be_reused_by_any_stream` (`channels.rs`) checks
`can_begin_stream` and `relay_reserved` on the table itself, and all three handlers call `can_begin_stream`, so losing
the check inside that function would be caught. No other test found sends these requests over a connection on a used
relay channel. R-4B8XT (`service/CONTRACT.md:495`) lists this end-to-end test first in its `enforced_by`.

How to verify: read the request order in the test against `connection.rs:679-749` and downloads::start.

Fix: create the file, so an accepted download answers DownloadStarted. Use a separate cancelled relay channel for each
request kind, or check that the message names the TCP relay, so one attempt cannot mask the next.

Reviewer's suggested bucket: other, because it is a test gap with correct product code and partial unit coverage.

Confidence: confirmed from source; nothing was run.

Possible cover: none known.
