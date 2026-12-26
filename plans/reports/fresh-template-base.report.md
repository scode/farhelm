## What this was about

A template that named an agent but omitted permissions could silently reuse YOLO from an earlier launch. It could also
reuse a wrapper command and run on the open session's machine or in a recently used folder.

You chose the same starting point for all five direct shortcuts. Command-J, a template sequence outside New, the
lightning button, a number shortcut and the switcher's Quick Launch row now start in the home folder on the machine
running the helm, with the chosen agent's own default permissions and no wrapper.

## Things you should know

A template can still set any of those choices. If only the host changes, the folder defaults to home there. Later
templates keep earlier choices unless they override them or the new agent cannot use them. An incomplete launch opens
New with those choices intact. Host confirmation and what a successful launch remembers are unchanged. Some agents
default to YOLO.

A sequence inside New edits the visible form. Picking from the switcher's templates section also opens ordinary New for
editing. Both still use New's usual defaults.

## Open questions and possible follow-ups

The launch templates guide still says direct launches follow the open session and recent folders. The next docs refresh
should correct “What a direct launch fills in”. Code plans leave that page to the docs flow.

Only tests now supply a hidden draft that waits for folder history. I kept that behavior because this plan explicitly
preserves the rule for drafts that depend on history. Removing it would require retiring that rule separately.

## PRs

- [#6884](https://github.com/scode/farhelm/pull/6884/changes) fixes direct template defaults and closes the report about
  inherited approvals.

## Checks run, reused and skipped

Both runs used Ubuntu x86-64 and
`cargo nextest run --locked -p farhelm-gui --lib -E 'test(/^templates::|^launcher::|^main_view_tests::|^switcher::/)'`.
The recorder IDs were `9377912b-a80c-4155-b05d-6e6b235aa9ab` before review fixes and
`e9749a2f-40c8-40c9-8041-d5c48c1be060` at f90332ef.

All 1,459 selected GUI tests passed before and after review fixes. They compare the five shortcuts with ordinary New,
including prior YOLO, explicit overrides, custom agents, sandbox placement, delayed replies and refused launches. Reused
the second run at f90332ef because the last edit only added the PR link to the archive. Rust formatting, test delay
checks, changelog format, instruction links and spec structure passed. The spec checker reported 385 warnings. Markdown
formatting passed for changed text. Checking the entire archive also flagged older entries, which I left untouched.
Skipped screenshot comparisons and unrelated suites because no drawing or backend code changed.

## Review gate

Opus High found no blocking bug. I extended the sandbox and custom agent checks, clarified which switcher action
launches, made the choice of defaults explicit and corrected stale descriptions. Spec review deferred to landing
(#6855). Skipped the wording review because no in-app text changed.

### Landing

#### What else landed

Fourteen plans landed together in this round, this one seventh. The others are `session-activity-and-status-follow-ups`,
`close-and-delete-frozen-shell-tabs`, `guarded-advice`, `preserve-isolation`, `edit-hidden-command`,
`mac-uninstall-list`, `grant-reach`, `settings-consent`, `interrupt-jobs`, `suspend-limits`, `restart-jobs`,
`tab-job-lifetime` and `replace-history`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `active-downloads-list` (#6842, #6853 and #6864), `background-file-uploads` (#6875),
  `menu-escape-focus-and-waiting-forms` (#6847, #6856, #6861 and #6868), `chat-malformed-requests-and-transcript`
  (#6845, #6848, #6850 and #6857), `chat-shortened-file-edits` (#6844, #6846 and #6852) and `recipe-reconnect` (#6872).
- Three small plans that only record that you closed a finding: `close-chat-speech` (#6869), `close-dialog-scroll`
  (#6870) and `close-request-length` (#6873).

`menu-escape-focus-and-waiting-forms` added a test with a shortcut that names no folder and is refused because the last
folder can't be read. With this plan such a shortcut starts in the home folder at once, so the case no longer exists.
The landing took it out of the test and kept the other two cases (#6884).

`restart-jobs` and `replace-history`, later in this round, also change the launcher. They touch other parts of it.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). Two reviewers shared the
written rules between them, checked this plan against them, and read its code and tests for bugs. One more read all
fourteen plans of the round against each other and against what main gained. They found the test above and some comments
that this plan had made untrue, and nothing that needs a decision from you. The landing fixed both (#6884). The app's
code is as the executor left it, except that one unused import is gone. Four more reviewers, who hadn't seen the first
review, read these changes and found nothing wrong with them. The new pictures came later. Three further reviewers read
that change, but they saw only the checksums of the pictures. Only the landing looked at the pictures themselves.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The report says that no drawing changed, so it skipped the reference pictures. Two of them did change, in light and
  dark. They show an incomplete quick launch. The folder is now `~` instead of the last one used, and one of them no
  longer lists recent launches, because that scene never answers the later request for them. In the app they appear when
  the form opens. The landing looked at the new pictures and published them.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- The website's page on launch templates still says, under "What a direct launch fills in", that a direct launch follows
  the open session and recent folders. That is no longer true. Only a docs refresh may edit it, so the plan and the
  landing left it. No note tracks it.
- The code that lets a hidden launch wait for the folder history is now used only by tests. The plan explicitly kept the
  rule for it, so removing it means retiring that rule first. Two reviewers raised it too. Nothing tracks it.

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
