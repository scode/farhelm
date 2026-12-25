# Moving the mouse over a terminal whose program tracks all motion counts as typing

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Some full-screen programs ask the terminal to report every pointer move, even with no button held. In such a session,
moving the mouse over the terminal is treated as typing. A voice prompt sent by clicking Send is then pasted without
being submitted, and a view scrolled back jumps to the bottom and loses its selection.

## Details

Bucket: `other`. The prompt text stays in the agent's input and the user can press Enter; the scroll position is easy to
restore. It also rests on a program that turns on mode 1003, which no record shows for a supported agent.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-terminal-attached-3/f1`. Source and contract analysis only, unless the text
says otherwise.

Coverage check when recorded: `R-D30DP` withholds Enter when "any terminal input arrives", which can be read literally
to include motion reports, but gives no reason that would accept this. `FILTER.md`, "Harm whose route is not established
in shipped code", may apply: nobody has shown a supported agent that turns on mode 1003. The scroll-back half needs only
some program that does, so the match is not clear.

Location: `crates/gui/farhelm-gui/src/terminal/attached.rs:1426`

hover_moved (attached.rs:4002) calls mouse_report with a Move and button -1 on every pointer move over the grid.
mode_reports (crates/gui/farhelm-input-mapping/src/pointer.rs:111) admits that only in MouseMode::Motion (DECSET 1003).
mouse_report (attached.rs:3890) sends every report through send_user (attached.rs:1420), which increments user_inputs
(:1426), calls view.follow (:1430) and clears the selection (:1431). upload_input (attached.rs:1861) adds Enter to a
landed voice prompt only if guard.input == self.user_inputs (:1875); the guard is taken at Send, so one reported cell of
motion during draining or upload drops Enter.

Route: macOS, live agent terminal whose program set 1003, start hands-free dictation, click Send in the recording pill,
which floats over the terminal's grid and blocks the pointer only within itself (voice/overlay.rs:210), move the pointer
away before the upload lands. The scroll route needs only 1003: scroll with the bar (scrollbar, :1530s) or scroll_page,
then move the pointer to another cell. R-D30DP (CONTRACT/voice-dictation.md:199) withholds Enter when 'terminal input
arrived', and the code comment on the guard speaks of typing and dialogs (attached.rs:1844). For the blocked mark,
R-KAMR0 (CONTRACT/session-status-row.md:587) already excludes this same event: 'pointer motion with no button held and
wheel scrolling do not count', because it 'can reach a window the user is not using'.

Tests: typing_during_a_voice_upload_keeps_the_paste_but_suppresses_enter covers typing only; the motion step of
the_program_gets_the_mouse_reports_its_mode_asks_for (attached/tests.rs:9128) checks only the report sent, not the
scroll position, selection or input count.

To verify: read the call chain above.

Fix: send button-less moves without the user-input side effects (as focus reports do through send, :1408), keeping them
for presses, releases and drags; decide the wheel's case with the same rule.

Confidence: likely. The call chain is confirmed from source, not observed running. MISSING PREMISE: that an agent
Farhelm supports turns on mode 1003. Searched for a record of one and found none: the supervisor's screen fixtures
(claude, codex, muse, antigravity) are plain screen text and titles, which carry no terminal modes;
tests/fixtures/grid-mouse.jsonl is an encoder table; .agents/real-agent-tui.md, docs/agent-screen-fixtures.md,
docs/harness-drift-tests.md and the agent_kind sources do not mention mouse modes; the fake agent's cues enable only
1000 and 1002; every 1003 in the crates is emulator or input-mapping code and synthetic tests. What would settle it: the
mode sequences a supported agent writes at startup. The scrollback half needs only some program that does.

Possible cover: R-D30DP's 'no terminal input arrived' can be read literally to include motion reports. The doc comment
on mouse_report says the scroll and selection part follows the old app's mouseMessage, for reports in general.

The whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9 adds the wheel and mouse clicks as
routes to the same withheld Enter. They do not need mode 1003.

`AttachedTerminal::wheel` (`crates/gui/farhelm-gui/src/terminal/attached.rs:1480-1526`) sends the wheel through
`send_user` whenever `wheel_goes_to_program` (`crates/gui/farhelm-input-mapping/src/pointer.rs:232-234`) is true. That
is the case in any mouse reporting mode, and also on the alternate screen without mouse reporting. `mouse_report`
(`attached.rs:3928-3963`) does the same for presses, releases and drags in the modes that report them. Each one raises
`user_inputs` (`attached.rs:1436`), and `upload_input` adds Enter only if that count has not changed since Send
(`attached.rs:1885`).

For the user this means: they dictate a prompt to a full-screen agent, press Send, and scroll the agent's conversation
while the recording uploads to a remote host. The prompt is pasted and stays unsent, although they typed nothing.
Earlier dictations were sent by themselves, so they may wait for an agent that has received nothing. The queued
`withheld-dictation-send-unexplained.md` is about the missing message; this item is about withholding Enter for no
reason.

Fix: leave wheel reports out of the count, as R-KAMR0 already does for the blocked mark. Two cases can reasonably still
count. A wheel turn on the alternate screen without mouse reporting reaches the program as arrow keys, which can change
what is in its prompt. A click can move the agent's cursor or choice.

The triage outcome recorded for this item covers only motion with no button held ("Send buttonless motion without the
typing side effects"), so the wheel needs its own decision or a widened one.

Confidence: the call chain is confirmed from source and nothing was run. That a supported agent turns on mouse reporting
or the alternate screen is unverified here. The bucket stays `other`, since the text is visible in the prompt and one
Enter sends it. Possible cover: R-D30DP skips Enter when "any terminal input arrives", without a reason that fits
scrolling.
