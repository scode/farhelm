# A goal held behind an unanswered prompt can regain a clock after lost output

Reviewed commit: 0fcde06d911de46b735b07c786aebe2ddb8c9473

## TLDR

A running goal can show a misleading elapsed time and a dated finish even though Farhelm lost output during that turn.

## Details

Review codex-11/l12 at 0fcde06d911de46b735b07c786aebe2ddb8c9473

Static path at 6551db148 under crates/farhelm-supervisor/src/direct_agent/. With a steer unanswered, A completes and B
starts live. codex/input.rs:785-819,728-750 retain A and save B with a nonzero observation. A gap during B invokes
codex.rs:1239 and input.rs:239-246, marking A only. A matching steer result during the scan ends A and publishes B via
input.rs:649-665,854-870. begin_turn at :538-559 initializes B as certain unless its time is zero. recovery.rs:483-505
keeps that already-active turn. Its next live finish is dated at input.rs:889. CONTRACT.md:2614-2619 requires the start
for identity but no elapsed time and an undated finish. Preserve uncertainty on an unfinished held successor through
checkpoint and publication and issue TurnUncertain for its own number. Check a pending steer, completed A, observed B,
gap, accepted steer and active B metadata across adoption. Additional verification: CONTRACT/direct-agents.md:479-484
requires omission through completion. codex/tests/switch.rs:983-1008 exercises this ordering but sets
context_interrupted directly and checks model evidence only. codex/input.rs at the introducing revision already kept
started_at_ms without a successor uncertainty flag. Gap recovery in #7000 allows publication after loss. Discovery 3
extension: the same loss of uncertainty occurs without a successor. If the start of an independent goal was observed
before a gap while a user's start was pending, input.rs:756-765 saves candidate_at. A refusal during the scan at
:653-657 calls reject_start at :830-844, which discards the uncertain local turn but republishes the candidate with the
original nonzero time through :854-860. Carry the gap state for the candidate too. Unlike l15, this path has a known
active ID at gap time, so recovery selects Open and can succeed.

Suggested bucket: other, inaccurate clock under specific ordering. Confidence: confirmed by source. Comparison with
codex-4/l12: codex/tests.rs:1054-1101 explicitly tests a steer with one successor before the response, sufficient for
this finding. The neighbor requires a second distinct successor at input.rs:732-755. No second continuation or overlap
error is required here. This narrows the ordering premise.

Possible coverage: distinct from resumed opening timing and activity age. codex.rs:1362-1378 handles legacy model
context only.
