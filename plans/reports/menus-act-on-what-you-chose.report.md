## What this was about

Five ways in which the desktop app could act on something other than what you picked. All came from code reviews, none
from a user, and you settled them together on 2026-12-24 with "Ignore stray input everywhere". All five are fixed:

- **A session's menu in the sidebar.** You open it to press Stop. The agent finishes by itself, "Mark unread" goes, and
  Delete moves up over the lower half of where Stop was. An ended session with no other terminals is deleted without a
  question. If Farhelm made its checkout and no other session uses it, the checkout goes to the trash. The menu now
  closes when its choices change.
- **A group's menu.** The group below disappears, and Ungroup takes the place of Move down. Your click dissolves the
  group without asking. This menu now closes too.
- **Actions on marked sessions.** The window is stuck, you unmark a session and press Delete, and when the app catches
  up the session you took out is deleted as well. Stop, Delete and Restart/Replace now look again at what is marked and
  shown when they handle the press. Stop and Delete look once more when you press Confirm in their question.
- **"Replace with…".** It fails for session A after you have moved on. Later you choose it on session B, and A's
  unfinished form opens without naming A. Launching it deleted A and left B. Each session now gets its own form, and as
  you decided in planning, A's unfinished form is kept.
- **A press held while switching sessions.** You hold the mouse on a link in a terminal tab, switch sessions with the
  keyboard, come back and let go, and the link opened. An unfinished text selection could also overwrite your clipboard.
  Leaving a session now drops the press, as switching tabs already did. This only happened in a session of an agent that
  uses Farhelm's own interface, while something you had sent was still on its way or a note still named a prompt that
  was not sent.

## Things you should know

- **The menu of the session you are looking at can close by itself while its agent works.** New output makes the session
  unread for a moment, until Farhelm marks it read, and "Mark unread" turns into "Mark read" and back. If the window
  draws in between, the menu closes. Working sessions report new output about once a minute and at every start or end of
  a turn, so that is about how often it can happen. I didn't measure how often it does. The plan says that this change
  of name closes the menu, so I left it. The first follow-up below is about it.
- **A session's menu also closes when the text above its choices takes more or fewer lines,** for example when another
  client gives the session a much longer title. The plan only named changes of the choices themselves. I added this
  because the choices move just the same, and Delete could still have come under a click meant for Stop. A group's menu
  does the same for its name. One narrow gap is left here: a change in the height of that text is only known once the
  window has drawn it, so a click that arrives before the next one, normally a small fraction of a second, can still
  reach a choice that has moved. Stop and Delete refuse such a click if the session's title or status caused it, but not
  if somebody renamed its custom agent or container host in that moment. Ungroup, Rename, Pin, Move, Mute and Mark read
  or unread never refuse it. The product rules already accept gaps this short.
- **It also closes when a launch that was starting ends,** if you opened it meanwhile: Clone and Replace with… then lose
  the line that says they wait for that launch. The plan asked for this behavior but not for the rule edit it needs: the
  product rules said that a launch in the background leaves menus alone, and now they name this exception.
- **Two more product rules, which you confirmed on 2026-11-10, now have an exception for these menus:** that focus never
  leaves an open menu, and that a late result never moves focus once you have moved on. When one of these menus closes
  by itself, focus goes back to where it was before the menu opened. The plan didn't list these edits or the one above.
  The spec reviewers found that all three follow from your decision, but you haven't confirmed them.
- **A click that comes just after a menu closed goes to what is behind it.** It can select another session in the
  sidebar, for example. Apart from the gap above, it can't reach anything in the menu.
- **Several unfinished forms can now wait at once,** at most one for each action on a session. They come back through
  the same action on the same session, or through "Open launcher" in the notice, newest first. As before, they are only
  in memory and are lost when the app loses its connection to the helm. A form whose session is gone comes back only
  through its notice.
- **New and Clone no longer bring back whatever form was waiting,** as had been decided on 2026-12-08. New now brings
  back only an unfinished New form, and Clone only one for the same session. The plan listed this change.
- **Pin, Mute, Mark read and Move to group for marked sessions keep the weaker check they had.** They leave out a
  session you unmarked, but not one that the list lost in the instant before the click. I left that because what they do
  is easily undone.
- **You can now have a form open while another launch is still starting.** That takes an unfinished form and its notice.
  You can edit it, but Launch says "Wait for the pending launch to finish" until the other one ends. The template
  shortcuts change such a form as they do any open launcher. I reworded the product and design rules that assumed no
  form could be open then. The plan listed only some of them. None of the rewording changes what you had decided.
