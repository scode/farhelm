### What this was about

Clicking an explanation in Settings could grant folder trust across hosts or turn conversation hooks back on while
someone was trying to copy the path to remove them. Both switches save immediately.

### Things you should know

Only the switch and its short label now change the setting. The agent icon and explanatory paragraphs sit outside the
click target. The switch is now beside its label on the left. The full explanations stay available to screen readers.
Selecting and copying text also works while Settings waits for the saved choice. A slower file copy started earlier
cannot overwrite that copy.

### Open questions and possible follow-ups

None.

### PRs

- [#6888](https://github.com/scode/farhelm/pull/6888/changes) separates the explanations from the switches.

### Checks run, reused and skipped

- On Linux, 584 Settings tests passed before review (c025ccdc-a35a-462c-907f-de211da404b0). After review, all 689
  selected tests passed (35982a58-18d3-4fab-ba6e-b3422ba55c72). Both ran `cargo nextest run --locked -p farhelm-gui`
  with four slots and no retries. The second run added the dialog layer and checkbox tests. The tests exercise
  selection, copying, label clicks, Space, accessible descriptions and the save requests. They dispatch the Mac Edit
  menu action on Linux. The native Mac menu itself was not exercised because the change is in shared action handling.
- `python3 scripts/check-gui-goldens.py --jobs 16 --update` on Linux produced 820 images
  (69b52662-e3b4-4ebe-9089-4dcb9933cea8). I inspected and refreshed the 12 changed references for six agent pages in
  both themes.
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings` passed before and after review. One interrupted
  attempt returned no result. Rust formatting, Markdown formatting on the changed entries, whitespace, instruction, spec
  structure, test delay and changelog checks passed with existing warnings. The runtime checks cover 9cafdedb, before
  the screenshot references and archive link were added. Those data changes do not affect the compiled controls.

### Review gate

Opus High found that copying with focus on the dialog could bypass clipboard tracking. The fix covers that focus state
and the Edit menu, keeps the label's usual contrast and updates the comments and screenshots. User-facing text review
was skipped because no in-app wording changed. Spec review deferred to landing (#6855).

### Landing

#### What else landed

Fourteen plans landed together in this round, this one ninth. The others are `session-activity-and-status-follow-ups`,
`close-and-delete-frozen-shell-tabs`, `guarded-advice`, `preserve-isolation`, `edit-hidden-command`,
`mac-uninstall-list`, `fresh-template-base`, `grant-reach`, `interrupt-jobs`, `suspend-limits`, `restart-jobs`,
`tab-job-lifetime` and `replace-history`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `active-downloads-list` (#6842, #6853 and #6864), `background-file-uploads` (#6875),
  `menu-escape-focus-and-waiting-forms` (#6847, #6856, #6861 and #6868), `chat-malformed-requests-and-transcript`
  (#6845, #6848, #6850 and #6857), `chat-shortened-file-edits` (#6844, #6846 and #6852) and `recipe-reconnect` (#6872).
- Three small plans that only record that you closed a finding: `close-chat-speech` (#6869), `close-dialog-scroll`
  (#6870) and `close-request-length` (#6873).

`background-file-uploads` and `active-downloads-list` are about moving files to and from a host. This plan's copy
protection is about the clipboard: a slower copy of a file's contents can't replace text that you copied later. They
don't affect each other. The landing merged the lists of reference pictures.

#### The landing's review

This plan had left its check against the written rules to the landing, as you allowed (#6855). Two reviewers shared the
written rules between them, checked this plan against them, and read its code and tests for bugs. One more read all
fourteen plans of the round against each other and against what main gained. Both reviewers of this plan found the same
gap, and nothing that needs a decision from you.

If you select an explanation and a question opens above Settings, copying with the keys still copied the text, but went
around the protection against a slower file copy that started earlier. The landing moved that copy to one place that
covers every dialog, and added a test (#6888). It also corrected a comment in the code. Four more reviewers, who hadn't
seen the first review, read this change and found the fix sound. One of them noticed that a later change to this code
would not have shown its reviewer the written rule that a newer copy cancels a slower file copy. The landing fixed that,
and corrected a second comment. Three further reviewers read both and had no objection.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PR is no longer a draft.
- The report says that a slower file copy can't overwrite the text you copied. That now also holds while a question is
  open above Settings.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- The Mac's Edit menu itself was not tried, because the change is in code that all platforms share. The tests send its
  Copy command on Linux.

From the landing's review:

- Other switches still change when you click their explanation. Examples are **Create Tensorlake sandboxes without
  asking**, which stops Farhelm from asking before a sandbox that bills, and the permissions in a host's settings, such
  as **Run farhelm commands without asking**. One of the reviewers noticed the Tensorlake switch. Your decision named
  only folder trust and hook setup, so the plan and the landing left the others. You may want them to follow. Nothing
  tracks it.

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
