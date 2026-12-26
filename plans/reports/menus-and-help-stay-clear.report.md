## What this was about

Ten small faults in the desktop app, found by the code reviews: pop-ups and hover help in the wrong place, texts that
said something untrue, and a list of screenshots that no longer matched the app. On 2026-12-24 you decided on eight of
them: make links right in the cases programs really use, ignore stray clicks everywhere (following the council's
opinion), give every untrue message the smallest correction that makes it true, and fix your own tools where they give a
wrong result. The other two, the sidebar help over a menu and the tunnel error that vanished, were scheduled without
asking you, because the written rules already required the fix.

What you could run into before:

- **Links near the window's edge did not open.** Farhelm refused the click and told you to enlarge the window, although
  the link's whole address was in view.
- **A menu stayed open after a click beside it.** You opened a session's menu and scrolled its row out of the list. A
  click on a control just outside the list ran that control, but the menu stayed if the row's hidden menu button lay
  under the click.
- **Sidebar help covered an open menu.** With a session's menu open, resting the pointer on a row drew the row's summary
  over the menu.
- **A tunnel error vanished too early.** Cmd-clicking a localhost link brought up the tunnel warning and at once removed
  the last tunnel error. If you cancelled, the error was gone.
- **Texts that were untrue:** open tunnels "stay active" while the host is offline; "Nothing was sent" after a failed
  feedback message that may have arrived; help on permission modes that left out always-allow answers; and a shortcut
  list that said a digit adds a numbered template, but not that this holds only before you start typing a name.

## Things you should know

- **Links.** Farhelm shows a preview of a link's address and accepts the click only while the whole preview is inside
  the window. Near an edge, rounding put the preview a fraction of a pixel outside. Farhelm now places it exactly; the
  check itself is as strict as before. The fault was common on a Linux desktop at 125% or 150% scaling, in a window that
  is not maximized. Two cases were not in the finding: a Mac with a Retina screen, where it was rare and only at the
  bottom edge, and the top edge at 120%. Both are fixed.
- **Menus at the window's edge.** Menus are placed the same way. A menu that reaches the bottom edge can now sit one
  screen pixel higher than before, because its last row of pixels used to be cut off. The reference pictures of six menu
  scenes changed for this reason, each in light and dark.
- **Sidebar help beside an open menu.** When the help of the sidebar's sessions, hosts and group headings would cover a
  menu, question or panel that is open beside the sidebar, it now goes above what you point at, or below it without room
  above. It tries only one of the two places. If the help would cover the menu there as well, it stays away, even where
  the other place is free. Lists have always done this. Three written rules now say so, as the plan listed them
  (R-2XVX8, R-WN3S5, R-3Q60E).
- **Feedback.** After a failed send, the dialog no longer says whether the message arrived, because it cannot tell. It
  still reports the failure. The hints on Cancel and Close say "Close without sending" only before you first press Send,
  and "Close this dialog" after that.
- **Permission help.** It again names your always-allow answers among the things that can loosen a mode, and says that
  Farhelm treats a YOLO launch as bypassing approval and sandbox checks. Version 0.47.0 said both. Only the release
  candidates since then did not.
- **Shortcut list.** The same is true here: only release candidates had the wrong text. The line now reads "In a
  sequence: add a numbered template before typing a name".
- **Release notes.** Because of that, the permission help and the shortcut list have no entry of their own. A note for
  the release editor went into the existing entry about the rewritten texts.
- **Screenshot list.** The list of scenes for your comparison pictures now waits for the app's current words. Two waits
  were stale that neither the finding nor the plan had listed: in the scene of a refused host uninstall and in the scene
  of a host that cannot be reached. They are corrected too.

## Open questions and possible follow-ups

- **The screenshot tool still refuses to run on main.** Before it starts, it compares its scene list with the app's
  reference pictures, and 103 of those pictures are missing from the list. I left this alone because it is a separate
  fault with many entries, and the plan covers only the waits. To check the new waits I switched that comparison off in
  a temporary copy. I recommend a small task that adds the missing entries and runs the tool's own test whenever a
  reference picture is added.
- **Three more screenshot scenes still fail.** They are Settings at Notifications, the end of a host's Permissions page,
  and the "Command copied" line under the Tensorlake key command. The app does have the words they wait for, so this is
  not the fault that was found. I did not look for the cause. I recommend looking at them in the same small task.
- **Ordinary help can still cover an open menu.** This is help that is shown above or below its control, such as that of
  the buttons on an uninstall notice. The agreed fix covers only help beside the sidebar. It is already in the review
  feedback queue, so nothing is needed from you now.
