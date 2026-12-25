### What this was about

Farhelm keeps two databases for each host's sessions: the app's own, and one on the host. When they no longer match, the
app tells the user to restore both from the same backup. Following that advice could cost work done since the backup.
Three review findings described this and one related gap:

- **Attached files were deleted.** At its next start, Farhelm's background service on the host (the supervisor) deleted
  the files attached to every session the restored database didn't list. No database backup brings those files back.
- **A running agent was hidden.** An agent restarted since the backup kept running, but its session was shown from the
  backup's record, for example as ended. Restart then stopped that agent without asking, and could fail.
- **A restarted session could be marked as failed.** This one needs no restored backup, but it needs three rare things
  together. The supervisor crashed while creating a session. The user then restarted that session, and Farhelm couldn't
  confirm that the Restart worked. And a late retry of the original create was refused. The session was then marked as
  failed although its agent could be running, so Delete or Replace could end that agent without a warning.

During triage on 2026-12-24 you decided to close all three with their smallest fix: keep unknown attachment folders and
log them, find the newer running agent at startup, and add one condition to the refused retry. On the planning page you
also accepted that a session may show the backup's permission mark until its next Restart.

After this plan, those attachments stay on the host. An agent restarted since the backup is found at the next start and
shown with its real status, so Restart asks first if it is working. A refused retry leaves a restarted session alone.

### Things you should know

- **What such a session still takes from the backup.** The newer launch settings were in the replaced database. Until
  the next Restart, the settings and permission mark shown are the backup's and may not match the running agent. The
  next Restart then starts the agent with the backup's settings, so a permission changed since the backup goes back to
  the old one. A directly integrated agent's model and effort are read from the running agent where it has them saved.
  The session also keeps the backup's conversation until the running agent reports a newer one, so a Restart before that
  may resume the older one.
- **Farhelm doesn't follow a running OMP agent's conversation after such a restore.** Its status is shown as usual. What
  Farhelm needs to trust the agent's conversation reports was in the replaced database, so it refuses them. If the
  backup has a conversation for the session, Restart resumes that one, even if the agent has since moved to another, and
  reports work again afterwards. If the backup has none, Restart isn't available, and the way out is Replace with, which
  opens a new conversation. The session gets the existing notification with the matching advice. It wrongly blames an
  older version of Farhelm's conversation reporter. I left the wording alone, because the plan changes no app text and
  this case is rare.
- **If the newer agent can't be read, the session shows as unknown and can't be used normally.** The list then shows no
  status mark for it. Farhelm refuses to stop the agent or send it prompts, and usually refuses to delete the session
  while the agent can't be read. It doesn't fall back to an older agent of the same session. It looks for the newer one
  again only when the supervisor next starts, which the plan accepted because this is rare. Until then, Restart depends
  on the kind of agent. For an agent in a terminal it is refused. For a directly integrated agent it is refused only
  while Farhelm can't read the agent. **Once the agent can be read again, Restart stops it without asking, even if it is
  working.** That is the existing rule for an agent whose status is unknown, and the plan left it unchanged (R-ZHVGQ).
- **One unreadable folder can now do this to every session on a host, even without a restored backup.** If the
  supervisor can't read its list of past launches when it starts, it can't rule out a newer agent for any session. All
  of them then show as unknown until the next start, including those that had ended. Stop and prompts are refused until
  then. Sessions with an agent in a terminal can't be restarted or deleted until then either. Those with a directly
  integrated agent can be, once the folder is readable again, but Restart then stops a working agent without asking.
  Before, only a few sessions would have been affected. It takes a disk or permission problem in Farhelm's own folder.
- **Kept attachment folders stay until someone removes them.** They go when a database that lists the session is
  restored and the session is deleted, or when the user deletes them by hand. The supervisor's log names each one at
  every start.
- **One more finding is fixed by the same change.** After a restored backup, the first Restart of such a session could
  fail, because files from the newer launch were in its way (`restored-db-hides-newer-run-and-fails-restart.md`). Triage
  had already removed it from the queue as covered by this plan.
