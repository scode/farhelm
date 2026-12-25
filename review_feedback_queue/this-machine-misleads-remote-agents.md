# For an agent on a remote host, "this machine" names the user's desktop

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user is in a session on a remote host and asks the agent to start something "on this machine", meaning that host.
Farhelm's list of hosts has an entry named exactly "this machine", but it is the computer that runs the Farhelm app. The
agent can take that name literally. The approval card then says "this machine" too, which the user reads as what they
asked for. The session starts on the wrong computer, or is refused there because the folder does not exist.

## Details

The listing copies the registry's display name for every caller (`agent_host`,
`crates/farhelm-helm/src/agent_requests.rs:5221-5234`), and `resolve_host` (1859-1899) matches it exactly, whoever asks.
The app shows "Local (this machine)" elsewhere (`crates/gui/farhelm-gui/src/hosts/identity.rs:26-29`, `107-113`), but
the launch card prints the name as the helm sent it (`crates/gui/farhelm-gui/src/approvals/model.rs:467`).

The table marks the caller's own host with `*`, and the manual explains that mark. It never says what "this machine" is,
and uses the phrase itself without explanation: "You cannot remove this machine or your own host"
(`crates/farhelm/src/agent_instructions.rs:279`).

Fix: say in the manual and beside the table that "this machine" is the computer running the Farhelm app and that `*` is
where the agent runs. Use the app's "Local (this machine)" on cards.

Suggested bucket: `other`, because the missing folder or the `*` usually catches it.

Confidence: likely. The names, the card and the missing explanation are confirmed from source. That an agent takes the
name literally is a judgement.

Possible cover: R-93YW1 makes the display name the selector and does not address this name. The queue item
`local-host-named-two-ways.md` is about surfaces in the app. `approval-cards-name-local-host-differently.md` asks for
"Local (this machine)" on the cards, for a request from the user's own computer and for hosts named in a request. It
keeps the helm's name for agents, so the list and the manual remain open here.

This came from the whole-product user-experience review. It was read in the source, not run. The behavior is unchanged
on main at `f3cacd97a`, where some lines have moved.
