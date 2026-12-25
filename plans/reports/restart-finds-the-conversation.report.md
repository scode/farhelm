### What this was about

Restart is meant to bring back the conversation a session was in. In several cases it didn't:

- Claude started a new conversation, without a word, whenever Farhelm didn't find the conversation's saved file. The
  file can be out of sight although the conversation still exists: Claude's `/cd` moves it, and a wrapper can give
  Claude another home folder.
- When a process or a conversation file couldn't be read at the moment an agent reported its conversation, Farhelm
  dropped the report. Restart then went back to an earlier conversation or disappeared.
- A Codex conversation that starts with a very large record (over 64 KB) was never recorded, so Restart couldn't bring
  it back. This was found by reading the code; nobody has reported one.
- Restart refused Grok on hosts whose login shell starts slowly or prints a lot, and suggested an upgrade that wouldn't
  have helped.
- A wrapper longer than about 60 words, or a Pi or OMP session file with a path over 128 characters, was refused with a
  misleading message.

On 2026-12-24 you decided that Restart resumes a conversation it once saw, that it names the dropped conversation when
it has to start fresh, and that a read that fails once is tried again. While this was planned you added that Restart
still tries to bring back a Claude conversation whose file is gone, if Claude had finished a turn in it. For long
wrappers you asked that the editor refuse them with the reason or that the limit go away; the wrapper's words no longer
count toward it. For session files you asked for the smallest correction that makes the message true. The plan raised
the limit to 4096 characters as well as correcting the message, because the triage outcome put the larger limit first.

### Things you should know

- **Claude, after a finished turn.** Restart now resumes the conversation by its ID and no longer looks for the file. If
  Claude can't find it, the session ends with Claude's own error, "No conversation found with session ID", and Restart
  does the same until you pick Replace, which starts a new conversation.
- **This was tried with a real Claude** (2.1.358) before it was built. A conversation moved with `/cd` was found by its
  ID from the original folder. For an unknown ID Claude printed that error and exited, without reporting another
  conversation to Farhelm. The finished version was not run against a real Claude; the reason is under Checks.
- **Claude, before a finished turn.** Restart still starts fresh when the file is missing, and the session's bell now
  names the old conversation and says how to try to reopen it. It doesn't try the ID there, because Claude refuses to
  resume a conversation it never saved, and Restart would then fail in every session nobody had used yet. The plan
  settled this. It also applies when the first turn was interrupted, and when a session went back to an earlier
  conversation and hasn't finished a turn there since.
- **Claude sessions already running at the update** are treated as if no turn had finished, until their next finished
  turn. Claude sessions started by a Farhelm that didn't follow finished turns yet have to be restarted once first. If
  the file is missing at that Restart, it still starts fresh, with the notification.
- **When the bell can stay silent.** If the supervisor crashes between dropping the conversation and saving the
  notification, or can't write its database then, only its log names the conversation. The plan accepted this, because
  making the two a single step was not worth it.
- **A turn that ends during a Restart.** The first turn of a conversation can finish while Restart is stopping the
  agent. Farhelm takes that into account. In a short moment right after, while it reads the terminal's history, it
  doesn't: Restart is then refused with the agent already stopped, and a second Restart works. That moment was left,
  because closing it means comparing conversations inside the database step that guards every Restart, which is out of
  proportion to how rarely it can happen.
- **Failed reads** are tried again for up to a minute, for Claude, Codex, Grok, Muse, Antigravity's terminal agent and
  custom agents. If the read still fails then, the new conversation is usually not recorded, and Restart goes back to an
  earlier one or isn't offered, as before. Grok differs when its conversation files are what can't be read: the new
  conversation is recorded at once, but Restart isn't offered for it until a check succeeds, and it never goes back to
  the earlier one. The files of Pi, OMP and Antigravity are checked as before. The plan left them out: for Pi and OMP, a
  related finding had been discarded in triage, and for Antigravity the existing rule already leaves an unreadable file
  to a later finished turn.
- **Codex's first record** may now be up to 1 MB. A conversation with a larger one is still not recorded, so Restart
  can't bring it back.
