# Dead warmed peer is not detected before start_pair spawns and boots the graphical Mac guest

Reviewed commit: 877308969e816e5997d2d477b59a18ad4520edbd

## TLDR

If a pre-warmed headless peer crashes while waiting for activation in a Skydive brick test, the fixture pool silently
ignores its exit and `serve` still opens a visible Mac VM window and waits through the full Mac boot and readiness check
before refusing the activation and leaving a live Mac guest to clean up with `--discard-failed`.

## Details

Bucket: `other` (maintainer release-testing tooling). From the trailing review of
`2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282..877308969e816e5997d2d477b59a18ad4520edbd` (run
`5f75567d-0222-4546-b2a6-bf090a6d6d40`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Warmed peer liveness is checked inside `_parallel` alongside booting the Mac VM

Reviewer record `mac-vm-brick-skydive/f2` (finding, log line 6); location: `releasing/mac-vm-test/control.py:306-314`
(spans commits `d7a8319155b00e4276e0771965e5349acc6f45bd` and `3b1f1374a020c374215a53ccbc0518c2624facbb`).

- Reviewed commit: `877308969e816e5997d2d477b59a18ad4520edbd`
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: Confined to maintainer brick-test tooling when a pre-warmed headless peer exits or crashes between warming
  and pair activation.

Three interacting locations produce this behavior:

1. `releasing/mac-vm-test/brick_pool.py:246-247` (`serve`): the polling loop executes
   `for child in children: child.poll()` without checking whether any child exited unexpectedly (or whether a pending
   pass's warmed peer exited). A crashed peer is only noticed when `serve()` eventually unwinds into
   `finally: supervise(children)`.
2. `releasing/mac-vm-test/brick_pool.py:172-186` (`use_reserve`): validates `control.data.get('warmed') == peer` and
   `.pool.lock` (`require_pool`), without checking that the warmed peer is still `'running'`.
3. `releasing/mac-vm-test/control.py:295-314` (`start_pair`): checks
   `if self.state(role)['State'] != 'running': raise Refused('prepared peer is no longer running')` inside the
   `_parallel` worker thread concurrently with `self.start('mac', headless=False)` in the sibling thread. Because
   `_parallel` (`control.py:287-293`) joins all `ThreadPoolExecutor` workers before propagating the exception, a dead
   warmed peer still causes `start_pair` to spawn the graphical Mac VM (opening a visible Tart window), record its
   `run_pid`, and wait up to 120 seconds for Mac startup plus 120 seconds for Mac readiness before finally raising
   `'prepared peer is no longer running'`.

In addition, `releasing/mac-vm-test/brick_test.py:701-741` (`Run.prepare`) persists `entry['phase'] = 'preparing'`
before `use_reserve` / `start_pair`, so once `start_pair` refuses on the dead peer, the pass transitions to
`phase = 'failed'` with a live Mac VM that requires `--discard-failed` cleanup instead of failing fast before starting
the Mac.

How to verify: Inspect `releasing/mac-vm-test/control.py:287-314`, `releasing/mac-vm-test/brick_pool.py:172-186`, and
`releasing/mac-vm-test/brick_pool.py:246-247`. In a unit test where `already_started=('linux',)` has
`state('linux') == {'State': 'stopped'}`, `start_pair(('mac', 'linux'), already_started=('linux',))` still calls
`start('mac', headless=False)` and `ready('mac', 120)` before raising `Refused`.

Fix: In `control.py:start_pair`, verify `self.state(role)['State'] == 'running'` for every role in `already_started`
before calling `self._parallel(roles, boot)`. Also inspect `child.poll()` results in `brick_pool.serve` so an unexpected
exit of a pending reservation's warmed peer records pool failure promptly.

### Provenance

Trailing code review of `2fd8c363a6bd5e9d3511d34e4534d8ab1ab58282..877308969e816e5997d2d477b59a18ad4520edbd` (run
`5f75567d-0222-4546-b2a6-bf090a6d6d40`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `mac-vm-brick-skydive/f2` (finding), group `mac-vm-brick-skydive`, findings log line 6
