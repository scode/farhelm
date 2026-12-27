# A question can remove the last visible work item and leave the transcript stuck in reading mode

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

Opening the work row for a question can stop automatic scrolling even after the row disappears. There is then no row to
close to resume following.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `work-1/l6` at `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1851`.

Commit `66f4bfc9cdba803844c6c5cc1ec92d30e9db4202` (#6065, confirmed by blame).

Source at crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2038–2045 tracks the opened group by slots. Once the
form settles and the sole call completes empty, lines 302–309,1506–1521,1602–1609 and transcript/work.rs:207–212 hide it
without removing its inspected slot. transcript.rs:1851 tests map nonemptiness alone. Even replay at 931–940 extends
inspection over a non-work piece touching that slot. The follow guard at view.rs:9417–9420 blocks bottom resumption.
tests/questions.rs:2189–2230 checks row accounting without opening the group. Verify by tracing a single such group
opened while the form waits, answer, empty completion, then more output while at bottom. Drop inspection of non-work
items and restrict replay inheritance to actual work. R-Q76YA ties reading to surviving work. End or the new lines pill
still recovers.

Suggested bucket: other, recoverable reading disruption.

Confidence: confirmed by source for the stale state, no execution.

Possible cover: neighbouring l4 describes this same sole-call loss of following per synthesis handoff. Neighbouring l7
concerns restoration after trimming, a separate fold issue.

Proposed drop: none.

### work-2/l4 — Finishing the sole call behind a form can leave auto-follow off with no work row left to close

`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1602`

Commit `66f4bfc9cdba803844c6c5cc1ec92d30e9db4202` (corrected after blame, interacting with
b359d2984b8e09a5a88ee5123555a6b15c63d660)

After opening work that contains just a question tool, a user can answer it and lose the work row while new replies
still scroll out of sight.

Source analysis resolves the inspection lead. In
crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1477-1497,1506-1521 a settlement marks the call asked. When it
completes empty (:302-309,1578-1609) it ceases to be work (transcript/work.rs:205-212). tests/questions.rs:2148-2166
explicitly expects just the settled answer and :2189-2235 checks counts without opening the group. Neither path clears
the inspected slot set by opening the group (:2035-2049). view.rs:9417 suppresses following at the exact bottom while
inspecting. Verify by tracing the only-call case in tests/questions.rs::leaving_the_call_out_counts_as_no_new_line with
the work opened, everything fitting, then a long reply. At transcript.rs:1850-1851 any slot counts, and :931-940 even
propagates the obsolete inspection mark across a non-work piece on replay because :1863-1879 yields both kinds of piece
and :687-694 still recognizes the absorbed tool. Prune non-work slots on absorption and rematch only surviving members.
This is an interaction with the later question feature, not reachable before forms.

Suggested bucket: other, the user can still press End or use the pill.

Confidence: confirmed for a settled form with a single empty completed call.

Possible cover: R-Q76YA, R-W4Y0S and R-YC4WY. Synthesis confirms work-1/l6 is the same issue, including replay
propagation and the bottom guard. Count once. l7 instead concerns loss of a surviving group's fold on restoration.

Proposed drop: none
