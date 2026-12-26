## What this was about

After a disconnect or failed Delete, Farhelm could see a chat agent switch conversations without saving the new ID.
Restart could then quietly resume the older conversation. It now stops before interrupting anything and names both IDs
when you can use either in Restart with…. If nothing was saved, the disabled Restart explanation shows the usable ID. A
failed attempt to open a conversation doesn't erase the warning. A new report from the agent supersedes it.

## Things you should know

- The supervisor remembers that unsaved ID only until it restarts on the host. After that, Restart uses the saved ID. If
  the process holding the chat disappears before saving a switch from `/clear`, Restart also uses the saved ID. While an
  earlier process still has the new transcript, Restart checks its conversation so the two stay together.
- When Farhelm can't read the history, it suggests retrying first. It suggests Delete only after the initial connection
  and process checks and only if Delete isn't known to be blocked. That removes the history shown in Farhelm. Deleting
  the sandbox or container with the session can also remove the agent's own copy.
- A failed Restart now warns when its helper replied but vanished before identifying the agent and cleanup can't be
  confirmed. The agent may still be running. Farhelm checks for processes marked as belonging to the session, but
  without a verified process ID it can’t safely stop an unidentified process. The session keeps the new launch marked as
  starting instead of reverting to the previous run. A failed new session still shows the warning if its verified helper
  freezes, even though Farhelm now tries to stop that helper.
- A non-text conversation ID fails the opening. A missing or null ID on resume or load still means the requested
  conversation. A failed clear keeps the conversation you were in.

## Open questions and possible follow-ups

No decision needed. The limits above were agreed during planning. Terminal-session errors are separate from chat history
and outside this plan.

## Pull requests

