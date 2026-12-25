### What this was about

Eleven review findings about a session's dot, age, sounds, phone alerts and warnings. In most of them, Farhelm followed
a redraw, a restart or an old state instead of what the agent did. In two, a message said something untrue. They were
found by reading the code; nobody reported them.

- **Uninstall.** After the supervisor on a host restarted, a session used through the Farhelm interface (Antigravity)
  that was recorded as exited counted as ended, even while its old process didn't answer. Uninstall could then go ahead
  over a process that was perhaps still running.
- **Narrow Claude Code windows.** A question whose last line breaks across two rows showed as idle, so there was no
  waiting mark, sound or phone alert.
- **Age of Antigravity (Farhelm) sessions.** Changing the model of an idle agent made its session look active just now
  and unread. So did a restart of the supervisor.
- **Resizing.** Opening or resizing the window of an idle shell, or of an agent whose screen Farhelm doesn't recognize,
  made it show as running for a moment and move up in the list.
- **Missing conversation report.** Typing only `/model` in a new Codex or Muse session brought up a warning a minute
  later that the agent should have reported its conversation by now and that Restart can't resume it, although nothing
  was wrong. A session whose agent had already ended could get it too.
- **A failed deletion.** When deleting a session's container failed, hovering its dot said to wait for an action,
  although none was running.
- **Mark unread.** If you marked the open session as unread, restarting the app or a short loss of connection marked it
  as read again.
- **Notification times.** The bell's list called the time a notification was sent the session's last activity.
- **Timed mutes.** If the computer slept past the end of a timed mute, output from after that end was marked as read.
- **Phone alerts.** When several alerts were due together, all were sent, even if you had answered a session or switched
  alerts off while an earlier one was still being sent.
- **Startup sounds.** Starting the app could play a sound for something that had happened on a remote host while the app
  was closed.

During triage you decided to fix all eleven in code, each message with the smallest correction that makes it true. On
2026-12-24 you also decided what an Antigravity (Farhelm) session shows after its supervisor was down, and approved the
new wording of ten rules. All eleven are fixed, with the limits below.

### Things you should know

- **Uninstall can now be refused over a session that shows as exited.** This affects Antigravity (Farhelm) sessions,
  after the supervisor on their host has restarted or lost its connection to the agent's process. It lasts until the
  supervisor has read that process or found it gone. A process that hangs keeps Uninstall refused until it ends or the
  host is rebooted, and the refusal says so. Until then, a sandbox holding the session isn't suspended for being idle
  either. I found no way for an agent to keep running behind a recorded exit, so this closes the gap in case there is
  one.
- **An exit from before a reboot still counts as one.** The wording you approved made Uninstall wait for every agent
  that hasn't been checked. A reboot ends every process, so I added an exception for exits recorded before it. Without
  it, Uninstall could have stayed refused even after a reboot, when Farhelm can't use the folder through which it
  reaches the agent's process. This goes beyond the wording you approved (R-N0Z5E, R-BDDCN).
- **After its supervisor restarts, an Antigravity (Farhelm) session can show a wrong age.** As you decided, work that
  finished meanwhile counts from when Farhelm read it, so it looks more recent than it was. Also as you decided, a
  question asked meanwhile keeps the older time, so a session you had already read can stay marked as read although it
  is waiting for you. Work still going on keeps the older time too, until the agent next writes something, or for good
  if it ends first. I added that last case to the rule (R-4WQD3).
- **The open session can still lose its unread mark after a restart.** As you approved, the mark survives a restart of
  the app and a lost connection, and new output ends it. If the app learns of output only later, for example because a
  remote host connects after the app has started, that counts as new output, and the open session is marked as read. The
  wording you approved described this for a closed app; I added "or disconnected" (R-91S3P).
- **An open session is now marked as read by its own output even while it is muted.** I added this; the plan didn't have
  it. Without it, a session you are looking at could turn unread as its timed mute ends. For a session that isn't open,
  a gap you approved remains: if a remote host's clock runs ahead, output from shortly before the end of a timed mute
  can show as unread.
- **The warning about a missing conversation report can still be wrong.** For Codex and Muse, Farhelm now waits until it
  sees the agent working. If the agent is already busy when you press Enter, or the command itself makes it work, the
  warning can still follow a mere command. It can also come late, because a first turn that ends within a few seconds
  can go unseen. In an Antigravity terminal session Farhelm can't tell when the agent works, so the warning can always
  follow a mere command there. It now says that the report is missing only if you have sent a prompt.
