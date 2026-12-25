# The Farhelm interface keeps its conversation through restarts and lost connections

## What this was about

This concerns agents in the Farhelm interface, today Antigravity (Farhelm) sessions. Six problems from the review queue,
all found by reading the code, none reported by a user:

- You sent a message just as Farhelm on that host restarted or reconnected to the agent. The agent read it, but Farhelm
  could later say that it was not delivered, so you might have sent the same work twice. A `/clear` lost at that moment
  could stay stuck without a warning.
- You pressed Restart while the agent was still reloading its conversation. The new run then showed only what had been
  reloaded so far, and the rest of the earlier conversation was gone from the screen.
- You opened an agent with a long conversation over a slow connection. Farhelm gave up after five seconds and started
  over, forever, so you only ever saw the reconnect card.
- A new session failed to start on a Mac after its agent was already running. An agent that ignored the request to end,
  and that hid the marker Farhelm knows its programs by, could keep running, with what it had started and with no
  session to stop it from.
- You restarted an agent whose Podman container could not be confirmed stopped. A terminal agent's Restart warns about
  that, this one said nothing.
- You switched away from a session while a message was still on its way, and that session was then deleted or lost its
  agent. Farhelm kept its hidden view and went on trying to connect until you switched sessions again.

On 2026-12-24 you decided three of them: close the gaps where something of yours is lost (the Restart), don't let one
slow thing block what is around it (the slow connection), and fix the rare cases where Farhelm would act wrongly or
leave you stuck (the failed start). The other three were recorded without asking, because existing rules already settled
them. For those three, a fix of more than about 100 lines was to come back to you.

All six are fixed as decided. In particular:

- A Restart during a reload keeps the whole earlier conversation. The interrupted run's warnings show once each, below
  the line that separates the old run from the new one.
- Farhelm now waits up to 60 seconds for a conversation to arrive. The longest one it sends takes about 10 seconds at
  110 KB/s, the slowest connection Farhelm is meant to serve. Terminals keep their five seconds.
- After a failed start, Farhelm identifies the agent before it cleans up, and ends it with the programs still attached
  to it, even if it ignores the request to end. Before it reports that the process holding the agent may still run, it
  checks once more whether that process is gone. If it can't confirm the cleanup, it keeps the session, and deleting the
  session tries the cleanup again.

## Things you should know

- **When a host accepts the connection to an agent and then sends nothing, Farhelm now tries again after 60 seconds
  instead of 5.** If the host stops answering altogether, it is about 35 seconds. "Reconnect now" does nothing in the
  meantime, as before while an attempt is under way. This is the price of the longer wait, and the plan chose it over
  having the host report progress.
- **A full-length conversation still doesn't open below about 17 KB/s,** and may need another attempt when the same
  connection is busy with a lot of terminal output. Both are calculated, not measured.
- **A failed start can now leave a session where it used to leave none.** When Farhelm can't identify the agent that was
  running, it ends what it can find and keeps the session, because something may still run. The session says that
  Farhelm could not confirm that everything it started has stopped, as a terminal agent's failed start already did.
  Deleting it tries the cleanup again, but if the agent hides its marker, Delete can't find it either: the session goes
  and the agent may run on.
- **On a Mac, one more case remains after a failed start, and the existing rules accept it:** the agent itself ends, but
  a program it started has detached itself and hides its marker. Farhelm doesn't find that program, and says nothing.
- **Only Macs were exposed to the failed-start problem.** On Linux, every new session runs in a systemd scope, a group
  that holds everything the agent starts.
- **Two of the three fixes with the limit of about 100 lines are slightly over 100.** The fix for messages wrongly
  reported as undelivered adds about 105 lines and the one for hidden views 109; the Podman warning adds about 90. I
  counted both as "about 100" and did not bring them back to you, although your limit counts tests. Of the added lines,
  88 and 57 are tests. The hidden views were at 94 until code review found two gaps in the tests, and that fix also
  removes 42 lines.
- **No on-screen wording is new.** The Podman warning and the kept session's sentence are the ones terminal agents
  already had. The technical details after that sentence can now give reasons that only a Restart gave before.
- The plan says no release note is needed. Each PR still carries its draft changelog entry, as every fix does, so the
  release will have entries to keep or drop.

## Open questions and possible follow-ups

- **After a failed Restart, the next one can still lose warnings.** You press Restart during a reload, the new agent
  fails to start, and Farhelm brings the previous run back. At the next Restart, warnings given during the reload are
  missing, and earlier ones, such as "this message was not delivered", stand above the separator, where another reload
  removes them. The conversation itself is kept. Left over because it takes two failures in a row, no rule promises
  more, and the decision was about the Restart that interrupts the reload.
