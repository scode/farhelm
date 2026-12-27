### What this was about

After a reboot, one mistaken Delete could remove every marked interrupted session without a question. Even a single
session got different treatment depending on whether you used its row menu or its header.

### Things you should know

Delete now asks about interrupted sessions from either place and from the keyboard. It asks once for a group. The
question names the sessions and warns that you won't be able to resume them in Farhelm. A count above the list makes the
risk visible even when the affected rows are off screen. The warning applies even if Resume is unavailable, including
for shells.

Skip session confirmations still works. Open tabs, permanently lost status and sandbox or container deletion still force
a question. The row menu can still delete an ordinarily completed session without asking.

### Open questions and possible follow-ups

None.

### PRs

- [#6969](https://github.com/scode/farhelm/pull/6969/changes) Ask before deleting interrupted sessions.

### Checks run, reused and skipped

The initial run (`a3d552cd-e460-4956-a667-aca36775cdf5`) passed 1,385 tests and failed one that expected immediate
deletion after interruption. I updated that test to confirm first and check that a newly running session still prevents
deletion. At `ba109f90`, the focused rerun (`bfdd507f-fb8b-4a62-8475-bb285a162893`), all 1,386 list and pane tests
(`1424c5e4-7c98-410d-a2d9-c89f26cea85b`) and the screen comparison (`280db1de-edd5-4656-8248-c312a156a959`) passed.

```sh
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'interrupted guard' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^session_list::menu_tests::each_delete_carries_the_precondition_of_what_its_row_showed$/)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'interrupted delete' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(session_list|session_pane)::/)'
python3 scripts/record-test-run.py --kind development --selection 'GPUI app goldens' --concurrency 'one renderer process per CPU' --keep-farhelm-env FARHELM_GOLDENS_DIR -- python3 scripts/check-gui-goldens.py --jobs 16
```

Formatting, GUI lints, test delays, instructions and changelog checks passed. The spec check reported 384 warnings and
no errors. After the wording edits, all 1,386 tests passed again at `9beb8683` (`fea51d7d-2913-4473-b44f-ec9fb2a248e3`),
as did the static checks. Reused the screen comparison because the reference scenes don't show the interrupted Delete
question. Skipped live agents and the wider suite because only the desktop confirmation changed.

### Review gate

Opus High caught the old test expectation and the offscreen risk. The fixes also put the whole-environment warning first
and cover interrupted sessions sharing a sandbox. I applied both wording edits from Gemini 4 Neon High to make the
resume warnings more direct. Spec review deferred to landing (#6855).
