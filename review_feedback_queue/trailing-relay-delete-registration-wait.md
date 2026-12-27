# The relay spec promises immediate release during registration but Delete only interrupts the later launch wait

Reviewed commit: 9ee170036e6cd5b41afd9722b2598983803b344c

## TLDR

After Allow, deleting the asking session can still wait for registration and the agent can hear a registration refusal
instead of an unknown outcome.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `delete-2/l13` at `crates/SHARED/agent-relay.md:315`.

Closing lead as a specification mismatch. R-XMMNT says “as soon as” Delete needs the fence and R-GX2TV counts thirty
minutes after Allow. helm agent_requests.rs:4952–4989 awaits rechecks and registration before :5002–5008 starts either
clock or deletion watch. provisioning/tensorlake_add.rs:417–437 can queue behind registration and then refuse an edited
recipe. Compare Allow, Delete while queued, then refusal. The test at agent_requests.rs:17562–17590 starts only after
build entry. Narrow the promises to waiting for an accepted launch task and state when its timer starts. No long
provider wait established under the registration lock (environment/recipes.rs:1368–1370 releases before cleanup).

Suggested bucket: other, inaccurate guarantee rather than established prolonged delay.

Confidence: confirmed ordering from source.

Possible cover: R-GX2TV detail refers to the launch task, consistent with the narrower interpretation, but R-XMMNT lacks
that qualification.

Proposed drop: none.
