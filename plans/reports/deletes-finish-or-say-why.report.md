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