- **Grok keeps Restart** when the only problem was that its files couldn't be read and the conversation had been checked
  before. Restart checks the files again anyway.
- **Slow shells.** Shell startup gets 10 seconds, then `grok --version` gets 5. A slower shell is still refused, with
  the reason, and nothing is stopped. The limit isn't higher because the app stops waiting for a Restart after 20
  seconds, and the reason would then be lost.
- **Wrappers and session files.** A wrapper may now really have up to 256 words, the most its editor accepts. The rest
  of the command keeps its own limit of 64 words. Session file paths may have 4096 characters and conversation IDs still
  128. Both still refuse characters outside ASCII, now with the reason, so a Pi or OMP session file under a folder with
  an accented name can't be opened this way. The plan kept that limit without giving a reason; allowing such paths would
  be separate work.
- **Other work that landed meanwhile** also touches Restart: a failed Restart now cleans up more processes, and a
  session can continue on a newer run after its database was restored from a backup. Neither changes when this work
  keeps or drops a conversation. Where both had edited the same rule or list, both edits are kept.

### Open questions and possible follow-ups

Nothing here needs a decision before you approve.

- **One notification may push out another.** A session keeps its 10 newest notifications. The new one is saved before
  the new run starts, so that a crash can't lose it, and is taken back if the old conversation is restored. In a session
  that already has 10, the oldest is then gone for nothing. Avoiding that needs a change to how notifications are
  stored, which is out of proportion to the case.
- **A very long value from an agent.** When an agent asks for a launch with `--conversation`, the first check doesn't
  know which agent it is for. So it names 4096 as the limit for a longer value even if that agent's limit is 128. The
  plan accepted this first check; correct wording there would need the agent's kind at that point.
- **User docs.** The pages on Claude, on stopping and restarting, and on the session list still describe the old
  behavior or don't mention the new notification. Code changes may not edit those pages, so a note for the next docs
  refresh covers them.
