## What this was about

An older launch template can still be useful even if Farhelm won't let you save its command again. Undo works by saving
the old copy. When that would fail, a single click on **Delete permanently** used to remove the template for good. You
chose to require confirmation in that case.

## Things you should know

The question shows the saved name even if you've typed a new one. It explains why there's no Undo and starts on
**Cancel**. Escape before confirming keeps the draft. Once you confirm, Escape doesn't stop the deletion. If the helm
refuses, the question stays open and shows the reason.

Deletion still acts on the latest copy under the name shown. If someone fixes it while the question is open, confirming
still deletes it permanently. Ordinary **Delete** still works immediately with about ten seconds to undo. Cancelling the
question leaves any earlier Undo on its original timer. A successful deletion ends that offer.

## Open questions and possible follow-ups

Making the earlier Undo easier to see and explaining when it ends belong to the separate plan for ordinary template
deletion.

## PRs

- [#6898](https://github.com/scode/farhelm/pull/6898/changes) asks before permanently deleting an older template.

## Checks run, reused and skipped

- Recorded `cargo nextest run --locked -p farhelm-gui -E 'test(templates::)'` on Ubuntu x86-64. One of 489 tests
  initially expected focus to return to Cancel even after Escape during a pending request
  (5e19631d-ad67-4c57-8c50-b373142c99f8). That keypress deliberately prevents a later refusal from moving focus. The
  corrected test and a new test simulating Mac clicks passed (f4a92699-1e8a-4e11-a9e4-ab63f2890841). All 490 then passed
  (4dd4e54e-c0a0-4f1b-86bc-c584bba2e112). After two refusal messages changed, all 38 tests in `templates::leave_tests::`
  passed (f38e17e6-fde2-4c00-bdd5-00570034dc45). Reused the remaining coverage at 99566ebf because only those messages
  and the archive link changed.
- Rust and Markdown formatting, test delay checks, changelog format, instruction links and spec structure passed. The
  spec checker reported 386 warnings on unchanged rules. No native Mac run on the Linux worker. Skipped screenshots
  because no existing scene shows this question and the shared prompt layout didn't change.

## Review

Spec review deferred to landing (#6855). Opus High caught focus loss after Mac clicks, unclear advice during another
write and missing keyboard references. I addressed these and verified the corrections. Neon High identified two refusal
messages that now tell you to choose Cancel before checking the template again.

### Landing

#### What else landed

Nineteen plans landed together in this round, this one fifth. The others are `late-action-bell-notifications`,
`ready-checkout-and-cache-follow-ups`, `delete-jobs`, `confirm-trash-row`, `confirm-tensorlake-key`, `import-losses`,
`confirm-adopt`, `confirm-takeover`, `forget-host`, `uninstall-local-loss`, `voice-send`, `claude-endpoint`,
`expired-signin`, `new-tab-focus`, `sandbox-origin`, `linux-survivors`, `checkout-lifetime` and `close-restart-screen`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `chat-malformed-requests-and-transcript` (#6850 and #6857), `chat-shortened-file-edits` (#6844, #6846 and #6852) and
  `recipe-reconnect` (#6872).
- The round before this one: `session-activity-and-status-follow-ups` (#6865, #6871, #6879 and #6890),
  `close-and-delete-frozen-shell-tabs` (#6851 and #6867), `guarded-advice` (#6880), `preserve-isolation` (#6881),
  `edit-hidden-command` (#6883), `mac-uninstall-list` (#6882), `fresh-template-base` (#6884), `grant-reach` (#6893),
  `settings-consent` (#6888), `interrupt-jobs` (#6895), `suspend-limits` (#6885), `restart-jobs` (#6886),
  `tab-job-lifetime` (#6891) and `replace-history` (#6894).
- Small plans that only record that you closed a finding: `close-chat-speech` (#6869), `close-dialog-scroll` (#6870) and
  `close-request-length` (#6873).
- Changes to the instructions for agents and to their tools (#6917, #6918 and #6931).
- Corrections to the written rules (#6914), records of the product council's opinions (#6912), and TODO entries and
  follow-up plans (#6915, #6920, #6921 and #6928).

None of them changes how a template is deleted. `fresh-template-base` (#6884) changes what a new template starts from.
`confirm-trash-row`, just before this plan, uses the same kind of question.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). One reviewer did it, and
read the code and tests for mistakes. One more read all nineteen plans of the round against each other and against what
main gained. They found one thing to fix and nothing that needs a decision from you. A list in the written rules names
the dialogs in which a click on an empty spot keeps the keyboard where it is. The new question was missing from it. More
reviewers, who hadn't seen the first review, then read all the landing's fixes.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- The earlier Undo is still easy to miss, and nothing says when it ends. That belongs to a separate plan,
  `visible-template-undo`, which is waiting in the queue.

The landing leaves nothing else.

#### Checks

Checks run now, on the nineteen plans of this round together. The first reviewers read commit 3bf864ec, the second group
57d3fd54 and the third a3634a00. After a3634a00 the landing changed only two code comments, the names of two tests in a
written rule, and the list of reference pictures. It also moved the round onto what main had gained meanwhile (#6921,
#6928 and #6931), which changes only planning tools, agent instructions, TODO entries and queued plans. That made commit
ffa689b2. The landing checked those changes itself. Merging gives the commits new ids.

On the test worker (Linux on arm64), at a3634a00:

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; all 6835 passed, 19 more are
  ignored by design (run 2787c40f-d37e-4f02-bfb0-2ce81699cca7).
  `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49 tests in the
  first, 48 passed, and the one that pastes is always skipped on Linux (run 520fe1cd-d019-4bf0-9509-8fdae503ef65). Every
  step of the second passed (run c57e979e-e000-4909-9708-7564955f754e).

On two rented cloud machines (Linux on x86_64):

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`, at cb3630d8; all 8103
  passed, 180 more are ignored by design (run a3bbd1eb-6b16-4007-a6b0-61782a3eccec). One of them,
  `the_protocol_survives_a_login_zsh`, passes without checking anything where zsh is not installed, as here.
- After cb3630d8 the landing changed the daily cleanup of cached repositories and the text about Uninstall outside the
  app. The tests of those two and of the helm's channel to the window,
  `cargo nextest run --locked -p farhelm-supervisor -p farhelm-helm --lib` with a filter for them, ran on the final
  version of that code; all 136 passed (run b56d47b4-e7a8-415e-9823-ed106e6fca3b).
- The app's reference pictures, `python3 scripts/check-gui-goldens.py --update`, on the final version of the app's code
  (run 43084733-ac51-4b0e-92f4-35ee89b7abe7). Compared with the pictures that the plans had recorded, only the Uninstall
  question differed, in the light and the dark theme, because the landing made its text longer (#6904). The landing
  looked at both and published them.

On the development machine, at a3634a00, these passed: `python3 -B scripts/test-gui-agent.py` (98 tests of the tool with
which agents drive the app, run 5a333f39-47da-43c7-858e-406d05df7452), `python3 -B scripts/check-gui-lints.py`,
`python3 scripts/check-crate-layering.py`, and `python3 -B scripts/spec-for check` at each of the round's 24 commits.
These passed at ffa689b2: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
`python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
`python3 -B scripts/todo-picker.py check`, `dprint check` (Markdown formatting) on the changed files, and
`python -B scripts/check-test-sleeps.py` with the isolated interpreter.

Earlier runs that failed, and why:

- The first build didn't compile, because plans of this round and main meet in the same code (run
  05c0a143-14c5-43b6-a2a0-a7551bf449d5). The landing fixed it.
- One app test then failed, because two plans of this round treat a tab that opens late differently (run
  2f3d504d-9102-4c66-b713-4151175d616a). The landing joined them (#6913).
- After the first fixes, three app tests failed (run 75131f3b-f1d7-46bc-8122-c07745099d23), and after the second fixes
  two (run 6c5ee3b1-f956-4198-b392-14b5475ba5eb). They expected the earlier words or steps. The landing updated them.
- The first version of the landing's new test for the daily cleanup failed, because the test itself was wrong (run
  ed4f4826-dc79-4b65-8ec0-e5ffb8d5df7e).

Reused: nothing from the reports. Their runs are from before the rebase.

Skipped:

- A Mac, a real agent, a real screen reader and a real cloud sandbox. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
