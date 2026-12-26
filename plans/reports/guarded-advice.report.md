## What this was about

When an agent tried to start a session on a host that asks before YOLO launches, Farhelm gave the same refusal for
several different reasons. The only remedy it named would let every agent on the host start YOLO sessions. You asked for
safer options first.

## Things you should know

The refusal now says what Farhelm could verify. For example, Goose defaults to YOLO. The agent can choose Approve, Smart
approve or Chat instead. If Farhelm cannot reproduce a saved session's start or resume command, the message suggests
starting fresh or using Clone in the app. It doesn't assume an update caused the mismatch.

The permission checks are unchanged. An agent still cannot confirm on your behalf. Command launches still need the host
setting even with `--no-yolo`. So do agents that only support YOLO. Changing the setting cannot make an agent copy a
legacy session that lacks the necessary launch choices.

## Open questions and possible follow-ups

An interrupted managed checkout can still use its original launch after a template edit. The refusal describes that
launch. It doesn't say whether a retry key is safe to change. The manual covers that distinction separately because
using a new key after a lost reply can duplicate work. Changing retry handling was outside this guidance fix.

## PRs

- [#6880](https://github.com/scode/farhelm/pull/6880/changes) suggests safer launches after a YOLO refusal.

## Checks run, reused and skipped

- On Ubuntu x86-64, recorded `cargo nextest run --locked -p farhelm-helm -p farhelm --lib --bins` with filters for YOLO,
  the agent manual and a forged clone. All 42 selected tests passed (8817dbf0-95a0-4b34-a85d-4ff85fd21773). After review
  fixes, included legacy cloning too. All 43 passed (a47d1073-5142-41ea-9def-e1c4d7bbd364) and passed again on the final
  wording (4960080e-b3ab-4927-a480-e36a9b73ace3). No earlier run was reused.
- Rust formatting, changed Markdown, changelog format, instruction links, test delays and spec structure passed. Only
  the appended archive section was checked for formatting because older entries have unrelated differences. The spec
  checker reported 386 warnings, including pre-existing dependency and citation warnings on touched files.
- Skipped the full suite and native macOS testing because the change is confined to shared refusal text and local CLI
  guidance.

## Review

Spec review deferred to landing (#6855). Opus High found no blocking issues. This PR clarifies the retired-agent message
and strengthens tests for legacy copies and the manual's permission examples. The final Neon High review led to seven
wording corrections, including naming the full commands and explaining missing launch choices without guessing the
cause.

### Landing

#### What else landed

Fourteen plans landed together in this round, this one third. The others are `session-activity-and-status-follow-ups`,
`close-and-delete-frozen-shell-tabs`, `preserve-isolation`, `edit-hidden-command`, `mac-uninstall-list`,
`fresh-template-base`, `grant-reach`, `settings-consent`, `interrupt-jobs`, `suspend-limits`, `restart-jobs`,
`tab-job-lifetime` and `replace-history`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `chat-restart-and-helper-cleanup` (#6830, #6836, #6838 and #6849).
- `active-downloads-list` (#6842, #6853 and #6864), `background-file-uploads` (#6875),
  `menu-escape-focus-and-waiting-forms` (#6847, #6856, #6861 and #6868), `chat-malformed-requests-and-transcript`
  (#6845, #6848, #6850 and #6857), `chat-shortened-file-edits` (#6844, #6846 and #6852) and `recipe-reconnect` (#6872).
- Three small plans that only record that you closed a finding: `close-chat-speech` (#6869), `close-dialog-scroll`
  (#6870) and `close-request-length` (#6873).
- A tool that counts what reviews cost (#6876).

None of them changes when an agent may start a YOLO session. `preserve-isolation` and `edit-hidden-command`, the next
two plans of this round, change other refusals and other parts of the same instructions for agents. Their advice agrees
with this plan's.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). Two reviewers shared the
written rules between them, checked this plan against them, and read its code and tests for bugs. One more read all
fourteen plans of the round against each other and against what main gained. They found one thing to fix and nothing
that needs a decision from you.

The written rule still said that the refusal only names the host and the setting. It now also says that a safer launch
comes first where there is one, and that an old session without saved choices can't be copied either way (#6880). Four
more reviewers, who hadn't seen the first review, read this change and found nothing wrong with it.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- If a launch with a managed checkout was interrupted and its template was edited since, a retry still uses the original
  launch, and the refusal describes that one. It doesn't say whether it is safe to change the retry key. The
  instructions cover that separately. Changing how retries work was outside this plan. Nothing tracks it.

From the landing's review:

- In one rare case the refusal gives advice that can't help. An agent started old Grok in YOLO mode with a retry key and
  a managed checkout, that was interrupted before Farhelm retired old Grok, and the template was edited since. A retry
  is then told that the host setting would allow the launch, but old Grok can't be started any more. It needs all of
  that together, so the landing left it. Nobody has seen it happen, and nothing tracks it.
- The website's page on approving agent requests says that the refusal names the host and the setting. That is true but
  leaves out the safer launches. Only a docs refresh may edit it. No note tracks it.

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
