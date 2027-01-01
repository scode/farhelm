# The blocked-settings test passes even if compaction allows model and effort changes

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A test meant to keep settings fixed during compaction would miss a regression that lets a viewer change them.

## Details

Review report compact-2/l3 on ce7c5b574033db91dae78725839a75b042344618

The test at crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:5041-5050 submits SetMode and accepts any error.
runtime.rs:2603-2618 always refuses this request before reaching the guard at runtime.rs:2414-2415, even for idle
sessions. The permission_offer assertion covers a separate route. The actual viewer setting path is SetConfigOption with
a listed model or effort. Check the same valid choice in an idle control and during compaction with the test double,
asserting a compaction refusal and unchanged state. This settles the lead by tracing the wrapper and checking
runtime/tests/codex.rs and codex/tests/compact.rs for equivalent coverage.

Suggested bucket: other, a test blind spot only. Confidence: confirmed by source.

Possible cover: R-HCKBW and R-KYVNC.

Proposed drop: none
