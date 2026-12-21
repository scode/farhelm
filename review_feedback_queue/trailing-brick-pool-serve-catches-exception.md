# brick_pool.serve catches Exception instead of BaseException, leaving pool state running on interrupt

Reviewed commit: 3b1f1374a020c374215a53ccbc0518c2624facbb

## TLDR

If the background Skydive fixture pool process (`brick pool`) is interrupted with Ctrl-C (`SIGINT`) or `SystemExit`, it
skips its failure-recording path, so `brick status` keeps reporting `pool: "running"` with no journal decision or stderr
supervision notice even though the pool loop has stopped.

## Details

Bucket: `other` (maintainer release-testing tooling). From the trailing review of
`2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282..877308969e816e5997d2d477b59a18ad4520edbd` (run
`5f75567d-0222-4546-b2a6-bf090a6d6d40`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `brick_pool.serve` misses `KeyboardInterrupt` and `SystemExit`

Reviewer record `mac-vm-brick-skydive/f1` (finding, log line 1); location: `releasing/mac-vm-test/brick_pool.py:253`.

- Reviewed commit: `3b1f1374a020c374215a53ccbc0518c2624facbb`
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: Confined to maintainer brick-test tooling when `brick pool` is interrupted with `KeyboardInterrupt`
  (`SIGINT`) or `SystemExit`.

In `releasing/mac-vm-test/brick_pool.py:253-260`, `serve()` wraps its main loop with `except Exception as error:` before
`finally: supervise(children)`. Every other foreground supervisor in the harness
(`releasing/mac-vm-test/brick_test.py:737`, `brick_test.py:2148`, `brick_test.py:2313`,
`releasing/mac-vm-test/control.py:237`, `control.py:345`, and `releasing/mac-vm-test/brick_timing.py:51`) catches
`BaseException` so `KeyboardInterrupt` and `SystemExit` still record failure state, write the journal decision, and
print the supervision notice before entering `finally: supervise(...)`.

Because `KeyboardInterrupt` inherits from `BaseException` rather than `Exception`, interrupting `brick pool` skips lines
254-258:

1. If `children` is non-empty, `finally: supervise(children)` silently blocks waiting for warmed Tart children to exit
   while `workflow.json` still reports `"pool": "running"` and nothing is logged to stderr or the journal.
2. If `children` is empty (for instance, interrupted during `park_next` or idle polling before any peer warmed) or a
   second interrupt aborts `supervise`, `serve()` exits and releases `.pool.lock` while `workflow.json` and
   `brick status` still report `"pool": "running"`.

How to verify: Inspect `releasing/mac-vm-test/brick_pool.py:253-260` against `brick_test.py:2313`, or raise
`KeyboardInterrupt` from `run.pause` in a unit test calling `brick_pool.serve(run)` and observe `run.data['pool']` stays
`'running'`.

Fix: Change `except Exception as error:` at `releasing/mac-vm-test/brick_pool.py:253` to
`except BaseException as error:` (`serve()` does not hold `run.locked()` around the `try` block, so acquiring it in the
handler is safe).

### Provenance

Trailing code review of `2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282..877308969e816e5997d2d477b59a18ad4520edbd` (run
`5f75567d-0222-4546-b2a6-bf090a6d6d40`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `mac-vm-brick-skydive/f1` (finding), group `mac-vm-brick-skydive`, findings log line 1
