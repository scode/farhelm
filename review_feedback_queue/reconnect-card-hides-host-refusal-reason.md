# The reconnect card promises a reconnect that a host has refused for good, and never says why an open terminal was cut off

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When a host refuses to open a session's terminal, the card gives the reason, but its other words go on promising that
the terminal will reconnect once the connection is back. For some reasons that never happens, and the card doesn't say
what would help. A terminal that was already open and is cut off with a reason doesn't show it at all, not even when the
reason warns that typed input may be lost.

## Details

Bucket: `other`, where triage put this finding; the reviewers suggested `high`. The part that was triaged is fixed: the
card now shows why the last attempt was refused. The rest is what later reviews added, and is not triaged.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Seven reviewers reported the
defect independently. Confirmed from source, not reproduced.

First, a terminal that was already attached loses its reason. `refusal_reason`
(`crates/farhelm-helm-client/src/terminal.rs`) gives the card a reason only for an attempt that never attached. One
reason of the other kind matters to someone who was typing: the supervisor says that the connection to the terminal
ended before it confirmed the input, "so some of it may be lost"
(`crates/farhelm-supervisor/src/service/grid_stream.rs`). The user never sees that, and the reconnected terminal gives
no hint that a line may be missing.

Second, the card's own words stay false for lasting reasons. It says "It will reconnect automatically once the
connection is back" (`RECONNECT_EXPLANATION`, `crates/gui/farhelm-gui/src/terminal/chrome.rs`), and its probing line
says "it will reconnect automatically when back online" (`reconnect_line`, same file), while the host is connected and
other sessions on it work. The supervisor tells reasons that can pass from those that won't until it restarts
(`may_pass`, `crates/farhelm-supervisor/src/hosts/terminal.rs`; `host_attach_refusal`,
`crates/farhelm-supervisor/src/service/handlers.rs`). A reason line below a promise that contradicts it leaves the user
to pick. Changing the heading and the explanation needs a flag in the protocol: the notice's code is `other` and
`tab_unavailable` is false for the agent's terminal by rule (R-2VD3M).

Lasting reasons are another protocol version, snapshot format or tag, an unreadable launch record (R-HVSQB), or another
process on the host's socket.

Third, the user isn't told the way out. In this state the session's row shows neither a status nor a reason
(`crates/farhelm-supervisor/src/service/status.rs`; `crates/gui/farhelm-gui/src/session_list/status.rs`), and Stop and
Restart are refused, while Delete with no tabs open can work (R-NNGTQ). R-YP71A asks a message like this to say what can
help.

A directly integrated agent's chat has the same two gaps. Some of its refusals are final: its saved state was written by
a newer Farhelm or can't be read, or the process at its socket can't be used. The supervisor then stops trying (the
`Ended::Unusable` arm of `run`, `crates/farhelm-supervisor/src/direct_agent/runtime.rs`) and refuses each attach with
"the agent's host cannot be read (…)", without the "attach again shortly" of a passing refusal (`unserved_link`, same
file). Stop, Restart and Delete already word a remedy for the same states: "update Farhelm on this host to use it, or
delete the session" (`stopped_direct_refusal`, `crates/farhelm-supervisor/src/service/core/direct_agents.rs`). The
refusal could carry the same one.

The wording of the reasons themselves is a separate finding, `shell-tab-band-misdescribes-lost-terminal.md`. There,
"host" means the small process that holds the terminal, and a user reads it as their machine.

R-48MNQ (`CONTRACT/session-view.md`) fixes the card's heading, also for an attempt that the host refused, so another
heading changes that rule. An unreachable host has a card of its own, so this one shows while the helm can reach the
host, or for a moment after it stopped.
