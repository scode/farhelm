### What this was about

A frozen shell tab could keep an ended session or failed chat from being deleted or replaced, even after the user agreed
to close all tabs. Closing just the frozen tab could also fail, leaving the user to delete a session they wanted to
keep. The maintainer chose to let Farhelm end a frozen tab when it can verify which process belongs to it, including
after a supervisor restart.

### Things you should know

Close leaves the agent and other tabs running. Stop can close frozen tabs when the user agreed to stop the session with
tabs open. If the user saw no tabs, Stop refuses before stopping the agent when a shell may still run. Delete and
Replace apply the same tab checks to ended sessions and to the particular failed chat the user saw. A warning about
other tabs doesn't cover a shell that disappeared from the list and may still be running. Farhelm checks before it
starts teardown, even when that shell has started answering again.

Farhelm still refuses when it can't verify the target. A damaged record can still prevent deletion. On Linux a tab whose
process group is uncertain can also require a working systemd user manager. A failed first cleanup of a live shell
leaves the next Close to the user. Once Farhelm knows the shell exited, it hides the tab and retries cleanup. A new live
answer restores the tab and wakes the supervisor to reconnect. Pending retries last only until the supervisor restarts.

### Open questions and possible follow-ups

No decision needed. A way to force deletion despite damaged records and broader changes to tab numbering and recovery
advice have separate plans. Outside systemd scopes, a job that detaches from its shell, drops its identifying markers
and ignores hangup can survive. The plan keeps the existing process cleanup limits because Farhelm cannot safely
attribute such a job to the tab.

### The PRs

