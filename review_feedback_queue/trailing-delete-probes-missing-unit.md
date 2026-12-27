# Delete still probes systemd with no possible unit, and the damaged-ID test allows that wait

Reviewed commit: f6b3845add83099fc9a008b9902bf04a5eeb5dae

## TLDR

Deleting a session whose ID cannot name a scope can still wait for a silent manager despite the intended bypass.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `systemd-1/l6` at `crates/farhelm-supervisor/src/service/sweep.rs:1542`.

Source only. crates/farhelm-supervisor/src/service/teardown.rs:547-557 skips discovery, but :662-669 enters
sweep.rs:1516-1543 with both sets empty. The empty case logs and falls through to available(), which probes a cold
manager (scope.rs:887-889,981-1002). The new test at teardown.rs:2335-2361 explicitly accepts any number of Probe
events. It catches a refusal, not the claimed absence of questions. Skip availability when both sets are empty, keep the
portable sweep, and require an empty operation log. The unconditional availability call predates this change, which now
claims to bypass it.

Suggested bucket: other, avoidable delay and test gap on a nonstandard row.

Confidence: confirmed.

Possible cover: R-WT3JB excludes hypothetical corruption checks. This is about the changed test's own explicit fixture
and empty-unit path, not demanding a corruption check.

Proposed drop: none.
