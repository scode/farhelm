# No test covers a second snapshot or an early end-of-replay marker as protocol faults

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the host sends a second full transcript on one connection, or says the replay is over before sending any transcript,
the app must drop the connection and start over. The test file says it covers this, but no test checks either case, so
losing the check would go unnoticed.

## Details

Bucket: `other`. A gap in tests; the shipped code looks right.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-direct-tests-1/f8`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-48NJ4's `enforced_by` ends in `review`, which admits partial test coverage without
naming these cases.

Location: `crates/gui/farhelm-gui/src/direct_agent/tests.rs:4`. Bare names such as `view.rs`, `slash.rs`,
`transcript.rs`, `links.rs`, `grid.rs`, `tests.rs`, `tests/work.rs` and `transcript/work.rs` are in
`crates/gui/farhelm-gui/src/direct_agent/`. Bare `acp.rs` and `runtime.rs` are in
`crates/farhelm-supervisor/src/direct_agent/`. Line numbers are at the reviewed commit. Everything here comes from
reading source and spec; nothing was run.

The file header (tests.rs:1-9) lists 'the catch-up's shape, whose breach restarts the stream as a terminal's protocol
fault does' among what the tests cover. R-48NJ4 (crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md) names three
breaches besides an undecodable frame: an event before the snapshot, a second snapshot, and the marker before the
snapshot. an_event_before_the_snapshot_restarts_the_stream (tests.rs:5419) covers the first; the two tests after it
cover undecodable frames. The shape test in the view is one inequality, `snapshot != self.awaiting_snapshot`
(view.rs:2954), and a separate branch for the marker (view.rs:3427). Changing the first to
`!snapshot && self.awaiting_snapshot`, or deleting the second branch, would leave the known tests passing. How checked:
Harness::attach always sends attach, snapshot, marker. I looked at every replay_complete call in tests.rs (20, by grep
with the lines before each): each follows a snapshot on its attachment, and none is followed by another snapshot on it
as far as those excerpts show. The fault's words, 'unexpected protocol data', appear in no direct-agent test. A second
snapshot in transcript.rs:4789 is a reattach at the model level, not a breach. Not every other test was read in full.
The code itself looks right for these two cases. One nearby difference from the rule: once the idle bound has ended a
quiet catch-up (caught_up is set), a marker that still comes before the snapshot returns early at view.rs:3424 and is
not a fault. I did not check whether the helm client can send both.

Verify: read the tests named. Fix: two short tests like the first, one sending a second snapshot on a live attachment
and one sending the marker first, each expecting the close and the restart.

Confidence: confirmed by source inspection for the named tests and marker calls; not executed.

Possible cover: R-48NJ4's enforced_by lists `review` beside three tests, which discloses that tests do not cover all of
it, but does not name these cases.