- **Only an unfinished New form still holds back quick launches and the Cmd+J list.** An unfinished Clone, Replace with
  or Restart with used to do that too, without saying so once you had dismissed the notice.
- **I didn't try the five cases in the running app.** What is said here about them comes from unit tests and from
  reading the code. An end-to-end test of the real app did use the session menu, without anything changing under it.
  That Delete lands on Stop's place is shown by a test that lays out the real menu, in a window high enough for the menu
  to stand below its button. In a lower window the menu is moved up to fit, and Stop and Delete stay in place when a
  choice above them goes. So the original problem needed room below the button. That two clicks on marked sessions can
  both arrive before the window redraws was read in the code for Linux under X11 only. The stuck window and the held
  mouse button are simulated in tests.

## Open questions and possible follow-ups

Nothing here blocks approval.

- **Should the menu of the open session stay open when only its own new output flips "Mark unread"?** I recommend yes:
  you are looking at that session, so its output is read at once, and nothing you chose has changed. It is a small
  change, because Farhelm can tell this case from a session you marked unread yourself. I left it because the plan says
  that the change of name closes the menu, and an exception is yours to decide. If you want it, it needs a TODO entry;
  nothing else carries it.
- **The groups listed under "Move to group" can still shift while that list is open,** so a click can put the session in
  the wrong group. The plan said to report this and not to fix it. It loses nothing, and you can move the session back.
  The product rules now name it as a known gap. No finding or TODO entry covers it.
- **After you dismiss the notice of a failed New launch, quick launches still do nothing and don't say why** until you
  open New. That is older than this work, and it stays in the review queue. I narrowed that finding to what is left of
  it (`dismissed-launch-notice-blocks-quick-launch.md`).
- **"Rename" shows its key only in the menu of the open session.** If the session becomes the open one while its menu is
  up, that line can get about 6 px taller (calculated, not measured). That moves the choices below it down, and the menu
  stays open. I left it, because 6 px is a small part of a choice's height.

## The PRs

