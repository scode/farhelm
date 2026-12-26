# Triage outcomes

## recalled-agent-clear-runs-farhelm-clear.md

- Outcome: `fix spec+code`
- Assessment: You pick the agent's own /clear from the menu, cancel with Ctrl+C, then bring the line back with Up and
  press Enter. Farhelm's /clear runs instead. Partly correct: the box says /clear and that runs. No agent offering its
  own /clear was checked. Checked on main (`c755f4a1f`) by source inspection, not reproduced. Bucket: Looks like
  `other`.
- Decision: One question settled 7 findings: "Are these seven acceptable as they are, and should Farhelm's rules say
  so?" The maintainer chose "Accept six, fix the outdated approval" on 2026-12-24: Six stay as they are, with the reason
  written into the rules. For the last one (an outdated approval after an update), Farhelm withholds Allow when an older
  chat session lost output. About 30 lines of rules and 40–80 of code. Rules to change: R-51AQN. Replaced later on
  2026-12-24, when the maintainer approved the redesign in `efforts/direct-agent-slash-and-clear.md`: a draft now
  records which command was picked, which covers this case without extra work, so it is fixed instead of accepted.
- Completion criteria: The agent's own `/clear`, picked, set aside with Ctrl+C and brought back with Up, runs as the
  agent's. Covered by a test. The rule states the behavior.
- Execution: planned in `plans/queue/slash-menu-keeps-the-pick.md`

## exact-command-name-loses-to-longer-one.md

- Outcome: `fix spec+code`
- Assessment: In the Farhelm interface the user types a complete slash command and presses Enter while the menu is open.
  If the agent lists a longer command starting with the same letters first, that longer one is highlighted and is what
  Enter takes. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. default_highlight
  (crates/gui/farhelm-gui/src/direct_agent/slash.rs:427-449) looks for an exact match only in menus of choices; for
  commands it takes the first row. With the menu closed, Enter sends the typed name. R-51AQN says "A choice the typed
  filter names exactly is highlighted ahead of the active one" and says nothing for commands. The wrong row is visibly
  highlighted before Enter. Not verified: Whether a supported agent today lists such a pair with the longer name first.
  Bucket: `high`. high fits if a real agent lists such a pair; otherwise other.
- Decision: One question settled 24 findings: "Should these separate, ordinary bugs be fixed?" The maintainer chose "Fix
  them all" on 2026-12-24: Right-to-left wrapping is the largest, at about 250 lines. For this finding that means
  `fix spec+code`. Rules to change: R-51AQN.
- Completion criteria: Highlight a command whose name equals the typed text ahead of the first row, built-in commands
  first. About 35 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/slash-menu-keeps-the-pick.md`

## trailing-status-line-hints-highlighted-row-when-none.md

- Outcome: `fix code`
- Assessment: You type a slash command with a value nothing matches. The line under the box may say Enter runs and Tab
  completes, although no row is selected and neither key does that. It shows only with agents that report no mode, model
  or effort. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced.
  crates/gui/farhelm-gui/src/direct_agent/view/prompt_strip.rs:669-670 shows the menu's hint whenever the menu is shown,
  without asking whether a row is highlighted. complete_slash does nothing without one (view.rs:5528). Corrected: the
  code moved out of view.rs, and the words are now 'Enter runs, Tab completes, Esc closes' (view.rs:1098), no longer
  mentioning a highlighted row. Bucket: `other`.
- Decision: One question settled 98 findings: "Should every message that says something untrue, or gives advice that
  can't work, be corrected?" The maintainer chose "Fix them all" on 2026-12-24: Each gets the smallest correction that
  makes it true. Most change only words. A few need Farhelm to find out what really happened first. For this finding
  that means `fix code`.
- Completion criteria: Show the menu hint only when a row is highlighted, and otherwise only 'Esc closes'; one test.
  About 15 lines, tests included.
- Execution: planned in `plans/queue/slash-menu-keeps-the-pick.md`

## trailing-enter-sends-fragment-when-default-withdrawn.md

- Outcome: `fix spec+code`
- Assessment: You type part of a command, see the agent's matching command selected in the menu, and press Enter just as
  the agent withdraws it. Farhelm sends the half-typed text, with any files, as an ordinary message instead of asking
  you to choose again. Confirmed. Checked on main (`230cbcdb1`) by reading the code, not reproduced. hold_unseen_default
  (crates/gui/farhelm-gui/src/direct_agent/view.rs:5471-5497): when no row is left it refuses only if an earlier press
  was already refused, so the first press passes and submit (view.rs:3938-4055) sends the fragment. A default replaced
  by another row is refused; one that simply disappears is not. Bucket: `other`.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix spec+code`.
  Rules to change: R-51AQN.
