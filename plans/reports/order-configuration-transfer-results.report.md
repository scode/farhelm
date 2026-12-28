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

### Landing

An import result now stays in Settings when you open and cancel the file picker, and a failed transfer always shows
before a waiting close goes on.

This landed together with seven other plans. None of them changes Settings. Since this work was built, main had gained
three earlier plans (#7090, keeping the typing line in view, #7091, clearing setup advice when you adopt a replacement
host, and #7092, when Farhelm offers to forget a container host), the v0.48.1 release notes and planning text. #7090
changes the text field that Settings also uses, but nothing about transfers or closing. An independent reviewer compared
all of these and found no conflict in behavior. The only conflict was in the TODO list, where I removed only this plan's
entry and kept the others.

I changed nothing in the PR. The executor had already had the whole change reviewed against the rules. One more
independent reviewer read all of it here, together with the rules for its main behavior, and found nothing that needs
fixing now.

That reviewer did find a rare case where a failed save can go unseen. It needs an export or file check, a switch's save
and another save all running when you press Close:

1. The transfer fails first, and Settings stays open to show it.
2. The switch's save then fails, but Farhelm is already keeping the transfer's failure and drops this one.
3. You press Close again. Once the last save succeeds, Settings closes without telling you about the switch.

Before this change the same failure was lost too, one press of Close later. It was found by reading the code and has not
been reproduced. I left it because the loss is older than this plan and the case is rare. A small fix would let a later
failure from another page replace the transfer's. A queued review finding describes the same result with a different
cause (`review_feedback_queue/trailing-import-close-switch-refusal.md`), so the two could be fixed together. This case
itself isn't tracked anywhere yet.

The only other things I left are three older style warnings, described with the checks below.

On the test worker (arm64 Linux) I ran the unit tests of the desktop interface and the helm with all eight plans in
place. All 10,169 that ran passed (`f5c0b8ad-0740-4a9d-a096-75c5b6691abe`). I then made a small fix to #7087 and rewrote
a test in #7102 (their own reports have the details). After that I ran the desktop interface's tests again on the final
code, and all 7,273 passed (`8f41601f-77b1-4311-acd3-ef66c07672de`). Neither change touches the helm's code, so its
results still count. The first run skipped 21 tests that are marked to be run separately, mostly benchmarks. Two of them
need a real Mac.

The Rust linter passed for the desktop interface and the helm, and again for the desktop interface after those changes.
I allowed three style warnings that were already on main: a type with one much larger case (`large_enum_variant`), a
roundabout error check in a test (`err_expect`) and a needless copy in tests (`cloned_ref_to_slice_refs`). I left them
because they are unrelated to this work. They have no TODO entry, so they need one if you want them fixed.

I skipped the reference screenshots. None of them shows the new messages, and the controls that do appear in them, such
as Send and Cancel on a live recording, look the same as before. I skipped the protocol tests because no plan changes
that code, and for the supervisor I ran only its tests of direct chats, which include code that #7088 changes. I skipped
the end-to-end and installer tests because the unit tests cover the changed parts with stand-ins for SSH and the hosts.
I used no live hosts and ran nothing on a Mac because this round's test machine is a Linux machine with simulated hosts.

The spec check reported no errors and 370 warnings, all older. The formatting, whitespace, changelog, TODO and test
delay checks passed. While I was checking and merging, main gained only planning text, including #7107 and #7110, so the
test and linter results still count. Apart from that text, main now matches the tree I tested.

```sh
cargo nextest run --locked -p farhelm-gui -p farhelm-helm --lib
cargo nextest run --locked -p farhelm-gui --lib
cargo nextest run --locked -p farhelm-supervisor --lib -E 'test(/direct_agent::/)'
cargo clippy --locked -p farhelm-gui -p farhelm-helm --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
cargo clippy --locked -p farhelm-supervisor --all-targets -- -D warnings \
  -A clippy::large-enum-variant -A clippy::err-expect -A clippy::cloned-ref-to-slice-refs
python3 -B scripts/spec-for check
python3 -B scripts/todo-picker.py check
python3 releasing/check-changelog.py format
python -B scripts/check-test-sleeps.py
dprint check <changed Markdown files>
cargo fmt --check
git diff --check <base> <tip>
```
