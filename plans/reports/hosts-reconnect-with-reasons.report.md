# Lost connections come back, and refusals keep their reason

## What this was about

The review queue held ten findings about connections that drop and come back:

- **Another Farhelm's host was updated by itself.** A host can run a version that this Farhelm can't talk to. Farhelm
  then updated it automatically, even when another Farhelm managed the host. That one was locked out until it was
  updated too.
- **The reconnect card gave no reason.** When a host refused to open a session's terminal, the card said only that it
  would reconnect once the connection is back.
- **Every short drop became a long one.** After an agent in the Farhelm interface had lost its connection a few times,
  each later drop showed it as unknown for up to ten seconds, and messages were refused, even when it had been fine for
  hours in between.
- **A long error line was dropped.** When such an agent failed with one very long error line, the error showed an older
  line or no reason.
- **An upload failed during Restart.** A file dropped on a session's terminal tab while its agent was being restarted
  was refused with "no such session".
- **A paste could run line by line.** Right after a supervisor restart, a terminal took your typing before Farhelm knew
  how the program wanted a paste.
- **A terminal could stay without new text.** When output was lost because there was too much of it, and the loss cut a
  control sequence in half, the text after it stayed invisible.
- **The wrong side was told to upgrade.** An older supervisor that found a newer database said that the database needed
  upgrading.
- **A background session came back late.** Opening a session that was reconnecting in the background could take up to 30
  seconds to show it, although its host was back.
- **An agent's command hung on a dead connection.** When the computer running Farhelm lost its connection to a remote
  SSH host and Farhelm was closed later, a `farhelm agent` command on that host could hang for up to about 40 minutes.

On 2026-12-24 you decided to fix all ten. You also approved the rule texts that needed your approval, that your own
**Update** keeps working on a host that another Farhelm manages, and that hosts already in use keep updating by
themselves when this release first starts.

All ten are fixed as you decided. The finding about the reconnect card stays in the queue in a shorter form, for
problems that later reviews added to it (see the open questions).

## Things you should know

- **Farhelm now remembers who manages each host.** Farhelm updates a host on an incompatible version by itself only if
  it has connected to that host with the current settings, knows of no other Farhelm that has taken it over since, and
  doesn't see a different installation answering there. The record survives a restart. Changing a host's address,
  importing it or accepting a different installation there clears it. A host whose record was cleared, or that you just
  added, then waits for your click on **Update** if it runs an incompatible version.
- **Your own Update still works on a host that another Farhelm manages if the host runs an older, incompatible
  version**, Update all included. As before, the other Farhelm then can't connect until it runs a matching version too.
  On a compatible version, Update stays refused while Hosts shows **Take over**. Hosts and the button's hover now name
  the other Farhelm by its four-character tag.
- **Two gaps remain around existing hosts, both accepted at planning.** A host that another Farhelm took over before
  this release can still be updated by itself once, because nothing on this computer says so. And an SSH host that this
  Farhelm last reached before v0.47.0 may wait for one click on **Update**, because older versions left no sign of such
  a connection.
- **Hosts report another owner across versions only once they run this release.** Until then, Farhelm goes by what it
  remembers from its own connections.
- **SSH connections now end after about two minutes without a sign of life.** A `farhelm agent` command that goes to a
  dead connection now waits for at most about that long instead of up to 40 minutes, but it still isn't refused at once.
  Hosts with outbound tunnels already had this limit. It also applies when the computer running Farhelm sleeps for
  longer than that: an agent's request still waiting for your approval ends then. A request that would have changed
  something, such as creating a session, reports that its outcome is unknown.
- **A host older than 0.36.0 doesn't know that limit.** Farhelm doesn't stay connected to such a host anyway, and still
  shows that it needs an update.
- **A terminal waits up to three seconds after a supervisor restart** before it takes keys and pastes, and only while it
  is catching up. The wait is that short because the app gives an attempt up after five seconds without an answer. A
  terminal that needs longer opens anyway, and a paste can then still go in line by line.
