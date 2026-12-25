# One click on Stop ends an agent in the middle of its work

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent is twenty minutes into a task, with no terminal tabs open. The user means to press the larger-text button
beside Stop, or picks the wrong line in the session's menu, or thinks that Stop only interrupts the current turn. The
agent ends at once, together with every process it started, such as a build or a development server. In a shell session
the running command is gone for good.

Restart of the same agent asks first, although it resumes the conversation. So does Stop when an idle terminal tab is
open. A user who has met those questions expects one here.

## Details

Bucket: `highest`, uncertain. Running work ends on one unconfirmed click, and the bucket rules name lost processes. The
conversation can often be resumed with Restart, but not the interrupted turn, the processes, or a command that ran in a
shell session. An agent whose conversation Farhelm did not capture cannot be resumed at all. The queue kept the equally
well labelled one-click Delete of a credential in `highest` until it was fixed (`credential-delete-asks-nothing.md`, in
`TRIAGE_OUTCOMES_ARCHIVE.md`). The argument for `high` is that the control says that it ends the agent and its
processes, so the harm does not go beyond what the user pressed and needs a slip or a wrong expectation.

`asks` (`crates/gui/farhelm-gui/src/session_list/stop.rs:102`) is true only when the row lists terminal tabs. The module
documentation says that Stop asks "never just because the agent is alive ... as in the old app". Restart asks when the
agent reads working (`crates/gui/farhelm-gui/src/session_list/restart.rs:383`). Stop and suspend, the only stop control
of a sandbox session, behaves like Stop: its activity check leaves out the clicked session's own work
(`crates/gui/farhelm-gui/src/session_list/environment.rs:505`). Plain Suspend in the same state asks, though it loses
nothing.

Rules: R-94YRK (`CONTRACT/sessions-lifecycle.md`) specifies the question about tabs and says nothing about a working
agent without tabs. R-N0VYH (`CONTRACT/environments-sandbox-sessions.md`) exempts the clicked session's work. Neither
gives a reason. R-ZHVGQ (`CONTRACT/sessions-restart.md`) explains why Restart asks only about a working agent: "a prompt
shown on every live agent gets clicked through unread". That reason supports asking here in the same case. R-0CP42 has
the setting's help name Stop among the questions that Skip session confirmations skips.

Fix: ask while the agent reads working, by Restart's rule, under the same Skip session confirmations switch. The wording
"Stop the agent?" already exists in `consequence` (`stop.rs:123`). A shell needs a decision of its own, because its
status says less about a running command. This changes specified behavior, so it is the maintainer's call.

Verify: `stop_asks_only_about_tabs_and_carries_what_its_row_showed` pins the present rule.

Confidence: confirmed from source and tests; nothing was run. Found in the whole-product user-experience review.

The marked bar does the same to every marked session at one press (`DrawnAction::capture`,
`crates/gui/farhelm-gui/src/session_list/bulk.rs:975-1015`). Nothing says how many agents were working, and the Stops
that still wait their turn cannot be called back. In the same bar, Suspend and Stop and suspend first check for working
agents and ask when they find one.

When any marked agent is working, ask once and say how many, for example "Stop 8 sessions? 3 are working." The existing
bulk question already lists each session with its status. R-BTHWQ says that a bulk action asks once if any target
normally asks, so it follows the rule chosen for a single session.