- **After a failed Restart, the conversation may not say that the old agent had ended.** This happens when the agent
  ended during a reload, and Farhelm could not confirm the cleanup of the failed Restart. The next Restart then keeps
  the conversation and the warnings, but not the line saying that the agent exited. This plan introduced it: the run is
  now taken as it stood just before that exit, to keep the warnings. Left over because nothing you wrote is lost and no
  rule promises the line.
- **On a Mac, a failed Restart can still count as cleaned up when it isn't certain.** This happens when Farhelm's own
  process that holds the new agent dies before Farhelm has identified that agent. An agent that hides its marker could
  then keep running unnoticed. Code review found the same gap in the failed start of a new session, and there it is
  fixed. The spec review noted that this conflicts with the rule that a process Farhelm can't examine counts as not
  confirmed ended (R-TMNM3), though the rule that accepts very rare faults may cover it (R-XJFA6). Left over for Restart
  because it was so before, the plan covers only the failed start of a new session, and you would have to decide which
  rule wins. I recommend treating it like the failed start: say that the cleanup could not be confirmed.
- **After a failed Restart, a Podman container can still run on without a warning.** The new agent must have started a
  container in the short time before the Restart failed, and Podman must then fail to stop it. This holds for terminal
  agents too. Left over because the plan covers only the old agent's containers, and the original finding named no
  ordinary way to get here. The review queue item that mentioned it is closed, so it needs a new entry if you want it
  fixed.

## The PRs