- **After lost output, some stray characters can show.** If the lost part ends inside a control sequence, the rest of
  that sequence appears as text. Before, the text after it could be missing instead.
- **An agent in the Farhelm interface that is kept in the background still takes up to 30 seconds to reconnect while it
  stays hidden.** Farhelm keeps one connected there when a message to it is still on its way, for example, and that
  message waits as long. Only opening the session is faster. That is the fix you decided on. The finding also described
  a fuller one that watches the hosts of hidden sessions, so that the message goes out without opening the session. I
  didn't build it, because your decision didn't ask for it. It needs a second watcher over hidden sessions, so I
  recommend it only if the 30 seconds bother you.
- **The reconnect card shows only the last attempt's reason**, since an older one could be untrue by then.
- **The advice for a host on an older, incompatible version is shorter.** It used to say that you can update that host
  "or this helm". Updating the helm can't help there, so only the host is named now.
- None of this is proposed as a highlight of the release notes. The PRs have the usual draft changelog entries.

## Open questions and possible follow-ups

None of these needs an answer now.

- **The reconnect card still has two gaps.** Both were added to the finding after you triaged it, so your decision
  doesn't cover them. The shortened finding is in the queue (`reconnect-card-hides-host-refusal-reason.md`).
  - _Typing can be lost without a word._ When a terminal that was already open is cut off, the host can say that some of
    what you just typed may be lost. The app receives that text but doesn't show it. Showing it is a small change in the
    app. The alternative is to leave it, and a line you typed can then be missing without a hint. I recommend triaging
    this part first.
  - _The card can promise a reconnect that never comes._ Some reasons don't pass by themselves, for example when the
    program holding the terminal speaks a version that the host's Farhelm can't. The card now gives the reason, but
    still says that it will reconnect automatically, and doesn't say what would help. One option is to leave it, since
    the reason is there to read. The other is different words for lasting reasons, which changes a rule and the messages
    between Farhelm and its hosts. I recommend deciding this after the first part.
- **One kind of long error line is still left out**: one of more than 4 KiB that starts with at least 512 blank
  characters. It was so before. Left over because no agent is known to print one. Showing it would mean looking further
  into such a line for its first visible text. I recommend leaving it.

## The PRs

Each builds on the one before.

