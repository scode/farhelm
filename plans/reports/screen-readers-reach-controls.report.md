### What this was about

This plan settles nine findings from reviews about using the desktop app without a mouse or with a screen reader. Asked
whether everything should work with only the keyboard and be read out by a screen reader, you decided to fix six of
them. The other three were recorded without asking you, because existing rules already required the fix. What a user met
before:

- A long reason for a failed launch and the Open-Source Notices window could not be scrolled from the keyboard, and in a
  long list of notifications the entries without a link or button could not be reached. That text could only be read
  with a mouse.
- In a menu, nothing showed where the keyboard was when it stood on an unavailable command.
- A screen reader read a dimmed button, checkbox or menu command like any other, and pressing it did nothing. It never
  read a menu command's hover help. In a host's menu, that is the only place where Farhelm says why Suspend is
  unavailable, and that Adopt resets the host's permissions and clears its saved credentials and tunnels.
- The status shown while you launch templates by keyboard (the quick-launch pill) was empty for a screen reader.
- A screen reader could move the keyboard to something behind an open dialog. What you typed next, such as the rest of a
  password, then went to the terminal or button there.
- After a click on an empty part of a dialog, a help card called up by the keyboard stayed over the page.

### Things you should know

- **Nobody has tried this with a real screen reader.** What is told to screen readers follows the source code of the
  libraries that talk to them, and the tests check what Farhelm hands to those libraries.
- **Focus stays in an open dialog, menu or question, with one gap.** If a screen reader asks for something behind it,
  focus goes back to the control that had it, and a key pressed in between does nothing, unless a shortcut is being
  recorded or the key cancels a dictation. A question drawn inside the page or a form doesn't hold focus and never did.
  The gap: text entered with an input method, such as one for Chinese or Japanese, in that instant can still reach the
  control behind. The first open question is about it. Approval dialogs stay reachable over a dialog, and the page
  behind a dialog can still be read out.
- **"Unavailable" is part of the name in two cases.** On Linux, the library in use passes the state on for only some
  kinds of control. So buttons, ordinary menu commands, tabs and list entries say ", unavailable" in their names, as you
  decided. Two kinds of button already had the word in their name and would have said it twice, so their own names
  changed on both systems: an unavailable Restart is now named "Restart", and the sidebar's update buttons, while they
  wait for a launch, "Update all: wait for the pending launch to finish". Linux still adds ", unavailable" to both, and
  a Mac reports the state itself. What shows on screen didn't change, and Restart's hover help still says "Restart
  unavailable" and why. On a Mac, an option that is both selected and unavailable gets the word too, because it would
  otherwise no longer be reported as selected.
- **Launch reads as unavailable while something is missing,** and pressing it still says what is missing.
- **How a menu command is described.** For most commands the hover help says the visible line again, more fully. There a
  screen reader gets the help alone. Where the line has something of its own, such as the new ID that Adopt accepts, it
  gets the line and then the help. Farhelm can't work out which case applies, so whoever adds a command has to mark it;
  an unmarked command has both read, which is long but loses nothing. Two exceptions and one loss:
  - Two commands keep both texts although the review of the wording (see "Review outcome") listed them for the short
    form, both only on a sandbox or container. For Stop, only the visible line says that the sandbox or container keeps
    running. For Resume on a stopped one, the help alone ("Starting the sandbox. …") sounds as if that were already
    happening.
  - For four commands the help says a little less than the line, and a screen reader now gets only the help. Move to
    group loses "Keep related sessions together", a group's Move up and Move down lose "Place before the group above"
    and "Place after the group below", and Help's Welcome loses that it "shows the introduction and first steps". The
    review had listed these four for the short form. The answer given for you (also under "Review outcome") said to
    follow that list, but also to keep both texts where the line adds something. I judged these losses too small for an
    exception. If you want both texts read there too, it means taking a marker off each command.
- **The quick-launch pill is read in another order than it is drawn:** what you typed, then the names that match, then
  the keys to use. Read as drawn, the matches would come only after the same list of keys each time.
