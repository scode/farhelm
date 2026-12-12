# A final replayed read can move the reader when startup notices disappear

Reviewed commit: 9b2ddc5f806ac2aa203bef3df570abd5d210a0cf

## TLDR

The transcript can jump as startup finishes while you read earlier messages.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `ready/r27`, log line 74, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:539-579`

TLDR While reading earlier messages during startup, the user can lose their place as the agent becomes ready, even when
the last read arrives already completed below the screen.

Details: crates/farhelm-supervisor/src/direct_agent/acp.rs:1947-1950,2018-2040,2141,2592-2608 can emit a tool start with
body and immediate finish for one completed read during load, then :1660-1661 accepts successful load. With no remaining
setup, a live Ready may follow in the same frame. In
crates/gui/farhelm-gui/src/direct_agent/transcript.rs:539-579,1021-1025 the latest read is unwatched but finishing folds
the body, so “folded != 0” unconditionally clears since_draw. Ready cannot record which notices were hidden.
view.rs:3169-3184,3256-3260 falls back to trims alone, doing nothing without a trim. A reader within a long replay, with
notices above and ample rows below, sees surviving rows move up by the height of the hidden notices. Tip
f677bd92fbe8e8a2e05117c293808c31e9ce5f61 acp.rs:1749-1751,2108-2130,2221-2231, GUI
transcript.rs:357-375,549-579,790-793, view.rs:3313-3329,3400-3403 retain this route. Preserve the record when the
folded rows were appended since the last draw, or track their removal.

Check the same frame with a completed last read and live Ready.

Bucket other, confirmed source under this delivery ordering, no observation of timing.

possible_cover R-Q76YA GUI INTERNALS.md:161-173 (tip :189-203) describes loss for a fold moving rows, explicitly accepts
a call that “grows below the reader” requiring “a call that is not the newest item” and a first Ready on snapshot. A
newly appended final read shrinks before first draw, moves no previously drawn row, and needs neither case. Distinct
from r19 snapshot count. proposed_drop false. Verified the delivery premise at review: acp.rs:855-912,1017-1035 reaches
Ready in that load response when there are no settings to send and no initial prompt. GUI view.rs:985-1001,1008-1024
collects multiple outputs before drawing. GUI transcript.rs:911-945 renders a body or location only when open. No reader
action on a drawer is necessary.
