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

### Landing

#### What else landed

This plan landed first in its round. After it came `trust-stays-with-its-machine` (#6147, #6156, #6157 and #6160), which
keeps saved trust and settings with the machine they were given to, and `restored-backup-keeps-newer-work` (#6181 to
#6183), about putting back an older database backup. They touch this plan in two small places, neither a problem. A
"Replace with…" form that waited for you still saves its settings as your last choice when you launch it, because you
reviewed them there; only Replace as guarded instead, which opens no form, saves nothing. And after a restored backup a
session's status can turn to unknown, which changes its menu's choices, so an open menu closes.

Main had gained more since this plan was built. One change met this plan in the text: `direct-agent-viewport-rendering`
(#6118, #6119, #6130 and #6134), which draws only the part of a long chat that is near the view, had reworded the
written rule about presses in a chat transcript, and this plan changes the same rule. I put the two versions together by
hand, and a reviewer checked the result against the finished code. Of the rest, one group helps this plan: a held key no
longer goes on in whatever gets the keyboard next (#6126 to #6129), so a key you are holding when a menu closes by
itself does nothing behind it. The others don't affect it: questions that a double-click no longer answers (#6120 to
#6125), pasted text, a refused settings flag and hidden proxy passwords (#6141 to #6143), clearer warnings before a
delete, an import or an uninstall (#6144 to #6146 and #6148), approvals that show hidden text (#6150 to #6153), the
logout warning (#6138 and #6155), removed credentials (#6136, #6137, #6149, #6158 and #6159), chat answers and `/clear`
(#6168 to #6173), failed restarts (#6140, #6154 and #6163), and deletes that spare what you use (#6164 to #6166). What
remains were records of decisions, plans and review findings, and a smaller test build (#6131 to #6133, #6135, #6161,
#6162, #6167, #6174, #6186 and #6189).

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. They worked by reading. They found no bug in the app and nothing that needs a decision from you.

One of them found that three new tests of the session menu broke a rule about tests: they depend on where text wraps,
but ran with a simplified stand-in for the fonts. I moved them to the real fonts, and they still pass (#6175). Only
these tests changed. A new reviewer read that change and agreed.

#### What changed in the report

- The report says that the PRs were not moved onto a newer main. They now are.
- The report's test results, and its comparison of the reference pictures, are from before the rebase. The results below
  are from after it.
- The report's third follow-up, quick launches that do nothing after you dismissed the notice of a failed New launch, is
  now also part of a queued plan, `launch-answers-tell-the-truth`.

#### Leftovers

The executor's four follow-ups still stand, with the reasons given in the report: the open session's menu that closes on
that session's own output, the shifting list under "Move to group", the dismissed notice, and the key shown beside
"Rename". Both reviewers also came across the first one. One of them agreed with the executor's recommendation to make
an exception for it.

From the landing's reviewers. I left all four alone:

- **On a Mac, an Escape or Enter meant for a menu can reach the agent instead.** You open the menu of the session you
  are looking at, its agent writes something, and the menu closes by itself. If you press Escape in that same instant,
  the agent gets it, and that can interrupt its turn. An Enter goes to the agent too, and can send what you had typed
  there. This is new with this plan: before, the menu stayed open and took the key. A reviewer found it by reading, and
  nobody reproduced it. I left it because it needs a key press within your reaction time, the product rules accept gaps
  this short, and the exception that the executor recommends would remove its most common cause. For Escape, another way
  to close it would be to ignore that key for half a second after a menu closes by itself, as Farhelm already does after
  an Escape that closed one.
- **If you answer the question about launching without permission checks or without a sandbox while another launch is
  still starting, you have to answer it again.** Nothing is sent, Farhelm says "Wait for the pending launch to finish",
  and the next press asks once more. This is new, because until now no form could be open at that moment. I left it
  because it does no harm.
- **An unfinished form whose session you deleted, and whose notice you dismissed, stays in memory until the app next
  loses its connection to the helm.** You can't get back to it, and it does nothing. This is new too: before, at most
  one form was kept. I left it because each one takes a failed launch first, and forms are small.
- **The "Start a session" page of the docs is now partly wrong.** It says that `Cmd+N` or **+** brings back a draft that
  is waiting after a failed launch. That is now true only of a New form; the others come back through their notice or
  the same action on the same session. I left it because code changes don't edit docs pages. The next docs refresh has
  to correct it.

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
