# Clearing late question details can cancel the next new-line indicator

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

## TLDR

A reader who scrolls up can miss the new-lines indicator for the next message when the agent clears the last detail of a
completed question.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `work-1/l11` at `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1586`.

Source analysis. crates/farhelm-supervisor/src/direct_agent/acp.rs:4852–4903,6557–6590 accepts updates to ended calls
and forwards a supplied empty content list without status as a body replacement. In
crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1282–1301 this sets finishes=false. For a settled form with a lone
completed call and only body details, clearing them makes the call disappear (302–309,1813 and
transcript/work.rs:207–212). Even a closed one-row work heading is lost, but transcript.rs:1586–1609 skips the fold
adjustment. With that row previously seen, view.rs:9514–9529 then counts one fewer row against the last bottom. The next
single new row merely restores the old total. R-Q76YA in INTERNALS.md:386–388 excludes the disappearance. Compare
tests/questions.rs:2189–2230, then account for transitions in absorption on updates as well as finishes, retaining
ordinary visible body growth as output.

Suggested bucket: other, occasional missed indicator.

Confidence: confirmed by source for a supported late update, frequency unknown. No execution.

Possible cover: questions reviewers may cover this. Separate from l6 and neighbouring l7 as no disclosure choice is
involved.

Proposed drop: none.

### work-2/l9 — Clearing a settled question tool’s last detail can hide the next new line from a scrolled-up reader

`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1586`

Commit `66f4bfc9cdba803844c6c5cc1ec92d30e9db4202`

A new reply can arrive below the viewport without the new-lines button appearing.

The producer resolves the open premise. crates/farhelm-supervisor/src/direct_agent/acp.rs:4867-4903,6344-6346,6557-6589
accepts updates on remembered ended calls and forwards supplied empty content as an empty body (base None). In
crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1282-1301 a nonfinish replaces the body. For a settled completed
single question tool without locations or refusal, removing its last detail makes it absorbed (:302-309). Its closed
heading disappears, but :1586-1609 measures only finishes. With the reader scrolled up and no unread lines,
view.rs:9514-9529 subtracts one from appended without adjusting fold_rows. The next single new row only restores the
baseline. Trace tests/questions.rs:2189-2235 with a later empty replacement instead of absorption at finish. Account for
leaving work through ordinary updates just as through a finish, preserving genuine new output. R-Q76YA excludes
regrouping.

Suggested bucket: other, recoverable count error under late updates.

Confidence: confirmed by source, frequency unknown.

Possible cover: work-1/l11, count once. Separate symptom from l4 and l7, same membership transition handling.

Proposed drop: none
