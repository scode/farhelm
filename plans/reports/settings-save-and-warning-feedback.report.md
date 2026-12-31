### What this was about

After you saved a credential, Settings could move focus to Add and scroll past every host that missed the update. The
maintainer also adopted two smaller fixes. The ntfy test message could suggest it used an unsaved topic, and a failed
attempt to restore confirmations could put two periods after the error.

### Things you should know

If you wait for Save, focus returns to the previous control or the edited credential. If delivery misses a host, a
warning stays above the list. Scroll up to see which hosts missed delivery and why. Screen readers can read the warning,
the reasons and the next steps. Farhelm retries delivery when a host reconnects. To retry sooner, edit the credential,
enter the token again and save. Restart affected agents after delivery so they use the new value.

Send test uses the saved topic. Server acceptance still tells you nothing about whether your phone received the alert.
If restoring confirmations fails, Settings still shows the reason and warns that confirmations may be off.

### Open questions and possible follow-ups

The existing heading and focus controls handled this case. I recommend no new shared control. The same delivery report
works for GitHub tokens and API endpoint tokens. Two issues already in the feedback queue remain because the plan
preserves blank saves and the closing sequence.

- Saving an empty replacement keeps the stored token and can clear the report without retrying delivery. I would address
  this first in a separate decision about whether to disable that Save or let it retry the stored token.
- Closing Settings can still hide a missed delivery if you save a credential yourself while the close is saving another
  form, then move to Search. This comes from a code review. I would reproduce that sequence separately before changing
  how Close waits.

### PRs

- [#7502](https://github.com/scode/farhelm/pull/7502/changes) keeps credential delivery warnings visible and clarifies
  test alerts and confirmation errors.

### Checks run, reused and skipped

The original behavior failed all three regression cases. All 604 Settings tests then passed, and seven Settings
screenshot scenes matched at 776befd1. I reused those results for unaffected controls and scenes because later changes
only exposed help to screen readers and adjusted two messages absent from the scenes. The small-window test checks the
actual warning, keyboard and pointer scrolling, and focus after refresh. All 49 credential tests passed again after the
final wording changes. Formatting, diff, TODO, changelog, test delay and spec checks passed with 369 spec warnings. I
skipped broader runtime tests because the changes only affect Settings feedback and focus.

Runtime checks used `python3 scripts/record-test-run.py` with
`cargo nextest run --locked -p farhelm-gui --lib -E '<filter>'`. Run IDs and filters follow.

- `test(ordinary_missed_delivery) | test(restoring_confirmations_keeps) | test(settings::ntfy::)` —
  517c5df1-7369-4772-a3d8-a39f004fa833 reproduced all three original failures.
- `test(missed_delivery) | test(restoring_confirmations_keeps) | test(quiet_hours_words_and_the_test_line)` —
  b6b13979-5c82-46cf-ad51-150539dd9102 exposed an incorrect expectation of three spaces after a question mark. The
  reader gets one.
- `test(restoring_confirmations_keeps)` — d41e2d9a-fffe-451b-a7bf-5a43ce9852aa passed with the corrected expectation.
- `test(/^settings::/)` — 0029b40c-177b-47c5-80d4-5e0d9a832d8d passed.
- `test(settings::credential_tests::)` — fda684a5-18a0-4498-9eeb-0ec43edef7eb and 93df80da-b076-49a0-acd9-95ba12d80a93
  passed after accessibility and wording changes respectively.

The recorded screenshot comparison
`python3 scripts/check-gui-goldens.py --jobs 16 --scene 'settings-credential*' --scene 'settings-notifications*' --scene settings-sessions`
passed in 39e48b1e-190f-4a55-9096-70453f1022a8.

### Review gate

Opus High caught a broken test reference and ambiguous retry guidance. Both were fixed. The whole-stack spec review
found that screen readers missed the retry instructions. An independent review of the fix passed. The final wording
review led to two changes. The warning says some hosts missed delivery, and the retry instructions say to enter the
token again. I verified those wording changes locally.

### Landing

The independent review found that a host can install a token and then fail to remove a temporary copy. The warning now
says “Credential saved with delivery warnings” and points to the host details. A warning alone does not mean the host
missed the update. The landing tests also check that Settings requests the catalog again and gets the saved revision.
The approval focus changes in this round leave ordinary Save behavior alone. A separate review of the changes and the
wording check passed. I then added a local assertion that the refreshed row says “Replaced” and verified it in the final
run. This covers ordinary Save. The existing message when closing Settings can still describe a cleanup warning as a
missed delivery. The plan kept that separate close behavior.

This round covered approval and dictation controls, recipe imports, Mac removal advice, launcher setup, marked actions,
CLI prompt paths and retries, and Settings feedback. I ran full independent spec reviews on each rebased plan and
checked how the changes work together, including the Claude work on main.

On Linux x86-64, `python3 scripts/record-test-run.py` recorded two runs of
`cargo nextest run --locked -p farhelm-supervisor -p farhelm-gui --lib -E '<selection>'` with four slots and no retries.
The first passed 3,164 tests at `bc1cf4b5` (run `77397d34-388d-4e55-9790-4f4e453e532e`). After the landing fixes I reran
the selection and added permission Copy, steering and chat questions. All 3,270 passed at `aed379d0`, the same tree as
`04224be1` (run `210e074d-c9fb-43fb-a439-078cff66e761`). No selected test skipped at runtime. The final selection was

`test(/^installation::/) | test(/^settings::/) | test(/^launcher::/) | test(/^operations::/) | test(/^session_list::bulk/) | test(/^session_list::marking_tests::/) | test(/^approvals::/) | test(/^session_pane::/) | test(/^voice::/) | test(/^focus/) | test(/^layers::/) | test(enter_on_a_recent_setup) | test(approval) | test(dictation) | test(credential_delivery) | test(recording) | test(return_focus) | test(permission_copy) | test(steering) | test(/^direct_agent::tests::questions::/)`

The final tree passed `git diff --check`, `cargo fmt --all -- --check`, `dprint check` on changed Markdown, the test
delay, instruction, TODO and changelog checks and `scripts/spec-for check` (370 warnings, no errors). I used no earlier
test results in place of these runs. I skipped unrelated suites and screenshots because the fixes concern input timing
and a warning outside the captured scenes. The Mac change is advice only, so I didn’t install or reboot. The CLI plan
changed only written rules.
