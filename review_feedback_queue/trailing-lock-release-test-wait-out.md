# The lock-release test can wait out the whole retry and still pass

Reviewed commit: 898326a6fe487101fd8163479bc446f3a873c01b

## TLDR

A regression that blocks other records commands for several minutes could just make the test slow and still show green.

## Details

Review agent-4/l6 at 898326a6fe487101fd8163479bc446f3a873c01b

Correcting the previous candidate because .agents/validation.md:1293-1294 specifies cargo test for the separate xtask
workspace (Cargo.toml:36-38), so the root nextest timeout does not apply. In xtask/tests/records.rs:2267-2276, the
second command runs synchronously through :191-193, which has no deadline. If the first retains its slot lock for the
wait, the second blocks in xtask/src/records/clone.rs:179,1324-1328 until the first releases it on retry or exit. The
second can succeed then. Killing the first does not prove it was still waiting, and its exit status is discarded. Bound
the second call with run_bounded at xtask/tests/records.rs:195-197, shorter than retry.rs:101's minimum, and ensure
cleanup even on timeout. Static test analysis, no claim of a lock held by today's command.

Suggested bucket: other, maintainer test coverage. Confidence: confirmed by source.

Possible coverage: none
