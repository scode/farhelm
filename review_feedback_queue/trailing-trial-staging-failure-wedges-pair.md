# Early P0 trial staging failure before guest directory creation permanently wedges the pair

Reviewed commit: 9236782a9d43bff28bef935e336314d2cd6887aa

## TLDR

If `trial ask` fails before the Mac guest creates its `~/trial-<id>` directory (for example, `source_url()` refuses, a
guest state check fails, or `tart exec` fails), the pair becomes permanently wedged: `trial ask`, `trial collect`,
`trial inspect`, and `trial stop` all fail until `trial.json` is hand-edited.

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### staging failure before guest directory creation permanently wedges a trial pair against both collect and stop

Reviewer record `mac-vm-test-p0-and-brick/f2` (finding, log line 4); location: `releasing/mac-vm-test/trial.py:345-359`.

- Reviewed commit: `9236782a9d43bff28bef935e336314d2cd6887aa`
- Suggested bucket: other (maintainer trial rehearsal tooling).
- Confidence: confirmed
- `proposed_drop`: none
- `possible_cover`: none

1. In `releasing/mac-vm-test/trial.py:349-352`, `transition()` persists `entry['pending_task']` to `trial.json` before
   calling `transfer(run, pair, 'stage')`.
2. `trial_guest.execute()` (`releasing/mac-vm-test/trial_guest.py:247-257`) can fail before the guest executes
   `root.mkdir()`: `source_url(Source())` can raise `Refused`, `control.state(role)['State'] != 'running'` can raise
   `Refused`, `context['ssh'] != entry['ssh']` can raise `Refused`, or `control.mutate(['exec', ...])` can fail before
   `root.mkdir()` runs.
3. Once `entry['pending_task']` is saved in `trial.json` without `root` existing on the guest:
   - Re-running `trial ask` is refused (`trial.py:346`: `assignment already started`).
   - Running `trial stop` is refused (`trial_lifecycle.py:121`:
     `resolve outstanding work on a prepared trial pair before stopping`).
   - Running the documented recovery command `trial collect` (or `trial inspect`) calls
     `trial_guest.execute(run, pair, 'export')`, which runs `BOOTSTRAP` (`trial_guest.py:203-214`). For
     `action != 'stage'`, `BOOTSTRAP` unconditionally runs `os.chdir(root)` on the nonexistent `~/trial-<run_id[:12]>`
     directory, raising `FileNotFoundError` inside the guest and failing `control.mutate` with `CalledProcessError`.
4. Note that `trial_commands.py:300-303` explicitly tries to support `export` when `sequence.json` was never created
   (`if not path.exists() and task.get('issued', True): ...`), showing recovery after an early staging failure was
   intended, but `BOOTSTRAP` fails before `trial_commands.transfer()` can ever be reached.

How to verify: Inspect `trial.py:345-359`, `trial_guest.py:203-214,247-257`, `trial_commands.py:300-303`, and
`trial_lifecycle.py:120-122`.

Fix: Either validate pre-exec conditions (`source_url`, running states, SSH binding) before saving `pending_task`,
and/or have `BOOTSTRAP` (or `collect()` when `'stage' not in task` and `root` is absent) handle an absent `root` cleanly
when `not task.get('issued')` (returning an empty failed-staging export with guest diagnostics instead of crashing on
`os.chdir(root)`).

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `mac-vm-test-p0-and-brick/f2` (finding), group `mac-vm-test-p0-and-brick`, findings log line 4