- **Work right after a resize can show late or not at all.** This is about shells and agents whose screens Farhelm
  doesn't recognize. If one starts to work within a few seconds of a resize, "running" appears a few seconds later than
  before. Work that also ends within that time isn't noticed.
- **Until a host's first session list has arrived, its sessions play no status sounds at all.** If an agent there
  reports that it is blocked in that short time, you see the waiting mark but hear nothing. On a host that is connected
  but whose list keeps failing, that lasts until a list succeeds. Phone alerts and approval sounds aren't affected. This
  follows from the fix the plan chose; I noticed it during the work and wrote it into the rule (R-J5VZS).
- **A phone alert can be lost in one more rare case.** Alerts are now sent one at a time. If the connection to a host
  drops and returns while an alert for a waiting session there is queued behind another one, that alert isn't sent,
  although the session is still waiting. The same could already happen in the short wait before an alert is due. This
  follows from the fix the plan chose; I added the case to the rule (R-QMEWR).
- **The narrow Claude question is tested with an edited screen.** I didn't check whether Claude Code really breaks that
  line, or cuts it off, against a running agent.

### Open questions and possible follow-ups

Nothing here needs a decision from you now.

- **One old sound can still play at startup in rare cases.** If the supervisor on a remote host has itself only just
  started, its first list doesn't know the sessions' states yet, and the state that follows shortly afterwards can ring
  once. Closing this needs the supervisor's reply to be marked as not yet known all the way to the app. The plan chose a
  smaller fix inside the app, so I left it out. I'd leave it unless you notice it. The plan had already accepted another
  rare case: a host's first list arrives at the very moment the helm is putting together an update for the app.
- **An older refusal speaks of an "agent host".** When Farhelm can't reach the process of an Antigravity (Farhelm)
  agent, Stop, Restart, Replace and Delete say that its "agent host cannot be read right now". The review of the app's
  wording suggested "Farhelm can't reach this session's agent process", since "host" means a machine everywhere else.
  Restarting several marked sessions at once can now show that sentence too. It is older than this plan and shared by
  all four actions, so I left it. It would be a small wording change.

### The PRs

