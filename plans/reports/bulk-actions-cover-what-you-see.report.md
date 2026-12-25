## What this was about

Twelve findings from code reviews, about marking several sessions and acting on them, and about confirming an action on
one session. In about half of them, something you had asked for or confirmed was dropped or only partly done, and
nothing said so. As far as is known, nobody has run into any of them.

You settled them on 2026-12-24 with general answers: an action that is dropped or refused always says so, a question
always shows everything you agree to, everything works from the keyboard, and stray input is ignored everywhere.

What could go wrong, and what happens now:

- **A marked Suspend could vanish.** Before it suspends marked sandboxes or containers, Farhelm checks what is running
  in them. If you opened Hosts during that check, or the session list couldn't be read, nothing was suspended and
  nothing said so. A sandbox you pay for kept running. Now the marked sessions say that it was not started, in both
  cases.
- **The same check took the keyboard focus away** from the button in the bar for marked sessions, normally to the open
  session's terminal. What you typed next could reach its agent. Now the focus stays on the button.
- **The question that follows named your own machine by its host name** in the rows for sessions it won't suspend. Now
  it says "Local (this machine)", as the other rows do.
- **A refused Delete showed on only one session.** Marked sessions that share a sandbox or container Farhelm can't reach
  are deleted together, with the whole sandbox or container. If that was refused, only the first session said so. Now
  each of them does.
- **The question for that Delete listed only the first of those sessions.** Now it lists all of them.
- **Confirming could cover fewer sessions than the question named.** A session that a filter hid while the question was
  open was left out silently. Now a notice says how many sessions were skipped, and why. The same notice appears when
  the session list can't be loaded by the time you confirm.
- **Moving marked sessions to a group left hidden ones behind,** when a filter hid them before their turn. Now they are
  moved too, since the move had already started for all of them.
- **A confirmed action could do nothing** when something else had started on that session meanwhile. The question closed
  as if it had worked. Now the session says that the action was not started. The dialogs for renaming a session and for
  naming a group, a new one included, say it in the dialog.
- **A Suspend of one session could vanish** if you turned to something else in the app while Farhelm checked what was
  running. Now the session says that the check has finished and that you need to choose Suspend again.
- **Delete could end a working agent on one click, with nothing on screen to warn you.** With **Skip session
  confirmations** on, that happened for a session whose status Farhelm has permanently lost. Such a session shows no
  status in the list. Now Delete always asks first for such a session, and the help of that setting says so. A session
  that only waits for its first status, after an update for example, is still deleted on the click. The plan you
  approved says so: that status arrives by itself, and a question there would come and go after every update.
- **Letting go of Shift, Cmd or Ctrl a moment before the mouse button cleared all your marks** and opened the session.
  Now the key counts if it was down when you pressed the button.
- **A range you drag could change when you let go,** because the bar above the list grew and moved the sessions under
  the pointer. Now the marks follow while you drag.

## Things you should know

- **"Status permanently lost" covers two cases, not the one the plan named.** The plan knew of an Antigravity (Farhelm)
  session when Farhelm has lost contact with its agent for good. After it was planned, a second case reached main. It
  needs a machine whose Farhelm data was restored from a backup. If a session's agent was restarted after that backup
  was made, and Farhelm can't read the newer agent, it can't say whether that agent still works. Delete now asks for
  both. That adds half a sentence to the rule you approved. I took your decision as covering it, since in both cases an
  agent may be running and the list shows nothing.
- **A range you drag can be one session off while the pointer rests.** On the edge between two sessions, marking one
  makes the bar taller, which moves the list, which unmarks it, and so on. The marks would have flickered between the
  two. So they never return to a range they already had until you move the pointer, scroll, or the list itself changes.
  If you let go while they are one off, you get what you see on screen. The plan wanted a last correction at that
  moment. I left it out, because marks that change as you let go are what the finding was about.
- **A hidden session can be suspended without being mentioned, and the plan accepts that.** Suspending a sandbox always
  affects every session in it. If a filter hides a marked session while Farhelm checks its sandbox, and another marked
  session of that sandbox is still shown, the sandbox is suspended as before. The notice counts only skipped sessions,
  so not this one. If a question opens, it lists the hidden session with the others that are suspended along with the
  sandbox. If nothing in the sandbox is working, it can happen that no question opens, and then nothing mentions it.