1. [#6404](https://github.com/scode/farhelm/pull/6404/changes): an agent in the Farhelm interface reconnects quickly
   again after a connection that held, and the start of a very long error line is kept.
2. [#6405](https://github.com/scode/farhelm/pull/6405/changes): a file dropped on a session's terminal tab during
   Restart is uploaded.
3. [#6406](https://github.com/scode/farhelm/pull/6406/changes): an older supervisor says that the database is from a
   newer version.
4. [#6407](https://github.com/scode/farhelm/pull/6407/changes): text after lost terminal output shows again.
5. [#6408](https://github.com/scode/farhelm/pull/6408/changes): after a supervisor restart, a terminal catches up before
   it takes typing.
6. [#6409](https://github.com/scode/farhelm/pull/6409/changes): the reconnect card gives the last attempt's reason.
7. [#6410](https://github.com/scode/farhelm/pull/6410/changes): opening a session that was reconnecting in the
   background reconnects it at once.
8. [#6411](https://github.com/scode/farhelm/pull/6411/changes): every SSH connection ends after two minutes without a
   sign of life.
9. [#6412](https://github.com/scode/farhelm/pull/6412/changes): hosts that another Farhelm manages are left out of
   automatic updates, and Hosts names the other Farhelm.

## Checks run, reused and skipped

The tests and the linter ran on a rented Linux machine, the tests through the repository's recorder.

- **The final code, everything around terminals, sessions, hosts and connections:** 5,024 of 5,024 tests passed, and the
  linter was clean for these parts (`5200ebc9-c203-4db0-9313-b6c1436eea0c`; `cargo nextest run` with a filter over
  `farhelm-proto`, `farhelm-supervisor`, `farhelm-helm-client`, `farhelm-helm`, `farhelm-gui`, `farhelm` and
  `farhelm-desktop`; `cargo clippy --all-targets -- -D warnings` for the same).
- **The final code, the rest of what PRs 1 to 4 touch:** 1,040 of 1,040 tests passed about agents in the Farhelm
  interface, uploads, the supervisor's database and the terminal emulator, and the linter was clean for the supervisor
  and the emulator (`6e703c8e-67b3-4a6d-be71-cb1ee909e5b6`; `farhelm-supervisor` and `farhelm-terminal-emulator`).
- **The desktop app from end to end, on the final code:** 48 of 49 steps passed. One was skipped, as expected on Linux:
  pasting a large text, because the test's display server doesn't let the app own the clipboard
  (`4ab208ce-2e19-4e61-b32c-2cce69d5eb98`; `scripts/gui-e2e-smoke.py`). The run opens sessions, types into them, reopens
  a terminal and works with hosts. It covers none of the cases this plan changed; the tests above do.
- **The repository's own checks, locally:** rules, instructions, fixed waits in tests, changelog entries and formatting
  pass.

No earlier result was reused.

These earlier runs failed. In every case a test was wrong, not the app's code, and all are fixed:

- 2 of 2,435 (`8bb727e0-86ba-4293-8db4-88c8ed539fc3`): new tests of the reconnect card.
- Two runs in which no test ran, because new tests didn't compile (`406b6e2c-8326-45b5-932b-1df6d94bb04c`,
  `8246900c-cc3a-45f2-81fa-67ff60b76f29`).
- 10 of 5,023 (`695d68c8-d26c-4063-a517-56e398ed3a94`): older tests that expected the behavior from before PRs 8 and 9.
- 1 of 5,024 (`b29fbe4b-0c08-4d8a-9f64-4b6c52b333c0`): an older test that read a host's entry just before the new record
  of who manages it was written. I went through the tests that make the same comparison and fixed one more that could
  have failed that way.

Skipped:

- The rest of the test suite. The two selections above cover the areas these PRs change; the other tests cover code that
  they don't touch.
- Trying it against real hosts that run older releases, or with two computers that take a host from each other. That
  needs several machines with different releases of Farhelm, which this run didn't set up. The tests use simulated hosts
  that speak another version, report another owner or answer with another identity.
- Losing a real network connection for two minutes. The mechanism isn't new, so I didn't set up a machine whose network
  can be cut: that a silent connection ends was already tested for hosts with tunnels. The new tests check that the
  limit is passed on every SSH connection and what happens when a host refuses it.
- The installer and Mac tests, because the plan doesn't change the installer or anything specific to the Mac.
- The screenshot comparison, because no recorded scene shows the reconnect card with a reason or a host that another
  Farhelm manages.

## Review gate's outcome

- **Code review:** one fresh reviewer per PR, 24 findings in all, all fixed. One was serious: PR 9's change to automatic
  updates left four existing tests without a host that had connected before, so they could not pass. The rest were
  small, apart from one medium finding each in PRs 8 and 9.
- **Rules review of each PR:** done for every PR except PR 2, which changes no rule. The findings were wording and
  missing cross-references in the rules, and all are fixed. None needed your decision.
- **Rules review of the whole stack:** what you approved and what was built agree. It asked for two text fixes: a
  promise about later versions of the messages between Farhelm and its hosts left out one case, and one list of rules
  was missing an entry. Both are fixed, and a second review of these fixes was clean. Two of the 13 rules you approved
  ended up with different wording:
  - The security rule on updates (R-0AYHN) says that another owner is named "where Farhelm explains the version
    difference" instead of "in Hosts", because the same text also shows elsewhere.
  - The rule on the second connection attempt to a host older than 0.36.0 (R-6E396) now also says that this attempt
    never claims the host or takes it over.
- **One exception that the plan didn't have**, in the new rule on who manages a host (R-F3K7T): when an Update only
  fills in a program or state folder that the host's entry had left out, and the host answers, Farhelm still remembers
  that it manages the host. Otherwise one failed first update would have ended that host's automatic updates. The other
  differences from the plan's rule texts only make them more exact.
- **Review of the wording users see:** two findings. I took the first: the hover of **Update** now says "After the
  update, that Farhelm can only connect if it also runs protocol …". The second was about the text that explains a
  version difference. I took the part that was wrong (it told you that updating this helm would also help with an older
  host) and left the style of its older sentences alone, because this plan doesn't otherwise touch them. After these two
  text changes I reran the tests but not the code or rules reviews, because no rule changed.

### Landing

#### What else landed

Twelve plans landed together in this round.

- Before this one: `launch-answers-tell-the-truth` (#6322 to #6324, #6336, #6368 to #6371, #6391, #6392 and #6440);
  `direct-composer-keys` (#6301, #6316, #6320, #6325 and #6376); `ssh-sign-in-completes` (#6334, #6335 and #6345 to
  #6350); `host-uninstall-is-complete` (#6384 and #6386 to #6390).
- After it: `host-settings-keep-edits` (#6415 to #6418, #6420, #6422, #6424 and #6426); `app-starts-and-explains`
  (#6419, #6421, #6423, #6425, #6427, #6428 and #6454); `app-updates-keep-choices` (#6397 to #6400);
  `tools-release-checks` (#6393 to #6396, #6401 to #6403, #6413 and #6414); `tests-restart-and-launch` (#6450 to #6453);
  `tests-protocol-and-hosts` (#6433 to #6439); `tests-supervisor-store` (#6455 to #6459).

Three of the other plans meet this one:

- `ssh-sign-in-completes` names a host by its alias in Farhelm's own messages. The advice for a host on an older version
  now does that and also names the other Farhelm that manages the host. I merged the two by hand (#6412).
- `host-settings-keep-edits` changes the rule about a host that reports a different ID, which this plan changes too. I
  joined the two texts (#6416), as described below.
- `tests-protocol-and-hosts` adds tests of the first message between Farhelm and a host, which this plan changes. They
  fit together. I corrected one comment there.

Main had also gained work since this plan was built, and I read it against this plan. One part met it:

- **Closing terminal tabs** (#6337 to #6344). It changes how a session kept in the background is shown again, so that
  its other terminal tabs stay usable beside the card for a lost agent. This plan makes such a session reconnect at once
  when you open it. I merged the two by hand in #6410, with both kept.

The rest doesn't conflict with this plan: the chat view and its messages (#6252, #6269, #6271, #6275, #6278 and #6279),
approval dialogs (#6280, #6291, #6300, #6306, #6319 and #6321), actions on several sessions (#6308 to #6315, #6317 and
#6318), launch templates (#6292 to #6299), agents started through wrappers (#6358 to #6367), session status and alerts
(#6372 to #6375 and #6377 to #6383), ready checkouts (#6326 to #6332) and a record of a flaky test (#6385). All else was
bookkeeping of plans and two decisions noted in TODO.md (#6460).

#### The landing's review

Five reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. Nothing needs a decision from you, and they found no bug in this plan's code. One of them
didn't read every new test to the end.

The landing's test runs found one thing. A test compares how large Farhelm thinks your configuration is with what it
really sends to the app. It failed every time on the test worker. Since this plan, Farhelm connects to a host with
tunnels in one attempt instead of two, so on that machine a tunnel was already open before the comparison, and the state
of an open tunnel is not part of the configuration. I corrected the test, not the app (#6411).

Three more reviewers then read the fixes of the whole round without having seen the first reviews. They found one gap,
in a fix to `launch-answers-tell-the-truth`. I closed it, and one more reviewer read that and found nothing. One test
changed after that. The notes of `ssh-sign-in-completes` describe it. The advice for a host on another version now joins
this plan's words with those of `ssh-sign-in-completes`, so I had the wording review look at it. It suggested rewriting
all of the advice, for example "Update Farhelm on" instead of "update the farhelm binary on", and separate sentences
instead of semicolons. I left it as it is: these words are mostly older than both plans, and other messages take the
advice up in the middle of a sentence, so changing it is work of its own.

#### What changed in the report

- The rule about a host that reports a different ID now carries the texts of two plans (R-NEN0F). In short: Farhelm asks
  whether to adopt the new host or fix the destination, which only an ordinary SSH host has. On another version it asks
  only once the versions match. The second sentence is this plan's exception, which you approved. I shortened both texts
  to fit them together. The meaning is the same.
- "Only the host is named now" is still true, and the name is now the host's alias if it has one.
- The PRs are no longer drafts, and the test results in the report are from before the rebase onto a newer main. The
  results below are from after it.

#### Leftovers

The executor's follow-ups still stand, with the reasons given in the report. The landing adds one, from the wording
review:

- **The advice for a host on another version reads roughly.** In Hosts and on the card over a session it starts in
  lowercase, has no period, says "the farhelm binary" and chains its parts with semicolons. I left it because the words
  are mostly older than both plans and other messages use them in the middle of a sentence, so all of those would have
  to change together. If you want it fixed, ask for a follow-up.

#### Checks

Checks run now, on the twelve plans of this round together. What lands is the content of commit dae87d0e. Merging gives
the commits new ids. "The fixes" below are the landing's own, which the notes of these plans describe.

On the test worker (Linux on arm64):

- On dae87d0e: `cargo clippy --locked --workspace --all-targets -- -D warnings` passed; the desktop app's unit tests,
  `cargo nextest run --locked -p farhelm-gui --lib`, 5873 passed, and the 19 others are ignored by design (run
  aba155f1-0b11-4f4d-a64d-0fb4a0a87c3a); and the helm's unit tests, `cargo nextest run --locked -p farhelm-helm --lib`,
  2544 passed, and the 2 others need a real Mac (run 2446f9bf-d866-49ae-93dc-86688083ff19).
- On commit 0455a9c5, before the last fixes: the same lint and `cargo clippy --locked -p farhelm --bins -- -D warnings`
  passed. So did the app's unit tests; 5872 passed, and the 19 others are ignored by design (run
  de8aa561-faea-4b70-b205-f0ecc99cb0d5). Of the unit tests of the helm, the supervisor (the part of Farhelm on each
  host), the `farhelm` command and the code they share,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm -p farhelm-helm-client -p farhelm-desktop --lib --bins`,
  6003 passed, one failed, and 15 are ignored by design (run 68c1dc63-a177-4b7f-9ffe-8fbec4a90060). The failure is the
  test about the checked Tailscale machine, which the notes of `ssh-sign-in-completes` explain. After that commit only
  four things changed: the fix for the launcher's question about setting up Restart for an agent (see the notes of
  `launch-answers-tell-the-truth`), its test, the Tailscale test, and a paragraph in a draft for the release notes. So
  the results of the other parts still count.
- That test again, on dae87d0e, 12 at a time: 600 of 600 passed (run 9c6e348c-73fa-4966-93ef-4abc12ced482). Without the
  fix to the test, 300 of 600 failed (run f16bb541-efa6-47ae-8bed-4f5c11d25e5f). The new test for a host where Farhelm
  is already running passed 300 of 300 times (run 563ae5a2-97af-4003-b2e1-924fac6cd3ae). An earlier count with the fix
  showed 252 failures of 600 (run 0abcc150-cfe0-439d-b724-3cc5680d4f19), because it still used the build that I had made
  without the fix. After a forced rebuild there were none.
- One earlier try of the app's unit tests didn't compile, because a new test of mine had a mistake in it (run
  de7261bd-1aac-4760-95bc-7e30e516244d). The same mistake stopped a run on the rented machine (run
  03b45dd5-4b2d-4b60-813b-83f9564c8e17). I fixed it, and dae87d0e has the fix.
- The first full try, on commit db4861b8 before the fixes: the lints passed, and so did 5870 of the app's unit tests,
  with 19 ignored by design (run 6b841fc2-48e2-4a2e-bb13-73344c3abb38). Of the others 6002 passed and one failed, with
  15 ignored by design (run d7afdc50-4080-4590-97f3-bbcd77965358). That is the test about the size of the configuration,
  which the notes of `hosts-reconnect-with-reasons` explain. It then failed in 90 of 90 repeats, and passes since the
  fix.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`, on dae87d0e: the
  second, which starts, updates and ends the app, passed (run 951f5e07-f4a3-4b46-9d38-a972d4fd3f92). Of the first, 48 of
  49 steps passed, and the one that pastes is always skipped on Linux (run 89d5aeac-421c-495a-b3c5-bfffd508b51a).

On a rented cloud machine (Linux on x86_64):

- On db4861b8, before the fixes: all end-to-end tests except the one that builds a real container image,
  `cargo nextest run --locked -p farhelm --test e2e -E 'not test(/^podman_environments::/)'`; 660 passed, and the 114
  others are ignored by design or left out by that selection (run e0b22d64-2d31-45e1-954c-653698fb3ac3). One of the 660
  checked nothing, because it needs zsh and the machine had none. I didn't repeat them after the fixes, because the unit
  tests above cover what those change.
- On 0455a9c5: the end-to-end test that builds a real container image,
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^podman_environments::/)'`, passed (run
  71e222df-e549-49ea-be49-db35b39e9026), and so did 12 unit tests of the helm about forgetting a host (run
  8363e0e1-0aa1-4471-b1ca-8def1574fb13).
- On dae87d0e: all other test programs, among them those of the two small programs that keep agents and terminals
  running, `cargo nextest run --locked --workspace --exclude farhelm-desktop --exclude farhelm-gui` without the
  end-to-end tests and without the unit tests named above; 1018 passed, and the 52 others are ignored by design or left
  out by that selection (run f9fedebd-cfce-4902-b6eb-5d90c9475499).
- With the fixes: the five tests of the landing's fixes up to 0455a9c5 passed (run
  9ebfca7f-e770-4ffe-adbe-e1cd36d4eed6). Then I took the four fixes to the product out, and the four tests for them
  failed as they should (run 8eaa237f-3ebe-4b90-b24a-6abb2f263109). An earlier try of the same tests failed once because
  my new test for Undo was wrong (run 11678b5a-9fc4-4bba-a574-1184574fc261). The test for the question about setting up
  Restart passed on dae87d0e with the 59 tests near it (run 7d84fb8d-cea9-40df-8493-c333ad373dcd), and failed as it
  should with that fix taken out (run 080d9767-f8fe-450f-8def-3ceda57a22f5).
- While I fitted the plans to main, a compile check failed in three tests, because main or another plan had changed the
  code that they use. I fixed the tests.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on db4861b8; nothing differs from the plans' own
  new pictures (run d40d1728-b0f2-4fc6-8a2b-8a1dbe62f0ec). The fixes don't change how anything is drawn.
- These passed on dae87d0e: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- All 527 tests of the release tools for the Mac,
  `python3 -B -m unittest discover -s releasing/mac-vm-test -p 'test_*.py'`, passed (run
  2e372470-dbb7-4eae-acf4-716f20dfe08e), and so did the tests of the app's test driver,
  `python3 scripts/test-gui-agent.py`.
- `dprint check` (Markdown formatting) names one of the files that this round changes, `TRIAGE_OUTCOMES_ARCHIVE.md`. It
  fails on main too, and its old entries are not to be reformatted.

Skipped:

- Anything on a Mac, because none was available.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- Real Tailscale machines, a real uninstall of a host and a real release test, for the plans about them. Tests imitate
  these.
- Trying the changes by hand in the running app. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- On-demand CI. Landing does not require it.
