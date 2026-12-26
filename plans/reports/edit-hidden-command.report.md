## What this was about

If an agent tried to set a model on a template that runs a command, Farhelm refused and told it to delete and recreate
the template. The listing tells the agent that a command is set but omits its text. Even with approval to delete, the
agent might have no way to put the command or its resume command back.

## Things you should know

As requested, both the refusal and the agent instructions now point to editing the existing template in Templates. The
refusal still happens before approval and leaves the saved commands alone. A new template with conflicting settings used
to get the same advice. There's no saved copy to edit in that case, so the message explains which flags to omit for each
kind of launch.

## Open questions and possible follow-ups

None. Agents can still request deletion with approval. The decision concerned the advice, and left permissions alone.

## PRs

- [#6883](https://github.com/scode/farhelm/pull/6883/changes) preserves hidden commands by pointing to an in-place edit.

## Checks run, reused and skipped

On Linux x86_64, through the test recorder with four slots and no retries, ran
`cargo nextest run --locked -p farhelm -p farhelm-helm --lib --bin farhelm -E 'test(/agent_instructions::|template/)'`
for the manual, template writes, hidden commands and refusal paths. All 101 passed on 4ecfd330 (run
`6ab1ec46-8903-4fbc-8f8b-fd429cebf618`). After review, all 101 passed again on b7814bb2 (run
`46464407-bea8-4f43-bc93-d157d91b86d2`). Neither run reported a runtime skip. The final wording passed the same 101
tests (run `2b8e32e7-7178-44fe-aaca-07022b72d6b3`, no runtime skips). The tested revision f298667d has the same tree as
PR head 458a5d78.

Checked Rust formatting, whitespace, test delays, agent instructions, changelog format and spec structure (385 warnings,
zero errors). Checked Markdown formatting on the changed files, limiting the archive check to the new entry because
older frozen entries fail formatting. Reused the tests after adding the PR link, which only changed the archive. Skipped
the full suite, live agents and manual CI because the change only affects guidance and the selected tests exercise both
paths.

## Review gate

Opus High reviewed the change. I clarified both ways to fix a new template, restored the warning about copying commands
and the separate explanation of retired templates, and tightened the tests. Spec review deferred to landing (#6855). The
work follows the approved plan, so the landing monitor will run the full spec review once on the rebased change.

Gemini 4 Neon High reviewed the wording through Antigravity. Both suggestions are in the PR. The refusal names both ways
a template can change and includes `--prompt-file` among the conflicting flags on creation.

### Landing

#### What else landed

Fourteen plans landed together in this round, this one fifth. The others are `session-activity-and-status-follow-ups`,
`close-and-delete-frozen-shell-tabs`, `guarded-advice`, `preserve-isolation`, `mac-uninstall-list`,
`fresh-template-base`, `grant-reach`, `settings-consent`, `interrupt-jobs`, `suspend-limits`, `restart-jobs`,
`tab-job-lifetime` and `replace-history`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `active-downloads-list` (#6842, #6853 and #6864), `background-file-uploads` (#6875),
  `menu-escape-focus-and-waiting-forms` (#6847, #6856, #6861 and #6868), `chat-malformed-requests-and-transcript`
  (#6845, #6848, #6850 and #6857), `chat-shortened-file-edits` (#6844, #6846 and #6852) and `recipe-reconnect` (#6872).
- Three small plans that only record that you closed a finding: `close-chat-speech` (#6869), `close-dialog-scroll`
  (#6870) and `close-request-length` (#6873).

None of them touches templates that run a command, or what agents are told about them. `guarded-advice` and
`preserve-isolation`, just before this plan, change other parts of the same instructions for agents. The three fit
together.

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

- An agent that adds `--yolo` to a template that starts an agent is told to ask you, although it may have meant
  `--permissions yolo`. The refusal for a new template does name `--permissions`. It was so before this plan and is
  outside your decision, so the landing left it. The user experience effort has a report on the same missing advice for
  `--yolo` (`command-refusals-use-launcher-words`). It doesn't name this refusal.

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
