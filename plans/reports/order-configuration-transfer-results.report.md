### What this was about

Opening the file picker in Settings erased the previous import result, even if you cancelled. We also wanted to make
sure a close waiting on an export or a file check could never run ahead of the failure message.

### Things you should know

The Import card keeps its result until the next check starts. If you close Settings during an export or file check,
Settings now records the result before it resumes the close. A failure stops that close and brings the affected card
into view.

If you press Close again while a preference save is still running, that press waits for the save. It doesn't inherit a
file check that already failed, even if you stayed on another page. An export failure you haven't seen still keeps
Settings open until you've had a chance to read it.

### Open questions and possible follow-ups

None.

### PRs

- [#7097](https://github.com/scode/farhelm/pull/7097/changes) Keep configuration transfer results visible in Settings.

### Checks run, reused and skipped

All 555 existing Settings tests passed at `136bc958` (`3933217b-4af4-4590-a278-880099a8e7ed`). With the new regressions,
all 558 passed at `276db6d7` (`98521cce-5dd2-4410-91f9-45179cdc36db`). The overlapping-save fix passed all 559 Settings
tests at `b30e4117` (`be7cf9a9-dc0c-4fcd-afa3-ad600663b961`). All 77 transfer tests passed at `6293edf8`
(`011cf77d-4ee9-4833-bfa3-b03ca7deb7bb`). The tests exercise the Settings window with simulated file choices and helm
responses, including the order in which Settings handles a failure and a pending close before the next redraw.

```sh
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Settings pages, transfer and close' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^settings::/)'
python3 scripts/record-test-run.py --runner nextest --kind development --selection 'Transfer results and close' --concurrency '4 nextest slots, zero retries' -- cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^settings::transfer_tests::/)'
```

Rust and Markdown formatting, whitespace, test delay, changelog and instruction checks passed. The test delay check
timed out once and passed on the final revision. The spec checker found 370 warnings and no errors. I reused the wider
Settings results at `b30e4117` because only comments and a test assertion changed afterward. I skipped live file
pickers, live helm transfers and unrelated suites because the changes are confined to how Settings handles the picker
and transfer results.

### Review gate

Opus High flagged that returning to the failed card was already part of the last release. I verified that and narrowed
the release note to the file picker fix. The second review raised whether a finished file check should block another
close until seen. I kept that safeguard specific to exports, as requested. The spec review caught a second close
inheriting an earlier failure when a preference save was still running. I fixed that and switched the clipping test to
real text layout. An independent review of the changes confirmed the fix. I added its requested check that the first
close was actually waiting and verified that assertion locally. No in-app wording changed, so I skipped the wording
review.
