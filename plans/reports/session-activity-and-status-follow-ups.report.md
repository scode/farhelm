## What this was about

A command typed just after opening or resizing a terminal could run while the session list still showed the old activity
time. Farhelm mistook its output for the redraw. A Restart had the opposite problem. Reloading an old conversation could
look like new work, mark it unread and play the turn-finished sound.

A keystroke or completed paste now ends the redraw window immediately. Restart keeps the previous age and read state and
normally stays silent until there's new work. Antigravity (Farhelm) now dates a turn when a prompt starts it. A quick
answer can mark the session unread even within a minute of the prompt. If the agent died while the host's Farhelm
service was away, the session keeps the last known work time and still shows how it ended.

Errors that used to call the process an “agent host” now explain what Farhelm could tell about the agent process. The
old wording suggested a problem with the machine's connection.

## Things you should know

- You accepted a few limits on Restart. An agent Farhelm watches only for screen changes can start work on its own
  before the first idle reading. That looks like startup, so the list can stay read with the old age and no sound. After
  three quiet samples, further startup output can count as work. Restarting the host's Farhelm service during terminal
  startup can also make the remaining startup count. You can still hear a chime if the app misses the startup between
  refreshes or the host runs an older version.
- A prompt waiting in a queue doesn't count until it goes out. Splitting a running turn dates the new turn immediately,
  but if the status stays Running the list can wait for the periodic update. Going idle, asking a question or ending
  publishes any newer time. A finish in the same second as marking read can still stay read, as can a terminal that
  finishes before Farhelm samples it working again.
- After updating, an old quick answer can turn unread once, even if you saw it. The previous version saved the later
  time without sending it to the list. Ignoring that time would also hide answers you missed.
- After a connection loss, Farhelm uses the size the terminal reports to distinguish a pending resize from one it
  already applied. Without a previous screen, an unchanged attachment can make the list ignore one more screen change as
  a redraw. Typing still ends the window.
- The plan expected no edits to the program that starts the agent. It writes the first line of the error Farhelm shows.
  A newline in a generated socket path could cut off the actual reason, so I fixed the message at its source. The launch
  arguments and protocol are unchanged.
- Main gained chat recovery fixes while this ran. When landing, keep the newer conversation checks and read errors from
  #6836, #6838 and #6849 alongside the wording changes. The session list also gained automatic read handling in #6828.
  That still needs to compare against the latest published work time.

## Open questions and possible follow-ups

The shared “terminal host did not start” error can still appear for Antigravity (Farhelm). You explicitly kept that for
the separate startup error work, along with the existing maintenance report terminology. A newline in the name of a
child executable can still split its own error. That's a pre-existing failure outside the socket and agent wording
changes. The next docs refresh should mention the Restart sound exception in the session list guide. Code plans leave
that guide alone.

## The PRs

