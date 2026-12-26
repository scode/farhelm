# A failed New terminal quotes the session's internal ID and often gives no next step

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When a terminal tab cannot be opened, the red line on the session names that same session by a 36-character ID and
repeats itself: "Open tab: could not open a terminal tab for session <long ID>: ...". The useful part, for example that
the disk is full, comes last. When Farhelm cannot reach the agent's terminal, the line says that the "agent terminal
host cannot be read" and stops there. The user learns neither what is wrong in words they know nor whether to wait,
restart or update.

## Details

Bucket: `other`. The cause is in the text and nothing is lost.

Location: `crates/farhelm-supervisor/src/service/core/host_tabs.rs:850` and `:860` (`unwind_unstarted_tab`) for any
start that fails before the shell runs, a full disk included; and `open_tab` in `service/core.rs:15558-15578`, whose
refusals are "session <id> has no terminals to add a tab to; restart the session first" and "session <id>'s agent
terminal host cannot be read (<reason>), so no terminal tab can be opened beside it". The helm passes the text on
unchanged and the app puts "Open tab: " in front (`crates/gui/farhelm-gui/src/session_list/outcome.rs:85`).

For the unreadable agent terminal, + looks normal until it is pressed, because no recovery card covers that state. Some
of the reasons pass on their own: Farhelm retries them after a second and then less often (`Unavailability::may_pass`,
`crates/farhelm-supervisor/src/hosts/terminal.rs:633`). Others need a newer Farhelm. Only the case of a chat agent that
is still connecting says "try again shortly". For an unreadable chat agent, Stop, Restart and Delete already name a way
out (`service/core/direct_agents.rs`, `RefusedAction` and the refusal it feeds); New terminal does not.

Two ordinary failures are already worded well and stay outside this finding: a folder that has gone, and a shell that
dies at once.

How to verify: read the lines above. The exact error text on a full disk was not observed.

Fix: drop the session's ID and the repeated opening from what the user sees, lead with the cause, call it "this
session's agent", and add the next step: try again shortly for a cause that passes, or the advice that Stop and Restart
give for one that does not.

Possible cover: R-HHQBD specifies the refusal and not its words. R-0GZCQ asks for failures to surface. R-6GBV1 calls
terminal hosts an implementation detail. The plan `tab-closes-ask-and-report` makes New terminal unavailable, with a
reason, only while the recovery card applies, which is when the agent's terminal is gone and not when it is unreadable.

Confidence: confirmed from source, not executed; how often users reach the unreadable state is not known. From the
whole-product user-experience review.
