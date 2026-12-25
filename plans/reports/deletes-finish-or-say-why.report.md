## What this was about

Twelve findings from code reviews, all about what happens when you delete, stop, replace or restart a session and
something doesn't go to plan. In some of them a Delete you had confirmed was refused or got stuck. In others Farhelm
said something untrue, or said nothing at all. As far as is known, nobody has run into any of them.

What could go wrong, and what happens now:

- **A hung terminal tab blocked Delete.** The agent had ended, one of the session's shell tabs had stopped answering,
  and you confirmed a Delete whose question said that the open tabs would close too. Farhelm refused because of that
  tab, and closing the tab was refused as well. Now Delete ends the tab and removes the session without asking again.
  This follows the council decision of 2026-12-23 that you agreed with.
- **A Delete could wait up to 30 minutes for a sandbox.** That happened when the session's agent had asked for a session
  in a new sandbox or container, you had allowed it, and it was still being set up. Now the Delete, or Replace, goes
  ahead at once. The sandbox is still set up and its session appears in the sidebar as usual.
- **A Delete or Replace that failed late told nobody.** The app stops waiting for a host after 20 seconds. If the
  operation failed after that, the reason was only in a log. Now it appears in the Notifications bell, with the
  session's name. When Farhelm can't tell whether the operation worked, the notice says that and doesn't call it a
  failure.
- **Only the last "left behind" message stayed.** When several Deletes each left a checkout on disk, each message
  replaced the one before, so you lost the other folders' locations. Now all of them stay in the session list until you
  dismiss them. One Dismiss clears them all. If they don't all fit, a small scroll bar shows that there are more.
- **A failed start could leave an agent running.** When a create or Restart failed after the agent had already started,
  an agent that Farhelm could not recognize as its own, and that keeps running when its terminal closes, was left with
  no session to stop it from. Now it is ended. This matters on a Mac, where Farhelm has no systemd to clean up with.
- **A Stop could count an unknown state as "ended".** A chat agent whose launch failed may still be running, even when
  the app shows it as ended. A Stop sent then went ahead, so it could end an agent that you had been told was gone. Now
  nothing is stopped. The message says that Farhelm can't tell whether the agent ended, and names Restart or Delete as
  the way on, whichever works for that session. If neither does, it says that Delete is blocked and why.
- **Five messages were wrong.** Delete refused because of a tab that was already closed. Delete said "try again" for an
  agent it can never end, such as one started by a newer Farhelm. The trash briefly listed a checkout as a failed
  removal. The notice about a folder sent you to the trash when nothing had been moved. An interrupted upload was told
  that its session was deleted, although that Delete could still fail.
- **A stopped Podman container was reported as maybe still running** when only removing it had failed. Now that failure
  is only logged.

## Things you should know

- **After Farhelm restarts on a host, a hung tab it can't reconnect to still blocks Delete once the agent has ended.**
  You chose that on 2026-12-24. The way out is to restart the agent and delete the session while it runs. Closing that
  tab now says so, where it used to say that any Delete would do.
- **Replace does the same as Delete with a hung tab,** and so does a Delete that another agent asks for with
  `--stop-if-running`. The card you approve for that one already says that the tabs will close.
- **If the agent that asked for the sandbox still runs when its wait ends, it is told that the sandbox is still being
  set up** and will appear in its session list.
- **A Delete that another agent asks for is still refused while the sandbox is being set up,** as before. Only your own
  Delete, or a Replace, goes ahead. Otherwise one agent could make another lose the answer it is waiting for.
- **A container that stopped but couldn't be removed stays on the host.** This is about a container started with `--rm`,
  which Podman should have removed itself. It no longer runs, and nothing in the app mentions it. The plan accepted
  that, and the rules now say so (R-S3YVB).
- **If a create fails and Farhelm can't confirm that the agent ended, the failed session stays in the list** and
  remembers that process, so a later Delete can end it. The plan covered the case where only the agent may still run. I
  added the case where its terminal may still run too.

### Rules that changed

The plan listed all of these but the last two points. You approved the wording of eleven rules on 2026-12-24, and they
are in word for word: R-9BG71, R-NNGTQ, R-FECXS, R-JTD92, R-1P2ZG, R-06A3M, R-4TE2D, R-MZC01, R-XMMNT, R-74JV4 and
R-CP3RF. The others follow from what you decided on the findings, with the plan's wording, except in the last two
points, where the wording is mine.

