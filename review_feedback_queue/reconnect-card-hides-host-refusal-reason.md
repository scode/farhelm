# The reconnect card gives no remedy for a lasting refusal

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The card explains why the host refused a connection. When retrying cannot help, it still offers another attempt and
leaves the user to work out what to do.

## Details

Bucket: `other`, where triage put this finding; the reviewers suggested `high`. The part that was triaged is fixed: the
card now shows why the last attempt was refused. The rest is what later reviews added, and is not triaged.

From the whole-product user-experience review at a81241ccde7526f6b3020e5624c9e9c6accffef9. Seven reviewers reported the
defect independently. Confirmed from source, not reproduced.

The card says "Farhelm will keep trying automatically." (`RECONNECT_EXPLANATION`,
`crates/gui/farhelm-gui/src/terminal/chrome.rs`). That is true even when every attempt will fail. The supervisor
distinguishes reasons that can pass from those that last until it restarts (`may_pass`,
`crates/farhelm-supervisor/src/hosts/terminal.rs`; `host_attach_refusal`,
`crates/farhelm-supervisor/src/service/handlers.rs`). The card cannot tell them apart. The notice code is `other` and
`tab_unavailable` is false for the agent's terminal by rule (R-2VD3M).

Lasting reasons are another protocol version, snapshot format or tag, an unreadable launch record (R-HVSQB), or another
process on the host's socket.

The user isn't told the way out. In this state the session's row shows neither a status nor a reason
(`crates/farhelm-supervisor/src/service/status.rs`; `crates/gui/farhelm-gui/src/session_list/status.rs`), and Stop and
Restart are refused, while Delete with no tabs open can work (R-NNGTQ). R-YP71A asks a message like this to say what can
help.

A directly integrated agent's chat has the same problem. Some of its refusals are final: its saved state was written by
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
