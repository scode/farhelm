# The published-terminal retry test skips the broken manager it claims to cover

Reviewed commit: d448a7cae412f4741d850f048d588a223e6693bd

## TLDR

A regression that rejects an already running terminal session on retry when the manager is down could pass this test.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `systemd-2/l3` at `crates/farhelm-supervisor/src/service/core/tests/host_terminals.rs:1562`.

Source confirms the lead. Under crates/farhelm-supervisor/src/, service/core/tests/host_terminals.rs:1533-1539 runs two
managers but lines 1562-1578 use s1 for both. scope.rs:174-175 accepts UUID shapes only. service/core.rs:11379-11390
skips require for s1, so neither pass reaches 11415 with a manager failure. Returning unresolved before checking the
published terminal in that case would pass both. Use a UUID throughout the row, entry and reservation, and assert the
fake saw Probe before replay under R-FHJE0.

Suggested bucket: other, a false-positive test with no demonstrated product loss

Confidence: confirmed

Possible cover: none

Proposed drop: none

Synthesis: The direct-agent counterpart does reach the manager. service/core/tests/direct_agents.rs:6913-6954 uses a
UUID, checks the pending reservation, then checks identity, socket and a single prompt. user_manager.rs:736-808 also
uses UUIDs but its positive evidence is sentinel or scope, so neither covers the affected terminal publication.
