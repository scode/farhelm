# Replay can assign a previously displayed form’s ID to a different request without losing any journal output

Reviewed commit: 9796af8970b0245b8712e00e93d5182b02efb93e

## TLDR

After reconnection the app can forget an answer being edited or associate it with a different question that looks the
same.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-1/l5` at `crates/farhelm-supervisor/src/direct_agent/acp.rs:4427-4448`.

Commit `9796af8970b0245b8712e00e93d5182b02efb93e` (#6060) activates the size check introduced by
a3453aaa12b4232df2213def6e007611ddef64a4. Enabled by 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202.

crates/farhelm-supervisor/src/direct_agent/runtime.rs:1109-1114 omits observation time on replay. acp.rs:4427-4448
counts that optional time toward both limits via acp/elicitation.rs:1047-1089, declining without advancing
next_question. If two requests finish in one output batch and the first only exceeds a limit with its time, the second
gets the next ID live. Events publish before the next flush checkpoints the decline
(runtime.rs:1058-1102,3877-3890,4780-4785,4925-4931). Re-adopting the earlier checkpoint before that flush replays both
without times, admitting the first under the second’s ID. No gap as required by the R-5B6V2 exception.
crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:391-418 forgets the draft if visible content differs.
question.rs:132-149 cannot distinguish identical visible forms with different underlying keys. Make admission
independent of observation times, reserving a fixed cost or shedding optional timestamps deterministically across the
entire waiting set. Check live and replay decisions at both byte boundaries.

Suggested bucket: other, rare reconnect and size boundary, no automatic send or established loss of durable work.

Confidence: confirmed by source for divergent admission and ID reuse. Draft impact depends on the viewer having taken up
the later form before reconnection.

Possible cover: Duplicate of questions-2/l1. R-5B6V2 covers lost output only. R-XJFA6 does not list this case.

Proposed drop: none Synthesis clarification of severity: A large private choice value with an explicit short label
(acp/elicitation.rs:657-672,945-951) can put just the saved representation at its limit. The next request can have
identical visible fields but different private values. On recovery the retained draft can now answer the first RPC
instead of the second on fresh Submit. question_dock.rs:1020-1055 sends public IDs, acp.rs:4483-4510 checks the current
wait and addresses its RPC, and elicitation.rs:961-982 maps to its private values. The previous attachment is fenced
(runtime.rs:3556-3595), the snapshot disarms the form and a new press must qualify (question_dock.rs:391-418,1058-1105).
No automatic redelivery established. Keep other given the boundary, timing and matching presentation required. This
affects the same agent and a form grants no command (R-YC4WY), with no demonstrated durable loss. Distinct from
questions-4/l4 which uses CancelTurn.

### questions-2/l1 — Replaying the same output can give a pending question’s ID to a different form

`crates/farhelm-supervisor/src/direct_agent/acp/elicitation.rs:1050`

Commit `9796af8970b0245b8712e00e93d5182b02efb93e`

Replaying the same output can give a pending question’s ID to a different form

Confirmed l1. crates/farhelm-supervisor/src/direct_agent/runtime.rs:1110,2113 omits live times on replay.
acp.rs:4427-4450 includes that optional time before measuring admission in acp/elicitation.rs:1049-1080 and advances
next_question only on success. crates/farhelm-proto/src/direct_agent/question.rs:282-286 measures serialized bytes. A
form just over the saved or visible limit with its timestamp but under without it is declined live. A following small
form can take its ID. If the supervisor reconnects before checkpointing these lines, replay admits the first instead and
shifts the second ID or declines the second. No output gap is required. This contradicts R-MG4R6 and R-FW5K0 identity
guarantees. GUI compares visible fields too (crates/gui/farhelm-gui/src/direct_agent/question.rs:141-150), so the
established consequence is changed pending forms and lost draft association, not automatic submission. Reserve a
deterministic time budget for both limits and test replay at the boundary. Synthesis revision: questions-1/l5 duplicates
this. runtime.rs:4774-4786 publishes before the next flush at 4925-4931. A viewer that took up B before checkpointing
can retain B's draft for A if the two have the same public projection but A exceeds the live saved-state limit through
hidden choice values. elicitation.rs:853-961 projects and translates these separately. view/question_dock.rs:391-418
keeps the matching dock through a snapshot, disarming or unlocking it. After the guard a fresh submission at
946-958,1020-1051 goes to acp.rs:4491-4508, which checks positional answers and sends A's RPC ID and values. Different
visible forms instead discard the draft. This is a possible wrong association on explicit submission, not rerouting a
previously sent answer.

Suggested bucket: other, retained after tracing impact. Requires a boundary form, interrupted checkpoint, an engaged
viewer and indistinguishable visible requests for wrong draft reuse. No established destructive effect or durable loss.
An established destructive use of that answer would change this assessment.

Confidence: confirmed by source inspection only.

Possible cover: R-5B6V2 concerns actual lost output, not complete replay

Proposed drop: none
