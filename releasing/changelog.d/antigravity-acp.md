---
kind: added
---

Experimental: you can now launch Antigravity through the Agent Client Protocol, as the new **Antigravity (ACP)** agent
type beside the existing terminal mode, with its own terminal-styled view, permission questions answered in the
session, and exact Waiting status. It is labeled experimental wherever it appears; the ordinary Antigravity terminal
mode is unchanged.

This is the plan's release note (`directly-integrated-harnesses-acp`), drafted with the protocol, helm and CLI PR, which
adds the agent type: the agent type, its launch rules and the protocol messages its view will use. The supervisor PR
then made a supervisor run it: the agent runs in a process of Farhelm's own on the session's host, so a turn and a
pending permission question survive the supervisor restarting or updating, and Restart, Restart with (a conversation you
name included), Stop and Delete work as for other agents. Later PRs of the same plan complete the feature (the desktop
view, the docs) and will edit this fragment, so the curator should read it against the whole plan's merged state.

Caveat: an Antigravity (ACP) session has no terminal of its own, so a managed checkout's clone or spare update for it
cannot ask for credentials; one that needs them fails instead of prompting. Shell tabs in the session are ordinary
terminals.

Caveat: when an Antigravity (ACP) session fails after its agent started, it shows error and its agent may stay
running, idle, until you stop, restart, replace or delete the session. Such a session blocks a host's Uninstall in the
desktop app even after you stop it; delete it first.

Caveat: a Guarded Antigravity (ACP) launch relies on the agent's own asking mode. If the agent offers none or refuses
to switch to it, the session does not start: its initial prompt is not sent, and the error names the mode the agent is
in, which is the mode a YOLO launch runs it in.

Caveat: Restart of an Antigravity (ACP) session only ever continues its conversation. If the agent cannot resume or load
it, the restart fails with an error, keeps the transcript, and opens no new conversation; Replace starts the session
over. An agent that can neither resume nor load conversations is not offered Restart for the conversations it opens.
When a session's agent turns out to be one (after Restart with such a launch, say), Restart is no longer offered, but
the session keeps its conversation: Restart with a launch whose agent can continue it, naming the conversation (the
failed Restart's error gives its ID, unless that Restart named another conversation), continues it.

The desktop view (PR 4) draws the session as a transcript with a prompt editor: prompts typed while the agent works
wait in a local queue; a permission question shows the whole command or diff and is answered with its buttons, with
`y`, `a`, `n` or a digit while the editor is empty, or with Alt and a digit while a draft is typed; files and images
pasted or dropped in upload to the host and ride the next prompt as removable chips; Up and Down recall earlier
prompts; a drag across rows copies them as shown; web addresses open on click (in the Mac app, hovering a remote
session's `localhost` address says whose port it is, and the transcript offers no tunnel for it); file paths offer the
same checked download and copy as a path printed in a terminal. The transcript and the editor follow the terminal text
size, and the transcript is a tab stop you can scroll with the keyboard.

From `farhelm agent`, the agent type is `--agent antigravity-acp`; it accepts `--prompt` and `--conversation` and cannot
be the declared agent type of a `--command` launch.

Caveat: `antigravity-acp` is now a reserved agent name. A custom agent registered with the ID `antigravity-acp` before
this release keeps its sessions, saved templates and launcher entry and can still be edited, but
`--agent antigravity-acp` now starts the new built-in agent type instead of it, and `farhelm agent agents` may list
both; register it again under another ID to reach it from the agent CLI.

The protocol, helm and CLI PR bumps the protocol (to 97), and the supervisor PR the supervisor's database schema (to
41): report both for release testing, with no public remote-hosts entry.
