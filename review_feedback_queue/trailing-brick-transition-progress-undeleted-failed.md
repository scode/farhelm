# brick_transition.progress reports unreachable checks on undeleted failed pairs as Not yet run

Reviewed commit: 1e82fdb90931d59be36a3ac4d12be23394f99da5

## TLDR

Right after importing a failed Skydive brick-test reply (or after a pair fails preparation), the cumulative progress
table printed by `brick reply` and `brick brief` labels checks that were already blocked and can never run as
`Not yet run` instead of `Could not run` with the stopping cause.

## Details

Bucket: `other` (maintainer release-verification tooling diagnostics only; does not alter pass/fail verdicts or
publication gates).

From the trailing review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..ee83080ac531a020e31579c8274936a4ec8ba21a` (run
`029acdd0-64be-4a03-9003-266b486426ca`, Antigravity CLI `agy -p`, `gemini-4-neon` at xhigh effort under
`persistent-review`). Source and contract analysis only (existing `releasing/mac-vm-test` unit suite passed 472 tests).

### `entry['phase'] != 'deleted'` short-circuits before checking failure/blocker state

Reviewer record `skydive-brick-test-tooling/f1` (finding, log line 8); location:
`releasing/mac-vm-test/brick_transition.py:143-155` (commit `1e82fdb90931d59be36a3ac4d12be23394f99da5`, still present at
`ee83080ac531a020e31579c8274936a4ec8ba21a` and `649b5362b83a683d669e47dc7d139a506cf09eed`).

- Reviewed commit: `1e82fdb90931d59be36a3ac4d12be23394f99da5` (still present at
  `ee83080ac531a020e31579c8274936a4ec8ba21a` and `649b5362b83a683d669e47dc7d139a506cf09eed`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: Source analysis only; not executed against a failing live pair.

In `releasing/mac-vm-test/brick_transition.py:132-157` (`progress` → `check`):

```python
elif len(results) < len(keys) and entry['phase'] != 'deleted':
    row(priority, label, 'Not yet run')
elif len(results) < len(keys):
    missing = next(key for key in keys if key not in entry['results'])
    if priority in ('P1', 'P2'):
        block = run.dead_end(entry['id'], missing)
    else:
        block = run.order_block(entry['id'], missing, (priority,))
    cause = block[1][1] if block and block[1] else entry.get('automation_failure', {}).get('check_id')
    reason = 'preparation failed' if entry.get('preparation_error') else 'pair closed before check'
    row(priority, label, 'Could not run', f'not reached, stopped at {cause}' if cause else reason)
```

Because `brick reply` (`brick_test.py:2345-2348`) and `brick brief` print this table while the active pair is still
`phase == 'ready'` (before `cleanup --discard-failed` deletes it) or `phase == 'failed'` (after a `preparation_error`),
`entry['phase'] != 'deleted'` is true for every undeleted failed pair:

1. After a P0 failure on `p0-installer-upgrade` (for instance `update-relaunch` failing, which breaks out of
   `skydive.record` before recording `local-supervisor-upgrade`, `remote-supervisor-upgrade`, `local-supervisor-agent`,
   and `remote-supervisor-agent`, while `settle()` only skips P1/P2), those four unreachable P0 checks print as
   `Not yet run` instead of `Could not run | not reached, stopped at update-relaunch`.
2. After a bonus check failure on `fresh` or `upgrade-*` (`brick_transition.py:176-181`), all subsequent unreachable
   checks on that pair print as `Not yet run`.
3. On a pair with `phase == 'failed'` (`preparation_error` set) or an `automation_failure` before results were recorded,
   every unrecorded check prints as `Not yet run` instead of `Could not run | preparation failed` or
   `not reached, stopped at ...`.

`releasing/mac-vm-test/test_brick_transition.py:173-181` (`test_deleted_pair_keeps_the_blocker`) only sets
`entry['phase'] = 'deleted'` before checking the blocker text, missing the undeleted `ready`/`failed` state where
`brick reply` renders the table.

How to verify: Call `brick_transition.progress(run, report)` on a run whose `p0-installer-upgrade` pair failed at
`update-relaunch` with `phase == 'ready'`, or a pair with `phase == 'failed'` and `preparation_error` set; observe
`Not yet run` rows for unreachable checks.

Fix: Compute `block` (`dead_end` / `order_block`) and `cause` first, and emit `Could not run` whenever
`entry['phase'] in ('failed', 'deleted') or entry.get('preparation_error') or entry.get('automation_failure') or block`,
falling back to `Not yet run` only when none of those stops the check. Add undeleted `ready`/`failed` unit tests in
`test_brick_transition.py`.

### Provenance

Trailing code review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..ee83080ac531a020e31579c8274936a4ec8ba21a` (run
`029acdd0-64be-4a03-9003-266b486426ca`), Antigravity CLI `agy -p` (`gemini-4-neon` at xhigh effort) under
`persistent-review`.

- `skydive-brick-test-tooling/f1` (finding), group `skydive-brick-test-tooling`, findings log line 8
