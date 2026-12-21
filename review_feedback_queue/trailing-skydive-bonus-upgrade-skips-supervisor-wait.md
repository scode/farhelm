# Bonus upgrade check probes preserved without waiting for local supervisor upgrade after relaunch

Reviewed commit: 2f628b9662b79546d68a7dcb68b49fe98d8840f3

## TLDR

During a supervised Skydive bonus historical upgrade pass (`upgrade-vX.Y.Z`), the post-relaunch `check` helper can
spuriously fail because it checks the local supervisor version immediately after the desktop PID returns, without
waiting for the local supervisor to finish upgrading.

## Details

Bucket: `other` (maintainer release-testing tooling). From the trailing review of
`274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Bonus upgrade check probes preserved without waiting for local supervisor upgrade after relaunch

Reviewer record `skydive-brick-test-tooling/f2` (finding, log line 2); location:
`releasing/mac-vm-test/trial_commands.py:165`.

Reviewed commit: 2f628b9662b79546d68a7dcb68b49fe98d8840f3 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none

TLDR: During a supervised Skydive bonus historical upgrade pass (`upgrade-vX.Y.Z`), the post-relaunch `check` helper can
spuriously fail because it checks the local supervisor version immediately after the desktop PID returns, without
waiting for the local supervisor to finish upgrading.

Details: In releasing/mac-vm-test/checkpoint_contract.py:124-131 (`relaunch_checks_app_only`), P0 upgrade pairs
(`p0-installer-upgrade`, `p0-updater-upgrade`) intentionally check only the desktop app at relaunch (leaving local
supervisor upgrade to `p0-installer-upgrade`'s separate `local` step), whereas bonus `upgrade-*` passes require the
candidate local supervisor at relaunch (`supervisor=not relaunch_checks_app_only(task)`).

However, in the Skydive guest flow:

1. releasing/mac-vm-test/skydive_commands.py:42-48 groups bonus upgrade's `check` command as
   `check=['restarted', 'preserved']` (there is no separate `local` step).
2. During `action == 'restarted'`, releasing/mac-vm-test/skydive_commands.py:267 delegates to
   `trial_commands.gate(ops, state, 'restarted', facts)`.
3. releasing/mac-vm-test/trial_commands.py:160-166 calls
   `wait_running(ops, ctx['candidate'].removeprefix('v'), label='restarted', previous_pids=old, supervisor=action == 'local')`.
   Because `action == 'restarted'`, `supervisor` is hard-coded to `False`, so `wait_running`
   (releasing/mac-vm-test/guest_ui.py:23-41) returns as soon as the new desktop PID exists without checking
   `running_versions`.
4. Immediately afterward in the same `check` invocation, `action == 'preserved'` runs
   releasing/mac-vm-test/skydive_commands.py:281-283:
   `versions = facts['versions'] = ops.version(); require_versions(versions, candidate, candidate)`. This immediately
   requires `versions['running_versions'] == [candidate]` with zero polling/wait.

If the newly relaunched desktop app is still handing over/upgrading the local supervisor from the previous release (or
starting the candidate supervisor), `preserved` fails immediately with
`preserved failed (unexpected local supervisor version)` and aborts the entire bonus upgrade pass. (By contrast,
`p0-installer-upgrade` explicitly calls `wait_running(..., supervisor=True)` for up to 60s during its `local` action,
and `guest_operations.py:745` waits with `supervisor=True` for `launch`/`reopen`/`announcements`.)

How to verify: Inspect `skydive_commands.py:46` (`check=['restarted', 'preserved']`), `trial_commands.py:165`
(`supervisor=action == 'local'`), and `skydive_commands.py:281-283`
(`require_versions(versions, candidate, candidate)`). Running `advance(root, state, 'check')` on an `upgrade-vX.Y.Z`
task while `ops.version()` initially reports the new desktop PID with the old supervisor version and upgrades the
supervisor 1 second later fails at `preserved` instead of waiting in `restarted`.

Fix: In `trial_commands.py:165`, pass `supervisor=action == 'local' or not relaunch_checks_app_only(ops.task)` (or
`supervisor=action == 'local' or ops.task['pass_id'].startswith('upgrade-')`) so bonus `upgrade-*` passes wait up to 60s
for the candidate local supervisor during `restarted` before running `preserved`.

### Provenance

Trailing code review of `274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `skydive-brick-test-tooling/f2` (finding), group `skydive-brick-test-tooling`, findings log line 2
