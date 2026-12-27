# Missing cancellation in restored history

Reviewed commit: 293cfbabe701594c58ffea5b3f841ba9c86cec8f

## TLDR

If Restart loads the wrong conversation and rolls back, the final history can omit the outcome of a permission request
the user saw disappear.

## Details

Later fix re-emits warnings on failed replay, addressing the missing explanation. Check the remaining missing
PermissionResolved event separately. The restored history adds tool endings and warnings only. See
`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (R-A6JEC: Launch settings and conversations),
`crates/farhelm-supervisor/src/direct_agent/runtime.rs` (Rehydrate::Failed),
`crates/farhelm-supervisor/src/direct_agent/runtime.rs` (replay_warnings).

### Evidence at the reviewed revision

Later fix re-emits warnings on failed replay, addressing the missing explanation. Check the remaining missing
PermissionResolved event separately. The restored history adds tool endings and warnings only. See
`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (R-A6JEC: Launch settings and conversations),
`crates/farhelm-supervisor/src/direct_agent/runtime.rs` (Rehydrate::Failed),
`crates/farhelm-supervisor/src/direct_agent/runtime.rs` (replay_warnings).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `streams-1/l14` at `crates/farhelm-supervisor/src/direct_agent/runtime.rs:1939`.

Source only. A same-conversation ask can wait during resume.
crates/farhelm-supervisor/src/direct_agent/acp.rs:3735-3759,2159-2165,2201-2215,3599-3613 cancels it before sending
load, with a warning and resolution in the same step as Rehydrate::Begin. runtime.rs:1893-1909,1944-1950 sets the
transcript aside before emitting those events. The new mismatch rejection (acp.rs:2286-2298,3717-3729) restores the
saved transcript at runtime.rs:1929-1940, adding missing tool endings only. Thus it keeps the permission request but
loses its resolution and R-A6JEC's cancellation warning even with no trimming. Viewers reset on both transitions
(runtime.rs:1889-1891), so an immediate response can prevent seeing the warning at all. Keep pre-load cancellations and
warnings with the restored history, distinct from replayed calls. Compare acp/tests.rs:9183-9252's driver assertions
with the snapshot after the mismatch. The actual cancellation still goes out and nothing is left answerable.

Suggested bucket: other, missing explanation on a rare failure.

Confidence: confirmed by source.

Possible cover: R-A6JEC at CONTRACT.md:1341-1349. Preexisting rollback behavior for ordinary failure also affects this
newly rejected answer. Distinct from history-1/f2 which concerns Restart interrupting a still-active load.

Proposed drop: none
