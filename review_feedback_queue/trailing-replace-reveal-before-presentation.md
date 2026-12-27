# Enter can act on a session row before its answer reappears

Reviewed commit: fe504f56c94e04fedd429c15c7c6de336fc5fcb7

## TLDR

Two quick presses of Enter may confirm Replace before the scrolled answer reappears. Whether earlier visibility counts
as consent is unclear.

## Details

Later fix for ordinary inline confirmations, including Trash. Session row answers still use drawn intersection, so
timing before presentation remains. R-930QX accepts partial visibility there but does not expressly waive a wholly
invisible answer. R-5NHH8 may allow early input for unchanged terms, subject to R-YT23K.
hidden-row-yolo-question-disables-header covers discoverability only. See
`crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (R-930QX: A key answers only what is wholly in view),
`crates/gui/farhelm-gui/src/prompt.rs` (holds_back), `crates/gui/farhelm-gui/src/session_list.rs` (reveal_answer),
`CONTRACT/helm-connection.md` (Summary, R-5NHH8 and R-YT23K), `CONTRACT/helm-connection.md` (R-5NHH8: Sub-second early
input), `CONTRACT/helm-connection.md` (R-G9KB0: Input acts on the frame shown).

Same reveal issue as keys-1/l4. R-930QX makes an exception for the session list, but does not expressly accept zero
visible area on the last presented frame. R-5NHH8 may allow the unchanged terms subject to R-YT23K. See
`crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (R-930QX), `CONTRACT/helm-connection.md` (R-5NHH8 and R-YT23K).

### Evidence at the reviewed revision

Later fix for ordinary inline confirmations, including Trash. Session row answers still use drawn intersection, so
timing before presentation remains. R-930QX accepts partial visibility there but does not expressly waive a wholly
invisible answer. R-5NHH8 may allow early input for unchanged terms, subject to R-YT23K.
hidden-row-yolo-question-disables-header covers discoverability only. See
`crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (R-930QX: A key answers only what is wholly in view),
`crates/gui/farhelm-gui/src/prompt.rs` (holds_back), `crates/gui/farhelm-gui/src/session_list.rs` (reveal_answer),
`CONTRACT/helm-connection.md` (Summary, R-5NHH8 and R-YT23K), `CONTRACT/helm-connection.md` (R-5NHH8: Sub-second early
input), `CONTRACT/helm-connection.md` (R-G9KB0: Input acts on the frame shown).

Same reveal issue as keys-1/l4. R-930QX makes an exception for the session list, but does not expressly accept zero
visible area on the last presented frame. R-5NHH8 may allow the unchanged terms subject to R-YT23K. See
`crates/gui/farhelm-gui/src/prompt/CONTRACT.md` (R-930QX), `CONTRACT/helm-connection.md` (R-5NHH8 and R-YT23K).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `keys-1/l4` at `crates/gui/farhelm-gui/src/session_list.rs:822`.

At the reviewed revision, crates/gui/farhelm-gui/src/session_list/replace_yolo.rs:317-336 and session_list.rs:820-839
request a reveal on the first press and accept any intersection on the next. vendor/gpui/src/window.rs:7249-7255 can
redraw before dispatching the second fresh press without presenting the reveal.
session_list/lifecycle_tests.rs:1929-1941 and test_support.rs:344-345 check settled frames. No change of target or
wording is claimed. The historical inline concern is corrected for ordinary non-Cancel answers inside
focus::scroll_region. Current prompt.rs:1040-1056,1356-1359,1400-1414,1451-1492,2094-2098 creates a fresh presentation
record on visibility changes and blocks activation until the answer is shown wholly visible. Current
prompt/CONTRACT.md:379-391 and session_list.rs:945-949 leave session rows on their independent intersection check.
Independent consultation agrees on that limit and rejects my proposed drop based on prior visibility. The row exception
permits partial visibility. It does not expressly allow activation while the presented answer is still wholly hidden.
Require presentation of at least some part of the row answer after a complete loss of visibility. No ordinary
centered-dialog overflow was established at the minimum window size (bootstrap.rs:66).

Suggested bucket: highest, because Replace can retire the existing session and its work.

Confidence: Confirmed by source for two fresh presses with an intervening redraw before presentation. No execution
evidence. The contract does not explicitly settle whether prior visibility alone suffices.

Possible cover: CONTRACT/helm-connection.md R-G9KB0 refers to R-5NHH8 for early input. R-YT23K preserves named guards.
R-XRNS6 addresses previously shown consent for background updates without establishing that the row visibility guard
expires before presentation.

Proposed drop: none

### confirm-1/l6 — Replace reveal uses drawn bounds, with no new presentation guard for unchanged consent (keys-1/l4)

`crates/gui/farhelm-gui/src/session_list.rs:822`

Commit `fe504f56c94e04fedd429c15c7c6de336fc5fcb7` (neighbour, not introduced by confirm)

Two quick Enter presses can reveal then accept a previously seen Replace answer before the reveal appears.

crates/gui/farhelm-gui/src/session_list/replace_yolo.rs:328-336 and session_list.rs:820-839 gate by intersection after
vendor/gpui/src/window.rs:7249-7255 redraws. prompt.rs:856-874,1063-1072 gates new wording only. No additional guard
found. Check two fresh keys without presentation in between. Require a shown reveal if this is a named guard. Unsettled
premise is whether previously shown unchanged consent requires renewed visibility, which needs contract clarification.

Suggested bucket: highest if forbidden, replacement retires work.

Confidence: likely by source only, assumes no intermediate presentation.

Possible cover: CONTRACT/helm-connection.md R-G9KB0 explicitly says “The accepted gaps R-5NHH8 and R-MJERP allow early
input to act as delivered.” R-5NHH8 detail only says “Accepted: confirmed by the maintainer on 2026-10-10.” R-YT23K
preserves named guards. R-XRNS6 still holds for unchanged prior consent.

Proposed drop: duplicate of keys-1/l4, “An early redraw can let Enter confirm a still-hidden Replace answer before the
reveal reaches the screen”. Keep the neighbour record for adjudication.