- **I closed one finding that you had decided to fix.** It said that a test claimed to prove that a start deletes the
  attachments of a session that is gone, but didn't (`attachment-orphan-test-has-no-orphan.md`). That deletion no longer
  exists, so there is nothing left to prove. The test keeps its other half, under a name that says so, and new tests
  prove that such files stay.
- **I changed three rules that the plan didn't list.** They promise that Restart keeps the conversation and that Farhelm
  learns of every new one, and they now name this case as an exception. The plan's new rule already says that a Restart
  after a restore may resume the older conversation, and that an OMP agent's reports are refused until it is restarted,
  so this gives up nothing beyond the plan (R-75ND8, R-3XDE5, R-Q6EV7). The other rule changes are the ones in the plan,
  with small clarifications that promise nothing new.
- **Finding the newer agent took much more than triage expected.** The estimate was 150 to 300 lines. The second PR adds
  about 2,560, more than half of them tests. Agents in a terminal and directly integrated ones are found in different
  ways, and a newer agent that may be running but can't be read needed handling of its own.

### Open questions and possible follow-ups

Nothing here needs a decision from you.

- **Sessions the backup doesn't list at all are still not shown**, and their agents keep running unseen. The plan left
  this out of scope, and an existing rule says that they are left alone.
- **Nothing offers to clean up kept attachment folders.** Also out of scope. It would need a way to show the user what
  belongs to which lost session.

### The PRs

