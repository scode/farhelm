## What this was about

If Antigravity (Farhelm) started a development server in one turn, pressing Esc to cancel a later turn could stop the
server too. The chat said only “Turn cancelled.” You asked for a warning in the existing help and cancellation message,
with no extra confirmation or change to which commands stop.

## Things you should know

The Stop turn button's hover and spoken help now explain that stopping a turn, including with Esc, can end commands from
earlier turns. The cancellation message says those commands may have stopped. Farhelm cannot tell which ones did.

The button appears while the agent is waiting on a form. If you press Esc without seeing that help, the cancellation
message may be your first warning. The short keyboard hint stays as it was because a longer hint could cut off the
warning and hide the context meter in a narrow pane.

## Open questions and possible follow-ups

None for this change. A warning before every Esc would need a change to the controls beyond the wording you requested.

## PRs

- [#6895](https://github.com/scode/farhelm/pull/6895/changes) explains how cancellation can affect earlier commands.

## Checks run, reused and skipped

- On Linux, `cargo nextest run --locked -p farhelm-gui --lib` through the test recorder selected questions, stopping,
  keyboard hints and transcript tests. All 172 passed in run `0d9f405b-8b50-4938-b744-0062fb402eea`, including the Stop
  tooltip and cancellation with and without a duration. This covers `cbcee55e`. Only the archive link changed after
  that, so the same results apply to `012c3be4`.
- `cargo fmt -p farhelm-gui -- --check`, `scripts/check-test-sleeps.py`, `scripts/check-agents-md.py`,
  `scripts/spec-for check` (385 warnings, no errors), `releasing/check-changelog.py format`, `dprint check` on the
  active Markdown files and `git diff --check` passed. The archive received only the new entry.
- Skipped live agent tests and the full suite because the change only explains existing behavior. The tests check what
  Farhelm says, not whether a real server exits.

## Review gate

Opus High found gaps in test coverage and a risk of clipping the longer keyboard hint. Both were addressed. Gemini 4
Neon High found no wording issues. Spec review deferred to landing (#6855).

### Landing

#### What else landed

Fourteen plans landed together in this round, this one tenth. The others are `session-activity-and-status-follow-ups`,
`close-and-delete-frozen-shell-tabs`, `guarded-advice`, `preserve-isolation`, `edit-hidden-command`,
`mac-uninstall-list`, `fresh-template-base`, `grant-reach`, `settings-consent`, `suspend-limits`, `restart-jobs`,
`tab-job-lifetime` and `replace-history`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `active-downloads-list` (its last PR: #6864), `background-file-uploads` (#6875), `menu-escape-focus-and-waiting-forms`
  (#6847, #6856, #6861 and #6868), `chat-malformed-requests-and-transcript` (#6845, #6848, #6850 and #6857),
  `chat-shortened-file-edits` (#6844, #6846 and #6852) and `recipe-reconnect` (#6872).
- Three small plans that only record that you closed a finding: `close-chat-speech` (#6869), `close-dialog-scroll`
  (#6870) and `close-request-length` (#6873).

`chat-malformed-requests-and-transcript` changed how the chat shows a turn that a newer prompt overtook, in the same
place where this plan extends "Turn cancelled." The landing joined the two (#6895). Only a cancelled turn gets the new
sentence. An overtaken one gets no such line, as main has it.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). One reviewer did it, and
read the code and the tests for bugs. One more read all fourteen plans of the round against each other and against what
main gained. They found one thing to fix and nothing that needs a decision from you.

The written rules and their history didn't mention the new warning. They do now (#6895). Four more reviewers, who hadn't
seen the first review, read this change and found nothing wrong with it.

#### What changed in the report

- The checks in the report ran before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The report reuses its test run because only a link changed after it. That was true before the rebase. The runs below
  cover the result.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- The Stop turn button, whose help has the warning, shows only while the agent waits on a form. If you press Esc during
  ordinary work, the cancellation message may be the first you hear of it. A warning before every Esc would need more
  than the wording you asked for. Nothing tracks that warning. An open finding in the queue asks to show the button
  whenever a turn runs, which would also show this help (`running-turn-shows-no-stop-control`).
- Nobody tried this with a real agent that left a server running. The executor skipped it because only words changed,
  and the landing left it for the same reason.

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
