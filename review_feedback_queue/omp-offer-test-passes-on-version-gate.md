# The test of OMP's Restart offer for bad saved conversations passes for an unrelated reason

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Nothing is wrong for users today. A test that should stop an OMP session from offering Restart for a missing, foreign or
malformed saved conversation would still pass if that protection were removed.

## Details

Bucket: `other`. Test-only; the product code is correct by inspection.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-agent-kind-2/f2`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm-supervisor/src/agent_kind/mod.rs:4876`.

locator_round_trips_hostile_paths_and_controls_the_offer calls restart_offer(.., 0) at mod.rs:4876 (fileless token),
4916 (the other vendor's snapshot) and 4932 (malformed tokens). ownership_proof_implemented(Omp) is true and
accepts_unversioned_ownership(Omp) is false, so restart_offer returns NotCaptured for any OMP value at version 0 before
typed_locator_offer looks at the token. The test's own unproven_offer shows this: a valid OMP token at version 0 is also
NotCaptured. So for an OMP snapshot these three assertions are vacuous, while their messages and the doc comment claim
they pin the offer boundary. The Pi snapshot's assertions are real, and the filled_resume_argv assertions beside them do
examine the token, so substitution is covered; only the OMP offer is not. The test is cited as enforcement at
agent_kind/INTERNALS.md:777 and agent_kind/CONTRACT.md:284 (R-G6Q9K and R-2RD14); R-HN4DH cites a different test.

Fix: use version 1 for the OMP side of those three checks.

Verify: read restart_offer's version check against the literal 0 arguments.

Suggested bucket: other; test-only, the product code is correct by inspection. Confidence: confirmed from source; not
executed.

possible_cover: none known.