- [#6175](https://github.com/scode/farhelm/pull/6175/changes): a session's menu closes when its choices change.
- [#6176](https://github.com/scode/farhelm/pull/6176/changes): the same for a group's menu.
- [#6177](https://github.com/scode/farhelm/pull/6177/changes): Stop, Delete and Restart/Replace leave out sessions that
  were unmarked.
- [#6178](https://github.com/scode/farhelm/pull/6178/changes): each session keeps its own unfinished form.
- [#6179](https://github.com/scode/farhelm/pull/6179/changes): leaving a session drops a press held in a terminal tab.

Each removes its finding from the review queue and has a changelog entry. The first two entries may read better as one,
and the second one says so to the release agent. The PRs were not moved onto a newer main during the work.

## Checks

Run now, on a rented Linux machine, through the test recorder, on the final version:

- All unit tests of the desktop app's interface: 5281 tests, all passed (run `4e54cf1f-3079-4f5c-a381-b520f1432e42`).
  Four helper tests that only run on request were skipped.
- The real app end to end, `python3 -B scripts/gui-e2e-smoke.py`: 48 of its 49 steps passed (run
  `b909d257-b56b-461b-968a-6161ea866377`). The other, a large paste, never runs on Linux.
- `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`, outside the recorder, on the whole stack and on
  #6178's own code: no errors.

Also through the recorder: fourteen deliberate faults put into the new code, a few at a time, to see that the tests
notice.

- On a slightly earlier version, over the 2013 tests of the session list, the launcher, the terminals and the templates.
  Unbroken, all pass (run `16269219-f8cc-46cd-9d80-e93c15e3bfad`). The menu staying open, marked sessions not looked at
  again (one fault for Restart/Replace, one for Stop and Delete), another session's form coming back and the press
  surviving a switch: all five caught (run `9af83554-963a-4a73-945d-4c5ada3f00d2`). The taller text above the choices,
  the list's newest state, two launches at once and quick launches being blocked: all four caught (run
  `bbf5c6e7-cbba-4d13-95d0-3f6bd1f3e499`). The changed menu still being drawn once and "Restart with…" opening another
  action's form: both caught (run `b670d90d-c16e-49c0-8cb3-7fa7b6778fdf`).
- One was not noticed in that last run: a notice opening the newest form of any kind instead of its own. I made that
  test stricter and tried it again below.
- On a later version, over the 887 tests of the launcher and the marked sessions: Confirm not looking at the list's
  newest state, Restart/Replace not looking at it, and that notice again. All three caught (run
  `4afba2f9-6f9c-4fa4-8cfd-12ce2fba5efc`). The test that failed twice, last in the next list, failed in it too.

Earlier runs that failed, all during this work. One failure was a fault in the app's new code: an error that stopped it
from compiling (run `1da5cdf8-bd2e-4b86-a73a-b77e6e62f831`). The others were in tests, all fixed:

- 3 of 5259 in the first version of #6175 alone (run `2de0f38b-0117-4779-bc07-18f22900108f`). Two were existing tests
  that expected an open menu to stay up while its choices changed. One of these showed me that a product rule promised
  it for launches, which led to the exception named above. I changed both tests. The third was a fault in a new test, as
  are all the failures below.
- 10 of 319 (run `74ae80f2-cf39-41cc-87e7-b287fbffc4a9`), and an import missing from a test (run
  `a2096c01-8913-495e-a36b-39185238ce11`).
- 4 of 5278 (run `a672f6d8-b3f9-4bc4-90f3-95eb984561ca`), looked into with extra output in two more runs
  (`d5a66270-1380-4a5e-b145-ae7b0a0fd719`, which did not compile, and `c4d44367-f8ba-4078-bb01-506049ab97ab`).
- One test, twice, in the two full runs before the last (5278 of 5279, and 5280 of 5281 in run
  `de19b74f-e5ed-4eb2-b815-ac4dfc2d9d29`). Its made-up session was set up wrongly in two ways, and the first fix removed
  only one of them. The recorder's id of the first of these runs was not kept; the test runner's own id for it is
  `0095c39b-dcd4-40a3-b1b9-cae596643780`.

Run now, outside the recorder, so without run ids: `cargo fmt --all --check`, the test sleep check, the changelog format
check and `python3 -B scripts/spec-for check`. No errors.

Reused: the comparison of all the app's reference pictures, `python3 scripts/check-gui-goldens.py`, on this machine:
nothing looks different (run `df7bf3d6-f48e-4b15-aed9-d2293bfcea73`). It ran on a slightly earlier version. Since then
the app's own code has changed only in what Confirm checks for marked sessions, in how the code picks one error text,
and in comments. None of these changes what a picture shows. Also reused: the same `cargo clippy` command on the code of
#6175, #6176 and #6177 alone, without an error. Only comments have changed in them since.

Not covered: nothing was tried on a Mac or with a real agent, and nobody looked at the running app. The end-to-end run
opens the session menu and uses it, but it does not make the menu change under the pointer, and it never opens a group's
menu or marks sessions. The unit tests do all three.

Skipped: the tests of the helm, the supervisor and the command line, because nothing in them changed.

## Review gate

- Code review (Opus at high effort, fresh context): three reviewers read the five PRs, one #6175, one #6178, and one
  #6176, #6177 and #6179, each PR on its own with its own findings. The plan asked for one reviewer per PR; I gave the
  three small ones to one. A fourth then read the fixes. The two most serious findings were in #6178. With two launch
  notices up, the second one's "Open launcher" did nothing, and an unfinished form could lose its error when another
  action was started on the same session. Both are fixed. So are the others: the taller text above a menu's choices,
  marked sessions that the list had just lost, a form's default folder, and weak spots in tests and comments. Four are
  left as they are and described above: the menu of the open session closing by itself, the narrow gap after the text
  above the choices changes height, the key shown beside "Rename", and the weaker check of Pin, Mute, Mark read and Move
  to group. The fourth reviewer found nothing serious and led to the check when you press Confirm. No code reviewer has
  read what came after: that check, a small rewrite of how a refused launch picks its error text, comments, and the last
  tests. A test covers the check.
- Spec-compliance review: reviewed, then verified by reviews of the later changes. #6175, #6176, #6178 and #6179 were
  each reviewed first. #6177 changes no rule. Then two new reviewers read the whole stack. Two more read the rule
  repairs that followed, and another two the check when you press Confirm. None found behavior that breaks a rule or
  anything that needs your decision. What they found was wording: rules that still said that open menus never close by
  themselves, or that any launch holds back the launcher where only one that the launcher sent does. All of it is fixed.
- User-facing text review: clean. Gemini 4 Neon had no findings. The app has no new words: a waiting form reuses the
  sentence "Wait for the pending launch to finish".
