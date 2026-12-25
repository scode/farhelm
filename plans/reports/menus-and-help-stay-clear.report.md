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
