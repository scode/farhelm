## What this was about

Renaming a template used to save a second copy, move the quick-launch mark and number key, then delete the original. If
a step failed, closing the editor or saving under a third name could leave both copies. The helm now saves the draft,
moves the shortcuts and removes the old name in one transaction. If the helm refuses, the editor shows the reason and
keeps the draft ready for another Save. It never retries on its own.

## Things you should know

- A disconnect can leave you unsure whether the rename finished. Check the template list after reconnecting. Either the
  entire rename committed or nothing changed.
- As agreed in planning, a rename can replace edits an agent made to the original while the editor was open. It refuses
  to replace a different template at the destination. If the original was already gone from the list when you pressed
  Save, the editor checks the new name and does an ordinary save. Another writer can still take the name between that
  check and the save, and the save can overwrite their template. The maintainer kept this behavior for ordinary saves so
  you can still save the draft after the original disappears. Checking for concurrent changes on ordinary saves was
  outside this plan. If the original disappears during a rename, the helm refuses it.
- You can rename old templates whose names contain spaces or slashes. A number key moving to the new name frees any
  stale key left there. Other shortcuts stay put.

## Open questions and possible follow-ups

No decision needed. Duplicates left by older versions still need manual cleanup. The plan covered new renames and there
is no reliable way to tell which old copy you intended to keep.

## The PRs

- [#6805](https://github.com/scode/farhelm/pull/6805/changes) adds the helm transaction and tells connected editors
  about it.
- [#6809](https://github.com/scode/farhelm/pull/6809/changes) switches the editor to one request and removes half-saved
  rename tracking.

## Checks run, reused and skipped

On Ubuntu 24.04 x86-64, recorded nextest runs used four slots and no retries. The baseline build stopped with exit 143
during compilation (a8b46d92-7222-494b-ad22-4540588ec3c6, cause unknown). It supplied no test evidence.

- Ran `cargo nextest run --locked -p farhelm-gui -p farhelm-helm -p farhelm-proto --lib -E 'test(/template|rename/)'`
  for rollback, collisions, shortcut moves, updates to idle clients, editor refusals and related saves. The helm change
  passed 702 tests (e28bf740-2f68-4353-8be0-cce537e46665, c0a561b0). The combined change passed 695
  (8f5e2ac1-f263-4dc5-90fc-4ef3d4a1ece4, 1cf4de68) after replacing the multi-step tests. Reused the latter run and
  Clippy with warnings denied on the same libraries and tests. Only prose and refusal strings and their test fixtures
  changed since.
- Repeated that command with `test(/template_rename|refused_rename/)` for the final messages. All seven passed
  (8c24869f-8985-4290-88d3-7d9fc49bb233). No runtime skips in any completed selection.
- Rustfmt, dprint and diff checks passed. The instruction and spec checks found no errors and reported existing
  warnings. Changelog format and the test delay check passed. These cover the renamed headings, rule citations, release
  fragment and changed tests.
- Skipped screenshot comparisons because no layout or captured scene changed. The real channel and editor tests exercise
  the affected paths, so I skipped unrelated workspace and installation suites.

## Review gate

Opus at high effort found no correctness issues in either PR. I fixed the documentation, test formatting and coverage
references it flagged. Both PRs had spec reviews followed by local corrections. The whole stack reviewed clean at
b3562f67. Gemini 4 Neon at high effort suggested three standalone refusal messages. I applied those wording changes and
verified them locally at 5e4bed01 with no new spec routing. Two unrelated observations concern the scope of agent
discovery documentation and a comment on how invisible characters display. Neither affects the rename or changes how
names are validated, so I left those separate topics alone.
