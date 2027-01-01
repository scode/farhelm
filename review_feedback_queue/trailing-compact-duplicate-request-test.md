# The second Compact assertion only exercises duplicate request rejection

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The test can pass even if another viewer can start a new compaction while one is already running.

## Details

Review report compact-4/f3 on 9c64ae4ae46eb0f29201e6f0fb80e9ca4f900424

All paths relative to crates/farhelm-supervisor/src/direct_agent/. codex/tests/compact.rs:35-48 always uses
viewer-request. At :299-305 accepted and the next request therefore use the same ID. codex/compact.rs:308-318 rejects
that ID before checking busy state through clear_refusal (codex/open.rs:245). A missing busy check would still pass this
assertion, and assert_busy does not distinguish two operations. Use a distinct ID on the second attempt and assert
unchanged saved state and no outbound command. Synthesis extension: the last refusal assertion at
codex/tests/compact.rs:388-389 also reuses the failed ID. The metadata assertion directly checks support withdrawal but
the input assertion cannot isolate that gate. Use a fresh ID there too. The runtime guard at runtime.rs:2412-2415
independently protects users.

Suggested bucket: other, regression test coverage only

Confidence: confirmed from source

Possible cover: none

Proposed drop: none
