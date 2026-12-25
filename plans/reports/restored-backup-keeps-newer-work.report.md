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
