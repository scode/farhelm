# Screen reader announcements in open chats

## What this was about

A screen reader user waiting in an open chat might miss a question or permission request. The session stays quiet, and
the next key they type could answer a request they never heard.

## Things you should know

You chose to drop this report. I removed it from the feedback queue and archived the decision. Farhelm behaves as
before. That leaves the possible missed announcement and unintended answer unchanged. Actual speech remains untested.

## Open questions and possible follow-ups

None. The two other reports from the same decision have separate plans.

## PRs

- [#6869](https://github.com/scode/farhelm/pull/6869/changes) closes the report about open chat announcements.

## Checks run, reused and skipped

I checked the diff for the single removal and preserved decisions. The instruction and spec checks passed. The Markdown
formatter passed on the index, active ledger and new archive entry. The full archive still fails on older entries, which
I left alone to preserve unrelated records. I reused no test runs and skipped runtime tests because only records
changed.

## Review gate

Opus High found no issues. I verified the subsequent PR link locally. Spec review deferred to landing (#6855). I skipped
the wording review because no in-app text changed.

### Landing

#### What else landed

Nine plans landed together in this round, this one seventh. The others are `active-downloads-list`,
`background-file-uploads`, `menu-escape-focus-and-waiting-forms`, `chat-malformed-requests-and-transcript`,
`chat-shortened-file-edits`, `recipe-reconnect`, `close-dialog-scroll` and `close-request-length`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `delete-trash-and-bell-notices` (#6816, #6820, #6825, #6834, #6837 and #6843) and `chat-restart-and-helper-cleanup`
  (#6830, #6836, #6838 and #6849).
- Changes to the instructions for agents and to a tool that counts review costs (#6874 and #6876).

None of them changes what a screen reader hears in an open chat. Other plans of the round also took findings out of the
feedback queue, and the landing kept every removal and every recorded decision.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). One reviewer did it for
this plan and the two others that close a finding from the same decision. One more read all nine plans of the round
against each other and against what main gained. They found nothing to fix and nothing that needs a decision from you.
The landing changed nothing after the review.

#### What changed in the report

- The checks in the report ran before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

Farhelm behaves as before, as you decided. The landing leaves nothing.

#### Checks

Checks run now, on the nine plans of this round together, at commit 43815eae unless another is named. What lands is the
content of that commit. Merging gives the commits new ids. The first reviewers read commit 5cbf086e. After it, the
landing changed one test script, one comment in a test, three texts of rules or briefs and some findings, and nothing in
the app, the helm or the supervisor.

On the test worker (Linux on arm64):

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6753 passed, 19 are ignored by
  design (run 19950564-9bf0-450f-8a6f-abb05b82b36b).
  `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49 tests in the
  first, 48 passed, and the one that pastes is always skipped on Linux (run f08ff159-76e1-4b62-b410-89cf17b6bc02). Every
  step of the second passed (run 0ec4d8be-e7e5-429e-b172-9420c97f54f0).

On two rented cloud machines (Linux on x86_64):

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7995 passed, 180 are
  ignored by design (run 20c38930-3f50-4d6a-8a07-ac84c200747c). One of them, `the_protocol_survives_a_login_zsh`, passes
  without checking anything where zsh is not installed, as here. This ran at ff2783a2, which differs only in a small
  change to the app that the landing took back, with its test, and in rule texts.
- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  4e82851f-5cc4-45a8-81f5-8daec2d8b924). This ran at 5cbf086e. The app's code is the same.

On the development machine, these passed: `python3 -B scripts/spec-for check` (0 errors) at each of the round's 19
commits, `python3 -B scripts/test-gui-agent.py` (98 tests of the tool with which agents drive the app, run
20408762-c765-417d-9949-be6e349e62c1), `cargo fmt --all --check`, `python3 -B scripts/check-gui-lints.py`,
`python3 scripts/check-crate-layering.py`, `python3 scripts/check-agents-md.py`,
`python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`, `dprint check` (Markdown
formatting) on the changed files except the triage archive, which already failed it on main, and
`python -B scripts/check-test-sleeps.py` with the isolated interpreter.

Earlier runs that failed, and why:

- The first clippy run, at edf7fe7f, stopped at a test that didn't compile because two of the plans meet in it. The
  landing fixed it (#6844).
- At 5cbf086e, one test of the first suite that drives the app failed because it expected the old words of the Replace
  form (run b4edd777-e263-4510-a930-8e208e87e4b0). The landing changed the test (#6868). The app's unit tests passed
  there (run 20509e5f-77ff-4aba-85cd-b36014d049f5), and so did the second suite (run
  e147a8d5-61e5-4333-a005-500d46c20aca) and the 98 tests (run 612fe103-b61b-494f-a8d4-b960d4ea1f3e).
- A build on a rented machine ran out of memory before any test started (run 48d344c0-c778-4ddf-973d-5d8d59ccaa98). It
  was repeated in smaller steps.
- The landing tried a small change to Downloads. Its own test first didn't compile (run
  3e1ac6d2-a7f6-4351-bb68-d6464eaf2919) and then failed, because the case it was for can't happen (run
  d7276e73-fd64-4471-8dfb-442443859eb4, the other 6753 passed). The landing took the change back.
- One of the 98 tests, `test_stop_tree_stops_every_process_under_a_matching_root`, failed once in a pass that wasn't
  recorded, on a very busy machine, and passed seconds later in the run above. It expects a stopped process to be gone
  at once. This round doesn't touch it, and TODO.md already lists the fix.

Reused: nothing from the reports. Their runs are from before the rebase.

Skipped:

- A Mac, a real agent, a real screen reader and a real cloud sandbox. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
