# The Linux launch contract promises a recheck after a failed tab or Restart check that Create skips

Reviewed commit: d448a7cae412f4741d850f048d588a223e6693bd

## TLDR

Right after Farhelm refuses a tab because the manager is down, a new session can still be created and show a launch
error instead of being refused. The spec gives both predictions.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `systemd-2/f2` at `CONTRACT/process-cleanup.md:159`.

CONTRACT/process-cleanup.md:159-165 R-CEY1Z says “the next launch, Restart or tab open checks again” after a failed
check but also says “A new session does not check a manager found usable earlier”. In
crates/farhelm-supervisor/src/service/core.rs:16360-16370 a failing confirm_answering after a successful probe refuses
that tab without invalidating the cached success, as scope.rs:2458-2475 tests. The next create at
core.rs:9823-9829,16319-16330 only asks require, answered from cache at scope.rs:970. R-YR8KD distinguishes the probe
from the live question. Clarify in R-CEY1Z that a failed initial probe is retried, but a later failed question does not
revoke a successful probe for new creates. Verify by tracing those two actions in order.

Suggested bucket: other, contradictory spec on failure handling. The implementation follows the more specific caching
rule.

Confidence: confirmed by source

Possible cover: R-YR8KD specifies the intended behavior but does not resolve the two claims in R-CEY1Z.

Proposed drop: none

Synthesis: scope.rs:930-943 logs and returns the live failure without touching the cache.
spec-lore/crates/farhelm-supervisor/src/service/sweep/HISTORY.md:22-25 also says 'after any failed check' but motivates
retry of cached negatives specifically. Clarify whether the intended exception extends to a known failed live check, and
pin a Create following that failure without start_over.