- Completion criteria: Refuse the first Enter too when the row on screen has gone, state it in the rule, and add a test.
  Fits beside enter-on-closing-choice-menu-sends-command.md and enter-follows-unshown-menu-visibility.md. About 50
  lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/slash-menu-keeps-the-pick.md`

## enter-on-closing-choice-menu-sends-command.md

- Outcome: `fix code`
- Assessment: The command menu can stay visible for one more frame after Farhelm has decided to close it. Enter in that
  instant sends the typed command to the agent as a message, not the choice you still see selected. Confirmed. Checked
  on main (`230cbcdb1`) by reading the code, not reproduced. Render defers closing the menu (about
  crates/gui/farhelm-gui/src/direct_agent/view.rs:9890), so one frame shows it while its state is already closed, and
  Enter then takes the typed text. It also needs an agent command named like a model choice, completed with Tab, then
  withdrawn and offered again at that moment. Not verified: Follows from source; not run. Bucket: `other`.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix code`.
- Completion criteria: Refuse Enter while the shown frame still has a menu that is closing; best done with
  trailing-enter-sends-fragment-when-default-withdrawn.md. About 40 lines, tests included.
- Execution: planned in `plans/queue/slash-menu-keeps-the-pick.md`

## enter-follows-unshown-menu-visibility.md

- Outcome: `fix spec+code`
- Assessment: In a very short window the command menu is hidden for lack of room. If room returns just as you press
  Enter, Farhelm may run the selected command before you see the menu. If that command starts a fresh conversation,
  messages still waiting are discarded. Partly correct. Checked on main (`230cbcdb1`) by reading the code, not
  reproduced. slash_shown_open (crates/gui/farhelm-gui/src/direct_agent/view.rs:5101) judges room by the last drawn
  frame, not the last shown one, and in_view in slash.rs does not notice a hidden frame in between. Clicks are guarded
  by placement, Enter is not. Corrected: the route needs a window smaller than Farhelm's 720x560 minimum
  (crates/gui/farhelm-gui/src/bootstrap.rs:199), which R-A373P says cannot happen. On Linux that minimum is only passed
  on to the window manager (vendor/gpui_platform_linux/src/linux/wayland/window.rs:289, x11/window.rs:793). Not
  verified: Whether a real tiling window manager makes the window smaller than its minimum, and the key timing; both
  need running it. Bucket: `other`. Would be highest if a window manager is shown to shrink the window below the
  minimum, since waiting messages could then be discarded unseen. No such route is established.
- Decision: One question settled 40 findings: "How far should “ignore stray input everywhere” reach?" The maintainer
  picked no option and wrote "Go with the council's opinion." on 2026-12-24. The council's opinion was to fix 39 of the
  40 and to leave only the clicks in a chat that is about to be greyed out. For this finding that means `fix spec+code`.
  Rules to change: R-51AQN.
- Completion criteria: Let Enter require the same shown placement a click already requires; one test. Fits beside
  trailing-enter-sends-fragment-when-default-withdrawn.md. About 40 lines, tests included. The rule states the behavior.
- Execution: planned in `plans/queue/slash-menu-keeps-the-pick.md`