- **Tab stops at more places.** The launcher's messages, when they hold no button, both notification lists and the text
  of the Open-Source Notices window can now have focus, and then the arrow keys, Page Up, Page Down, Home and End scroll
  them. The notices window opens ready to scroll. Page Up, Page Down, Home and End also scroll the launcher's messages
  while a button in them has focus, such as an answer to the YOLO or hook setup question. A click on a launcher message
  that holds no button now puts focus on it; before, focus stayed where it was.
- **Where the work departs from the plan or adds to it:**
  - On Linux, pressing the button that an open menu or question belongs to also moved the keyboard to that button while
    the menu stayed open. The plan did not know this. Focus now goes back into the menu there too, and the rule about
    dialogs and focus says so (R-XBPQ5).
  - The help of a menu command often starts with the command's own name ("Rename: give this session a new title"). That
    start is now left out, which the plan did not ask for.
  - With no notifications, the sidebar's panel has no Tab stop for its empty list.
  - The test version of the interface toolkit now remembers what it last told a screen reader, so that a test can check
    the word "unavailable" gets there.
  - One written rule changed that the plan did not list (R-95RYK). It now says that a menu command's spoken description
    has the visible line and the help, or only the fuller one where both say the same. The agent that answered for you
    approved this; you have not seen it.
- **The three fixes with a size limit stay within about 100 lines, the limit triage set.** They are the help that stayed
  after a click, the Open-Source Notices window and the quick-launch pill. They add 70, 103 and 69 lines, tests and rule
  text included. Not counted are the changelog, the triage records and edits to the review queue. For the Open-Source
  Notices window those queue edits are another 18 lines, because its finding was shortened and not removed. I count 103
  as about 100 and did not stop for it.

### Open questions and possible follow-ups

- **Is it acceptable that text from an input method can still reach the control behind a dialog?** It takes a screen
  reader asking for something behind the dialog and, in the instant before focus is back, text entered with an input
  method. The plan accepts this for text that comes "without a key press", and the rule (R-XBPQ5) says the same. But an
  input method can also take a real key press before Farhelm sees it, on a Mac and on Linux, and then the same can
  happen. The rule therefore describes the gap too narrowly. I did not widen it, because accepting a wider gap is your
  decision. I recommend accepting it: the instant is as short, and it needs one changed sentence in the rule. Closing
  the gap would be a task of its own.
- **On a Mac, no key closes the Open-Source Notices window.** Escape and Cmd+W do nothing there, and Cmd+Q, the next key
  a person might try, quits all of Farhelm. A later review added this to the finding that the window could not be
  scrolled, after that finding was already settled. I left it because nobody has decided it, and it touches what Cmd+W
  means. The finding stays in the review queue, reduced to this. I recommend a small task that lets Escape and Cmd+W
  close this window. In the main window Cmd+W closes the shell tab that is shown, or deletes the open session with the
  usual question when its main terminal is shown. Closing this window would be one more meaning. This was read from the
  code, not tried on a Mac.
- **A button scrolled out of view in the launcher's messages can still be pressed.** When a refused launch offers a
  Settings button and you scroll that button out of view while it has focus, Enter still opens Settings; what you typed
  in the launcher is kept. Only questions refuse a key while their button is out of view. In the launcher this is partly
  new: before, these keys scrolled its messages from a button only in the question about creating a sandbox. Other
  scrolling dialogs already worked this way, so I left it: whether ordinary buttons should refuse a key too is a
  decision about all dialogs. I recommend leaving it: Enter there only opens Settings, and the draft is kept. This is
  recorded only here.
- **Messages beside the buttons still don't scroll from the keyboard in five other places:** in Settings, the editors
  for recipes, credentials and custom agents; the recipe editor in Add host; and a refusal in Trash. The rule that every
  scrolling area works from the keyboard (R-W4PPP) covers them if a text ever gets longer than its area. I left them
  because the findings didn't cover these dialogs and nobody has shown that it happens. I recommend one small task that
  checks all five and fixes them where needed.
