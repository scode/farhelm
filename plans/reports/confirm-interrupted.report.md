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

### Landing

The full landing review found that the extra warning could leave too little room to read the session name in a small
window. I shortened it for sandbox and container sessions and checked both kinds of deletion with a 20,000-character
title at the minimum window size. The warning about deleting the whole environment still comes first. I also aligned the
rule summaries with the approved requirement to name interrupted sessions and explain the loss of Resume. Both
independent reviewers cleared the changes on a second pass. I then applied the wording review’s suggestion to name
Farhelm in the short warning and verified that wording locally.

The first-message recovery work in this round (#6968) offers Copy separately on the same pane. The retry change already
on main asks about replacements independently of Delete. The review instructions, council records, sign-in and file
transfer clarifications, template and switcher notes and queue changes had no effect on either action. I kept both sets
of changes to the shared records.

I ran the following on the aarch64 Linux test worker through the recorder with four slots and no retries. The combined
selection covers both plans and the interactions between the launcher, list, drafts and session pane.

- `cargo nextest run --locked -p farhelm-gui --lib` with
  `-E 'test(/^(session_list|session_pane|launcher|drafts)::|first_message/)'` passed 2,421 tests at `1166a66f`
  (`cef696da-3779-4b51-9599-b11c69a0e5a9`), 2,423 at `948c49dc` (`7f68bd14-7cec-4372-bbef-53aa7ea96618`), 2,424 at
  `0bffbfeb` (`3abeeb57-5297-4a5c-b404-0ab1c225fa65`) and 2,425 at `182a88c0` (`3c6b1a86-2143-4212-8ee7-22bb2e85d81c`).
  No runtime skips.
- During the repairs, the same command with
  `-E 'test(/a_failed_session_read|a_huge_title_leaves_an_environment|interrupted|first_message/)'` passed 33 tests
  (`8288991d-200c-4931-b0bd-bb08434313bb`).

I reused the 2,425-test run at `182a88c0` for unchanged code after documentation and queue updates. Rust formatting,
test delay, instruction, changelog, whitespace and structural spec checks passed. The spec checker reported 384
warnings. The first Markdown check found a wrapping issue in the parity guide and differences in the triage archive. I
corrected the guide and checked the two appended entries against dprint separately because reformatting the whole
archive would rewrite unrelated history. Other changed Markdown passed.

I skipped the wider suite and live agents because the behavior under test is in the desktop and the tests supply the
host replies. No reference screenshot shows either recovery state or the new question. I didn't repeat the full lint run
given the pre-existing unnecessary clone in a test for agent action notes. CI runs on request.