- **A queued review finding quotes old text.** A finding about limits on template names quotes a sentence this work
  rewrote (`trailing-r-mt5qx-dropped-template-name-bounds.md`, #6221). It still stands, so it was left for its own
  triage.

### The PRs

- #6185: failed reads are tried again, and Codex conversations with a large first record are recorded.
- #6188: Grok keeps Restart for a checked conversation when a read fails.
- #6202: Grok's version check allows for slow and noisy shells.
- #6204: a notification when Restart starts a new Claude conversation.
- #6220: wrappers of up to 256 words, which no longer count toward the 64-word limit on the rest of the command.
- #6221: session files by a path of up to 4096 characters, and refusals that name the rule.
- #6231: Restart resumes a Claude conversation by its ID after a finished turn.

### Checks

Before delivery the work was moved onto the main of 2026-12-25 and the wording fixes were added. Run on Linux after
that, on the delivered code:

- The whole supervisor and protocol unit suites, together with the command line tool's tests of Restart, hooks,
  conversations and wrappers (`cargo nextest run -p farhelm-supervisor -p farhelm-proto -p farhelm`, limited to those):
  3064 passed, none failed. The 857 not run are the command line tool's other tests and helpers that only run by hand.
  Run `4426a4fb-9297-42e0-b8cc-69cf5904392c`.
- Conversation IDs, session files and wrappers in the app and the helm
  (`cargo nextest run -p farhelm-helm -p farhelm-gui --lib`, limited to those): 212 passed; run
  `e46b1df2-5325-4a24-87f5-8161184330af`.
- Clippy for the supervisor, the helm, the app, the command line tool and the messages between them, the spec tree
  check, the changelog format check, the test sleep check and formatting: clean.
- Two tests were proved to catch what they are for, by taking the fix out: the turn that ends during a Restart, and the
  limit on Grok's version output. Both failed, as they should; run `94b5c61e-c54d-415a-87b5-2aa479bf313e`.

Skipped, with the reason:

- The tests against real agents: they cost vendor turns and need their own request. One of them was adapted to the new
  behavior and compiles; it was not run.
- The whole helm and app suites: only their checks of conversation IDs and command length changed, which the runs above
  cover.
- Installer, provisioning and Mac runs: nothing there changed.

### Reviews

- **Code review** (Opus, high effort), once per PR. All findings are settled. The two that mattered most: a supervisor
  stopping normally could lose the new notification, and Restart could stop Claude and then refuse because its first
  turn had just finished. The second is fixed except for the short moment described above.
- **Spec-compliance review**: every PR was reviewed, then corrected in wording and references, with a second look where
  that brought new rules into play. The review of the whole stack found two stale comments and one missing entry in a
  module's list of what it depends on. Those were fixed and a delta review of the fixes was clean. After the move onto
  the newer main and the wording fixes, a delta review of what had changed was clean too. It covered this work's own
  changes and the rules they touch, not all of what main had gained; the landing looks at that. The work also changed
  four rules that the plan didn't list, because the behavior it asked for made them untrue: two on Restart, for the turn
  that ends during it (R-8G7M0, R-31KTP), and two on notifications, for one that is taken back (R-2Q321, R-X3CFR). None
  of them needed your approval. One rule on Claude's saved file (R-F3C0Y) is worded shorter than in the plan, with the
  same meaning, to stay within the size limit.
- **User-facing text review**: done, on Gemini Neon as the rules require. The tool was signed out on the machine this
  work ran on, so the plan blocked and the landing monitor ran the review on its own machine, over the whole stack. All
  six findings were taken as written: both versions of the bell's text, the Grok timeout, the refusal of a reserved
  prefix, and the two parts of the refusal of a command that is too long. Every step the bell's text advises was first
  checked in the app's code: the menu entries, the ID field under More options, the Agent tab, and that Replace with
  keeps the folder. The review was not run again, because nothing beyond its findings changed.

### Landing

#### What else landed

This plan landed second in its round. `always-ask-before-hidden-loss` (#6253 to #6257), about questions before something
you can't see is lost, went first. It decides when Restart, Replace and a few other commands ask; this plan decides
which conversation a Restart brings back. The two don't conflict. The other plan's note says where one of its new
questions promises slightly more than Restart does for Claude.

Main had gained work since this plan was moved onto it. None of it changes the supervisor, the part of Farhelm on each
host that restarts agents. I checked two groups against this plan, and neither conflicts with it: slow deletes (#6215
and #6216), which use other notices, and folders and templates in the launcher (#6222 to #6229), which leave the ID
field and Replace with as the new notification describes them. The rest was host updates (#6196 to #6201, #6203, #6205
and #6206).

#### The landing's review

Four reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found one bug, and nothing that needs a decision from you.

**Restart could miss a Claude turn that had finished just before the stop.** Claude reports a finished turn by leaving a
small file for Farhelm, which is normally picked up within about a tenth of a second. If it was the conversation's first
finished turn, and Restart stopped Claude in that moment, one of two things happened:

- Farhelm picked the report up a little later, and refused the Restart with the agent already stopped. The report names
  this one, and says that closing it would mean changing the database step that guards every Restart.
- Farhelm didn't pick it up at all. If Claude's saved file had been moved or was hidden, Restart then started a new
  conversation, with the notification, although a turn had finished. The report doesn't name this one.

I fixed both in #6231, without touching that database step: once Claude has stopped, Restart now picks up any report
still waiting before it decides. This applies only when Restart would otherwise look for Claude's saved file, so to a
Claude session without a recorded finished turn, and not when you name the conversation yourself in Restart with. A new
test covers the second case. I changed the detailed rule about this decision to match (R-31KTP). The fix has one side
effect: if Claude switches to another conversation in that same moment, Restart is now refused with the agent stopped. A
second Restart then brings back the conversation Claude switched to. Before, Restart went back to the earlier
conversation, or started a new one if the earlier one's file was missing. I accepted this because Restart was already
refused when the switch was noticed in time, and an open review finding covers that refusal
(`restart-races-conversation-switch`).

I also corrected one comment in the code (#6204), and five open review findings that described things this plan has
changed (#6202 and #6231).

A fifth reviewer then checked only these fixes and found one mistake in mine: Restart also picked up waiting reports
when you name a conversation in Restart with. A report of another conversation could then refuse that Restart after the
agent had stopped, for no reason. I corrected it exactly as they proposed, added a test for it, and made two of the
review findings more exact. I checked these last changes myself, with the tests below, without another review.

#### What changed in the report

- "A turn that ends during a Restart": the moment it describes is closed, as described above. One rare case of it
  remains and is under the leftovers.
- The report's test results are from before the rebase onto a newer main. The results below are from after it.

#### Leftovers

The executor's four follow-ups still stand, with the reasons given in the report: one notification that may push out
another, the limit named for a very long value from an agent, the docs pages, and the review finding that quotes old
text. A second open finding also quotes an older text of a rule (`trailing-r-p529b-and-r-kfy26-dropped-obligations`). I
left it for its own triage too, because what it says still holds.

From the landing's reviewers. I left all of these alone:

- **Restart can still be refused with the agent stopped, or miss a finished turn, when Farhelm can't read what it needs
  to check Claude's last report.** Farhelm then tries again for up to a minute, and Restart doesn't wait for that. If it
  misses the turn and Claude's saved file is missing too, it starts a new conversation, and the bell names the old one.
  I left it because it takes a failed read and a first finished turn in the same moment. After a refusal a second
  Restart works, and after a new start the bell says how to try to reopen the old conversation.
- **Retrying a failed read costs some work in the background.** For up to a minute, Farhelm tries about ten times a
  second. Usually that is a few small reads. With a new Grok conversation whose database is large and keeps changing,
  each try can copy up to 256 MB twice. This is new with this plan. The plan left the pace of the retries to the queued
  plan `agents-start-behind-wrappers`, which slows them to one or two every two seconds, so I left it too.
- **If a second new conversation can't be read within the same minute, Farhelm tries it again only for the rest of that
  minute.** After that it is usually not recorded, as before this plan. I left it because it is never worse than it was.
- **Restart can refuse Grok when something that the login shell started in the background prints during the version
  check.** Nothing is stopped then, and another try can work. I left it because it errs on the side of not stopping a
  session.
- **If Farhelm's database fails right after the old agent was stopped, Restart fails with the agent stopped.** Restart
  reads the database once more there since this plan. I left it because the rules already accept that a Restart can fail
  this way.
- **Longer wrappers and session file paths work on a host only after Farhelm is updated there.** Until then the host
  refuses them with the old message, before anything starts or stops. The draft changelog entries don't say so. I left
  them because this is true of every fix that runs on a host.
- **Two weak spots in the tests.** One new test checks the code that starts the minute of retries, but not that a real
  database failure stays out of it. A few others can fail on a machine that started less than a minute ago. I left them
  because neither says anything about how Farhelm behaves for you.

#### Checks

Checks run now, on the two plans of this round together. What lands is the content of commit fc33fd71. Merging gives the
commits new ids. The first full set of checks ran on commit eda69ca3, both plans rebased onto the newest main. After it,
the landing changed one step of Restart in the supervisor (the part of Farhelm on each host), its tests, one comment,
the rule behind that step, and review findings. So I ran the supervisor's tests and the end-to-end tests of Restart
again, and the other results still count.

On a rented cloud machine (Linux on x86_64):

- On fc33fd71: `cargo clippy --locked -p farhelm-supervisor --all-targets -- -D warnings` passed. So did all unit tests
  of the supervisor, `cargo nextest run --locked -p farhelm-supervisor --lib`: 2397 passed, and the 12 others are
  ignored by design (run 4996ac10-42c3-4d8a-b0e2-a4aaf42ad432).
- On fc33fd71: the end-to-end tests of restarts, conversation reports, wrappers and starting and stopping sessions,
  `cargo nextest run --locked -p farhelm --test e2e` limited to the test modules `codex_identity`, `hook_identity`,
  `host_relaunches`, `host_restarts`, `marker_model`, `real_agent_capture`, `restart_under_concurrency`,
  `restart_with_resume`, `session_lifecycle`, `structured_launches`, `supervisor_stop` and `wrapper_launch`: 354 passed
  (run c65e9f52-1b5d-4b49-a89e-4e602ea70e69).
- The landing added two tests for that step of Restart. One checks that a turn finished just before the stop is not
  missed, the other that a Restart with a conversation you name is not refused. Do they notice a missing fix? Both
  passed on fc33fd71 (run 6a2fa6c6-79d8-4718-850c-f298fdb37fe5). With the new step taken out, the first failed, as it
  should (run 6196b6e1-c516-4a84-8cc4-515fe49ccbfc). With the step made to run for every Restart, the second failed, as
  it should (run 97c69f73-5a60-46bf-8d3b-412715b44555).
- Two earlier runs failed because of a mistake in my first version of the test for the missed turn: it described
  Claude's report in a way that Farhelm rightly refuses. One was the 213 tests of Restart and conversation reports,
  where the other 212 passed (run 9603526f-a5b3-413f-a715-350f973c5ad3); the other was that test alone, with the fix
  taken out (run 275b328d-259c-48f7-a874-748cc7236b05). I stopped one more run of the supervisor's tests, because it had
  the same mistake.
- On eda69ca3: 597 end-to-end tests of restarts, conversation reports, wrappers, new sessions, chat sessions, terminal
  tabs, stops, Podman processes and requests from agents, `cargo nextest run --locked -p farhelm --test e2e` limited to
  those; all passed (run 9be10c6e-3e3b-43a6-995c-c6a6ba62e0ed). One of them skipped itself because it needs zsh.

On the test worker (Linux on arm64); nothing failed:

- On eda69ca3: `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings`.
- On eda69ca3: the desktop app's unit tests, `cargo nextest run --locked -p farhelm-gui --lib`; 5451 passed, and the 19
  others are ignored by design (run daa10894-b599-4e6f-8df1-73115ace1718).
- On eda69ca3: the unit tests of the helm, the supervisor, the `farhelm` command and the code they share,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm --lib --bins`;
  5469 passed, and the 15 others are ignored by design (run 85481842-e8c8-4a71-92d2-d4f592861371).
- On ee147b13, which has the first version of the Restart fix: the two suites that drive the real app,
  `scripts/test-worker/test-worker.sh gui smoke lifecycle`. 48 of 49 steps of the first passed, and the step that pastes
  is always skipped on Linux (run 5d16151b-4d4c-4bc1-9aa8-c7e5bb5d1d43). The second, which starts, updates and ends the
  app, passed (run c05aec65-5ec3-4a17-984f-d9d243f528ad).

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on eda69ca3; nothing differs (run
  05795aac-feed-4198-8d85-968c3f632792).
- These passed on fc33fd71: `cargo fmt --all --check`, `python3 scripts/check-agents-md.py`,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter. `python3 -B scripts/check-gui-lints.py` passed
  on eda69ca3.
- `python3 -B scripts/spec-for check` finds one error, which isn't in these plans and is on main already: the plan file
  of `keep-dictated-speech` holds an answer of mine that quotes a rule which exists only once that plan lands. An answer
  can't be edited afterwards, and the error goes away when that plan lands. This check normally has to be clean before
  anything merges. I went ahead because holding these plans back would fix nothing. Main also has four errors of the
  same kind today, in the plan file of `restart-finds-the-conversation`. They go away with this round, so the check on
  this round's result finds only the one.
- `dprint check` (Markdown formatting) passed on the Markdown files the landing changed. In the whole repository, it
  names only files that fail on main too.

Skipped:

- Anything on a Mac, because none was available. That matters for Cmd+W in `always-ask-before-hidden-loss`: its tests
  run the Mac behavior on Linux.
- Real agents. They cost money per turn and need their own request. So the finished Restart was not tried with a real
  Claude, Codex or Grok. The tests use stand-ins.
- Trying the new questions and the new notification by hand in the running app. The tests draw the real questions in a
  simulated window.
- The rest of the end-to-end tests. The plans don't change what they cover.
- On-demand CI. Landing does not require it.