- **Acting on marked sessions while an earlier check still runs now gives a message.** If you act on marked sessions
  while an earlier check of the same sandbox or container is still running, those sessions say so and ask you to try
  again. The plan didn't ask for this. A review found that such a session could end up with no message at all.
- **A hidden session can still be deleted with its sandbox.** If the question covered several sessions of a sandbox
  Farhelm can't reach, confirming deletes the whole sandbox, also when a filter has hidden one of those sessions by
  then. The question listed it, so it isn't counted as skipped. This is part of the rule wording you approved.
- **Skipped sessions stay marked,** so you can clear the filter and repeat the action.
- **None of this has been tried by hand in the app, and nothing ran on a Mac.** All the fixes have automated tests,
  except for one case named under Checks, but I could run them only on Linux. On a Mac, the marking and dragging fixes
  are the ones worth trying by hand.

### Rules that changed

The first two have the meaning you approved with the plan, except for the second kind of lost status above. The third is
not in the plan. The message about two checks at once needed no rule change.

- After you confirm an action on several marked sessions, one notice counts those that were skipped because the list no
  longer showed them or couldn't be loaded. If a marked Suspend is dropped during its check, because Hosts was open or
  the list couldn't be loaded, the sessions say so themselves (R-G7ACS, R-KS7NC, R-BTHWQ).
- Delete asks when the status is permanently lost, whatever the setting (R-CR7XB, R-0CP42, R-BTHWQ, R-A2A3P, R-4MQ7F,
  R-PAD9D, R-3VXG8).
- A dragged range can stay one session off a resting pointer, as described above (R-AE8SZ). The rule promised a range
  that always matches the pointer, which can't be kept without flicker. I took this as a detail of the fix you asked
  for. The marks you see are still the marks you get.

## Open questions and possible follow-ups

Nothing here blocks your approval. Four leftovers:

- **Replace still ends the agent of a session with a lost status on one click,** when confirmations are skipped. The
  list shows no status there either. The plan deliberately changed only Delete, so I left it. Asking there too costs one
  more question in a rare case. Leaving it means that Replace can still end a working agent without a warning. I
  recommend asking, in a small change of its own.
- **The docs don't mention the new question.** The pages about Settings and about stopping and restarting list what
  still asks with confirmations skipped, and a session with a lost status isn't in those lists. Code PRs may not edit
  these pages. I recommend adding it in the next docs refresh, which reads the release notes and will find it there.
- **The title of one Delete question still says "environments".** It reads "Delete marked sessions and whole
  environments?", while Farhelm otherwise says sandbox or container. The wording review found it. It is older than this
  work, and changing it means new titles and buttons for sandboxes, containers and both, so I left it. Until then one
  title uses a word that the rest of the app avoids. I recommend changing it together with the Replace question above.
- **The queued plan `keep-dictated-speech` cites a rule that doesn't exist,** so the rules check reports an error on
  main. It has nothing to do with this work, and code PRs may not edit plans, so I left it. I recommend correcting the
  citation in the next planning PR.

## The PRs

Each builds on the one before.

