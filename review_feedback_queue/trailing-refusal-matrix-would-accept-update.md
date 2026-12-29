# The refusal matrix would accept update advice for a version-zero tag or checkpoint

Reviewed commit: 2b93add7da7d80c7fd4e38783dbce5f58c031083

## TLDR

A test meant to catch misleading update recommendations would pass if the runtime classified an unknown older format as
newer.

## Details

Review chat-10/f1 at 2b93add7da7d80c7fd4e38783dbce5f58c031083

Clarified after checking adjacent tests. Under crates/farhelm-supervisor/src/,
service/core/tests/direct_agents.rs:4083-4087 claims version-zero coverage. Lines 4135-4156 and 4160-4179 store the
classifier result, independently requiring only format 14 to be newer. Lines 4223-4237 and 4269-4273 derive both the
expected cause and update advice from that result. Inspect direct_agent/runtime.rs:3622-3627, 3668-3682 and 5972-5979.
Mapping a zero version to NewerTag or NewerCheckpoint would leave Delete eligibility unchanged and satisfy those
assertions. direct_agent/checkpoint/tests.rs:2606-2612 checks the lower-level is_newer_format predicate, and
service/core/direct_agents.rs:5560-5570 tests a separate record-mismatch helper. Neither checks the mapping to Stopped.
Add fixed expected causes alongside the input fixtures before testing the messages. The current runtime mappings are
correct. Static analysis only.

Suggested bucket: other, test coverage only. Confidence: confirmed.

Possible coverage: R-0PMVC requires the distinction, no acceptance of the test gap.