- [#6830](https://github.com/scode/farhelm/pull/6830/changes) Reject unreadable conversation IDs.
- [#6836](https://github.com/scode/farhelm/pull/6836/changes) Stop verified helpers and report uncertain cleanup.
- [#6838](https://github.com/scode/farhelm/pull/6838/changes) Explain why Restart couldn't read the chat history.
- [#6849](https://github.com/scode/farhelm/pull/6849/changes) Refuse a silent return to an older conversation.

## Checks run, reused and skipped

- On Linux,
  `python3 scripts/record-test-run.py … -- cargo nextest run --locked -p farhelm-supervisor -p farhelm-proto -p farhelm-gui --lib -E …`
  passed 674 selected tests covering chat opening, recovery, cleanup, status, wire compatibility, menus and cards. Run
  `be35f0fb-4ccb-478b-9ff2-18d3de31bf63` used the same tree as `67a2c189e03f`, with no runtime skips. Earlier runs
  `88332ef9-cc07-4ac3-aea0-e11557109ddc` and `864dac71-08c3-480f-80ef-f39505d97115` exposed a bad test setup. A clear
  refuses an unrecordable ID, so the test now uses an initial opening for that case.
- `cargo clippy --locked … --all-targets -- -D warnings` passed for the supervisor, helm, protocol, GUI and CLI. The
  first run flagged a redundant clone in a test assertion, now fixed.
- `git diff --check`, `cargo fmt --all --check`, `dprint check` on changed Markdown, the changelog format and test delay
  checks passed. `python3 -B scripts/spec-for check` reported 384 warnings and no errors.
- No earlier runtime result needed for the final selection. Skipped the full suite, CI and live agent runs. The focused
  tests exercise the failure paths with controlled replies. The assigned worker runs Linux, so Mac process cleanup
  remains untested. No existing screenshot scene sets the new optional ID. The GUI tests check the displayed and
  accessible text.

## Review gate

Opus High reviewed each draft. The fixes include keeping the warning through a failed named restart and distinguishing
an already reaped agent from one whose identity Farhelm never learned. The whole stack was reviewed against the specs,
then verified by delta review after correcting a missing dependency and revising messages. Antigravity's Gemini 4 Neon
High review led to six wording fixes, including removing repeated explanations and pointing directly to the ID shown.

### Landing

#### What else landed

Two plans landed together in this round, this one last. The other is `delete-trash-and-bell-notices` (#6816, #6820,
#6825, #6834, #6837 and #6843). Both add an ID to what the hosts report about a session, but not the same one, and
neither changes what the other does.

Since this plan was started, main had also gained these, besides the bookkeeping of the plans:

- `dictation-kept-recording-follow-ups` (#6813, #6819, #6829, #6835 and #6840), `approval-card-focus-and-shortcut`
  (#6815, #6824 and #6833), `sidebar-width-drag-and-read-state` (#6822, #6828, #6832 and #6841) and
  `bulk-action-prompts-and-marks` (#6827, #6831 and #6839).
- `slash-menu-keeps-the-pick` (#6812 and #6821), `returned-prompt-missing-file-row` (#6823), `recent-agent-views`
  (#6818) and `launcher-and-template-form-polish` (#6811, #6814, #6817 and #6826).
- `container-host-and-lifecycle-follow-ups` (#6788, #6795, #6798 and #6808), `config-transfer-follow-ups` (#6780, #6793
  and #6804), `file-transfer-errors-and-banners` (#6785, #6794, #6803 and #6806), `template-validation-and-stacking`
  (#6801, #6807 and #6810) and `atomic-template-rename` (#6805 and #6809).
- Records of the product council's advice and of your decisions on findings (#6854 and #6855), and a TODO entry (#6858).

`sidebar-width-drag-and-read-state` made the buttons and menus of a session ignore a click only when something that
matters to it changed after you last saw it (#6832). For that, the app keeps a list of what matters, and every new piece
of information about a session has to be put on it or left off on purpose. This plan adds one, the unsaved conversation
ID, so the app didn't compile until the landing decided. The ID now counts, because the explanation of a disabled
Restart shows it (#6849). In the rare case that the ID changes just before you click, that click is ignored and you
click again.

`bulk-action-prompts-and-marks` changed the words of the questions before Restart. This plan changes the explanation of
a disabled Restart, so the two don't meet. If you restart several sessions at once and one of them has an unsaved
conversation, that session normally refuses and shows the reason on its row. The second item under Leftovers has the
exception.

#### The landing's review

Four reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read the two plans against each other and against what main gained. Apart from the missing ID above,
which two of them found too, they found no bug and nothing that needs a decision from you.

The landing's one change is the comparison of that ID, with a case for it in an existing test (#6849). It is what both
reviewers proposed. Nobody else reviewed it, but all the checks below include it.

#### What changed in the report

- The commits and test results in the report are from before the landing's rebase. The results below are from after it.
- The PRs are no longer drafts.
- The report says that a failed attempt to open a conversation doesn't erase the warning. That holds when the process
  that held the chat had already ended before the attempt. See the first item under Leftovers for the other case.
- The rest still holds.

#### Leftovers

From the landing's review:

- Suppose an agent is still running in a conversation that Farhelm couldn't save, you name another conversation in
  **Restart with…**, and the new agent fails before it opens that one. The next plain **Restart** then goes back to the
  older saved conversation without naming the unsaved one. This takes two failures in a row, one of them a failed save
  or a `/clear` that wasn't saved yet. The code does this on purpose, and the rules promise the warning only for a
  process that had already ended. The landing left it for that reason. Nothing else tracks it.
- Suppose nothing was saved for a chat, its disabled Restart names an unsaved ID, and an attempt to open that ID with
  **Restart with…** fails. If you then mark the session and use **Restart/Replace** for several sessions, Farhelm
  replaces it: it starts over and deletes the session, and the ID it showed goes with it. The agent's own copy of the
  conversation is not what this deletes. The rules say on purpose that the remembered ID doesn't count for this action,
  so the landing left it. Nothing else tracks it.
- The website's page on Stop, Restart and Resume doesn't say that Restart can refuse and name two conversations, or that
  the explanation of a disabled Restart can name one. Nothing on the page is wrong. Only a docs refresh may edit it, so
  the landing left it. Nothing tracks it.

From the report:

- Farhelm forgets the unsaved ID when its supervisor restarts on the host. If the process that holds the chat ends
  before a `/clear` is saved, Restart goes on from the saved conversation. You accepted both at planning, so the plan
  left them. Only the rules record them.
- When Farhelm can't connect to the old process at all, the message doesn't suggest Delete. You chose this at planning,
  because Delete usually refuses then too.
- After a failed Restart whose helper vanished before it named the agent, the agent may still be running. Farhelm warns
  about it, but can't safely stop a process it can't identify. The plan asked only for the warning.
- Nobody tried this on a Mac or with a real agent. The executor and the landing had only Linux, and the tests use
  stand-ins for the agent. One of the two fixes for cleaning up after a failed start matters most on a Mac.
- Similar messages in terminal sessions still speak of a host when they mean a process. They are outside this plan, and
  a finding that waits for triage (`terminal-process-errors-look-like-host`) covers them.

The landing leaves nothing else.

#### Checks

Checks run now, on the two plans of this round together, at commit 6370dce8. What lands is the content of that commit.
Merging gives the commits new ids. The reviewers read commit dc0ea7fc. After it, the landing made the three fixes to the
app's code and tests and corrected the finding.

On the test worker (Linux on arm64):

- All unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6646 passed, 19 are ignored by
  design (run a6436a95-1c33-428d-8477-22c5e0da3f67).
  `cargo clippy --locked --workspace --all-targets --keep-going -- -D warnings` passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49 tests in the
  first, 48 passed, and the one that pastes is always skipped on Linux (run 50435860-f5f6-48bc-8b1d-9b27880cbd27). Every
  step of the second passed (run 7a903d93-b7f3-43b2-9916-3862fb7b5ba6).

On two rented cloud machines (Linux on x86_64):

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7966 passed, 180 are
  ignored by design (run 7afa7286-c0b4-469e-9a1b-62f411f19f4f). Two of those that passed checked nothing. One needs zsh,
  and the machine had none. The other, about a container that can't be stopped when a chat restarts, wrongly decided
  that the machine couldn't run it, which is a known fault of these tests (`FLAKES.md`). So its group of four ran again,
  `cargo nextest run --locked --workspace --exclude farhelm-gui -E 'test(/^scoped_podman::/)'` (4 passed, run
  e05d9abe-91dc-4d30-b9ca-752918e1dc34). This time that test ran in full, and another of the four skipped itself in the
  same way. That one had run in full the first time.
- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  cbdec5c4-cb54-46ab-93eb-0e2a5ba749c1).
- The clippy command above passed here too, just before the last change, which edited only the text of the finding.

On the development machine, these passed: `python3 -B scripts/spec-for check` (0 errors) at each of the round's 10
commits, `python3 -B scripts/test-gui-agent.py` (98 tests of the tool with which agents drive the app, run
24c9fd04-ec75-4784-81bc-6be3c99b91b3), `cargo fmt --all --check`, `python3 -B scripts/check-gui-lints.py`,
`python3 scripts/check-crate-layering.py`, `python3 scripts/check-agents-md.py`,
`python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`, `dprint check` (Markdown
formatting) on the changed files, and `python -B scripts/check-test-sleeps.py` with the isolated interpreter. They had
also passed on dc0ea7fc (the 98 tests in run bbc8c4f0-f29e-4b5f-a6f9-04c212a87fd5).

On dc0ea7fc, the app or its tests didn't compile, so these failed before any test ran: the app's unit tests (run
e3f20486-e6fe-48c2-a356-a77f439fa4e5), all other tests (run 4c2624c1-6195-46d9-9d7f-cfec23519284), the reference
pictures (run 294be147-bc20-4a6d-b668-14a24ebc4bdc), the first of the two suites that drive the real app (run
ad84e0e8-7dae-4f00-8752-fa9de3c01724) and clippy. The second of those suites reported a pass there (run
d06ac54b-fc71-4e7a-ba29-9175d29f780c), but the app didn't build from that commit, so that pass doesn't count. The
landing's fixes above are the answer to that.

Reused: nothing. The report's own runs are from before the rebase.

Skipped:

- A Mac, a real agent and a real cloud sandbox. The tests use stand-ins.
- The project's own on-demand CI. Landing does not require it.

While this round was being tested and merged, main also gained five changes that these checks didn't see: changes to the
instructions for agents (#6859 and #6874), a script that measures what the reviews against the rules cost (#6876), plans
for 59 of your review decisions (#6863) and a change to the script that checks the instruction files (#6866). None of
them touches a file that either plan changes.
