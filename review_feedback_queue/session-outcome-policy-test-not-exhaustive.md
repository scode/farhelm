# The test of how a session's recorded ending may change skips a third of the cases it claims

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

One test is meant to pin every rule for how a session's recorded ending may change. It checks 24 of the 36 combinations,
while its description says that all are checked and that a new case could not be forgotten. A wrong rule among the
missing ones would pass. Nothing is wrong for the user today.

## Details

Bucket: `other`. Test gap; the rules read as correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-store-1/l4`, `sup-store-2/f2`. Source and contract analysis only, unless the
text says otherwise.

Location: `crates/farhelm-supervisor/src/store.rs:8248`

transition_policy_covers_every_state_and_transition says it is "Pure and exhaustive by construction: every transition is
tried against every state, so a new variant on either side fails to compile rather than silently going unexercised". Its
body is a hand-written Vec of (state, transition, expected) tuples; nothing enumerates or matches the enums, so a new
variant compiles without a case. Against Transition::apply (store.rs \~500-597: six transitions, six states) the missing
pairs are ConfirmRunning/Error; StopRequested on Launching, StopRequested, Interrupted and Error;
ObservedExit/Launching; StopCompleted on Launching and Running; RediscoveredExit on Running, Exited, Interrupted and
Error. The table also has no inferred SentinelError case. Neighbouring pure tests cover StopRequested/Error and inferred
errors against Running and StopRequested (store.rs:8595-8635); the database tests at 12012-12320 add none of the other
missing pairs. Service tests that stop real sessions may exercise some indirectly; not checked. Verify by listing the
tuples. The rules themselves read as correct; this is a coverage gap, not a behavior bug. Fix: generate the pairs from
state and transition lists and compute the expected value in an exhaustive match, or add the missing rows and drop the
claim.

Confidence: confirmed by source reading for the store's tests.

A second reviewer listed the same 12 missing pairs independently and also found no wrong arm in `Transition::apply`.
