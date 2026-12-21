# before-remove does not verify captured_conversation on both remote sessions, causing require_readded to fail late

Reviewed commit: 2f628b9662b79546d68a7dcb68b49fe98d8840f3

## TLDR

On the installer pair's remote-host Remove/re-add check, if the P0 remote agent session has not captured a conversation
before Remove, the pre-Remove helper succeeds and lets the operator perform Remove and Re-add, only for the post-re-add
helper to fail with 'remote conversations missing after re-add' even though Remove/re-add preserved the exact database
rows.

## Details

Bucket: `other` (maintainer release-testing tooling). From the trailing review of
`274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### before-remove does not verify captured_conversation on both remote sessions, causing require_readded to fail late after Remove/re-add

Reviewer record `skydive-brick-test-tooling/f5` (finding, log line 6); location:
`releasing/mac-vm-test/skydive_commands.py:187-188`.

Reviewed commit: 2f628b9662b79546d68a7dcb68b49fe98d8840f3 Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none

TLDR: On the installer pair's remote-host Remove/re-add check, if the P0 remote agent session has not captured a
conversation before Remove, the pre-Remove helper succeeds and lets the operator perform Remove and Re-add, only for the
post-re-add helper to fail with 'remote conversations missing after re-add' even though Remove/re-add preserved the
exact database rows.

Details: On `p0-installer-upgrade`, the remote Linux host holds two sessions when `remote-host-remove` begins: the old
P1 session (whose capture was verified in `old-sessions`) and the new P0 remote agent session (started during
`remote-supervisor-agent`, where neither `trial_assignment.py:92-97` nor `skydive_commands.py:130-142` requires
`captured_conversation` because P0 excludes capture checks).

In releasing/mac-vm-test/skydive_commands.py:179-189 (`menu`), `before-remove` states its contract as
`Freeze the premise before each menu action. A failed start cannot prove a product bug.` It checks
`len(before['session_ids']) == 2` and saves
`proof['original'] = remember(ops, 'conversations', identities(ops.sample_sessions('remote')))`, without checking
whether both rows have `captured_conversation`.

Later, after the operator clicks Remove and re-adds the host, `readded` calls `require_readded`
(`skydive_commands.py:322-327`):

```python
if (len(rows) != 2 or sorted(rows, key=lambda r: r['id']) != sorted(facts['original'], key=lambda r: r['id'])
        or {row['id'] for row in rows} != set(facts['before']['session_ids'])
        or not all(row.get('captured_conversation') for row in rows)):
    raise ValueError('remote conversations missing after re-add')
```

Because `require_readded` requires `all(row.get('captured_conversation') for row in rows)` while `before-remove` did not
verify that premise, a missing capture on the P0 remote agent before Remove is not caught before the menu action; it
fails only at `readded` with a misleading message blaming re-add.

How to verify: Inspect `skydive_commands.py:187-188` vs `skydive_commands.py:322-327`. With
`original = [{'id': 'old', 'generation': 2, 'captured_conversation': 'c1'}, {'id': 'new', 'generation': 1, 'captured_conversation': None}]`,
`menu(..., 'before-remove', ...)` succeeds while `require_readded` raises
`ValueError('remote conversations missing after re-add')` even when `sessions == original`.

Fix: Verify `len(original) == 2 and all(row.get('captured_conversation') for row in original)` inside `before-remove`
(`skydive_commands.py:187-188`) so a missing pre-Remove capture fails the premise before Remove runs.

### Provenance

Trailing code review of `274581c8466adfc168f352c382fb289a0ff925d4..2f628b9662b79546d68a7dcb68b49fe98d8840f3` (run
`bc158e91-4087-4905-a98a-97c000a09286`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `skydive-brick-test-tooling/f5` (finding), group `skydive-brick-test-tooling`, findings log line 6
