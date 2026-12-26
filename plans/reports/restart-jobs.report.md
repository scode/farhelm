## What this was about

An agent can leave a build or a server running after it finishes a turn or exits. Restart can stop that work even when
it resumes the conversation. The old help explained resuming the conversation and left out the risk to the job.

## Things you should know

You chose to explain this in the existing help. Restart, Restart with and the action for marked sessions now warn about
background jobs even when the agent is idle or has exited. Separate terminal tabs keep running on Restart. The marked
action can also Replace sessions, so its help explains that Replace can stop jobs too and closes those tabs.

The warning is in hover and screen reader help. Someone who clicks directly can still restart an idle or ended agent
without seeing a question. Cleanup and the conditions for asking have not changed.

## Open questions and possible follow-ups

None.

## PRs

- [#6886](https://github.com/scode/farhelm/pull/6886/changes) explains which jobs Restart can stop.

## Checks run, reused and skipped

- On Linux, the test recorder ran `cargo nextest run --locked -p farhelm-gui --lib` with four slots and retries off. The
  first run covered restart, the launcher, session list and session pane (ec602939-8e7e-4298-b5a8-6750f1d45870, 2,353
  passed). After review, the restart, context menu, recovery card, header, marked action and launcher search tests
  passed on d175a643 (ac1204d2-118a-49b1-b9f2-f6e092d93eb5, 472 passed). Neither run reported runtime skips. After the
  final wording edit, the same 472 passed on bb851db3, the identical tree to b36cf51f
  (fcd0f80c-6f3e-45c7-9362-b6a8e7b82469), with no runtime skips. No tests reused.
- Rust formatting, Markdown formatting of the changed text, changelog, agent instructions, test delays and spec checks
  passed. The spec checker reported 385 warnings and no errors. Only the new archive entry was checked for formatting
  because older entries have unrelated formatting differences.
- Skipped live agents, the full suite and CI. The change concerns help text and leaves process handling alone. The tests
  inspect the help and spoken text. I skipped screenshot comparisons because the existing scenes do not show this hover
  help at the minimum window size. The warning uses existing paragraph help without a line limit. I saw no evidence of
  clipping, but the tests do not establish where that tooltip fits at the smallest window size.

## Review gate

Opus High found four minor issues. I clarified the difference between Restart and Replace, checked the marked menu and
recovery card, tested idle and exited agents independently and updated stale test descriptions.

Spec review deferred to landing (#6855). The change follows the approved plan, so the landing monitor will review the
rebased change.

Gemini 4 Neon High via Antigravity suggested explaining Restart before Replace to match the button. I applied that
wording fix and checked the result locally.

### Landing

#### What else landed

Fourteen plans landed together in this round, this one twelfth. The others are `session-activity-and-status-follow-ups`,
`close-and-delete-frozen-shell-tabs`, `guarded-advice`, `preserve-isolation`, `edit-hidden-command`,
`mac-uninstall-list`, `fresh-template-base`, `grant-reach`, `settings-consent`, `interrupt-jobs`, `suspend-limits`,
`tab-job-lifetime` and `replace-history`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `active-downloads-list` (#6842, #6853 and #6864), `background-file-uploads` (#6875),
  `menu-escape-focus-and-waiting-forms` (#6847, #6856, #6861 and #6868), `chat-malformed-requests-and-transcript`
  (#6845, #6848, #6850 and #6857), `chat-shortened-file-edits` (#6844, #6846 and #6852) and `recipe-reconnect` (#6872).
- Three small plans that only record that you closed a finding: `close-chat-speech` (#6869), `close-dialog-scroll`
  (#6870) and `close-request-length` (#6873).

`menu-escape-focus-and-waiting-forms` reworded nearby notices and questions about Restart and Replace. They don't
contradict the new warning. `replace-history` and `suspend-limits` in this round change other text in the same places.
`fresh-template-base` changes how the same form starts, but none of its text.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). Two reviewers shared the
written rules between them, checked this plan against them, and read its code and tests for bugs. One more read all
fourteen plans of the round against each other and against what main gained. They found nothing to fix and nothing that
needs a decision from you. The landing changed nothing after the review.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- The tests don't show whether the longer help fits in the smallest window, because no reference picture shows this help
  at that size. The landing didn't check it either. This help has no line limit that would cut it off, so neither
  expects a problem. Nothing tracks it.

From the landing's review:

- The website's page on Stop, Restart and Resume says that tabs survive a Restart, but not that background jobs may
  stop. Only a docs refresh may edit it. No note tracks it.

The landing leaves nothing else.

#### Checks

Checks run now, on the fourteen plans of this round together, at commit 5c93be42 unless another is named. The first
reviewers read commit f0865db5, the second group 4705a888 and the third e2c74820. After e2c74820 the landing changed
only one check in one test. While the round was landing, main gained records of the product council's opinions (#6912),
corrections to the written rules (#6914), and TODO entries and wishes from plans you had reviewed (#6915). None of these
changes code. The landing rebased the round onto them as commit f0ea8b72 and kept both sides in two places: a list of
rules that a reviewer gets to read, and two counts in the index of the user experience effort. The code is the same as
in 5c93be42, so the runs there still count. Two more reviewers read the rebased round and found nothing wrong. After
that, main gained two changes to the instructions and tools for reviewing plans (#6917 and #6918), which touch nothing
here. Merging gives the commits new ids.

On the test worker (Linux on arm64):

- The tests of failed starts and failed Restarts that the last change concerns,
  `cargo nextest run --locked -p farhelm-supervisor --lib` with a filter for them; all 29 passed (run
  a296ed23-28ee-44aa-9434-60e9a898edc8). `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings`
  passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`, at e2c74820. Of 49
  tests in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  1151ea4d-a9fc-4d5a-be75-0755a5a94116). Every step of the second passed (run ed0f5f2d-3c72-4c72-8010-9c7e609753ba).

On two rented cloud machines (Linux on x86_64):

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`, at e2c74820; 6763 passed, 19 are
  ignored by design (run fda16280-80da-4889-94fa-70e09555f28d).
- All supervisor tests on failed creations and on Antigravity (Farhelm) sessions, at e2c74820; all 165 passed (run
  7e735e75-be41-4e01-bda4-0d1c077d8e6c).
- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`, at 7b854d80; 8057 of 8059
  passed, and the other two still expected old error messages (see below) (run 903fd03b-fdcd-47b1-947f-82b2b3816078).
  180 are ignored by design. One of the tests that passed, `the_protocol_survives_a_login_zsh`, passes without checking
  anything where zsh is not installed, as here. After 7b854d80 the landing changed only those tests, one more test and a
  list that decides which rules a reviewer gets to read.
- The app's reference pictures, `python3 scripts/check-gui-goldens.py --update`, at 4705a888 with two changed comments
  (run 76f25054-b862-490b-8ad7-2423dfd3d176). Four pictures changed on purpose (#6884). The landing looked at them and
  published them. After that nothing changed in what the app draws.

On the development machine, at f0ea8b72, these passed: `python3 -B scripts/spec-for check` (0 errors) at each of the
round's 18 commits, `python3 -B scripts/test-gui-agent.py` (98 tests of the tool with which agents drive the app, run
f0aeb01e-e26f-447e-ba8f-a800f4fce9d8), `cargo fmt --all --check`, `python3 -B scripts/check-gui-lints.py`,
`python3 scripts/check-crate-layering.py`, `python3 scripts/check-agents-md.py`,
`python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`, `dprint check` (Markdown
formatting) on the changed files, and `python -B scripts/check-test-sleeps.py` with the isolated interpreter.

Earlier runs that failed, and why:

- The first build, at 21255c25, didn't compile, because plans of this round meet in the same code (run
  12dfd5e4-afe5-471a-89c3-4e61b150ef23). The landing fixed it.
- At 8233e2a9, one app test failed, because it covered a case that a plan of this round makes impossible (run
  42fe589e-3043-4c5c-b440-9cd0a2d94cd9). The landing took the case out (#6884). Clippy refused two lines there, which
  the landing also fixed. The reference pictures differed only in the four named above.
- Five supervisor tests that main gained while the plans were being built expected error messages that this round
  rewords on purpose. They failed at 8233e2a9 (run f273df35-41b1-4c3c-8569-a53819e1aa1f), three of them again at
  4705a888 (run 2c5577e1-4e20-4369-b9fa-a5cfea4748c4), and the other two at 7b854d80, where the other 2697 supervisor
  unit tests passed (run e359bab9-6d73-417c-a54d-f21f3ba6ac5a). The landing updated them (#6890), and they pass in the
  runs above.

Reused: nothing from the reports. Their runs are from before the rebase.

Skipped:

- A Mac, a real agent, a real screen reader and a real cloud sandbox. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.
