# Skydive host reconcile skips desktop-identity tracking for all non-COMMON actions

Reviewed commit: 2f628b9662b79546d68a7dcb68b49fe98d8840f3

## TLDR

When importing a supervised Skydive guest export on the host, the coordinator skips desktop process identity tracking
for P2 announcements and every other non-P0 action, so exports with missing quit/relaunch transitions, contradictory
reopen PIDs, or window frames from a different PID pass host validation.

## Details

Bucket: `other` (maintainer release-testing tooling). From the trailing review of
`274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Skydive host reconcile skips desktop-identity tracking for all non-COMMON actions, including P2 announcement relaunches and bonus reopen/window frames

Reviewer record `skydive-brick-test-tooling/f3` (finding, log line 13); location:
`releasing/mac-vm-test/skydive.py:136-140`.

Revision note: Added concrete proof from `test_skydive.py:216-220,274-294` showing the test suite itself emits identical
PIDs for P2 (`stage`/`feed`/`bell`/`normal`), contradictory PIDs between `reopen` (`desktop.pid=2`) and
`reopen.transition` (`after.desktop_pids=[3]`), and mismatched PIDs between `frame1..19` (`pid=101`) and `desktop`
(`pid=2`), all accepted by host import.

Reviewed commit: 2f628b9662b79546d68a7dcb68b49fe98d8840f3 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none

TLDR: When importing a supervised Skydive guest export on the host, the coordinator skips desktop process identity
tracking for P2 announcements and every other non-P0 action, so exports with missing quit/relaunch transitions,
contradictory reopen PIDs, or window frames from a different PID pass host validation.

Details: The host import (`skydive.reconcile`, `skydive.cross_check`, `skydive_commands.validate`) exists to cross-check
exported guest facts independently of the guest helper's `ok` boolean (`skydive_commands.py:385`, `trial.py:165`).

On the guest, `releasing/mac-vm-test/skydive_commands.py:281-285` tracks desktop identity across every non-COMMON
action:

- `if action == 'stage': state['trial_desktop'] = ctx['desktop']`
- `track_desktop(state, 'restarted' if action in ('bell', 'normal', 'launch-again') else action, identity)` This
  enforces that:
- For P2 (`p2-announcements`), `feed` runs on the same candidate desktop as `stage`, `bell` launches a brand-new desktop
  process, and `normal` launches another brand-new desktop process.
- For all other non-COMMON actions (`seed-old`, `local-before..after-uninstall`, `peer`, `conversation`, `terminal`,
  `extra`, `frame1..19`, `seed-state`, `continuity-before`, `preserved`, `resumed`, `remote-update`, `before-quit`,
  `reopen`), the desktop process stayed the same (except `launch-again`, which must replace it).

On the host, `releasing/mac-vm-test/skydive.py:136-140` only runs `track_desktop` when
`action in skydive_commands.COMMON and action not in ('stage', 'installed')`:

```python
if action in skydive_commands.COMMON and action not in ('stage', 'installed'):
    identity = facts['desktop']
    if not identity.get('pid') or not identity.get('start'):
        raise Refused('missing desktop identity')
    track_desktop(desktop, action, identity)
    entry.update(desktop)
```

Consequences (directly demonstrated by `releasing/mac-vm-test/test_skydive.py` itself):

1. For P2 (`stage`, `feed`, `bell`, `normal`), `reconcile` never calls `track_desktop` for `feed`, `bell`, or `normal`,
   and `skydive_commands.validate` (`skydive_commands.py:404-409`) only checks
   `facts['versions']['desktop_pids'] == [facts['desktop']['pid']]` and
   `action == 'stage' and facts['desktop'] != entry['trial_desktop']`. Neither `validate`, `cross_check`, nor
   `reconcile` verifies that `bell` and `normal` had distinct desktop identities from `stage`/`feed` and from each
   other. Indeed, `test_skydive.py:216-220` supplies `pid=2, start='2'` for all four P2 steps (no relaunch at all), and
   `test_handoff_budget` passes `p2-announcements`.
2. Across all other non-COMMON steps (P1 survival/remove/uninstall, bonus `upgrade-*`, bonus `fresh`), host `reconcile`
   never enforces desktop continuity or the `launch-again` PID change. Indeed, `test_skydive.py:216-220,290-294`
   supplies `desktop={'pid': 2, 'start': '2'}` for `before-quit`, `launch-again`, and `reopen` even while
   `reopen.transition` claims `launched_desktop_pids=[3]` and `after.desktop_pids=[3]`, and host import accepts the
   contradiction.
3. For `window-drag` (`frame1..frame19`), neither `skydive_commands.validate` (`skydive_commands.py:425-427`) nor
   `skydive.cross_check` (`skydive.py:92-95`) checks that `frame['pid'] == facts['desktop']['pid']`:
   `test_skydive.py:274-279` supplies `frame['pid'] == 101` (from `test_window_geometry.py:29`) alongside
   `desktop['pid'] == 2` and passes.
4. `entry.update(desktop)` at `skydive.py:140` also mutates `entry['trial_desktop']` in-place mid-loop before all steps
   finish validating.

How to verify: Inspect `skydive.py:136-140`, `skydive_commands.py:404-427`, and `test_skydive.py:216-220,274-294`.
`test_handoff_budget` already exercises these exact unverified/contradictory PIDs and passes.

Fix: In `skydive.py:136-140`, run `track_desktop` for all actions except `installed` and non-P2 `stage` (initializing
`desktop['trial_desktop'] = entry['trial_desktop']` on P2 `stage`, and passing `'restarted'` to `track_desktop` for
`action in ('restarted', 'bell', 'normal', 'launch-again')`); cross-check
`reopen.transition['after']['desktop_pids'] == [facts['desktop']['pid']]` and `frame['pid'] == facts['desktop']['pid']`;
update `entry['trial_desktop']` only after validation; and update `test_skydive.py`'s `observe` helper to emit realistic
relaunch and window PIDs.

### Provenance

Trailing code review of `274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `skydive-brick-test-tooling/f3` (finding), group `skydive-brick-test-tooling`, findings log line 13
