# Partial settings stop test cannot tell whether the older request actually retired

Reviewed commit: 2a9778d32b78bebcb9df27b5bd4a0fb1240381ae

## TLDR

A test could miss a stop that warns but leaves an older settings change blocking a fresh conversation.

## Details

Review lifecycle-3/f1 at 2a9778d32b78bebcb9df27b5bd4a0fb1240381ae

Adding the helper trace. crates/farhelm-supervisor/src/direct_agent/acp/tests/stops.rs:445-466 promises the first of two
unanswered changes is retired alone. Its final checks see the warning and the newer ID. At :59-68 pending_id calls
acp.rs:6555-6577, which returns the maximum ID under R-ZE9PQ. Keeping both yields the same result. The all-changes test
at stops.rs:405-434 stops through the newest ID and cannot cover partial retention. Production
acp.rs:3075-3106,3782-3787 currently removes the older request. Check directly that it is absent or answer only the
later request and require no pending change and a successful clear.

Suggested bucket: other, test coverage only. Confidence: confirmed by source.

Possible coverage: none
