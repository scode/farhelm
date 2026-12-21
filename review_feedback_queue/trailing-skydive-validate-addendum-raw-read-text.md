# skydive_commands.validate reads addendum.md directly without artifact(), crashing collect and bypassing bounds

Reviewed commit: 2f628b9662b79546d68a7dcb68b49fe98d8840f3

## TLDR

On a bonus Skydive pass (`fresh` or `upgrade-*`), if `addendum.md` is missing or unreadable when the operator's reply is
imported, `brick reply`/`brick collect` crashes with an unhandled `OSError` instead of rejecting only the addendum
check, blocking import of all other completed checks on that pair.

## Details

Bucket: `other` (maintainer release-testing tooling). From the trailing review of
`274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### skydive_commands.validate reads addendum.md directly without artifact(), crashing collect if missing and bypassing symlink/size bounds

Reviewer record `skydive-brick-test-tooling/f4` (finding, log line 4); location:
`releasing/mac-vm-test/skydive_commands.py:422-424`.

Reviewed commit: 2f628b9662b79546d68a7dcb68b49fe98d8840f3 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none

TLDR: On a bonus Skydive pass (`fresh` or `upgrade-*`), if `addendum.md` is missing or unreadable when the operator's
reply is imported, `brick reply`/`brick collect` crashes with an unhandled `OSError` instead of rejecting only the
addendum check, blocking import of all other completed checks on that pair.

Details: During `ask`, releasing/mac-vm-test/skydive.py:355-357 reads `addendum.md` through
`brick_test.artifact(run.directory, 'addendum.md', limit=32768)` (which prevents symlink escape outside `run.directory`,
bounds file size to 32 KiB, and raises `Refused`, a `RuntimeError`) and snapshots its text into `task['addendum']`.

During import, releasing/mac-vm-test/skydive_commands.py:422-424 validates `action == 'extra'` with a raw filesystem
read instead of `artifact(...)`:

```python
elif action == 'extra':
    if facts['addendum'] != hashlib.sha256((run.directory / 'addendum.md').read_text().encode()).hexdigest():
        raise ValueError('addendum changed')
```

Meanwhile, releasing/mac-vm-test/skydive.py:142-143 catches only `(KeyError, TypeError, RuntimeError, ValueError)` — NOT
`OSError`:

```python
except (KeyError, TypeError, RuntimeError, ValueError) as error:
    return completed, failures, f'{action} evidence rejected: {error}'
```

As a result:

1. If `addendum.md` was moved, deleted, or is unreadable when `reply`/`collect` runs,
   `(run.directory / 'addendum.md').read_text()` raises `FileNotFoundError` (`OSError`), which escapes `reconcile` and
   aborts the entire `collect` call before ANY earlier completed checks (`old-fixture`, `seed-state`, `update-relaunch`,
   `preserved-state`, `codex-resume`, `remote-update`, `reopen`, or `app-start`, `remote-provision`,
   `codex-conversation`, `remote-terminal`) can be recorded.
2. Using `.read_text()` directly instead of `artifact(run.directory, 'addendum.md', limit=32768)` also bypasses
   `artifact`'s symlink-confinement and 32 KiB size-limit checks.

How to verify: In `test_skydive.py`, remove `run.directory / 'addendum.md'` after `ask` and before `reply` on a bonus
pair (`fresh` or `upgrade-*`). Observe `skydive.transition(..., 'reply')` raising an unhandled `FileNotFoundError`
instead of recording the earlier passing checks and marking `addendum`/`extra-*` as `could-not-run`.

Fix: Use `brick_test.artifact(run.directory, 'addendum.md', limit=32768)` in `skydive_commands.py:423` (and hash those
raw bytes directly, also checking agreement with `entry['pending_task']['addendum'].encode()`). Because `artifact`
raises `Refused` (a `RuntimeError`), `reconcile` catches it cleanly and preserves earlier completed steps.

### Provenance

Trailing code review of `274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `skydive-brick-test-tooling/f4` (finding), group `skydive-brick-test-tooling`, findings log line 4
