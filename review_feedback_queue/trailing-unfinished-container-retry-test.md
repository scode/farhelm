# Unfinished container test can finish before the retry with its place connected

Reviewed commit: d16f03cba824d907b0d9ca0075ef92c3a0785a13

## TLDR

The regression test can miss an unintended automatic container start once its host connects.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `sandboxes-1/l11` at `crates/farhelm-helm/src/manager.rs:17971`.

Source only. manager.rs:17938-17946 starts both actors before 17966-17970 waits for the place. The container can already
say Unreachable. At 17971 retry_now only enqueues work (3736-3738,3895-3896). unreachable_error at 18541-18549 uses
wait_for_state at 2767-2780 which accepts the existing value. Thus 17973-17976 can inspect the initial refusal and empty
counters even if the next pass would check or start. Synchronize on a fresh completed actor pass after the place
connects before inspecting counters.

Suggested bucket: other, test coverage gap limited to the connected case.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
