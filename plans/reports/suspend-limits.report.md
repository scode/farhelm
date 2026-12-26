## What this was about

Suspend promised that a container's processes would continue on Resume. Rebooting the machine running that container
ends the processes, even though saved files survive. You asked for that distinction in the existing help and on the
suspended session page, without adding a question.

## Things you should know

The container's Suspend menu description, hover help, spoken help and suspended session page explain the reboot risk.
Pausing still frees CPU and keeps memory in use. Tensorlake sandbox wording and billing information stay the same.
Nothing changes about what Farhelm stops, preserves or starts.

## Open questions and possible follow-ups

The separate Stop and suspend help, the Hosts confirmation and the bulk Suspend explanation still describe ordinary
suspension without the reboot caveat. I left them alone because this decision covered Suspend help and the suspended
session page. A follow-up could repeat the warning there for people who go straight to those actions.

## PRs

- [#6885](https://github.com/scode/farhelm/pull/6885/changes) explains what a reboot does to paused container processes.

## Checks run, reused and skipped

On Ubuntu x86-64, ran
`cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(session_pane::environment_tests|session_list::environment_tests|hosts::lifecycle|environment_ui::)/)'`
through the recorder. All 68 selected tests passed in `8cd6c940-856b-43ee-a86e-61b3f1415444`. With the menu test, all 69
passed in `bed76f74-90dc-46aa-8873-6adb98d595d3` and again with final wording in `872382b4-f58c-4c9d-a584-a0a7a77cbf7a`.
The tests check container and sandbox text, including what a screen reader hears. No earlier test result was needed for
the final revision.

Rust and changed Markdown formatting, changelog, test delays, instruction links and spec structure passed. Checked only
the new archive entry to leave older formatting alone. None of the 385 spec warnings name the changed files. No
screenshot fixture shows the changed container text. Skipped reboot and provisioning tests because only wording changed.

## Review gate

Opus High caught the menu's unqualified promise and a gap in the spoken description. Both are fixed. Applied three
Gemini 4 Neon High wording suggestions, including distinguishing paused processes from an agent deliberately stopped
before suspension. Spec review deferred to landing (#6855), as you authorized for work that follows the approved plan.

### Landing

#### What else landed

Fourteen plans landed together in this round, this one eleventh. The others are
`session-activity-and-status-follow-ups`, `close-and-delete-frozen-shell-tabs`, `guarded-advice`, `preserve-isolation`,
`edit-hidden-command`, `mac-uninstall-list`, `fresh-template-base`, `grant-reach`, `settings-consent`, `interrupt-jobs`,
`restart-jobs`, `tab-job-lifetime` and `replace-history`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `active-downloads-list` (#6842, #6853 and #6864), `background-file-uploads` (#6875),
  `menu-escape-focus-and-waiting-forms` (#6847, #6856, #6861 and #6868), `chat-malformed-requests-and-transcript`
  (#6845, #6848, #6850 and #6857), `chat-shortened-file-edits` (#6844, #6846 and #6852) and `recipe-reconnect` (#6872).
- Three small plans that only record that you closed a finding: `close-chat-speech` (#6869), `close-dialog-scroll`
  (#6870) and `close-request-length` (#6873).

None of them changes what Suspend does or says. `session-activity-and-status-follow-ups`, first in this round, touches
the code of the same menu, but changes nothing you see in it.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). Two reviewers shared the
written rules between them, checked this plan against them, and read its code and tests for bugs. One more read all
fourteen plans of the round against each other and against what main gained. They found nothing to fix and nothing that
needs a decision from you. The landing changed one line of a test, because the project's lint refused it (#6885).

#### What changed in the report

- The checks in the report ran before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The report names the places that still lack the reboot warning. The question for a single session under **Stop and
  suspend** does include it.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- The help of **Stop and suspend**, the question in Hosts and the explanation of a bulk Suspend still describe
  suspending without mentioning a reboot. Your decision covered the Suspend help and the page of a suspended session.
  Both reviewers raised it too. Your wider answer also mentions "existing questions", so you may want these to follow.
  Nothing tracks it.
- Nobody rebooted a machine with a suspended container for this. The executor skipped it because only words changed, and
  the landing left it for the same reason.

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