- [#6258](https://github.com/scode/farhelm/pull/6258/changes): a message the agent read during a reconnect is no longer
  reported as undelivered, and a lost `/clear` ends with a warning.
- [#6259](https://github.com/scode/farhelm/pull/6259/changes): a Restart during a reload keeps the whole earlier
  conversation.
- [#6268](https://github.com/scode/farhelm/pull/6268/changes): long conversations open over slow connections.
- [#6273](https://github.com/scode/farhelm/pull/6273/changes): a new session that fails to start ends its agent too, or
  stays so that you can delete it.
- [#6274](https://github.com/scode/farhelm/pull/6274/changes): Restart warns about a Podman container that may still
  run.
- [#6277](https://github.com/scode/farhelm/pull/6277/changes): a hidden conversation view goes away with its session.

## Checks run, reused and skipped

Run on the finished stack, and passed. Afterwards only comments, one sentence of a rule, one test's name in a rule's
list, a draft changelog entry and the links in the triage archive changed:

- The tests of these agents, failed starts, host restarts and Podman cleanup, and all tests of the app's connection
  code:
  `cargo nextest run -p farhelm-supervisor -p farhelm -p farhelm-helm-client --lib --test e2e -E 'test(direct_agent) | test(failed_creates) | test(host_restart) | test(scoped_podman::) | package(farhelm-helm-client)'`,
  724 reported as passed (recorder run `0daa88ce-b8bb-4849-b975-0c2015240bd5`). One of them checked nothing, because zsh
  was not available.
- The desktop app's tests of hidden views and the session pane:
  `cargo nextest run -p farhelm-gui --lib -E 'test(set::tests) | test(session_pane)'`, 462 passed (recorder run
  `6367da3b-8fd0-429f-a218-54ece724325a`).
- `cargo clippy --all-targets -- -D warnings` for `farhelm-supervisor` and `farhelm-gui`, and the formatting check.
- `scripts/check-test-sleeps.py` and `releasing/check-changelog.py format`.

`scripts/spec-for check` fails with four errors, none from this plan. Another queued plan,
`restart-finds-the-conversation`, cites a rule ID that doesn't exist (R-NEB0H). The errors are on the main this stack is
based on too. I left them because code PRs may not edit plans.

Reused: the same clippy command for `farhelm` and `farhelm-helm-client`, from earlier in the work. In those two, only
comments changed after it.

Three of the fixes were run without their change, to see their new tests fail. They did: the undelivered message
(recorder run `e26a917b-d137-485b-85be-206d1c27d250`), the failed start (`8e2df1be-ca02-483a-a142-5565852044f4`) and the
hidden views (`b3f6a11a-b083-4de4-980e-c29a116e59fd`, and `b0f7254d-1cfa-4158-af25-5ee6608c2802` with only half of the
change taken out). The tests of the other three fixes were not run that way.

Three runs failed while I was writing tests. Each time the new test was at fault, not the product:

- One test's stand-in agent shared a process with the test, so Farhelm rightly could not confirm its end
  (`4669b0b6-b26a-4b3b-803b-6a2dd7e6040b`).
- The new test for hidden views was wrong twice before it checked the right moment
  (`008407b1-8fae-4b04-8298-cc75ef3abd68`; the id of the second run was not kept).

Skipped:

- A real slow connection. The tests use a stand-in host that holds the conversation back. The 10 seconds above are
  calculated, not measured.
- A real Antigravity account, because a real agent can't be made to fail at a chosen moment.
- Anything on a Mac, because none was available. The failed-start tests run on Linux without a scope, which leaves
  Farhelm with the same means as on a Mac.
- The tests of the rest of Farhelm, and the installer and provisioning tests, because nothing they cover changed.

## Review gate's outcome

- **Code review** (a fresh Opus reviewer at high effort for each PR): all findings are settled. The ones that mattered:
  - Restart during a reload: when a failed Restart could not be fully cleaned up, the next Restart lost the interrupted
    run's warnings. Fixed. The case where the failed Restart was undone cleanly is the first follow-up above.
  - Failed start: when the process holding the agent died before the agent was identified, Farhelm took it for "there
    was no agent" and dropped the session. Fixed.
  - Hidden views: no bug, but the new test also passed without half of the fix. The test now fails without it.
  - Two findings were declined. One, on the first PR, suggested simpler code for noting that the agent had ended. It
    would have changed nothing for you, and the plan had asked to keep that code. The other, on the third PR, was about
    code in the conversation view that no longer runs. It is older than this plan. The rest were small and taken.
- **Spec-compliance review**, for each PR that changes a rule and then for all six together: reviewed, then corrected
  locally. The findings to fix were all sentences in a rule or comment that said slightly too much or too little, two of
  them in my own new text. I corrected them, mostly in the reviewers' words, and checked them myself instead of
  repeating the review. The review also noted one conflict between the code and a rule that is older than this plan: the
  failed Restart in the follow-ups above. I left it for you to decide. The code of this plan needed no change.
- **The review of on-screen wording was skipped,** because no wording a user sees was added or changed.

### Landing

#### What else landed

Four plans landed together in this round. `keep-dictated-speech` (#6180, #6187, #6217 and #6244) came before this one,
and `sandbox-setup-recovers` (#6190, #6194, #6207, #6218, #6233 and #6245) and `config-transfer-is-safe` (#6260 to
#6267) come after it. I found no conflict between them and this plan. It meets the first in one place: a hidden view
that goes away with its session gives up its dictated recordings, which are kept.

Main had also gained work since this plan was built, and I read it against this plan. None of it conflicts:

- **Restart and conversations** (#6185, #6188, #6202, #6204, #6220, #6221 and #6231). They change Restart for agents in
  a terminal. Restart for agents in the Farhelm interface is untouched. The new notification about a dropped
  conversation doesn't cover these agents.
- **Questions before something hidden is lost** (#6253 to #6257). They changed the same part of the app that hides and
  shows session views. Both changes are kept, and for a session that is over, its hidden view goes away as this plan
  wants.
- **Deletes that wait for a sandbox, and their notices** (#6214 to #6216), **folders and templates in the launcher**
  (#6222 to #6229) and **host updates** (#6196 to #6201, #6203, #6205 and #6206). They work on other parts of Farhelm.

The rest was bookkeeping of plans.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. The plan follows the rules, and the reviewers found nothing that has to be fixed in
Farhelm before this lands. The only decision for you is the executor's question under "Leftovers". One of them found a
narrow case that this plan made worse. It is the first leftover below.

They also found three open review findings that this plan had made partly wrong. For example, one said that every
session on a slow connection is given up after five seconds. I corrected them in #6277. The landing changed nothing
about what Farhelm does here.

#### What changed in the report

- The spec check no longer reports errors. The rule it missed has landed.
- The report's test results are from before the rebase onto a newer main. The results below are from after it.

#### Leftovers

The executor's four follow-ups still stand, with the reasons given in the report. The third is a question for you: on a
Mac, should a failed Restart say that it could not confirm the cleanup, when the process that held the new agent died
early? The landing's reviewer agrees that one rule asks for that and that another may excuse it.

From the landing's reviewers. I left all of these alone:

- **After a failed start, an agent can be left running where Farhelm used to end it.** This is new with this plan. It
  takes two failures at once: the start fails, and the process that holds the agent answers Farhelm once and then stops
  answering without ending. Farhelm then keeps the session with an error that says so, and Delete can still end the
  agent. I left it because it is rare and nothing is hidden from you. The fix is small, but it changes which process
  Farhelm may signal, and that deserves its own review and test. I would do it as a follow-up.
- **Warnings given while a conversation reloads are lost if that reload fails, or if the agent ends during it.** The
  conversation itself is kept. It was so before this plan, which covers only a Restart during the reload.
- **One new test can fail on a very busy machine.** It checks that a long conversation still arrives over a slow
  connection, and it depends on real time. I left it because it passed in this landing, and a pause of more than half a
  second is needed to upset it.

#### Checks

Checks run now, on the four plans of this round together. What lands is the content of commit 62f855b9. Merging gives
the commits new ids. The first full set of checks ran on commit e790cfec, all four plans rebased onto the newest main.
After it, the landing made the small fixes that the notes of these plans describe: in dictation, in the question about
unsaved changes in Settings, and in one sentence about setting up a Tensorlake host. So I ran the lints and all unit
tests again, on commit cf4531dd. After that only text changed: a few open review findings, the text of two rules, and
one changelog sentence. No code or test did. The end-to-end tests and the reference pictures from before the fixes still
count, because the fixes don't touch what they cover.

On the test worker (Linux on arm64):

- On cf4531dd, with the fixes: `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- On cf4531dd: the desktop app's unit tests, `cargo nextest run --locked -p farhelm-gui --lib`; 5539 passed, and the 19
  others are ignored by design (run 57af9f84-6dd3-4cd1-9d66-0afa17094e96).
- On cf4531dd: the unit tests of the helm, the supervisor (the part of Farhelm on each host), the `farhelm` command and
  the code they share,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm -p farhelm-helm-client -p farhelm-desktop --lib --bins`;
  5788 passed, and the 15 others are ignored by design (run 5b59a46a-3168-41df-a7f1-7b9ac0ac73e0).
- On 62f855b9: the two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`. 48 of
  49 steps of the first passed, and the step that pastes is always skipped on Linux (run
  8f4b40ea-437d-465a-89eb-10b99c0b37de). The second, which starts, updates and ends the app, passed (run
  c3be2231-8fd7-4900-9257-1b06a790eaea).
- On e790cfec, before the fixes: the same lints passed, and so did the second set of unit tests (5788 passed, run
  5d270db5-1326-4168-87b1-e789954b0844). Of the desktop app's tests, 5537 passed and 1 failed (run
  31b52653-a0d6-4d62-8399-6b41abae101c). The failure was the new test of `config-transfer-is-safe` that still used an
  old name for a Delete button. Two of the landing's reviewers had predicted it. It is fixed and passes now.
- I stopped one earlier run, because the merge of `sandbox-setup-recovers` with main did not compile yet.

On a rented cloud machine (Linux on x86_64):

- On e790cfec: all end-to-end tests except the one that builds a real container image,
  `cargo nextest run --locked -p farhelm --test e2e -E 'not test(/^podman_environments::/)'`; 657 passed, and the 114
  others are ignored by design or left out by that selection (run 4f88ae94-3f83-4405-bb92-2294b21258ce). One of the 657
  checked nothing, because it needs zsh and the machine had none.
- Before that, the same command failed to build, for the reason given above, and ran no tests.
  `cargo check --locked --workspace --all-targets` passed once the merge was right.
- On cf4531dd: do the tests notice a missing fix? I ran the three tests that cover the landing's fixes in the app, and
  the corrected test about the Delete button. All four passed (run e33943a6-6141-4ae7-9433-bf3e322f008f). With the three
  fixes taken out, the three tests failed, as they should, and the corrected test still passed (run
  30f4c48d-a46f-45a0-87e8-119f80aefb68).

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, before the landing's fixes; nothing differs (run
  a3af8ab1-d6db-45c1-a6e2-ff666cc3d825). The app's code was the same as on e790cfec. The fixes draw nothing new.
- These passed on 62f855b9: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, and `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
  `python3 -B scripts/check-gui-lints.py` passed before the fixes.
- `dprint check` (Markdown formatting) passed on the review findings that the landing changed. In the whole repository,
  it names only files that fail on main too.

Skipped:

- Anything on a Mac, because none was available. That matters most for `keep-dictated-speech`, whose Mac microphone code
  has never been compiled, and for quitting during an export in `config-transfer-is-safe`.
- A real microphone, a real Tensorlake account and real agents. The last two cost money and need their own request. The
  tests use stand-ins.
- The end-to-end test that builds a real container image. These plans don't change how images are built.
- Trying the changes by hand in the running app. The tests draw the real window in a simulation, and the smoke test
  above drives the real app through its basic steps.
- On-demand CI. Landing does not require it.
