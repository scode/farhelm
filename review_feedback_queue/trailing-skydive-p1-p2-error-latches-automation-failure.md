# Skydive latches automation_failure for P1/P2 harness errors on p0-installer-upgrade, blocking P2 and cleanup

Reviewed commit: 2f628b9662b79546d68a7dcb68b49fe98d8840f3

## TLDR

During a supervised Skydive release brick test, a non-permission guest harness error during a P1 or P2 check on the
installer pair (after all P0 checks passed) blocks the P2 follow-up (for P1 errors) and refuses ordinary cleanup of that
pair (for both P1 and P2 errors), even though the brick-test procedure and guest-native runner allow P2 and normal
cleanup to continue.

## Details

Bucket: `other` (maintainer release-testing tooling). From the trailing review of
`274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Skydive records automation_failure for P1/P2 harness errors on p0-installer-upgrade, blocking P2 and ordinary cleanup

Reviewer record `skydive-brick-test-tooling/f1` (finding, log line 5); location:
`releasing/mac-vm-test/skydive.py:249-261`.

Revision note: Expanded from P1-only to note that the exact same line also latches `automation_failure` on a transient
P2 `announcements_feed` error (HTTP 5xx/timeout) when the operator stops at `STOP` and omits `p2-announcements`.

Reviewed commit: 2f628b9662b79546d68a7dcb68b49fe98d8840f3 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none

TLDR: During a supervised Skydive release brick test, a non-permission guest harness error during a P1 or P2 check on
the installer pair (after all P0 checks passed) blocks the P2 follow-up (for P1 errors) and refuses ordinary cleanup of
that pair (for both P1 and P2 errors), even though the brick-test procedure and guest-native runner allow P2 and normal
cleanup to continue.

Details: In releasing/mac-vm-test/BRICK-TEST.md:32-34, 107-112, and 187-189, both runners share the same tier failure
rules: a non-permission guest harness failure at a P1 check makes that check `could-not-run` (stopping only later P1
checks on that pair) without stopping the pair, blocking P2, or blocking ordinary cleanup, and a P2 failure/unavailable
check never blocks ordinary cleanup. Guest-native implements this explicitly in
releasing/mac-vm-test/brick_test.py:1211-1228 by recording a P1 harness failure as `could-not-run` without setting
`entry['automation_failure']`.

In Skydive, releasing/mac-vm-test/skydive.py:249-261 does not restrict `automation` latching to P0/bonus checks:

- Lines 249-250:
  `if (problem and status == 'could-not-run' and not row and key != 'old-sessions' and not failures and not automation): automation = task['import_failure'] = key`
- Lines 254-257: if `run.operator_record` raises `Refused`, it also sets `automation = task['import_failure'] = key`.
- Lines 260-261:
  `if automation: entry['automation_failure'] = dict(check_id=automation, kind='harness-failure', status='could-not-run', ...)`

Two concrete triggers:

1. P1 harness error: A non-permission guest command error (e.g. SSH timeout or helper `RuntimeError` during
   `before-remove`, `readded`, `before-uninstall`, etc.) halts a P1 check on `p0-installer-upgrade` after all P0 checks
   passed and the operator stops at `STOP - ...` and omits that check row. `skydive.record` latches
   `entry['automation_failure']` with that P1 `check_id`. Thereafter `brick ask DIR p0-installer-upgrade` for P2 is
   refused by `run.require_no_failure()` (`brick_test.py:1632`), and ordinary `brick cleanup DIR p0-installer-upgrade`
   is refused (`brick_test.py:2036`), forcing `--discard-failed`.
2. P2 transient network error: During the P2 follow-up, `p2-feedback-send` succeeds, then `feed` hits HTTP 503 or curl
   timeout (`guest_operations.py:553-568` returns `outcome='could-not-run'`, so `skydive_commands.py:248-252` leaves
   `proof['product_failure']` unset and raises `RuntimeError`). The helper prints `STOP - feed failed (RuntimeError)`;
   the operator stops and reports `p2-feedback-send: pass` while omitting `p2-announcements`. `skydive.py:249-261`
   latches `entry['automation_failure']` with `check_id='p2-announcements'`, which blocks ordinary cleanup of
   `p0-installer-upgrade` (`brick_test.py:2036`).

How to verify: Call `skydive.record` on `p0-installer-upgrade` in `full` scope where all P0 checks and `old-sessions`
pass, `before-remove` fails with a non-product `RuntimeError`, and the reply omits `remote-host-remove`. Observe
`entry['automation_failure']['check_id'] == 'remote-host-remove'` and `run.operator_checks('p0-installer-upgrade')`
raising `Refused('stop after the first failed or unavailable check; preserve this run')`. Similarly for P2 with `feed`
returning a non-404 error and `p2-announcements` omitted from `reply['checks']`.

Fix: Align `skydive.record` with `brick_test.py:1211-1228` and `BRICK-TEST.md:187-189`: only latch
`entry['automation_failure']` for P0/bonus checks or explicit permission/auth stops (rather than any omitted P1/P2 check
after a non-product helper error), while still recording the P1/P2 check as `could-not-run` and letting `run.settle()`
skip dependent P1 checks.

### Provenance

Trailing code review of `274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `skydive-brick-test-tooling/f1` (finding), group `skydive-brick-test-tooling`, findings log line 5