- A confirmed Delete or Replace that covered the tabs ends a hung one, except one that Farhelm couldn't reconnect to
  after it restarted (R-9BG71, R-NNGTQ, R-FECXS, R-JTD92, R-1P2ZG, R-06A3M).
- A user's Delete or a Replace ends the wait for a sandbox launch, and the launch carries on (R-4TE2D, R-MZC01, R-XMMNT,
  R-J2P84, R-GX2TV).
- Notices about what a Delete left behind stay until dismissed (R-74JV4).
- A late failure of Delete or Replace reaches the Notifications bell (R-CP3RF, R-068V0, R-BBMQG, R-T383X, R-MGMZY,
  R-1CJK0, R-FYHV7, R-5ET5A).
- The container warning is only for a stop that couldn't be confirmed (R-1E79V, R-S3YVB, R-RZNNN).
- A failed start is cleaned up from the agent's own process (R-KQHJK, R-9A5TQ).
- Not in the plan: one sentence about how Farhelm remembers the agent process of a failed session, so that it agrees
  with the previous point (R-E9QT5).
- Also not in the plan: the rule about deleting one of several sessions in a sandbox or container said that its
  discarded checkout is never listed. Trash does list it while the removal runs or after it failed, and other rules
  already said so. The sentence now agrees (R-S3E58).

Two more rules moved, word for word, to the file that other parts of the code are told to read: one about recording a
checkout's move before making it (R-02QYE), one about a launch's private files (R-1C96D). The queued plan
`failed-create-keeps-session` still names the old file for the second. Searching for the rule number still finds it.

The approved text for hung tabs makes the short version of the rules on destructive actions 11 bytes longer than the
repository's size limit. I recorded an exception instead of shortening your wording.

## Open questions and possible follow-ups

There are no open questions. These are left over:

- **An odd message when a host sends an answer Farhelm can't read.** Deleting a session in a sandbox or container then
  says that the connection "ended before it answered", which isn't quite what happened. The result is right: it says
  that the outcome is unknown. I left it because no finding covers it. I recommend leaving it.
- **Late failures of Stop, Restart, Rename and create are still only in the log.** None of the twelve findings asked for
  them. The plan expects late Stop notices from separate work on replies that don't match what happened
  (`replies-match-session-changes`), which isn't in the queue yet and can reuse what was built here. Nothing is planned
  for the other three. I recommend adding them to that work.
- **Delete's own refusal doesn't name the way out.** When Delete refuses because of a hung tab that Farhelm couldn't
  reconnect to, it still ends with "Check the session and try again", and trying again doesn't help. Only closing the
  tab tells you to restart the agent and delete the session while it runs. The approved plan changed the advice for
  closing a tab and not this one. I recommend adding the same advice here as a small follow-up.
- **Trash can show a vague reason.** When a Delete can't move a checkout that should be discarded, Trash later shows a
  general reason for the failed removal and not the real one. One of the twelve findings mentioned this in passing. Your
  decision on it didn't ask for a change, so the plan left it out. I recommend leaving it until someone runs into it.
- **Two docs pages are slightly behind.** The page about the session list says that a session gets a notice when
  container cleanup failed; now that is only when the container may still run. Neither that page nor the one about Stop
  and Restart says that a late failure of Delete or Replace shows up in the bell. Code PRs may not edit those pages. I
  recommend picking this up in the next docs refresh.

## The PRs

Each builds on the one before.