- **The launcher cuts off the permission help after eight lines.** The restored words about always-allow answers are
  near the end, so for some modes the launcher's `?` card may still not show them. The marks on a session's row show the
  text whole. I left it because the agreed fix covers only the words, not how the launcher draws them. It is already in
  the review feedback queue, so nothing is needed from you now.
- **Should the launcher's YOLO choice be worded as carefully?** Its hover text says "the agent bypasses its approval and
  sandbox safety checks". That is the same claim the row's help and the launcher's own `?` card no longer make, because
  Farhelm does not check it. No rule covers the launcher's text, and the plan did not name it. I recommend leaving it:
  there you are choosing the mode, and the plain words are the stronger warning.

## The PRs, one line each

- #6582: a preview, menu or other pop-up that is pushed back from the window's edge ends inside the window.
- #6583: a click over the hidden part of a scrolled-away menu button closes the menu.
- #6584: sidebar help leaves an open menu, question or panel clear; also the three rules.
- #6585: a tunnel error stays until the next open is really sent; the tunnel list tells the truth about an offline host.
- #6586: the feedback dialog no longer claims that nothing was sent.
- #6587: the permission help names always-allow answers and words YOLO as Farhelm's own classification.
- #6588: the shortcut list says when a digit adds a template.
- #6589: the screenshot scenes wait for the app's current words.

## Checks run, reused and skipped

Tests, Clippy and the captures ran on Linux on a remote test machine. The comparison with the reference pictures ran on
the development machine. Tests ran through the test recorder.

- All library tests of the desktop app (`cargo nextest run -p farhelm-gui --lib`): 5,882 passed, 19 skipped (run
  1b5cb4b0-285e-417a-961c-864140c3615c).
- `cargo clippy -p farhelm-gui --all-targets -- -D warnings`: no findings.
- I put 15 deliberate mistakes into the changed code to see whether the tests notice them. They noticed 13. One changed
  nothing in the result, so no test can notice it. One was missed: leaving out the last pixel of the shift at the
  window's edge. I corrected that test. Then I repeated this mistake and one other, and both were noticed (runs
  95c4eca4-0be4-4d35-888f-2e644ff255b8 and e79f80d3-5dc8-498d-88a0-2c16c7ec19b4). The run ids of the first round were
  not kept.
- The app's drawn screens against their reference pictures (`scripts/check-gui-goldens.py --update`): seven scenes
  changed, each in light and dark. Six are the menus described above and one is the shortcut list. I looked at them and
  published the new pictures.
- The screenshot scenes with corrected waits, 17 in all: every one could be taken, in light colors and at the wide
  window size only.
- The shortcut list in the smallest window: the longer line still fits on one row.
- The check of rules and their citations (`scripts/spec-for check`), the check of delays in tests
  (`scripts/check-test-sleeps.py`), the format of the release notes, and formatting: no errors.
- Skipped: a run on a Mac, and a run on a real Linux desktop at 125% or 150% scaling. The link fault was found by
  calculation and never seen in the running app. The tests check the fix by calculation at 100% to 200% scaling, and
  with a real pop-up only at 200%, because a test window cannot have the frame of a Linux window.
- Also skipped: the tests of the other parts of Farhelm, since only the desktop app changed.

## The review gate's outcome

- Each PR had an independent code review. None found a fault in what the app does, except one: at 120% scaling a link
  preview at the top edge would still have been refused. That is fixed. Three reviews found a test that would have
  missed part of what it was meant to check, and one found the first of the two extra stale waits. All were taken,
  except one suggested cleanup: two internal names for the same kind of help placement could now become one. It changes
  nothing for you and was outside the plan.
- The review against Farhelm's written rules ran on the five PRs that edit rule files. Three were clean. In #6585 two
  comments named the wrong rule, which I corrected and checked myself. In #6587 the list of what that part of the app
  depends on lacked an entry; it was added, and a second, smaller review of it was clean. The review of all eight PRs
  together was clean.
- The review of user-facing text made two suggestions, and I took neither. It preferred "when not typing a name" in the
  shortcut list. The plan gives the words "before typing a name", and they also hold for the next name in a sequence. It
  also wanted to smooth the restored sentence about what can loosen a permission mode. The plan asks for the older
  sentence as it was, and its other copies in the app's tests and pictures have the same words.

### Landing

#### What else landed

Fifteen plans landed together in this round.

