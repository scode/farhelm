## What this was about

After a disconnect, Farhelm may have missed the answer to `/clear`. If the user tries again and queues a prompt, a late
success for the first request could send that prompt to the wrong conversation. After reviewing recovery of two prompt
retractions, the maintainer chose a test for this sequence. The existing behavior passed. No product code changed.

## Things you should know

The test simulates a gap in agent output after the host wrote the first request but the acknowledgement was lost.
Farhelm keeps the original conversation and its history, marks the gap and warns once that output was lost and the
conversation continues without clearing. The first request has no bytes left to resend. The user's second request has a
different ID and starts at the next byte.

The late reply leaves the warning and queue intact. Only the retry's reply releases the prompt. The test checks the
saved checkpoint and the one outgoing prompt, including its destination. Farhelm reports the new conversation for
Restart only after the host saves the switch.

## Open questions and possible follow-ups

I recommend stopping here. The request IDs and byte ranges distinguish a deliberate retry from duplicate delivery. The
test supplies the gap directly. A real host would retain this small stretch of output. Testing how much output it takes
to force a gap would exercise journal storage, a separate question from how the supervisor handles the two replies.

## PRs

- [#5750](https://github.com/scode/farhelm/pull/5750/changes) covers a late reply during a `/clear` retry.

## Checks run, reused and skipped

- Ran
  `cargo nextest run -p farhelm-supervisor --lib -E 'test(direct_agent::runtime::tests::) | test(direct_agent::checkpoint::tests::)'`
  through the recorder for the regression and adjacent recovery cases. All 117 selected tests passed before and after
  review edits, with no runtime skips (runs 7c02a346-200a-4ddf-9e9a-caf0e9f8e5e1 and
  43edc752-5e9f-4426-bcd9-207aea9679d0).
- Checked the changed Rust test with `cargo fmt -p farhelm-supervisor -- --check`,
  `cargo clippy -p farhelm-supervisor --tests -- -D warnings` and `python -B scripts/check-test-sleeps.py`. Checked the
  TODO removal with `dprint check TODO.md` and whitespace with `git diff --check`. All passed.
- Reused no checks. Skipped broader suites because only a scripted test and its TODO changed.

## Review gate

Opus 5.5 found no correctness defects. I strengthened the checkpoint and fixture checks, clarified the test's intent and
reused the existing reply helper. The full spec review was clean at `8bc9cf5d`. No in-app wording changed, so the
wording review did not apply.

### Landing

#### What else landed

This was the only plan in its round. Since the PR's base, main gained only bookkeeping: the trailing review's record and
the review items it queued, and the queue's own commits. None of it changes code, a spec or a test, and the landing's
cross-plan review found no interaction with this plan. The rebase applied without conflicts and left the plan's own
changes exactly as the executor delivered and tested them.

#### The landing's spec review

Skipped. The executor's final spec review of the whole PR was clean, this was the only plan in the round, main gained
only bookkeeping since the PR was based, and the rebase changed nothing in the plan's own diff (checked by comparing the
diff before and after the rebase).

#### Fixes the landing made

None.

#### Checks

Checks run now, on the plan's PR rebased onto the latest main, which is the tree that landed:
`python3 -B scripts/spec-for check` (0 errors), `cargo fmt -p farhelm-supervisor -- --check`, `dprint check TODO.md`,
`python3 -B scripts/todo-picker.py check`, `python -B scripts/check-test-sleeps.py` (no unexplained delays) and
`git diff --check` on the PR's changes. All passed. After the merge, the landing confirmed that main matches the tested
tree apart from the queue's own files.

Reused: the executor's recorder runs of
`cargo nextest run -p farhelm-supervisor --lib -E 'test(direct_agent::runtime::tests::) | test(direct_agent::checkpoint::tests::)'`
(runs 7c02a346-200a-4ddf-9e9a-caf0e9f8e5e1 and 43edc752-5e9f-4426-bcd9-207aea9679d0, 117 passed, no runtime skips) and
its `cargo clippy -p farhelm-supervisor --tests -- -D warnings`. Both covered the PR as delivered (`8bc9cf5d`). Since
then main gained only Markdown bookkeeping and the rebase left the PR's own changes identical, so the tested code is the
code that landed.

Skipped: broader suites, since the PR adds one supervisor test and removes its TODO entry.