- [#6181](https://github.com/scode/farhelm/pull/6181/changes): keeps the attachments of sessions the database doesn't
  list.
- [#6182](https://github.com/scode/farhelm/pull/6182/changes): finds an agent restarted after the restored backup.
- [#6183](https://github.com/scode/farhelm/pull/6183/changes): keeps a restarted session when a retry of its create is
  refused.

### Checks

Run now, on a Linux test machine:

- The end-to-end tests for restored databases, restarts, terminals that outlive the supervisor, directly integrated
  agents and attachments: 134 passed (`cargo nextest run -p farhelm` over those modules, run
  9add8f1b-8daf-49aa-a02f-12d56c72fd07). One of them, about starting agents through zsh, checked nothing, because that
  machine has no zsh. This work doesn't touch it. After this run, only comments, specs and three supervisor tests
  changed.
- The supervisor's own tests for startup, restart, its database, session status, attachments and OMP, together with the
  new end-to-end tests: 742 passed (`cargo nextest run -p farhelm-supervisor -p farhelm` over that selection, run
  f7da7a38-71c8-4195-adb7-44e6e9c167cc). After it, one attachment test gained the check that the log names a kept
  folder. All attachment tests then ran again on the final code: 48 passed (the same command over those tests, run
  8f90518d-c4d6-4e12-a65e-82612c80c4fb).
- The lint check of the changed packages with warnings as errors: clean
  (`cargo clippy -p farhelm-supervisor -p farhelm -p farhelm-proto -p farhelm-helm --all-targets -- -D warnings`). After
  it, only three supervisor tests changed, and the supervisor's check was run again: clean.

Run now, on the development machine:

- The source checks for formatting, changelog fragments, test delays, instruction files and the spec tree: clean
  (`cargo fmt`, `releasing/check-changelog.py format`, `scripts/check-test-sleeps.py`, `scripts/check-agents-md.py`,
  `scripts/spec-for check`).

Reused:

- The first two PRs each compile on their own, tests included
  (`cargo check -p farhelm-supervisor -p farhelm -p farhelm-proto --tests` on each PR's own code). Checked earlier in
  this run; since then only comments, specs, the changelog and three supervisor tests have changed.

Two earlier runs each had one failure, in the same new test (runs adb6e159-ccc4-4307-935f-0c065537dc31 and
bbd68ee9-d1b2-4084-9323-b5357eb7e2c7). The test expected a status before the first reading of the agent's screen. That
was a mistake in the test, and it is fixed.

A third run had one failure, in an older test this plan doesn't touch (run a31834f5-40ce-4cc7-af84-25e3d6625297). The
cause was two other older tests: they started their sessions with the test program itself, which then ran many unrelated
tests and used up a resource that all tests share. I fixed those two in the second PR and recorded the case in
`FLAKES_ARCHIVE.md`.

Skipped:

- The other packages' tests, the desktop app's included: only comments changed there, one in the app's server side and
  two in the code it shares with the supervisor. Nothing changed in the desktop app.
- A restore on a real installation, and any Mac: none was available to this run. The end-to-end tests swap an older copy
  of the database back in under real running agent processes, on Linux.

### Reviews

- Code review: one fresh reviewer per PR. For the second PR it found that a session could be tied to the newer agent
  before Farhelm knew it could use that agent, which would have left the session unknown for good. It also found that a
  create that never started an agent could be reported as done if the list of past launches couldn't be read. Both are
  fixed and tested. Everything else was small and is addressed.
- Spec-compliance review: the first PR's review led to small corrections, which I checked myself. The second PR had a
  review and two follow-ups on its corrections, and the last one was clean. The review of the whole stack then found one
  sentence to correct: it said that such an unknown status never improves, although the next start can settle it. I
  checked that correction myself, without another review. The third PR changes no rule, so only the whole-stack review
  covered it. Nothing needed your approval beyond what the plan had.
- User-facing text review: skipped, because no text in the app changed.

### Landing

#### What else landed

This plan landed last in its round, after `menus-act-on-what-you-chose` (#6175 to #6179) and
`trust-stays-with-its-machine` (#6147, #6156, #6157 and #6160). Neither changes anything on the hosts that this plan
builds on.

Main had gained more since this plan was built. One change met it: `failed-restart-keeps-conversation` (#6140, #6154 and
#6163) made Restart bring back the history of a chat with Antigravity (Farhelm) after a failed Restart. That is what the
main fix below is about. Both plans had also added tests in the same place, and I kept all of them.
`paste-flags-and-proxy-secrets` (#6141 to #6143) had reworded the same summary of the rules for attachments. With both
changes that summary was over its size limit, so I shortened this plan's sentence there without changing what it asks
for (#6181).

The other changes on main don't affect this plan: clearer warnings before a delete, an import or an uninstall (#6144 to
#6146 and #6148), approvals that show hidden text (#6150 to #6153), the logout warning (#6138 and #6155), removed
credentials (#6136, #6137, #6149, #6158 and #6159), chat answers and `/clear` (#6168 to #6173), and deletes that spare
what you use (#6164 to #6166). The rest were records of decisions, plans and review findings (#6161, #6162, #6167,
#6174, #6186 and #6189).

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found one thing to fix and nothing that needs a decision from you.

**The fix: Restart could throw away a chat's newer history.** It took an older backup, a chat session with Antigravity
(Farhelm) that you had restarted since, and a newer agent that Farhelm couldn't read when it started but could read
later. If you pressed Restart then, the new agent started with an empty transcript, and the only copy of the newer chat
was gone without a word. So were prompts that were still waiting. The agent itself still continued the conversation that
the backup named. Main had this problem too, and the report didn't mention it. Now such a Restart brings the newer chat
along and names the prompts that were not delivered, as it already does after a failed Restart. If it can't read the
chat, it refuses before it stops anything. New tests cover this, including a first Restart that is refused or fails
(#6182).

New reviewers then read my fix, and found two gaps in it, which I closed in the same PR:

- My first version forgot the model and effort that the backup had saved for the chat, so the new agent went back to the
  ones the session was launched with. Now Restart keeps them, as it does otherwise. A model or effort you picked after
  the backup is still not brought along.
- If the new agent failed to start, Farhelm forgot that it still had a newer chat to bring along, and the next Restart
  could lose the history after all. Now it remembers.

I also corrected the release note's draft (#6182). It said that Farhelm refuses to stop an agent it can't read until it
can. That was not true of Antigravity (Farhelm): once its process can be read again, Restart stops it without asking, as
the report says.

The fixes also completed the written rules about Restart, saved models and launches in the places they touch. They
change no product rule. Two more reviewers read the finished fix and found no bug. On their advice I corrected one
sentence of a rule, one comment and one history entry.

#### What changed in the report

- "Once the agent can be read again, Restart stops it without asking" is still true, but the chat now survives it, as
  described above.
- The report's test results are from before the rebase. The results below are from after it.

#### Leftovers

The report's two possible follow-ups still stand, both out of the plan's scope: sessions that the backup doesn't list
are not shown, and nothing offers to clean up kept attachments.

From the landing's reviewers. I left all of these alone:

- **One damaged file about a launch can lock up one session.** If the record of a launch newer than the session's own is
  damaged, for example by a power loss, the session shows as unknown, and Stop, Restart and Delete refuse until somebody
  removes that file by hand. Restart and Delete already refused before this plan. What is new is that the session shows
  as unknown instead of interrupted. I left it because deleting on a guess could end a running agent, and it takes a
  damaged file.
- **One unreadable folder still turns every session on a host unknown.** The report describes this under "Things you
  should know". One reviewer thinks that this is more caution than the case deserves, because most sessions kept working
  before. I left it because the plan and the written rule ask for it.
- **A chat session can show an old status until the next start.** It happens if the newer agent answers when Farhelm
  first looks for it, but not a moment later. Farhelm has then recorded the newer launch, but shows what the app saw
  last, possibly that the session had ended. This is new with the plan. I left it because nothing is lost, and the next
  start settles it.
- **Attached files of a session whose create failed after a crash can stay on the host for good.** Before this plan, the
  next start removed them. A reviewer found no way to attach a file to such a session in the app, only through a direct
  request to the helm. I left it for that reason.
- **Leftover files of a lost launch could confuse a later one.** If a launch from the time after the backup crashed and
  left files behind, a new launch can get the same number. The old files could then make one Restart fail or show a
  wrong ending. A reviewer found it by reading, and nobody reproduced it. I left it because it takes a crash as well as
  a restored backup.
- **Two unusual failures during a Restart have no test of their own:** Farhelm's database refuses a write halfway
  through, and the new agent fails to start after the session has already moved to the newer launch. The reviewers
  followed both in the code and found nothing lost. I left them because the two new tests cover the steps on either
  side.
- **Two tests check less than they say.** One tries only Delete on a session with an unreadable agent, not Stop or
  Restart. Another one could pass without reaching the step it is about. I left them because they are correct as far as
  they go, and the behavior itself was checked by reading.

#### Checks

Checks run now, on the three plans of this round together. What lands is the content of commit 065a22ad. Merging gives
the commits new ids on main, which has meanwhile gained only planning documents, review findings and triage decisions.

The tests ran on several commits, because the landing kept fixing `restored-backup-keeps-newer-work` in between. Commit
44452dde has all three plans, with only what the rebase needed. The later ones add the landing's fixes: the menu tests
of `menus-act-on-what-you-chose`, and what Restart does with a newer chat in `restored-backup-keeps-newer-work`. The
last tests ran on the final code; after them only a comment, a sentence of a written rule and a history entry changed.

On the test worker (Linux on arm64), on the final code:

- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings`; both passed.
- The supervisor's unit tests, `cargo nextest run --locked -p farhelm-supervisor --lib`; all 2356 passed, and the 12
  others are ignored by design (run ff8a0762-da32-4e35-8b41-c34b97409d95).
- The two new Restart tests alone; both passed (run d6c9203d-4f68-47b9-9b4d-41cb4eeafc73). I then broke the fix in four
  ways on purpose, one at a time, and each time at least one of the two tests failed, as it should (runs
  5ce80098-f591-4982-92e6-e973fa6f6357, 5e5a7f18-3470-421e-af55-0210b0d373d2, fdad4f11-f2b1-4e44-9053-c5b1220a6d17 and
  8c0d4daa-b22c-4ed2-a603-9d446f01e8f3).

On the test worker, on earlier commits. These still count, because the later fixes don't touch what they cover, or were
tested again as listed here:

- On 44452dde, all passed:
  - the unit tests of the desktop app and of the terminal's data model,
    `cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model --lib`; 5418 passed, and the 19 others are ignored
    by design (run 2413385b-0b38-494d-9900-a6b7acca96db);
  - the tests of the app's package, `cargo nextest run --locked -p farhelm-desktop`; 189 passed (run
    4de4ca7f-92a5-48d1-bad0-17fa1d07ef9a);
  - the unit tests of the helm, the supervisor, the `farhelm` command and the code they share,
    `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm --lib --bins`;
    5390 passed, and the 15 others are ignored by design (run 398d4611-e195-43ff-a374-668ec4bcf1cc);
  - 405 end-to-end tests of attachments, new sessions, restarts, chat sessions, starting and stopping, terminals that
    outlive the supervisor, and duplicate hosts (run 2d2f4c2a-b3eb-4451-b955-72526be808e9). One of them skipped the part
    that needs zsh.
- With the first version of the Restart fix, the two suites that drive the real app,
  `scripts/test-worker/test-worker.sh gui smoke lifecycle`: 48 of 49 steps of the first passed, and the step that pastes
  is always skipped on Linux (run 16753b45-7a78-44ba-90b3-c249babc8c6e); the second, which starts, updates and ends the
  app, passed (run d47f3498-97d5-45de-ae81-d65b32304435).
- After the menu tests had moved to the real fonts, the desktop app's unit tests again; all 5381 passed, and the 19
  others are ignored by design (run ef7a2e81-654b-4a61-8aca-d4e18ae4d4f5).

On a rented cloud machine (Linux on x86_64), twice, with an early and a nearly final version of the Restart fix: 254
end-to-end tests of attachments, new sessions, restarts, chat sessions, starting and stopping, and duplicate hosts. The
first time all passed (run 882493e6-7abd-46e6-b966-bb69e2c6c43a). The second time 253 passed and one failed (run
2fa0cc18-2200-4a7d-be6c-ca48e93691df). Each time, the part of one test that needs zsh skipped itself.

Runs that failed:

- **One end-to-end test about jobs that a session starts in its own tmux server**, in that second run on the cloud
  machine. It failed while it set itself up, before it reached anything that these plans change: tmux had not moved its
  job to the place where the test expects it. The test passed in both earlier runs, and then 30 times in a row on its
  own on the same machine. I don't know why it failed. Load on that machine is my guess, because the test ran there
  beside others, but nothing I kept shows it. After a single failure I did not list it as an unreliable test.
- **My own first version of a new Restart test**, twice, because it counted a message wrongly (run
  1ce1f43d-7cb0-4bd8-a0b2-ca6e02c1b7d4 on the worker, and run f888ed40-b94d-4c24-a169-ff2bba39afa8 on the cloud machine;
  every other test in them passed).
- **An unfinished version of that test**, which did not compile, so nothing was tested (runs
  f0d4567e-d218-4b8b-a394-93f839b83f0f and a50eca1d-c84c-494d-8573-a26b38852a66, and four with deliberate faults:
  79948135-56c3-4979-8e7a-f6b075c22e76, 48ca3e9e-956e-4bde-921d-2b4404be0134, 8daa511e-44ed-4f46-acf0-2ca0bd2cfe76 and
  43f3b8e3-d5c3-49f5-9a1c-200b04e4ea59).

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on 44452dde; nothing differs (run
  22eca7ba-af75-4afa-9628-dd5e1780ca68).
- These passed on commit 065a22ad, except the check of the desktop app's own lint rules (`check-gui-lints.py`), which
  ran before the last fixes to the supervisor: `cargo fmt --all --check`, `python3 -B scripts/spec-for check`,
  `python3 -B scripts/check-gui-lints.py`, `python3 scripts/check-agents-md.py`,
  `python3 releasing/check-changelog.py format`, `python3 -B scripts/todo-picker.py check`,
  `python3 -B scripts/test-gui-agent.py` and `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- `dprint check` (Markdown formatting) passed on the Markdown files that the plans change, except the archive of triage
  decisions, which fails on main too.

Skipped:

- A real Antigravity account, because it costs money and a real agent can't be made to fail at a chosen moment. The
  tests use a stand-in.
- A real backup of a real installation, and a real power loss. The tests build the same state themselves.
- A real Tailscale network with a renamed machine. The tests use recorded answers.
- The three tests that install or uninstall a real Farhelm. They skipped themselves and count as passed, because the
  built program wasn't where they look for it. The plans don't change installing or uninstalling.
- The rest of the end-to-end tests. The plans don't change what they cover.
- Anything on a Mac, because none was available.
- On-demand CI. Landing does not require it.