1. [#6208](https://github.com/scode/farhelm/pull/6208/changes): Delete refuses only for a reason that is true.
2. [#6209](https://github.com/scode/farhelm/pull/6209/changes): Stop is refused when Farhelm can't tell whether the
   agent has ended.
3. [#6210](https://github.com/scode/farhelm/pull/6210/changes): the trash, the "left behind" notice and an interrupted
   upload say what really happened.
4. [#6211](https://github.com/scode/farhelm/pull/6211/changes): a container is reported only when it may still run.
5. [#6212](https://github.com/scode/farhelm/pull/6212/changes): a failed start ends the agent it had already started.
6. [#6213](https://github.com/scode/farhelm/pull/6213/changes): Delete ends a hung tab that you agreed to close.
7. [#6214](https://github.com/scode/farhelm/pull/6214/changes): Delete no longer waits for a sandbox that the session's
   agent asked for.
8. [#6215](https://github.com/scode/farhelm/pull/6215/changes): every "left behind" notice stays until you dismiss it.
9. [#6216](https://github.com/scode/farhelm/pull/6216/changes): a Delete or Replace that fails late says why in the
   Notifications bell.

## Checks

The tests and the linter ran on a rented Linux machine, the tests through the repository's recorder.

- **All nine PRs, before the last wording changes:** 10246 of 10247 tests passed
  (`652858ff-efc8-4976-9985-a2e95fa2b752`; `cargo nextest run`). That covers the helm, the app's library, the messages
  between the parts, the parts of the supervisor that run sessions, and the end-to-end tests. The one failure was a new
  test of the small scroll bar. It expected the bar to stop at the very bottom, and it stops just above it. I corrected
  the test, and it passed in the next run.
- **The final code, apart from the text changes named here:** all 4272 tests that ran passed
  (`d6b7031d-fdaf-434b-978e-222e86df1618`). It covers the parts that the wording changes touched: the whole helm, how
  the supervisor runs sessions, the app's session list and notices, and the end-to-end tests of tabs, starts, Delete and
  Replace. After it, only comments, one sentence of a rule, a changelog text, one item in the review feedback queue and
  the triage archive changed.
- **Container tests, on the final code:** the 3 that use a stand-in for Podman passed
  (`c3cbb8d2-2b6f-4419-87d9-0a96ab0de3e0`), and so did the one that starts and stops real Podman containers
  (`2418b9b9-e78b-43c7-a555-df279e93f80a`). One of the three had skipped itself in the run of all nine PRs, because the
  machine was busy.
- **The supervisor's other tests, on the final code:** all 1350 passed (`31bf760c-47d8-4f10-904d-a79b1a387a26`).
- **The linter, on the final code:** clean for the helm, the supervisor, the app and the end-to-end tests
  (`cargo clippy --all-targets -- -D warnings`).
- **The repository's own checks, locally:** rules (`scripts/spec-for check`), instructions, test delays, changelog
  fragments and formatting. All pass, except that the formatter names eight files that were already unformatted on main.

Three earlier runs failed on the way. All causes were mistakes in the tests and are fixed:

- `3060060b-dc74-41d2-8bb1-1766442b618b` and `6b502714-4b63-477c-86d8-dcb4011a2adf`: the same three tests failed in
  both. One used a stand-in tab that Farhelm rightly treats as still starting, one still expected the old, untrue
  refusal, and one read a file before the test's agent was ready.
- `344f9797-d504-42ab-95eb-1434bddcc059`: the tests didn't build, because a new one lacked two imports.

Reused from the run of all nine PRs (`652858ff-efc8-4976-9985-a2e95fa2b752`): the app's other tests, the message tests
and the other end-to-end tests. Nothing they cover changed after it.

Skipped:

- **Tests on a Mac:** this run had only Linux machines. The fix for failed starts matters most there. Most of its tests
  turn systemd off, which is how Farhelm runs on a Mac, but no Mac ran them.
- **The app's reference screenshots:** none of them shows a changed message or the notices in the session list.
- **Three tests and part of a fourth that skipped themselves:** two set up a host and one uninstalls Farhelm from a
  host. They need an installable Farhelm, which wasn't in place there. The part needs the zsh shell. A test that skips
  itself counts as passed in the figures above. This work changes nothing that they cover.

## Reviews

- **Code review:** one fresh reviewer per PR. The three most important findings: after a failed start, Farhelm could
  treat an agent it had seen running as never started, and so not end it. A long newest notice could hide the older ones
  with no sign of them. And when Farhelm couldn't tell whether a Replace in a sandbox or container had worked, the
  message still said that it did not finish. The other findings were minor. All are fixed.
- **Rules review of each PR that edits a rule:** it found missing or outdated entries in the lists that say which code
  and tests belong to a rule, and one end-to-end test that still expected an old refusal. No rule was broken. All are
  fixed.
- **Rules review of the whole stack:** it asked for the two moved rules above. After those and the wording changes, a
  second review of just the later edits was clean. PR 3 got a review of its own, since it had come to edit rule files.
  It led to the corrected sentence about Trash and to one comment. Those last two edits were checked locally and not
  reviewed again.
- **Review of the wording users see:** 13 suggestions. I took seven, some only in part. They were clearer words, such as
  naming Notifications in the message you see after 20 seconds. I left six. Five would have changed phrases that other
  messages share. The sixth was about the message that both sessions still exist after a Replace, which can be wrong
  when the original is already gone. You already decided on 2026-12-24 that it gets corrected, in separate work
  (`replace-says-deleted-source-still-exists`).

### Landing

#### What else landed

This plan landed second in its round. `card-presses-hit-their-target` (#6184, #6192 and #6219), about approval cards
that move and screen readers, went first. It changes another part of the scrolling box that this plan's notices use, and
the two fit together. `folders-stay-with-their-machine` (#6222 to #6229), about folders and templates in the session
launcher, came after. It shares no rule with this plan.

Main had also gained work since this plan was built. Two groups change the same parts of Farhelm, so I read them against
this plan:

- **Failed restarts and creates** (#6140, #6154, #6163 and #6183). This plan ends the agent that a failed start had
  already started; those changes keep the chat history and the session when a restart or create fails. Both added
  something to the same record of a failed start, and I put the two together by hand (#6212). Nothing else in them
  needed a change.
- **Restored backups** (#6181 and #6182). After you put back an older copy of the database, Farhelm may be unable to
  tell whether a chat agent it finds is still running. Stop is refused in that case by a check that was there before
  this plan, and the plan's new check for Stop agrees with it.

The rest doesn't affect this plan: the logout warning (#6138 and #6155), removed credentials (#6136, #6137, #6149, #6158
and #6159), chat answers and `/clear` (#6168 to #6173), deletes that spare what you use (#6164 to #6166), menus, waiting
launch forms, bulk actions and links (#6175 to #6179), and saved trust (#6147, #6156, #6157 and #6160). What remains
were records of decisions, plans and review findings (#6139, #6162, #6186, #6189, #6191, #6193, #6195, #6230 and #6232).

#### The landing's review

Four reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found no new bug in the app and nothing that needs a decision from you. They looked
hard at two risks, and found no new way for either to happen: a failed start or a confirmed Delete ending a process that
isn't the session's, and a sandbox that runs and costs money without being shown. For the first, the tiny gap between
checking a process and ending it remains, which the rules already accept.

On their advice I corrected one comment in the code. It said that a refused Delete has always changed nothing, but a
Delete can fail partway. What Farhelm does and says is unchanged.

While this round ran, main added something to one of the review findings that this plan settles: a "left behind" notice
also disappears when the window's connection to Farhelm's server part, the helm, resets, for example during a helm
update, and then nothing else in the app names the folder. This plan doesn't change that, and the rule wording you
approved allows it. So I did not remove the finding from the review queue but shortened it to that case, for you to
decide at triage (#6215).

#### What changed in the report

- The report calls `failed-create-keeps-session` a queued plan. It has landed (#6090) and waits for your review. Its
  plan file does still name the old file for one of the two moved rules, which matters only if you send that plan back
  for more work.
- The report's test results are from before the rebase onto a newer main. The results below are from after it.

#### Leftovers

The executor's five follow-ups still stand, with the reasons given in the report: the odd message when a host's answer
can't be read, the late failures of Stop, Restart, Rename and create that are only in the log, Delete's own refusal that
doesn't name the way out, the vague reason in Trash, and the two docs pages that are slightly behind.

From the landing's reviewers. I left all of these alone:

- **If a sandbox fails to start after you deleted the session that asked for it, the reason may be visible nowhere in
  the app.** The agent that asked is gone, and the reviewer could not tell whether any screen shows the reason, which is
  in the log. The sandbox itself is removed, or stays listed as a host with the failure and a Retry button, so it isn't
  hidden from you. Before this plan, the same could happen only after the 30-minute wait had run out. I left it because
  it follows from your choice that Delete goes ahead at once.
- **The untrue "both sessions still exist" now stays longer.** You replace a session whose original is already gone, and
  Farhelm says that both still exist. Main had this message, but when the answer came late it was only in the log, and
  now it is in the Notifications bell too. I left it because its correction is already decided as separate work
  (`replace-says-deleted-source-still-exists`), which the report mentions under its wording review.
- **When a create or Restart fails and Farhelm loses contact with the new terminal, the message doesn't say that it
  couldn't check the agent, or why.** It does say that something may still run, and the session stays in the list. This
  is new with this plan. I left it because no state is wrong and it takes two failures at once.
- **On a Mac, a failed start can still leave an agent running in one rare case.** The new session's terminal never
  answers Farhelm at all, and the agent keeps running when its terminal closes and can't be recognized as Farhelm's.
  Farhelm then treats the start as cleaned up, and there is no session to stop that agent from. This plan ends the agent
  when the terminal did answer, so the report's "Now it is ended" doesn't cover this case. Main had it before. I left it
  because the rules accept it: without an answer, Farhelm can't learn which process the agent is.
- **One new test can fail on a very busy machine.** It checks a container that stopped but can't be removed, and gives
  two small scripts five seconds together. It passed in this landing's one run of it. I left it because five seconds is
  plenty in practice, and no failure of it is known.

#### Checks

Checks run now, on the three plans of this round together. What lands is the content of commit 4f312688, on the newest
main. Merging gives the commits new ids.

The tests ran on commit 2c15e5de, which has all three plans on a slightly older main. After it, the landing corrected
the wording of one product rule and of the detailed rule behind it, one draft changelog entry and two comments, and main
gained only plans, review findings, triage decisions, TODO entries and a design note. No code that runs has changed
since, so the results still count.

On the test worker (Linux on arm64); nothing failed:

- `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings`.
- The unit tests of the desktop app and of the terminal's data model,
  `cargo nextest run --locked -p farhelm-gui -p farhelm-grid-model --lib`; 5455 passed, and the 19 others are ignored by
  design (run 494cfc4a-35c6-47a4-8029-3b6988501b4b).
- The tests of the app's package, `cargo nextest run --locked -p farhelm-desktop`; 189 passed (run
  36f260d6-b359-4ba7-8d20-8eff59467a29).
- The unit tests of the helm, the supervisor, the `farhelm` command and the code they share,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm --lib --bins`;
  5424 passed, and the 15 others are ignored by design (run e3171453-81c4-4592-8034-a42fffd2432f).
- 406 end-to-end tests of attachments, new sessions, restarts, chat sessions, starting and stopping, terminals that
  outlive the supervisor, and duplicate hosts (run 77bc195c-8447-4b5e-8802-b4ba30db3bb3). One of them skipped the part
  that needs zsh.
- On 4f312688, the two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`: 48 of
  49 steps of the first passed, and the step that pastes is always skipped on Linux (run
  2376423f-e98e-43cc-b3d6-a11116ad5ff2); the second, which starts, updates and ends the app, passed (run
  bd862f5c-93c8-4c40-b5ed-89ab8710d5eb).

On a rented cloud machine (Linux on x86_64); all passed:

- 150 end-to-end tests of containers, Podman, sessions that agents start, terminal tabs, uploads, new sessions, restarts
  and stops (run 3764b751-e9ad-4a29-ae7c-d79ed09f70e3).
- The tests of Farhelm's patches to its UI library, among them the new one for a screen reader's press,
  `cargo test --locked --manifest-path vendor/gpui/Cargo.toml --features test-support` with the seven tests that
  `.agents/validation.md` names (run 80eb1af1-3148-4e01-ab22-235d37966834). A first try did not start, because I gave
  the recorder a wrong option.
- The test that stops real Podman containers,
  `cargo nextest run --locked -p farhelm --test e2e --run-ignored only -E 'test(/^scoped_podman_real::/)'` (run
  b735d9c5-5e3e-48fd-a448-1030b4f47259, on 4f312688).

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on 2c15e5de; nothing differs (run
  9a25fa81-3854-4d0f-bbd2-d94fcd3103fa).
- These passed on 4f312688: `cargo fmt --all --check`, `python3 -B scripts/spec-for check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format` and
  `python3 -B scripts/todo-picker.py check`. `python -B scripts/check-test-sleeps.py`, with the isolated interpreter,
  passed after the last change to a test file. `python3 -B scripts/check-gui-lints.py` and
  `python3 -B scripts/test-gui-agent.py` passed on 2c15e5de.
- `dprint check` (Markdown formatting) passed on the Markdown files that the plans change, except three that fail on
  main too: the archive of triage decisions and the two lists of the repository's checks.

Skipped:

- A real screen reader. The tests send the app the request that one sends.
- Trying the changed cards, notices and launcher by hand in the running app. The tests draw the real ones, in a
  simulated window.
- A real sandbox from a paid provider that is still being set up when its session is deleted, because it costs money.
  The tests use a stand-in.
- Two real machines behind one host entry. The tests simulate the change.
- The three tests that install or uninstall a real Farhelm. They skipped themselves and count as passed, because the
  built program wasn't where they look for it. The plans don't change installing or uninstalling.
- The rest of the end-to-end tests. The plans don't change what they cover.
- Anything on a Mac, because none was available. That matters most for the end of a failed start in
  `deletes-finish-or-say-why`, which is mainly about Macs. Most of its tests turn off systemd, as on a Mac.
- On-demand CI. Landing does not require it.