- Before this one: `launcher-lists-stay-steady` (#6551, #6552, #6562, #6563, #6572, #6575 and #6590);
  `tests-supervisor-stops` (#6677 to #6680); `tests-helm-connections` (#6553 to #6561); `settings-pages-keep-edits`
  (#6540, #6542, #6544 and #6546 to #6550); `host-setup-questions-hold` (#6565 to #6571); `terminal-links-open-whole`
  (#6573, #6574 and #6576 to #6581); `launcher-environments-explain` (#6591 to #6599); `session-pane-cards-offer-help`
  (#6600 to #6605).
- After it: `tests-direct-agent` (#6620 to #6623); `rules-terminal-and-agents` (#6606 to #6619); `rules-hosts-and-app`
  (#6624 to #6637); `rules-sessions-and-launching` (#6638 to #6647); `trash-counts-and-warnings` (#6671 to #6674 and
  #6681); `rules-reach-their-code` (#6691 to #6695).

Three of the other plans meet this one:

- `terminal-links-open-whole` changes which text becomes a link and what a second click does. This plan changes where
  the preview of a link is placed and when the last tunnel error goes away. They don't conflict.
- `trash-counts-and-warnings` and `host-setup-questions-hold` change another part of the rule on questions (R-2805S)
  that this plan's help must not cover. The texts agree.

Main had gained all fifteen plans of the round before this one (#6351 to #6545, with gaps), and six plans of the round
before that one, one of them only in part. They share the list of reference pictures with this plan, and some rule
files, tests and the list of screenshot scenes. No picture was changed by both, and the reviewers found no conflict.
While I checked the round, main also gained #6706 and #6709, which record reviews, TODO entries and opinions of the
product council, and #6708, which corrects the words of one refusal about configuration imports. The rest that main
gained is a change for dictation apps on a Mac (#6675), a test fix (#6676) and bookkeeping.

**One of the TODO entries in #6706 is already done.** It asks to check and fix previews at the window's edge at 125% or
150% scaling on Linux. That is the fault that #6582 fixes, and its finding has left the review queue. I will remove the
entry after the round.

#### The landing's review

Two reviewers shared the written rules between them, checked this plan against them, and read its code and tests for
bugs. One more read all fifteen plans and what main gained against each other, partly in samples. They worked by
reading. They found no broken rule, no bug, and nothing that needs a decision from you.

I changed nothing in this plan apart from formatting in one test (#6584) and bookkeeping where both sides had added
entries. The landing made small fixes in other plans of the round. None changes this plan. No new words appear on screen
because of the landing, so the wording review was not repeated.

#### What changed in the report

- The PRs are no longer drafts. The test results in the report are from before the landing's rebase onto a newer main.
  The results below are from after it.
- "Skipped: a run on a Mac": the app's tests have now run on a hosted Mac, as the checks below say. Nobody has looked at
  a real Linux desktop at 125% or 150% scaling.

#### Leftovers

The executor's follow-ups still stand, with the reasons given in the report. The screenshot tool still refuses to run on
main, and 103 pictures are still missing from its list. Nothing tracks that or the three scenes that fail, except this
report.

From the landing's reviewers. I left it alone, because a plan like this one may not edit docs pages. Nothing else
records it, so it is for you to ask for, or for the next docs refresh to pick up:

- **The docs page about agents** still says that YOLO starts an agent "with its approval and sandbox checks bypassed".
  That is the claim the permission help no longer makes, because Farhelm doesn't check it. The launcher's YOLO choice
  still makes it too; the report recommends leaving that one.

#### Checks

Checks run now, on the fifteen plans of this round together. What lands is the content of commit 97ee7bdf, on top of
what main gained while I checked: #6706, #6708, #6709 and bookkeeping of plans. None of the runs below includes those.
#6708 changes only the words of one refusal and its release entry, in files that this round doesn't touch, and no test
of this round quotes that refusal. Merging gives the commits new ids. "The fixes" below are the landing's own, made
after the first reviews. The notes of these plans describe them. One changes what the app does: which addresses in the
terminal are links. The others change comments, tests, the text of rules and a release entry.

On the test worker (Linux on arm64):

- On commit 97ee7bdf: the tests of the terminal's text model, which decides what is a link,
  `cargo nextest run --locked -p farhelm-grid-model`; 146 of 146 passed (run 637bdbdd-33d7-4e9e-97b9-5a5afe043dc3).
- With two deliberate mistakes in the code for links, the test of long addresses fails, as it should (runs
  3d98059c-7906-46dc-9b0e-85c280919ad9 and 3b6d55fd-c655-4e52-a670-2d9931561665). Without them it passes (run
  3cf6c1b8-050f-4e43-b61f-ef664f92f0b8).
- On commit 47c68c16, which differs from 97ee7bdf only in one rule, one comment, that test and a release entry: all unit
  tests of the desktop app, `cargo nextest run --locked -p farhelm-gui --lib`; 6130 passed, and the 19 others are
  ignored by design (run 013cdbc8-bc8f-41b2-9c54-97d67a5c85d1).
  `cargo clippy --locked --workspace --all-targets -- -D warnings` passed.
- The two suites that drive the real app, `scripts/test-worker/test-worker.sh gui smoke lifecycle`, on commit 520ba46e,
  before the fixes. Of 49 steps in the first, 48 passed, and the one that pastes is always skipped on Linux (run
  685bef50-75a9-4ad2-b864-46ef9cbc7436). Every step of the second passed (run 008b01e3-709c-48aa-b35e-154db50634a0).
  Neither has a step about links.

On a rented cloud machine (Linux on x86_64), on commit c279e0b3, before the fixes. Outside the app, they change only
comments and the text of rules, and the text model was tested again as said above:

- All tests except the app's, `cargo nextest run --locked --workspace --exclude farhelm-gui`; 7624 passed, one failed,
  and the 180 others are ignored by design (run 9cffc016-b91c-4562-8e9c-b70d12e53c11). The end-to-end tests are among
  them, also the one that builds a real container image. One of those that passed checked nothing, because it needs zsh
  and the machine had none.
- **The one failure is a fault in a test, not in this round's work.** The test is
  `github_checkout_dispatch_paths_preserve_authority_and_require_configuration`. It lets the program that keeps a
  session's terminal refuse to start, and checks that Farhelm reports the refusal. Its stand-in for that program
  sometimes ends before Farhelm can look at it, and Farhelm then gives another reason. I ran the test 400 times as it is
  on main, and it failed 164 times. With a stand-in that first reads what Farhelm sends it, it failed in none of 400.
  The ids of these two runs were not kept. No plan of this round changes that test or its stand-in, so I left it. After
  the round I will record it in FLAKES.md and TODO.md, with that fix.

Two earlier runs, while I fitted the plans to main, had failures of my own making, which are fixed. Two of 965 tests
around the joined code still expected what one side alone did, and once the app's tests did not compile (runs
9fa8524a-dd8a-4690-8b5f-ea2dffbc37a2 and c42300e3-dc5a-44ad-a435-68b7d02a28d0). All of these tests are in the later run
of the app's tests above.

On a Mac hosted by GitHub, started for this landing because several plans change code that only a Mac runs:

- On commit 47c68c16, which differs from 97ee7bdf as said above: the tests of the app, of the desktop program around it,
  of the terminal's text model and of the key mapping,
  `cargo nextest run --locked -p farhelm-desktop -p farhelm-gui -p farhelm-grid-model -p farhelm-input-mapping`; 6506
  passed, and the 19 others are ignored by design. The tests of the window toolkit's Mac part,
  `cargo test --locked -p gpui_platform_macos --lib`; 23 passed, and one is ignored because it needs someone logged in
  at the Mac. Both are in GitHub's run 51871181232.

On the development machine:

- The app's reference pictures, `python3 scripts/check-gui-goldens.py`, on commit 65dd9589, before the fixes. Nothing
  differs from the plans' own new pictures (run 3f81641f-3660-445e-9721-e84383eb42fc). The fixes don't change how
  anything is drawn.
- These passed on 97ee7bdf: `python3 -B scripts/spec-for check` (0 errors), `cargo fmt --all --check`,
  `python3 scripts/check-agents-md.py`, `python3 releasing/check-changelog.py format`,
  `python3 -B scripts/todo-picker.py check`, `python3 -B scripts/check-gui-lints.py`, and
  `python -B scripts/check-test-sleeps.py` with the isolated interpreter. The first of them also passed at each of the
  round's 118 commits.
- `python3 -B scripts/test-gui-agent.py`, the tests of the tool with which agents drive the app, passed on commit
  753e20b1, an earlier state of the round. Since then the tool has not changed, and in the app's own code only comments,
  rule text and one test have.
- `dprint check` (Markdown formatting) on the changed files names only two files that main already had unformatted.

Skipped:

- Trying the changes by hand on a Mac, because none was available.
- Real agents. They cost money and need their own request. The tests use stand-ins.
- A real Tensorlake account. Tests imitate it.
- Trying the changes by hand in the running app. The tests draw the real window in a simulation, and the suites above
  drive the real app through its basic steps.
- The tests of the installer. Of what they cover, the round changes only a comment.
- Repeating the deliberate mistakes with which the plans showed that their new tests can fail. Those runs are from
  before the rebase. The reviewers judged only by reading that the tests can still fail.
- The project's own on-demand CI. Landing does not require it. The run on a hosted Mac above was a separate one, made
  for this landing.