- [#6851](https://github.com/scode/farhelm/pull/6851/changes) lets a confirmed Delete or Replace end verified frozen
  tabs.
- [#6867](https://github.com/scode/farhelm/pull/6867/changes) lets Close and Stop end them and protects retries against
  a different terminal taking over.

### Checks run, reused and skipped

- All 185 selected Linux tests passed on the final tree c6518ef7 (13d031f3-2dc9-490c-ba39-29f5d3b43f8e), with no runtime
  skips. The supervisor and end-to-end tests covered real frozen hosts, restarts, failed chats, jobs that ignore hangup,
  scope checks, hidden shells, replacement terminals and automatic recovery. An early failed-chat test omitted the
  agent's launch record (a041061d-fa3c-42ea-8d48-a7a60255b01a). It passed in isolation after the fixture was corrected
  (f8b2d38f-ce52-4735-ad2d-d165cbb904c5) and in the final run. An earlier test build also caught a moved path in a new
  fixture (c5ae55a9-3b29-4e96-8c48-a471fffe6963), fixed before rerunning. The recorder ran
  `cargo nextest run --locked -p farhelm-supervisor -p farhelm --lib --test e2e -E '<tab, host, reconnect and teardown selection>'`
  with four slots and no retries.
- Clippy on both affected packages, Rust and Markdown formatting, changelog, instructions, spec and test-delay checks
  passed. The manifest, instruction and spec checks still report warnings. No new undeclared product rule appeared.
- Reused the Markdown and instruction checks from 25049947 after the last wording edits because only Rust strings, their
  formatting and test assertions changed. Skipped unrelated suites and GUI snapshots because the changes concern
  supervisor behavior and refusal text. The worker ran Linux, so macOS process handling was not exercised directly.

### Review gate

Opus reviewed each PR at high effort. The fixes included checking the process before cleanup and restoring hidden live
tabs. Independent spec reviews of both PRs and the whole stack found consent and retry gaps. The fixes were verified by
fresh delta reviews through ef3c1e01. Gemini 4 Neon at high effort reviewed the stack's wording. All 12 findings were
addressed, including clearer verification failures and advice after a systemd timeout. The wording changes were verified
locally and in the final test run.

### Landing

#### What else landed

Fourteen plans landed together in this round, this one second. The others are `session-activity-and-status-follow-ups`,
`guarded-advice`, `preserve-isolation`, `edit-hidden-command`, `mac-uninstall-list`, `fresh-template-base`,
`grant-reach`, `settings-consent`, `interrupt-jobs`, `suspend-limits`, `restart-jobs`, `tab-job-lifetime` and
`replace-history`.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `slash-menu-keeps-the-pick` (#6812 and #6821), `returned-prompt-missing-file-row` (#6823), `recent-agent-views`
  (#6818) and `launcher-and-template-form-polish` (#6811, #6814, #6817 and #6826).
- `dictation-kept-recording-follow-ups` (#6813, #6819, #6829, #6835 and #6840), `approval-card-focus-and-shortcut`
  (#6815, #6824 and #6833), `sidebar-width-drag-and-read-state` (#6822, #6828, #6832 and #6841) and
  `bulk-action-prompts-and-marks` (#6827, #6831 and #6839).
- `delete-trash-and-bell-notices` (#6816, #6820, #6825, #6834, #6837 and #6843) and `chat-restart-and-helper-cleanup`
  (#6830, #6836, #6838 and #6849).
- `active-downloads-list` (#6842, #6853 and #6864), `background-file-uploads` (#6875),
  `menu-escape-focus-and-waiting-forms` (#6847, #6856, #6861 and #6868), `chat-malformed-requests-and-transcript`
  (#6845, #6848, #6850 and #6857), `chat-shortened-file-edits` (#6844, #6846 and #6852) and `recipe-reconnect` (#6872).
- Three small plans that only record that you closed a finding: `close-chat-speech` (#6869), `close-dialog-scroll`
  (#6870) and `close-request-length` (#6873).
- Records of the product council's advice and of your decisions on findings (#6854 and #6855) and a TODO entry (#6858).
- Changes to the instructions for agents, to the tool that checks them and to a tool that counts review costs (#6859,
  #6866, #6874 and #6876), and plans for 59 of your review decisions (#6863).

`session-activity-and-status-follow-ups`, just before this plan, and `chat-restart-and-helper-cleanup` changed the same
code that ends a session's processes. The landing joined them. If Farhelm can't tell whether the agent is still running,
Delete now says "Farhelm cannot tell whether this session's agent is still running", the reason in brackets, and "so
nothing was deleted" (#6851). The rule about which processes Farhelm ends with a session or a tab now holds the text of
`chat-restart-and-helper-cleanup` and of this plan (#6867).

`tab-job-lifetime`, later in this round, adds a warning to New terminal's help. It changes nothing about how tabs are
closed.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fourteen plans of the round against each other and against what main gained. They found one bug
to fix and nothing that needs a decision from you.

All three reviewers found it. Suppose you close a frozen tab, its shell turns out to have exited, and the first cleanup
fails. The tab is hidden while Farhelm tries again. A Stop during that time was refused because of open tabs, although
none was shown. The landing fixed it and extended a test (#6867). Four more reviewers, who hadn't seen the first review,
read this fix and found nothing wrong with it.

The landing's version of the message above got its own wording review. It had no objection to the sentence itself, only
to some of the reasons in the brackets, see below.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PRs are no longer drafts.
- The report says that Stop refuses when a shell may still run that you were not shown. That still holds. It no longer
  refuses for a shell that is known to have exited.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- Outside systemd scopes, a job that detaches from its shell, drops its identifying markers and ignores the hangup
  signal can survive. Farhelm can't safely tell that such a job belongs to the tab. The plan accepted this. Nothing
  tracks it.
- Forcing a deletion despite damaged records, tab numbers and advice on recovery have plans of their own.

From the landing's review:

- In one rare case Delete's refusal says something untrue. A tab's shell has exited, the cleanup failed, and then the
  tab's process freezes. Delete then says that it can't tell whether the shell is still running, although Farhelm knows
  that it exited. The rules allow the refusal, and it takes an exited shell, a failed cleanup and a freeze in that
  order, so the landing left it. Nothing tracks it.
- The reason in the brackets of the message above can be technical, and in one case it contradicts the message: "it no
  longer takes connections, but its process still runs". The process means the helper around the agent, not the agent.
  The wording review pointed it out. The words come from code that terminals use too, so the landing left them. Nothing
  tracks it.
- Nobody tried this on a Mac. The executor and the landing had only Linux.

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
