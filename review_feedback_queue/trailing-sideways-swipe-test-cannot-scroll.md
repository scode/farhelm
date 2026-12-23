# The sideways swipe test checks a transcript that seems too short to scroll

Reviewed commit: 02a74e952997cc98d1e886eb6f45f1ea7fd79321

## TLDR

Swiping sideways over a wide table must not scroll the conversation up or down, also when the table is already at its
edge. The test that promises this uses a conversation that seems to fit on screen, so nothing could scroll even if the
code were wrong. A later change that scrolls the conversation at a table's edge would pass the tests. Users see nothing
wrong today.

## Details

Bucket: `other`. Nothing is wrong for users today.

From the trailing review of `b0f6112436cd59e7108ffe899fa2f1cc6779ddaf..02a74e952997cc98d1e886eb6f45f1ea7fd79321` (run
`c4aca11f-bdb8-4d1e-ba5f-a172f866535f`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Reviewer record `tables-drawing/f1` (findings log line 15); location:
`crates/gui/farhelm-gui/src/direct_agent/tests/tables.rs:168`. Source and contract analysis only.

Commit: 558c2227727fac7bfbfa793bb16dc55c5e9e6f7f.

Details: a_sideways_swipe_pans_one_table (tests/tables.rs:168) specifies that a swipe 'leaves the other table and the
transcript where they are, and stops at both ends without scrolling anything'. It attaches two tables of two rows each
and two one-line notices, reads h.scroll() and at the end asserts the same offset. It never asserts that scroll_max is
above zero, unlike other tests here that state such a premise. The pane is 900 by 560 (direct_agent/tests.rs:63). From
the source, a table is a tools line, a heading and two one-line rows with 6 px of padding each (view.rs:6714, 6798) and
a 20 px scrollbar (grid.rs:50), so the content is estimated at about 300 px and the transcript's share of the pane at
well over 400 px. With a maximum of zero the offset is always zero. This empties the claim both for the crooked first
swipe (6 px vertical) and for the swipes at either end. Partial cover elsewhere: panning_does_not_follow_new_output
(tests/tables.rs:214) does overflow, sits at the top and would catch an ordinary straight pan leaking into vertical
scrolling; the pan.rs unit tests check which events are pans. No test found covers an event at a table's end in the real
view. The code itself reads as correct: table_wheel (view.rs:7078) returns true for every Pan whether or not the table
moved, so the transcript never gets it. How to verify: read h.scroll().1 in the test. Fix: add enough lines after the
tables, scroll to a middle position, and assert as a premise that there is room both ways.

Suggested bucket: other. It is a test gap over correct behavior. Confidence: likely; the unverified premise is that the
content fits, which was estimated from the layout code and not measured by running the test.

possible_cover: R-PW8TS (CONTRACT/direct-agents.md) lists this test as enforcing the panning rules; it does not cover
the gap.

proposed_drop: none.
