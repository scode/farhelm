# A command typed right after opening a terminal tab goes to the agent

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In any terminal app, people press the shortcut for a new tab and start typing. In Farhelm the keyboard still belongs to
the agent until the new shell has opened. The command goes into the agent's prompt, and Enter submits it. If the agent
is waiting for permission to run something, the typing can approve that instead. The first key also counts as the user
having moved on, so when the shell opens it stays in the background and the rest of the typing goes to the agent as
well. Nothing says that this happened.

## Details

Bucket: `highest`, uncertain. Opening a tab and typing at once is a common habit, and the typing can approve a command
the user did not mean to approve. In the chat view of a directly integrated agent, with a permission request waiting and
an empty prompt box, a first "y" allows once and "a" allows always
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:4555-4601`), so `yarn dev` or `apt install` answers the request. In a
terminal, the captured permission screens of Claude Code and Codex have "Yes" already selected, and Codex's says "Press
enter to confirm" (`crates/farhelm-supervisor/tests/fixtures/screens/codex/0.166.0/waiting-permission.txt:38-42`,
`crates/farhelm-supervisor/tests/fixtures/screens/claude/2.1.319/waiting-permission.txt:26-31`), so the Enter that ends
the command can approve it. Both need a request to be waiting at that moment. If triage does not count such an approval
as a security consequence, this is `high`, for an unwanted prompt that reaches a working agent.

Location: `crates/gui/farhelm-gui/src/terminal/set.rs:2674`. `open_tab` records the user's input count at the press,
sends the request, and leaves the shown terminal and the keyboard where they are. When the reply and the updated row are
in, `choose_in` (`:826`) shows the tab only if `focus::has_moved_on` is false, and any key press or click since the
press makes it true (`crates/gui/farhelm-gui/src/focus.rs`). That includes pressing the same shortcut again out of
impatience, which opens nothing.

The wait is never zero. The supervisor watches each new shell for 250 ms before it answers (`TAB_LAUNCH_SETTLE`,
`crates/farhelm-supervisor/src/service/terminals.rs:30`; `settled_host_tab`, `service/core/host_tabs.rs:790`). Starting
the helper process and the round trips come on top, up to the helm's limit of 20 seconds. The usual length on real hosts
was not measured.

There is a second gap. Once the new tab is shown, keys typed before its terminal is live are dropped
(`terminal/attached.rs`, module docs, "Input goes out only while the terminal is live"), so a command can lose its
beginning there.

How to verify: `new_terminal_preserves_agent_input_after_moving_on` (`terminal/set/tests.rs`, from 3490) pins that
typing keeps reaching the agent and that the shell is not chosen. There the user has clicked back into the agent on
purpose. The same code runs for someone typing ahead for the new shell, and no test covers that.

Fix: show the new tab at once as opening and give it the keyboard, holding the keys for the shell or visibly refusing
them. If the open fails, go back to the previous terminal and say so. A click or a chosen tab would still count as
moving on. At the least, a repeat of the same shortcut should not.

Possible cover: R-V4P1S and R-8E0C9 say that a key press counts as moving on and that a later result then moves no
focus. They do not discuss keys typed for the thing being opened. R-5NHH8 accepts an action "in the sub-second window
before the screen updates", which may cover a fast open on the user's own machine and does not cover a slower one. The
missing progress sign is a separate finding with a shared fix.

Confidence: confirmed from source for where the keys go and for the tab staying hidden; likely for how often it happens.
From the whole-product user-experience review; three reviewers reported it.
