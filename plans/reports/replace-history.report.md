### What this was about

After a host reboot, Restart can still resume an interrupted conversation. Someone choosing Replace with to change
models saw that the old session would be deleted, but nothing about losing the conversation if the agent had stopped and
no tabs were open. The maintainer chose to explain that loss in the existing form.

### Things you should know

If Restart can resume the conversation and nothing is running, the launcher now says “If you replace this session, you
can't use Restart to resume this conversation in Farhelm.” This covers exits, interruptions and failures. It makes no
claim about recovery outside Farhelm.

If Restart becomes available while the form is open, the new warning has to appear before Enter can confirm it. The
launch button still confirms deletion. The warning gives no permission to stop an agent or close tabs that appeared
after the press. Running sessions keep their existing warnings.

### Open questions and possible follow-ups

None.

### PRs

- [#6894](https://github.com/scode/farhelm/pull/6894/changes) explains what happens to a resumable conversation in
  Replace with.

### Checks run, reused and skipped

- Linux GUI library tests through the recorder and nextest, four slots, no retries. All 1,108 launcher and replacement
  tests passed on 9e77c85c (5050d6d8-2b33-4ad1-abd9-8a57d0e8db1c). Reused that coverage outside Replace with because
  only test assertions, comments and wording changed afterwards.
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(replace) | test(launcher::)'`
- All 57 Replace with tests passed with stronger live warning assertions on 90717664
  (81d0127a-3d76-4d24-b523-4c7367f7a57b) and again with the final wording on 2f62aa6c, the same tree as 34943780
  (3a017bae-768e-4063-b940-21d6d9bdf404). No runtime skips.
  `cargo nextest run --locked -p farhelm-gui --lib -E 'test(replace_with_tests::)'`
- Rust formatting, Markdown formatting of affected files and the appended archive entry, whitespace, agent instructions,
  changelog format, test delays and spec structure passed. The spec checker reported 385 warnings. Filtering by diff
  showed 384 outside the changed files and one about “no longer” in the unchanged create-before-delete rule (R-5ET5A).
  None concern the new warning.
- Skipped screenshot comparison because the Replace with scene shows a running agent and the drawing code is unchanged.
  Skipped the full workspace suite, live agents and CI because the launcher tests exercise the changed warning,
  accessible text and requests directly. No supervisor or provider behavior changed.

### Review gate

Opus High found three wording issues. Corrected the changelog, the rule's coverage of failures and a comment.

Spec review deferred to landing (#6855). The change follows the approved plan, so the landing monitor reviews the
rebased change. Neon High through Antigravity flagged “link” as ambiguous. The warning now names the Restart action.

### Landing

#### What else landed

Fourteen plans landed together in this round, this one last. The others are `session-activity-and-status-follow-ups`,
`close-and-delete-frozen-shell-tabs`, `guarded-advice`, `preserve-isolation`, `edit-hidden-command`,
`mac-uninstall-list`, `fresh-template-base`, `grant-reach`, `settings-consent`, `interrupt-jobs`, `suspend-limits`,
`restart-jobs` and `tab-job-lifetime`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `menu-escape-focus-and-waiting-forms` (#6847, #6856, #6861 and #6868), `chat-malformed-requests-and-transcript`
  (#6845, #6848, #6850 and #6857), `chat-shortened-file-edits` (#6844, #6846 and #6852) and `recipe-reconnect` (#6872).
- Three small plans that only record that you closed a finding: `close-chat-speech` (#6869), `close-dialog-scroll`
  (#6870) and `close-request-length` (#6873).

`menu-escape-focus-and-waiting-forms` changed what the same form does while it waits for another launch or after a
failed one. The new warning stays in both cases. `restart-jobs`, two places before this plan, warns about background
jobs in the help of Restart, **Restart with** and the action for marked sessions. The help of **Replace with** doesn't
get that warning. The two don't contradict each other.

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

From the landing's review:

- In one case the warning says too much. If you enter the ID of the same conversation in the form, the new session
  continues it, and Restart can resume it again. The warning still says that you can't. Both reviewers noticed it. The
  wording review had chosen these words because a more exact one was hard to understand, so the landing kept them.
  Nothing tracks it.
- In a rare case the warning is missing. Restart can be unavailable for an Antigravity (Farhelm) session while Farhelm
  still keeps its conversation, which **Restart with** other settings could use. **Replace with** drops it without
  saying so. Both reviewers noted it. The plan limits the warning to conversations that Restart can resume, so the
  landing left it. Nothing tracks it.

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
