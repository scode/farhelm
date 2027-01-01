# The child wait test cannot distinguish a clock reset on entering Waiting

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The regression test would pass if the displayed timer restarted when approval was requested.

## Details

Review report children-1/f2 on d67e4011334dddeb0b833cc32e2d4286ca58aa7b

crates/farhelm-supervisor/src/direct_agent/claude/mod.rs:2546-2588 uses step for starts and both approval arrivals. At
3228-3232 every one is observed at 30. Setting the start time to the request time would pass the Some(30) check, survive
restore and still equal the original view on release at 40. R-ZE9PQ (CONTRACT.md:3176-3180,3291) requires continuity.
Use distinct observation times at entry and for the second request, assert the first start through withdrawal and
release. The final release already has a distinct time.

Suggested bucket: other — test coverage only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