1. [#6308](https://github.com/scode/farhelm/pull/6308/changes): marked Suspend says when it was dropped, keeps the
   focus, and names the local host.
2. [#6309](https://github.com/scode/farhelm/pull/6309/changes): a refused shared Delete shows on every session it
   covered.
3. [#6310](https://github.com/scode/farhelm/pull/6310/changes): a notice counts the sessions a confirmed action skipped.
4. [#6311](https://github.com/scode/farhelm/pull/6311/changes): the Delete question lists every session that goes with a
   shared sandbox or container.
5. [#6312](https://github.com/scode/farhelm/pull/6312/changes): a move to a group also moves sessions that a filter
   hides.
6. [#6313](https://github.com/scode/farhelm/pull/6313/changes): a confirmed action that finds its session busy says so.
7. [#6314](https://github.com/scode/farhelm/pull/6314/changes): a single Suspend says when its question could not open.
8. [#6315](https://github.com/scode/farhelm/pull/6315/changes): a click counts the keys that were down at the press.
9. [#6317](https://github.com/scode/farhelm/pull/6317/changes): a dragged range follows when the list moves under the
   pointer.
10. [#6318](https://github.com/scode/farhelm/pull/6318/changes): Delete asks when a session's status is permanently
    lost.

## Checks

The tests and the linter ran on a rented Linux machine, the tests through the repository's recorder.

- **All ten PRs, every test of the app that needs no special setup:** 5497 of 5497 passed, and the linter was clean
  (`143fcdd2-15f1-45d4-9d87-9d54fdb5e3e2`; `cargo nextest run -p farhelm-gui`,
  `cargo clippy -p farhelm-gui --all-targets -- -D warnings`). This was before four texts were reworded. 19 more are
  always left out of such a run: the reference screenshots below, benchmarks, and tools that are run by hand.
- **The final code, only the parts that the reworded texts touch:** 2022 of 2022 tests passed, with the same test
  command narrowed by a filter to those parts, and the linter was clean for the whole app
  (`d870b5ca-417c-483e-bed7-960e4242d90f`). They cover the session list, the session view, notices, the main view, Hosts
  and Settings. One new test for the reworded New group dialog is among them. After that run, only the list of reference
  screenshots changed.
- **The app's reference screenshots:** rendered on the development machine (`f7a01880-6b4e-401d-a5ec-0f8167edbfdc`),
  since they need access to a private repository. One of them changed, the Sessions page of Settings with the new help
  text, in light and dark. I looked at both and replaced them. No screenshot shows the other changes.
- **The repository's own checks, locally:** instructions, fixed waits in tests, changelog fragments and formatting pass.
  The rules check (`scripts/spec-for check`) reports one error, which was on main before this work: the queued plan
  `keep-dictated-speech` cites a rule that doesn't exist. It is the last of the leftovers above.

Two earlier runs of the same parts as the final one, before the reviews were settled, also passed: 2020 tests
(`996639a5-c136-4609-94f1-b582d7f6bc4b`) and 2021 tests (`6356c202-73ba-4179-ba15-85d1cd84a26b`).

Three runs failed on the way, all because of mistakes in the new tests, which are fixed:

- `0f919dbf-b743-4dc4-a1d2-f3d44fc0bc2f`: 1 of 376. A test gave the local host a name that Farhelm never sends.
- `1c682497-9f37-49da-a956-a25cab01e705`: 1 of 520. A test expected the session list to disappear when it couldn't be
  loaded, but it stays on screen.
- `c3f1c2d0-0469-41e8-bbee-5d0894884a35`: 2 of 1615. One test clicked a menu item by a wrong name. The other pressed an
  answer that isn't available at that moment.

One more run didn't compile, because two imports were missing.

Skipped:

- **Tests on a Mac:** I had only Linux machines.
- **The tests of the helm, the supervisor and end to end:** nothing they cover changed. The app sends the same requests
  as before.
- **One case has no test:** the check before a Suspend can end in the instant between the session list coming back and
  being drawn. The code handles it, but the app's tests draw at once, so they can't produce that instant. If it went
  wrong, a dropped Suspend would again say nothing.

## Reviews

- **Code review:** one fresh reviewer per PR, 33 findings in all, most of them small, all fixed. The most important one
  led to the range settling instead of flickering, as described above. One more reviewer then read all the fixes
  together and had eight remarks, all fixed too. Three mattered: two on the dragged range and one on two checks running
  at once. Before I fixed the dragged range again, a fresh reviewer checked its design, as the plan asks.
- **Rules review of PRs 1, 3, 4 and 10,** the ones that edited a rule file at that point: PRs 3 and 4 were clean. PR 4
  changed no rule, only the list of tests behind one. In PR 1, my first fix for two checks at once still left some
  sessions without a message. That is fixed, and a second review of the change was clean. PR 10 needed four corrections
  to texts about its rules, and the review of the whole stack covered them.
- **Rules review of the whole stack:** apart from the differences under "Things you should know", what the plan promised
  and what was built agree. It asked for one thing: the rule about dragging a range had to state that the range can stay
  one session off (R-AE8SZ). I added that, and a review of that edit, together with all of PR 9, was clean. The other
  five PRs edit no rule file and were reviewed only as part of the stack.
- **Review of the wording users see:** six suggestions, four taken. The notice now says "because Farhelm couldn't load
  the session list". A Suspend that was dropped while Hosts was open says "not started. Try again.". The New group
  dialog says "Not created" instead of "Not saved". The rows of a shared Delete say that the session is "permanently
  deleted along with the entire sandbox". I left two. One is the title named under the leftovers. For the other, the
  Settings help says "a session whose status Farhelm has permanently lost", as the plan asks. The suggested "can no
  longer check" would also fit a host that is only disconnected. The rules review was not repeated for these texts,
  since no rule's meaning changed.

### Landing

#### What else landed

Seven plans landed together in this round. `approval-cards-tell-everything` (#6280, #6291, #6300, #6306, #6319 and
#6321) came before this one. `tab-closes-ask-and-report` (#6337 to #6344), `templates-apply-what-they-show` (#6292 to
#6299), `agents-start-behind-wrappers` (#6358 to #6367), `status-follows-the-agent` (#6372 to #6375 and #6377 to #6383)
and `checkout-spares-never-block` (#6326 to #6332) come after it.

`tab-closes-ask-and-report` meets this plan. It also makes a confirmed Replace say so when the session is busy. I kept
this plan's version, which covers every action, and the tests of both. You see one line, not two.

Main had also gained work since this plan was built, and I read it against this plan. These parts met it:

- **Suspended containers** (#6239). A stopped container can now always be started, so main dropped the state "waiting
  for its host". One of this plan's tests used that state. I fitted the test and two comments to main (#6314).
- **Notices at the top of the window** (files sent, downloaded and dropped (#6281 to #6290), export and import of
  settings (#6260 to #6267) and dictation (#6180, #6187, #6217 and #6244)). Main and this plan each added notices to the
  same list. All of them are there (#6310).
- **Files sent to an agent** (#6283). Main and this plan both extended the rule about what a session's status affects
  (R-4MQ7F). Main added whether the path of an uploaded file is typed for the agent, and this plan added whether Delete
  asks. Both additions are in it (#6318).

The rest doesn't conflict with this plan: the chat view and its messages (#6246, #6248, #6252, #6269, #6271, #6275,
#6278 and #6279), permission requests of Antigravity (Farhelm) sessions (#6247, #6249 to #6251, #6270, #6272 and #6276),
the template editor (#6302 to #6305), conversation history (#6258, #6259, #6268, #6273, #6274 and #6277), sandbox setup
(#6190, #6194, #6207, #6218, #6233 and #6245), Restart (#6231) and a record of a flaky test (#6385). The other container
changes don't either. All else was bookkeeping of plans.

#### The landing's review

Three reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found no broken rule, no bug in the code, and nothing that needs a decision from you.
On their advice I made these corrections:

- The changelog entry about a Suspend that you moved on from said that its session always asks you to choose Suspend
  again. That happens only when the check found something to ask you about. Otherwise the Suspend goes ahead (#6314).
- Three open review findings described what this plan has fixed as still open or planned. I corrected them (#6318). They
  stay open.

Four more reviewers then read the fixes of the whole round. They found one more sentence in one of those findings that
was no longer true, and I corrected it (#6318).

The first three also confirmed that your decision covers the second kind of lost status, which the executor added to the
rule about Delete.

No words on screen changed at landing, so the wording review was not repeated.

#### What changed in the report

- "Four leftovers": there are three. The last one, about the queued plan `keep-dictated-speech`, is settled. That plan
  has landed, and the rules check reports no errors.
- "A Suspend of one session could vanish ... Now the session says that the check has finished and that you need to
  choose Suspend again": as above, that is so only when the check found something to ask you about.
- "Now Delete always asks first for such a session": there is a short exception. After Farhelm's background service on
  that host restarts, for an update for example, a session whose agent it had refused for good counts as only waiting
  for its status until the service refuses that agent again. Until then, with confirmations skipped, Delete doesn't ask.
  The rule says so (R-A2A3P).
- The PRs are no longer drafts, and the test results in the report are from before the rebase onto a newer main. The
  results below are from after it.

#### Leftovers

The executor's other three follow-ups still stand, with the reasons given in the report. So does its warning that
nothing was tried by hand or on a Mac.

From the landing's reviewers. I left both alone:

- **"Try again" can stay on a session that is already suspended.** Say you suspend marked sessions, and during the check
  you mark another session of the same sandbox and suspend again. The second one says that an earlier check was still
  running and asks you to try again. If the first Suspend then goes through, that line stays until your next action on
  the session. It is new with this plan. I left it because it takes two overlapping presses and does no harm.
- **A confirmed Stop can still do nothing without a word** if the session leaves the filtered list while the question is
  open. It was so before, and it is in the review queue (`stop-confirm-silent-when-filter-hides-row.md`). I left it
  because it is a separate finding that you haven't triaged.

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