- [#6372](https://github.com/scode/farhelm/pull/6372/changes): the dot after a failed deletion says that the deletion
  failed and points to **Hosts**.
- [#6373](https://github.com/scode/farhelm/pull/6373/changes): recognizes a Claude question whose last line breaks
  across two rows.
- [#6374](https://github.com/scode/farhelm/pull/6374/changes): stops taking the redraw after a resize for work.
- [#6375](https://github.com/scode/farhelm/pull/6375/changes): dates an Antigravity (Farhelm) session by what its agent
  does.
- [#6377](https://github.com/scode/farhelm/pull/6377/changes): warns about a missing conversation report only once the
  agent has worked, where Farhelm can tell, and never for one that has ended.
- [#6378](https://github.com/scode/farhelm/pull/6378/changes): makes Uninstall wait for agents that the supervisor
  hasn't checked.
- [#6379](https://github.com/scode/farhelm/pull/6379/changes): leaves output from after a late mute end unread.
- [#6380](https://github.com/scode/farhelm/pull/6380/changes): sends due phone alerts one at a time, so that a change in
  between counts.
- [#6381](https://github.com/scode/farhelm/pull/6381/changes): keeps the open session unread across a restart or a lost
  connection.
- [#6382](https://github.com/scode/farhelm/pull/6382/changes): plays no sound for what a remote host's first list
  brings.
- [#6383](https://github.com/scode/farhelm/pull/6383/changes): says when a notification was sent.

### Checks

Run now, on a Linux test machine:

- The tests of agent status, session notifications, the Antigravity (Farhelm) connection, Uninstall and the sounds:
  1,778 passed (`cargo nextest run -p farhelm-supervisor -p farhelm-helm -p farhelm-gui` over that selection, run
  6d4bbac2-2b92-48cf-bbfe-1c8940b5cb85). Afterwards I changed only a few words of Uninstall's refusal and one comment,
  and ran the Uninstall and sound tests again on the final code: 91 passed (run 03edcb19-7292-4d66-8796-cd8960b03188).
- A wider selection from the supervisor, the helm and the shared message types, before the last corrections: 1,421 of
  1,422 passed (run 56adc0df-3b18-4eca-ab8b-595c962737df). The one failure was a mistake in how a new test was set up. I
  corrected it, and the test passes in the run above.
- The app's session list, notification and sound tests: 839 passed (run 58829bc7-d127-40dc-925f-d9dd6b9f3592). Since
  then only comments changed in the app.
- The status and connection tests and all tests of the shared message types, again after a correction to the resize fix:
  609 passed (run 2b1249b0-80d7-4bf3-ba78-cf651be9b5ca).
- The lint check with warnings as errors: clean (`cargo clippy --all-targets -- -D warnings` over the four changed
  packages). It ran before the few words and the comment named above.
- Each PR also compiles without the ones above it, tests included (`cargo check --tests` over the same packages).

Run now, on the development machine:

- The desktop app's reference pictures of sessions, notifications and the session list: all match
  (`scripts/check-gui-goldens.py --scene ...`, run 5bb4f80f-4599-4a94-b5f7-873cc576f4f1). I skipped the other pictures,
  because these fixes don't touch what they show.
- The source checks for formatting, changelog fragments, test delays, instruction files and the spec tree: clean
  (`cargo fmt`, `releasing/check-changelog.py format`, `scripts/check-test-sleeps.py`, `scripts/check-agents-md.py`,
  `scripts/spec-for check`).

Reused: nothing from before this plan.

Skipped:

- Real agents, a remote host and a phone: none was used. The tests feed Farhelm recorded or edited agent output, and a
  stand-in server takes the phone alerts.
- The end-to-end suite: the tests above cover the changed behavior directly.

### Reviews

- Code review: one fresh reviewer per PR. One had no findings, and the findings on the others are fixed. These changed
  what you'd see: an agent that Farhelm normally recognizes no longer shows as running when a resize garbles its screen,
  a session whose agent ends at the last moment gets no conversation warning either, exits from before a reboot count,
  and an open muted session is marked as read (the last two are described above).
- Spec-compliance review: every PR that edits a rule was reviewed, then the whole stack. The only finding about behavior
  was in the resize fix: a garbled screen, seen twice, could still count as work. It's fixed and has a test. The other
  findings were about the wording of rules, mostly to name the gaps listed above, and I corrected them. A follow-up
  review of the changes since the full review was clean. After that I changed only the few words and the comment named
  under Checks, and filled the PR numbers into the triage archive.
- Rules beyond what you approved: three subjects now say more than the wording you approved. These are the exception for
  reboots (R-N0Z5E, R-BDDCN), the unread mark after a lost connection (R-91S3P) and the time kept by work still going on
  (R-4WQD3). I judged that none had to go back to you: the first keeps what Uninstall did before, the second makes the
  sentence agree with the rest of what you approved, and the third only states what the plan's own design does. Four
  rules changed or were added that the plan didn't list. A Claude Code, Codex or Muse screen garbled by a resize keeps
  its previous status (R-9PXZ6, R-523YG), which follows from your decision that a resize isn't work. The rule about
  phone alerts lost to a dropped connection names the extra case described above (R-QMEWR). A new rule records that the
  helm sends the session list before the host list, as it already did, because the startup sounds now rely on it
  (R-DZ3NE).
- User-facing text review: three findings. I took the first two in a shorter form: Uninstall's new refusal now gives its
  advice once and says "reboot", and Antigravity's warning asks for feedback only if you sent a prompt. The third was
  about the "agent host" sentence. I changed only its ending for restarting several marked sessions at once: it now says
  that this session was not restarted, because the others may have been. The rest is the follow-up above.

### Landing

#### What else landed

Seven plans landed together in this round. `approval-cards-tell-everything` (#6280, #6291, #6300, #6306, #6319 and
#6321), `bulk-actions-cover-what-you-see` (#6308 to #6315, #6317 and #6318), `tab-closes-ask-and-report` (#6337 to
#6344), `templates-apply-what-they-show` (#6292 to #6299) and `agents-start-behind-wrappers` (#6358 to #6367) came
before this one. `checkout-spares-never-block` (#6326 to #6332) comes after it.

None of the other six changes how a session's dot, age or alerts work.

Main had also gained work since this plan was built, and I read it against this plan. One part met it:

- **Permission requests of Antigravity (Farhelm) sessions** (#6247, #6249 to #6251, #6270, #6272 and #6276). Main had
  changed how Farhelm reads what the Antigravity agent writes (#6272), and what it saves for a restart (#6276). This
  plan dates a session's activity in the same place. I merged the two by hand in #6375, and fitted the tests of the
  saved form to main's newer one.

The rest doesn't conflict with this plan: the chat view and its messages (#6246, #6248, #6252, #6269, #6271, #6275,
#6278 and #6279), files sent, downloaded and dropped (#6281 to #6290), containers (#6234 to #6243, and #6307), the
template editor (#6302 to #6305) and a record of a flaky test (#6385). All else was bookkeeping of plans.

#### The landing's review

Four reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. Nothing needs a decision from you. They found one case where the code didn't follow this
plan's own new rule:

- **An old age beside a running session.** If part of what an Antigravity (Farhelm) agent wrote is lost, for example
  because the supervisor was away for too long, Farhelm can release a prompt that was waiting. The session then showed
  as running, but its age stayed at the old time until the agent wrote again. Now it counts from that moment. A new test
  fails without the fix (#6375).

The reviewers disagreed about this one. Two others had seen it too, and advised only to note it, because it was so
before and lasts only moments. I fixed it because this plan's rule covers it (R-R1Z4Y) and the change is small.

I also corrected two comments that promised an effect which doesn't exist, and five open review findings that described
what this plan has fixed as still open or planned (#6375 and #6383). The findings stay open.

Four more reviewers then read the fixes of the whole round without having seen the first reviews. They found no bug in
the code and no broken rule.

The suite that drives the real app then found one more thing, and it is a consequence of this plan that you may notice.
One step opens a session of a stand-in agent whose screen Farhelm doesn't recognize, types one line, and expects the
session to move up the list. It didn't move. Opening a session can resize its terminal, and since this plan the first
few seconds after a resize don't count as work. The report names this limit ("Work right after a resize can show late or
not at all"), but not that merely opening a session can be enough. So **a short command or prompt typed right after you
open a session may no longer move it up the list.** This is about shells and agents whose screens Farhelm doesn't
recognize, such as Grok, Pi, Goose and Cursor. That follows from the wording you approved, that a redraw after a resize
isn't work (R-H041Z, R-T1YQK), so I changed the test and not the app: it now types lines until the list moves (#6374).
That this is the reason is my conclusion from the code and the rule. One more reviewer checked it in the code and found
no other cause.

No words on screen changed at landing, so the wording review was not repeated.

#### What changed in the report

- "All eleven are fixed, with the limits below" leaves one limit out: **restarting an Antigravity (Farhelm) session that
  has ended still makes it look active just now, and unread.** The agent's startup messages count as activity. That part
  was added to one of the eleven findings after this plan was made. It stays open in the review queue
  (`restart-startup-marks-session-unread.md`), which describes the same effect for agents in a terminal. I left it there
  because a fix changes the rule about what counts as activity (R-R1Z4Y), and the two cases should be decided together.
- The PRs are no longer drafts, and the test results in the report are from before the rebase onto a newer main. The
  results below are from after it.

#### Leftovers

The executor's two follow-ups still stand, with the reasons given in the report.

From the landing's reviewers. I left all of these alone:

- **An agent that died long ago can show "just now".** If an Antigravity (Farhelm) agent ended in the middle of its work
  while the supervisor was away, its age counts from when Farhelm read that. The time of its last work would be more
  useful. The report's "or for good if it ends first" is about an agent that ends after the supervisor is back, and
  there the older time stays. I left it because you decided the same for work that finished while the supervisor was
  away: it counts from when Farhelm read it.
- **An agent that thinks for a long time without writing shows as running with an old age.** This is about Antigravity
  (Farhelm) sessions too. It was so before.
- **The docs page about managing hosts is now incomplete.** It says that Uninstall refuses while sessions run or tabs
  are open. Uninstall now also refuses over an Antigravity (Farhelm) session that shows as exited but whose process
  Farhelm hasn't checked yet. Regular PRs don't edit docs pages, so I left it for the next docs refresh. No note for
  that refresh exists yet.

#### Checks

Checks run now, on the seven plans of this round together. What lands is the content of commit 1959c969. Merging gives
the commits new ids. "The fixes" below are the landing's own, which the notes of these plans describe. The lints and
unit tests ran with all of them, on commit b0ec903a. After that only these changed: the index of the review findings,
two of the findings, two changelog entries, a comment, and one test of the real app. So those results still count.

On the test worker (Linux on arm64):

- On b0ec903a: `cargo clippy --locked --workspace --all-targets -- -D warnings` and
  `cargo clippy --locked -p farhelm --bins -- -D warnings` passed.
- On b0ec903a: the desktop app's unit tests, `cargo nextest run --locked -p farhelm-gui --lib`; 5744 passed, and the 19
  others are ignored by design (run f2445cf4-c4ba-42f2-b0cd-85e412b41bf2).
- On b0ec903a: the unit tests of the helm, the supervisor (the part of Farhelm on each host), the `farhelm` command and
  the code they share,
  `cargo nextest run --locked -p farhelm-proto -p farhelm-common -p farhelm-helm -p farhelm-supervisor -p farhelm -p farhelm-helm-client -p farhelm-desktop --lib --bins`;
  5925 passed, and the 15 others are ignored by design (run 30e51b9f-54b9-4581-81b9-0e629397392f).
- The first try of these, with the fixes still in progress, failed in the first lint because of two unused imports,
  which I removed. The unit tests passed in that try too: 5740 of the app (run ebef9e19-128a-400e-a8e6-d7cf59783ef6) and
  5924 others (run 95cb2898-04f1-4b5f-98c2-20f4a81383b7).
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`, on commit c2b9d779,
  which has the app's final code. The second, which starts, updates and ends the app, passed (run
  b74d5649-a020-4dfe-ae7a-5cbf6f349bb6). Of the first, 47 of 49 steps passed, the step that pastes is always skipped on
  Linux, and one failed (run d3d8df34-c9ff-407c-8378-7d40079af935). That is the step about the list's order, which the
  notes of `status-follows-the-agent` explain. With the step corrected, on 1959c969, 48 of 49 steps passed, all but the
  one that pastes (run 99f6d508-4cf5-4531-b14d-12db22cd01e2).

On a rented cloud machine (Linux on x86_64):

- On commit 699923bd, before the fixes: all end-to-end tests except the one that builds a real container image,
  `cargo nextest run --locked -p farhelm --test e2e -E 'not test(/^podman_environments::/)'`; 660 passed, and the 114
  others are ignored by design or left out by that selection (run 931ae0c7-e110-44a6-a485-f9a6312eafea). One of the 660
  checked nothing, because it needs zsh and the machine had none. I didn't repeat them after the fixes, which change the
  desktop app and how one kind of session dates its activity. The unit tests above cover both.
- On b0ec903a: the test that builds a real container image and runs containers with a real Podman,
  `cargo nextest run --locked -p farhelm --test e2e -E 'test(/^podman_environments::/)'`; it passed (run
  679a3969-bbd0-4ef7-a6ae-66cbdd8386dc). So did the helm's 12 tests about forgetting a host (run
  759aa804-9393-40ac-8a25-c87a7f2858f1).
- With all the fixes: the five new tests of the landing and one older test beside them passed (run
  f1437e70-4d77-44aa-91c9-adab8b3c8f0b). Then I took out each fix by itself, and the test for it failed as it should:
  the age after lost output (run 35b55256-b2f5-4577-a2ed-49bd48e5570d), the banner about permissions (run
  274dff36-1604-46a1-99ce-bf43def3feae), the reason in a kept recording's notice (run
  ae5f1e99-b7d1-427b-b7c4-2f3e96b7ff98), and Send beside the recovery card (run 99b8a31e-6a75-4bd9-9b72-7f695bf85f4f).
  The fifth new test covers a case that already worked.
- While I fitted the plans to main, a compile check failed on a test that used a state main had dropped. I fixed the
  test.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on c2b9d779; nothing differs from the plans' own
  new pictures (run 41cfb169-3129-4adc-8970-adfce33f5440).
- These passed on 1959c969: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter.
- `dprint check` (Markdown formatting) names only `TRIAGE_OUTCOMES_ARCHIVE.md` among the changed files, which fails on
  main too.

Skipped:

- Anything on a Mac, because none was available.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- A real `sudo`, a real memory shortage and a real sleeping computer, for the plans about them. Tests imitate these.
- Trying the changes by hand in the running app. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- On-demand CI. Landing does not require it.
