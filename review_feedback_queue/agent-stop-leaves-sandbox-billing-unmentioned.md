# An agent's stop of a sandbox session does not say that the sandbox keeps running and billing

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user finishes for the day and tells an agent to stop their sandbox session. The card says that the session's agent
will be stopped, and the agent reports "stopped". The sandbox itself keeps running and costing money until the idle
timer suspends it, after 30 minutes by default. A user who turned the timer off keeps paying while Farhelm stays
connected. In the app the same session offers only "Stop and suspend".

## Details

The stop arm (`crates/farhelm-helm/src/agent_requests.rs:625-675`) stops any admitted target. The card's title and facts
(`crates/gui/farhelm-gui/src/approvals/model.rs:248-252` and `563-565`) and the command's output
(`crates/farhelm/src/main.rs:2818-2829`) do not mention the sandbox. Neither does the manual's paragraph on stop
(`crates/farhelm/src/agent_instructions.rs:118-122`).

Fix: for such a target, say on the card, in the reply and in the manual that the sandbox keeps running and billing until
it is suspended.

Suggested bucket: `other`, because the default timer limits the cost.

Confidence: confirmed from source.

Possible cover: R-5Y41Z (`CONTRACT/environments-sandbox-sessions.md`) says that an agent's stop of one session keeps
plain Stop, and gives the reason for the app's change: "Plain Stop would leave the sandbox running and billing." It
specifies the action, not the silence. R-AM9XZ describes the timer.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