- [#6865](https://github.com/scode/farhelm/pull/6865/changes) Count commands typed immediately after a resize.
- [#6871](https://github.com/scode/farhelm/pull/6871/changes) Keep age and read state and silence the Restart chime.
- [#6879](https://github.com/scode/farhelm/pull/6879/changes) Date turns, quick answers and interrupted work.
- [#6890](https://github.com/scode/farhelm/pull/6890/changes) Explain agent process failures and how to recover.

## Checks run, reused and skipped

I ran the Rust selections below with the test recorder and `cargo nextest run --locked` on x86-64 Linux with a running
systemd user manager. The revisions explain which results I reused.

- Terminal resize, attachment, recovery and sampling at `cc7b8f0a` passed 343 tests, including
  `--test terminal_host_runtime` (bfb0c815-247d-40bf-a926-b5800513386f). Later sampling changes got their own runs. Ten
  smoke harness tests passed. The desktop smoke (`python3 -B scripts/gui-e2e-smoke.py`) at `e99ceb06` passed 48 steps
  including the single command after resize (ac7c9b46-5bf9-47fb-8a9f-0a9c1ec2bfd4). Linux skips the Mac clipboard step.
  The subsequent exit-time fix and failure messages don't affect that command.
- Restart and status at `8e39e4a9` passed 564 supervisor tests (d4d476a9-5454-4bda-bc25-2412214713f6). At `93e83365`,
  798 helm and protocol tests (726bccc3-c089-4e8f-bd4d-17085e2c99d5) and 30 GUI sound tests
  (3f323cb1-4d79-46de-84b1-71cab1aa94c0) passed. Those consumers haven't changed since. The extended check for a
  question answered during startup passed at `8c0531d7` (23f17636-e634-481c-8314-828f94e1fbb5).
- Turn and activity tests passed at `21bb33b4` (838, dfa696ea-c6c1-40d7-8f69-7f9b10677487). I repeated the runtime and
  ticker tests after the failure case changed (269 at `e99ceb06`, ad1e64ac-2b1b-483c-8bee-3332d6984e75) and all 79
  ticker tests after the final exit case changed (`d5f50626`, eadee199-0095-4f95-918e-aa63724a276d).
- An old Restart message assertion failed (5e1cdb26-72ce-478d-85e0-93faa4a8eb37). The corrected assertion passed on its
  own (8e05a307-f28f-4278-abc5-deac458671d5). The broader supervisor selection passed at `96e94650` (1,064,
  0f52a654-c6aa-48e9-98c5-e22fcf731937). After the wording revisions I reran the affected supervisor tests (872 at
  `e7ddd126`, 7ce64a83-f393-492e-b0b6-a5be9dba8252).
- `-p agent-host` passed 123 tests at `5a0f7c55` (ea8fafb2-2000-4578-bd5c-03bd390e09e5), excluding the fixture writer,
  which would regenerate frozen files. `cargo +nightly llvm-cov -p agent-host --branch` reported 96.61% line and 81.19%
  branch coverage (7838a71f-4f0f-4d01-93f0-fabebc88f833). `cargo mutants` on the three affected functions exited 3
  (f29825fb-a740-4d4e-ab47-c81cc35f5b44). Of 28 mutations, 22 were caught, one timed out, one didn't build and four
  survived. Three survivors have the same effect as the original. The fourth could cut short an unusually long program
  name in a startup error, a known gap in testing the message length limit. The timeout changed socket flags and shows
  the tests no longer finished within their budget. It does not establish which assertion would fail. Neither the flags
  nor the length limit changed in this work. The two signal exclusions matched. No agent-host source changed afterwards.
- `cargo clippy --all-targets -- -D warnings` passed for the CLI, supervisor, helm, protocol and GUI at `8c921a4e`, then
  again for the changed supervisor and agent-host at `a8944a4c`. Formatting, the changelog, agent instructions, TODO
  links, test delays and `scripts/spec-for check` passed. I skipped the full workspace, installer and release suites
  because the focused runs cover the changed paths. Live vendor tests require a separate request, so I used stand-ins.
- After the final copy edits at `8597760b`, the supervisor selection failed with 973 passes and one failure
  (55533810-5821-45b5-be39-7d914d0a8e75). The GitHub checkout dispatch test saw the exact failure in `FLAKES.md`. Its
  stand-in terminal can exit before Farhelm reads its process. That test and stand-in are unchanged. It passed alone
  (690c5612-e34a-4d52-a120-50aceff3b1b3). That doesn't rule out another occurrence. The focused repeat of the affected
  supervisor cases passed all 880 tests (a79294f1-8d4e-4846-b234-0086b6933120). I reused Clippy for those copy and
  assertion edits.

## Review gate

Opus at high effort reviewed each PR. I addressed findings about resize ordering, restart questions, publishing an exit
in the same sample as work, and how much a failed process check actually tells us. The spec reviews of #6865, #6879 and
#6890 finished with independent reviews of the fixes. I corrected the wording of #6871's rules locally against the
approved behavior. The four-part review of the stack found one missing link between Delete errors and the rule about
private sockets. An independent review verified that change at `e3b6f1af`.

Gemini 4 Neon at high effort reviewed the in-app wording once across the stack. I adapted ten suggestions, including
clarifying which failures call for an update and separating recovery advice from the original error. I kept the shared
startup error as agreed. I verified those final copy and assertion edits locally against the reviewed rules.

### Landing

#### What else landed

Fourteen plans landed together in this round, this one first. The others are `close-and-delete-frozen-shell-tabs`,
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

Two of these changed the same code as this plan.

- `chat-restart-and-helper-cleanup` gave a failed Restart new messages for a conversation that can't be read. Those
  stay, as the report asks. This plan's words about the agent process are used everywhere else (#6890). To tell the two
  apart, the landing added a small error type of its own. It also changed the tests of main that still expected the
  words that this plan replaces. Three further reviewers read those tests. They found that one no longer proved what it
  was for, and the landing tightened it.
- `sidebar-width-drag-and-read-state` decides when an open session menu counts as changed. It now ignores the new mark
  that a restarted session is still settling, which changes nothing in the menu (#6871).

`chat-malformed-requests-and-transcript` also touches this plan, see below.

#### The landing's review

Five reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fourteen plans of the round against each other and against what main gained. They found one
thing to fix and nothing that needs a decision from you.

Since `chat-malformed-requests-and-transcript`, Farhelm withdraws a saved permission request that it can't offer when it
reconnects to the agent, and then sends the next prompt in the queue. This plan dates a turn when a prompt starts it,
but not on that path. The list would have kept the old age until the agent wrote something. The landing fixed it and
extended a test (#6879). Four more reviewers, who hadn't seen the first review, read this fix and found nothing wrong
with it.

The landing's version of the messages got its own wording review. It made seven suggestions for plainer words. The
landing took none of them, see below.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PRs are no longer drafts.
- The report asks the landing to keep the newer conversation checks and read errors, and to compare against the latest
  published work time when an open session is marked read. Both hold.
- The report says that the helm, protocol and sound tests still count because nothing they cover changed. Main has since
  changed the helm and the protocol. The runs below cover the result.
- The rest still holds.

#### Leftovers

From the report, left by the executor:

- If an Antigravity (Farhelm) agent can't be started, the error can still say that "the terminal host did not start".
  You kept that for the separate work on start errors, and the user experience effort tracks it
  (`terminal-host-start-error-unreadable`). You also kept the old words in the report that Farhelm prints when it stops
  these processes for maintenance. Nothing tracks that.
- If the name of a program that the agent starts contains a line break, its own error can still be cut in two. It was so
  before this plan and outside its wording changes. Nothing tracks it.
- The website's page on the session list says that the sound plays when a running agent goes idle. It doesn't mention
  the exception for a Restart. Only a docs refresh may edit it, so the plan and the landing left it. No note tracks it.

From the landing's review:

- Some reasons inside the new messages are still technical, such as "it holds no checkpoint" or "this build cannot read
  tag version 2". When a conversation can't be read, a sentence that main uses for Restart can also appear in brackets
  in the middle of another one. The landing's wording review suggested plainer words. One reason even prints an internal
  name: "more than EVENT_QUEUE_LIMIT of events went unread". Another contradicts the message around it, see the notes of
  `close-and-delete-frozen-shell-tabs`. The executor had this plan's text reviewed once already and main has the
  sentence today, so the landing left it. The open report `shell-tab-band-misdescribes-lost-terminal` names the reason
  with the internal name, for terminals. Nothing tracks the rest.
- Nobody tried this with a real agent. The tests use stand-ins.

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