- **The quick-launch pill can be read, but its changes are not announced.** I left it out because announcing changes is
  the subject of a separate plan, `screen-readers-hear-changes`.
- **Two queued plans still use a spoken name that this plan removed.** `screen-readers-hear-changes` and
  `host-setup-questions-hold` give waiting buttons names like "Sign in unavailable: wait for the pending launch to
  finish", which on Linux would again say "unavailable" twice. I left them because a pull request with code may not edit
  plans. Whoever builds them should use "Sign in: wait for the pending launch to finish"; if you agree, a line in each
  plan would settle it.

### The PRs

- [#6651](https://github.com/scode/farhelm/pull/6651/changes): a press anywhere puts away help shown by keyboard focus.
- [#6652](https://github.com/scode/farhelm/pull/6652/changes): focus stays in the open dialog, menu or question when a
  screen reader asks for something behind it.
- [#6653](https://github.com/scode/farhelm/pull/6653/changes): a focus ring on unavailable menu commands.
- [#6654](https://github.com/scode/farhelm/pull/6654/changes): a menu command's help is read out.
- [#6655](https://github.com/scode/farhelm/pull/6655/changes): unavailable controls say so, with the change to the
  interface toolkit this needs.
- [#6656](https://github.com/scode/farhelm/pull/6656/changes): the launcher's messages scroll from the keyboard.
- [#6657](https://github.com/scode/farhelm/pull/6657/changes): both notification lists scroll from the keyboard.
- [#6658](https://github.com/scode/farhelm/pull/6658/changes): the Open-Source Notices window opens ready to scroll.
- [#6659](https://github.com/scode/farhelm/pull/6659/changes): the quick-launch pill has a name that says what it shows.

### Checks

Two agents built this. The first built the nine pull requests and stopped because it could not run the wording review. I
moved them onto the current main, applied that review's findings and ran the checks below on the result, on Linux.

Run now:

- `cargo nextest run --locked -p farhelm-gui --lib` (the app's whole library suite) and
  `cargo clippy --locked -p farhelm-gui --all-targets -- -D warnings`: 5948 tests passed, 19 skipped because they are
  marked to run only on request, and no lint warnings. Run `3569e63a-ac64-4c6d-9c2d-fa080bb89fe8`. An earlier run,
  `591f8f70-4ae0-484c-9cce-1704e620b226`, had one failing test, one I had just added: it found two buttons with the same
  name. I corrected the test.
- The Farhelm-specific tests of the interface toolkit, as `.agents/validation.md` lists them
  (`cargo test --locked --manifest-path vendor/gpui/Cargo.toml --features test-support` with their test files): all 20
  passed. Run `2d7b837a-2019-4b36-aafc-0021da1d857a`. After it nothing in the toolkit changed.
- Nine deliberate mistakes in what this round changed, put into the code one at a time to see whether the tests notice:
  each made a test fail. None is in a commit. The results are in the plan's working log
  (`plan/screen-readers-reach-controls`).
- `python3 scripts/check-gui-goldens.py` (compares the drawn app with its reference pictures): all match. Run
  `6b349510-2b53-4aa0-95e8-7a32131f0915`. After it only the spoken text of a few menu commands, code comments, rule text
  and review records changed, which draw nothing.
- `cargo clippy --locked -p farhelm-gui --tests -- -D warnings` on each of the eight lower pull requests by itself:
  clean.
- `python3 -B scripts/spec-for check`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/check-test-sleeps.py`, `python3 scripts/check-gui-lints.py`, `python3 scripts/check-agents-md.py`
  and `cargo fmt --all --check`: no errors.

Reused from the first agent:

- 35 deliberate mistakes in its version of the nine pull requests, just before its last corrections to comments, rule
  text and review records; each made a test fail. They still count, because the move onto the current main left each
  pull request's changes as they were, and what I changed after it has the nine mistakes above.

Skipped:

- A real screen reader, on either system. An unattended run can't judge what one says.
- macOS. These runs were on Linux. A test checks the names and states Farhelm hands over on each system, the Mac
  included, but nothing was run on a Mac.
- The end-to-end, installer and other suites. Only the desktop app and its interface toolkit changed, and the suites
  above cover what these fixes touch.

### Review outcome

- **Review of the user-facing text.** The rules allow only one tool for this review, and it was signed out where the
  first agent ran. So the plan stopped with a question to you: how to get the review done. The agent that lands the
  plans answered on your behalf. It ran the review itself, on the model the rules name (Gemini 4 Neon, high effort),
  over the nine pull requests as they were then. Its answer said which of the six findings to take, and that the review
  need not be repeated.
  - I took five as written: the order and pauses of the quick-launch pill, "Notification list" as the name of the
    notification lists, "Restart" without a second "unavailable", the same for "Update all: …", and a capital letter
    where a command's name is taken off its help.
  - The sixth said that most menu commands are read almost twice. I took it in the smaller form the answer asked for,
    which is the marker described above, with the exceptions of Stop and Resume.
  - I made the review's corrections to the changelog drafts as well.
- **Code review.** In the first round one independent reviewer read each pull request. They found no blocking fault, and
  the smaller findings were fixed except two. One asked for a check that an existing test already makes. The other
  wanted a different wording in a rule where the plan had set the text. In this round a fresh reviewer read what the
  wording findings had changed. They found no wrong behavior and seven smaller things: spoken texts of menu commands
  that lost something or were still said twice, outdated comments and a missing test. I fixed them, except the loss for
  the four commands above.
- **Review against the written rules.** Two reviewers read the whole stack, each with half of the rules. They found
  nothing that needs your approval beyond what was already approved for you (see the changed rule R-95RYK above). They
  asked for three small corrections, which I made and checked myself, without another review: one rule's summary did not
  mention what the rule now says about menu commands, one history note pointed at the wrong question, and a group's Move
  up and Move down did not have the short form yet. After that I only corrected the new test.

### Landing

#### What else landed

Six plans landed together in this round.

- Before this one: `recipes-and-containers-settings` (#6683 to #6690); `screen-readers-hear-changes` (#6660 to #6670).
- After it: `launcher-finds-agents-and-models` (#6649, #6650, #6682, #6704, #6705, #6707, #6710 and #6711);
  `replies-match-session-changes` (#6712 to #6720); `agent-commands-answer-cleanly` (#6698 to #6703).

Three of the other plans meet this one:

- `screen-readers-hear-changes` lands right before it. See the change to names below.
- `launcher-finds-agents-and-models` changes the launcher's messages, which this plan lets the keyboard scroll. The two
  fit.
- `replies-match-session-changes` turns off Save and Create when their session is gone. This plan makes a screen reader
  say that they are unavailable.

Main had gained all fifteen plans of the round before this one (#6540 to #6695, with gaps), and 24 test PRs of the round
before that one. `host-setup-questions-hold` and `menus-and-help-stay-clear` among them had changed host menus and
dialogs, so I joined four PRs by hand (#6652, #6654, #6655 and #6656). While I checked the round, you merged two more
fixes in the app. #6734 ignores the later clicks of a double-click on permission requests, forms and approval cards.
#6739 puts the warning at the top of the question about importing settings. #6734 changes some buttons that this plan
reports as unavailable while they wait, such as the answers to a permission request, but not how they are read out.
#6739 touches nothing that this plan changes. The rest that main gained is one small correction to a message, a fix for
dictation apps on a Mac, a test fix, and bookkeeping.

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all six plans against each other and against what main gained, partly in samples. They worked by
reading, before #6734 and #6739 came in. I read those two against the round myself. They found no bug. One rule
described a gap too narrowly, which I corrected as described below. That gap still waits for your answer; nothing new
needs a decision.

**The landing decided two things about what a screen reader says:**

- **All waiting buttons and commands are named the same way (#6655).** The report recommends "Sign in: wait for the
  pending launch to finish" for two other plans, which still said "Sign in unavailable: …". I made that change for both.
  It covers Sign in, the host commands that wait for a launch, and greyed answers of questions.
- **A host command that waits for a launch doesn't say its reason twice (#6654).** The reason is in its name, so its
  description has only the line you see in the menu. The rule on this (R-95RYK) says so.

These are new spoken words, so I ran the wording review on them (Gemini 4 Neon, high effort). It found the names with a
one-part reason clear. For reasons of two sentences, as on "Stop and suspend", it wanted a capital letter after the
colon and, on Linux, no comma after the final period. I left both, because the words stay the same. It also wanted the
sentence about Linux taken out of the draft for the release, because public notes leave Linux desktop behavior out. I
left that to the person who edits the release notes.

I also corrected texts:

- The rule about focus in dialogs (R-XBPQ5) said that only text entered without a key press can still reach what is
  behind the dialog. It now also names the other case from the report, a key that an input method takes, as a known gap
  that you have **not** accepted (#6652).
- One rule's short form was shortened to fit (#6652), one number in the index of the rules was out of date (#6655), and
  one rule now lists another test (#6654).

I checked these corrections myself, without another review, because they change no behavior.

#### What changed in the report

- **"Two queued plans still use a spoken name that this plan removed"** is settled, as described above.
- **The first open question** says that the rule describes the gap too narrowly. It doesn't any more. The question
  itself, whether you accept the gap, is still open.
- "Two kinds of button already had the word in their name": there were more after the rebase. All of them have lost it.
- "How a menu command is described" has one more exception: a host command that waits for a launch, as described above.
- The quick-launch pill was left to `screen-readers-hear-changes`. That plan doesn't cover it.
- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main,
  also those it calls "final". The results below are from after it.

#### Leftovers

Of the executor's six open points, one is settled: the names in the two other plans. Five still stand:

- **Whether you accept that text from an input method can reach the control behind a dialog** in the instant before
  focus is back. It takes a screen reader that asks for something there at that moment. The executor recommends
  accepting it, and so do I. If you do, one sentence in the rule changes, which then calls this gap accepted too.
- No key closes the Open-Source Notices window on a Mac. The finding stays in the review queue.
- A button scrolled out of view in the launcher's messages can still be pressed.
- Messages in five other dialogs still don't scroll from the keyboard.
- The quick-launch pill can be read, but its changes are not announced. The executor left it to
  `screen-readers-hear-changes`, which doesn't cover it, so nothing tracks it now. I left it because no plan of this
  round asks for it. It needs a small task if you want it.

The executor's reasons in the report still hold for all but the last. Nobody has tried any of this with a real screen
reader.

From the landing's reviewers: some waiting buttons, such as Sign in and Update all, have the reason both in their name
and in their description, so a screen reader can say it twice. It was so before this plan. I left it, because it is
longer but not wrong.

#### Checks

Checks run now, on the six plans of this round together. What lands is the content of commit 581f6aec, which includes
#6734 and #6739. Merging gives the commits new ids. A few runs are from earlier states of the round, and each says so.
Between those states and 581f6aec, the landing changed only tests, comments, the text of rules, a release entry and
review records. The only other difference is #6734, #6739 and a TODO entry from main. Both of these PRs change only the
app. #6741 reached main while this round was landing and is not in 581f6aec. It changes only an explanation in
`vendor/README.md`, next to one that `screen-readers-hear-changes` adds, so I rebased the plans that were still to land
and kept both texts. What lands otherwise equals 581f6aec. After that rebase I repeated only the checks that read the
documentation, and they passed.

On the test worker (Linux on arm64):

- On 581f6aec: all unit tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6277 passed, and
  the 19 others are ignored by design (run 16b1f8bc-52a9-4768-8463-b4b42adf1d0a).
  `cargo clippy --locked --workspace --all-targets -- -D warnings` passed.
- On an earlier state, 9c6722f2: the two suites that drive the real app,
  `scripts/test-worker/test-worker.sh gui smoke lifecycle`. Of 49 steps in the first, 48 passed, and the one that pastes
  is always skipped on Linux (run ca8e533b-a334-4799-9f7b-49e21540c289). Every step of the second passed (run
  77df37e3-720b-4946-a460-3254976e628e).
- On an earlier state, 0274a3b7: Farhelm's own tests of the interface toolkit,
  `cargo test --locked --manifest-path vendor/gpui/Cargo.toml --features test-support` with the test files that
  `.agents/validation.md` lists; all passed (run c72167ce-c649-4714-b044-3162b98dc9cd). The toolkit has not changed
  since.

Two earlier runs of the app's tests, while I fitted the plans to main, failed: 5 of 6274 tests (run
b68987b9-7795-43fe-986b-eb5399ac1d86), then one (run 582861ab-1900-439c-a1a2-a13c6b5af790). These tests, some from main
and some from the plans, still expected what one side alone did. I adapted them, and they pass in the run above.

On a rented cloud machine (Linux on x86_64):

- On an earlier state, fa014cc6: all tests except the app's,
  `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7654 passed, one failed, and the 180 others are
  ignored by design (run 2630b34c-4530-4b36-b402-10fe82e6406b). The end-to-end tests are among them, also the one that
  builds a real container image. One of those that passed checked nothing, because it needs zsh and the machine had
  none.
- **The one failure is a known fault in a test, not in this round's work.** The test is
  `a_scoped_stop_leaves_jobs_in_a_session_started_stock_tmux_server`. It looks too early whether tmux has moved its
  program to a place of its own, and fails before it reaches what it is about. FLAKES.md and TODO.md already describe it
  with that cause, and no plan of this round changes the test. On the final tree I ran it alone on the same machine, and
  it passed (run b73f8a20-da23-4c37-a02b-e8039bc9175a).

On a Mac hosted by GitHub, started for this landing because `screen-readers-reach-controls` changes how the interface
toolkit reports to a screen reader on each system:

- On 581f6aec: the tests of the app, of the desktop program around it, of the terminal's text model and of the key
  mapping, `cargo nextest run --locked -p farhelm-desktop -p farhelm-gui -p farhelm-grid-model -p farhelm-input-mapping`
  (run 75456827-84eb-4da1-8d91-26f5a3ce2ca9). It started 6653 tests, left out the 19 that are ignored by design, and
  ended as a success. GitHub's copy of the log lost lines, the closing summary among them: it shows 5543 of the tests
  passing and none failing, so for the rest the evidence is the run's own successful result. Also the tests of the
  interface toolkit's Mac part, `cargo test --locked -p gpui_platform_macos --lib` (run
  63521959-de1d-4184-b6dc-7410d9c94129): 23 passed, and one is ignored because it needs someone logged in at the Mac.
  Both are in GitHub's run 51893164635.

On the development machine, all on 581f6aec:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`; all match (run
  497ffb48-2eb8-45f3-93b7-e2e9119ca8c7).
- `python3 -B scripts/test-gui-agent.py`, the tests of the tool with which agents drive the app; 98 of 98 passed (run
  843c9257-f174-43b9-9ff7-c1598ee7f79d).
- These passed: `python3 -B scripts/spec-for check` (0 errors, also at each of the round's 51 commits),
  `cargo fmt --all --check`, `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter. Farhelm's patches to the interface toolkit
  still rebuild the changed files from the originals.
- `dprint check` (Markdown formatting) on the changed files names only two files that main already had unformatted.

Skipped:

- A real screen reader. An unattended run can't judge what one says.
- Trying the changes by hand, on Linux or on a Mac. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- A real Tensorlake account. Tests imitate it.
- The tests of the installer. The round changes nothing that they cover.
- Repeating the deliberate mistakes with which the plans showed that their new tests can fail. Those runs are from
  before the rebase. The reviewers judged only by reading that the tests can still fail.
- The project's own on-demand CI. Landing does not require it. The run on a hosted Mac above was a separate one, made
  for this landing.
