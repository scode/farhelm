## What this was about

Typing `exit` in a shell tab can end jobs you deliberately detached. The tab closes without a question, so a warning on
the close button alone was easy to miss. You asked for advance notice without another dialog.

## Things you should know

New terminal now shows the shortcut followed by a warning about exiting the new tab's shell. The warning can wrap
without being cut off after a fixed number of lines. When a session needs recovery, the button still explains why you
can't open a tab.

Farhelm still cleans up jobs it can reach when the shell exits. Some detached jobs can survive. The warning describes a
risk and makes no guarantee about a particular job.

## Open questions and possible follow-ups

The next docs refresh should mention that typing `exit` can end detached jobs. The guide to working in a session
describes the effect of closing a tab but calls typing `exit` a clean close without spelling out that consequence. This
code plan leaves the guide to the docs flow.

## PRs

- [#6891](https://github.com/scode/farhelm/pull/6891/changes) adds the warning to New terminal help.

## Checks run, reused and skipped

On Ubuntu x86-64,
`cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^(terminal::set::tests::|layers::tooltip_tests::|components::tests::hover_help::)/)'`
passed all 233 selected tests before and after review. Recorder runs were `f90d08df-65f6-45e5-aac3-4934dcd11cc2` and
`5d54581a-7c2b-4059-ae51-a61cb0aad390`. Reused the second run at f5e089f6 for the final revision because only the
archive entry changed. Coverage includes the shortcut, warning, unavailable control and paragraph help. Rust and changed
Markdown formatting, the new archive entry, test delays, changelog, instruction links and spec structure passed. The 385
spec warnings concern unrelated rules and references. No screenshot fixture shows the changed help. Skipped process
cleanup tests because the change leaves cleanup untouched. The test worker ran Linux. The existing Mac shortcut constant
was unchanged.

## Review gate

Opus High caught that “this tab” could mean the one already open. The warning now names the new tab's shell. Gemini 4
Neon High found no wording issues. Spec review deferred to landing (#6855), as authorized for work that follows the
approved plan.

### Landing

#### What else landed

Fourteen plans landed together in this round, this one thirteenth. The others are
`session-activity-and-status-follow-ups`, `close-and-delete-frozen-shell-tabs`, `guarded-advice`, `preserve-isolation`,
`edit-hidden-command`, `mac-uninstall-list`, `fresh-template-base`, `grant-reach`, `settings-consent`, `interrupt-jobs`,
`suspend-limits`, `restart-jobs` and `replace-history`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `active-downloads-list` (its last two PRs: #6853 and #6864), `background-file-uploads` (#6875),
  `menu-escape-focus-and-waiting-forms` (#6847, #6856, #6861 and #6868), `chat-malformed-requests-and-transcript`
  (#6845, #6848, #6850 and #6857), `chat-shortened-file-edits` (#6844, #6846 and #6852) and `recipe-reconnect` (#6872).
- Three small plans that only record that you closed a finding: `close-chat-speech` (#6869), `close-dialog-scroll`
  (#6870) and `close-request-length` (#6873).

`close-and-delete-frozen-shell-tabs`, second in this round, changes the same written rule about shell tabs. The rule now
holds both texts (#6891): how a frozen tab is closed, and that leaving its shell can end detached jobs.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). One reviewer did it, and
read the code and the tests for bugs. One more read all fourteen plans of the round against each other and against what
main gained. They found one thing to fix and nothing that needs a decision from you. A test's description quoted the
rule in words that it no longer has. The landing corrected it (#6891).

#### What changed in the report

- The checks in the report ran before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- The website's page on working in a session calls typing `exit` a clean way to close a tab and doesn't say that it can
  end detached jobs. Only a docs refresh may edit it, so the plan and the landing left it. No note tracks it.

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
