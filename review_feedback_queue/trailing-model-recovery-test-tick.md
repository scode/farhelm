# The model recovery test can exercise adoption twice and miss the pre-adoption tick

Reviewed commit: 6cdee328d7356ed4797693dd1eeefcfc27f7f49b

## TLDR

A regression that saves an old model only before the previous chat reopens could pass this test.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `restart-1/l7` at `crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs:11349`.

Under crates/farhelm-supervisor/src, service/core/tests/direct_agents.rs:11285–11352 labels a tick “before the old host
is read” but uses stored_direct_session_running with default hooks (:1538–1545).
service/core/direct_agents.rs:2098–2105,4623–4627 starts the runtime before the failed Restart returns.
direct_agent/runtime.rs:3186 spawns it independently on this multi-threaded executor. The later wait establishes
adoption for subsequent ticks only. Trace an adoption that completes during accept_writes. Hold the reopened runtime at
the existing adoption gate (runtime.rs:4532) until the first save assertion, or directly test the carried state before
adoption.

Suggested bucket: other, missing deterministic coverage only.

Confidence: confirmed by source only.

Possible cover: none

Proposed drop: none
