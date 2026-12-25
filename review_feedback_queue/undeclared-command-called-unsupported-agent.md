# A supported agent started as a plain command is called an agent Farhelm cannot resume

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user opens the Command tab, types `claude --model opus` and launches without touching "Agent type", which starts at
None. Later Restart is grey and says "Farhelm can't resume conversations for this agent, so Replace starts over".
Farhelm does support Claude. The user only had to choose the agent type. Because the message does not say so, they press
Replace, which repeats the same command and the same problem.

## Details

A command without an agent type is stored as a session of no known agent
(`crates/farhelm-proto/src/session_launch.rs:510-517`). The explanation is then the same one used for agents that have
no conversation tracking in Farhelm (`crates/gui/farhelm-gui/src/session_list/restart.rs:212-214`). Shells and sessions
from older versions get their own words just above (`:203-211`); commands do not. For a command that is not an agent,
such as a development server, the sentence speaks of an agent and conversations that do not exist.

In the launcher, the reason is given only in the hover help of the None choice (`launcher/view.rs`, near line 2461):
"Farhelm won't track or resume conversations for this command." The form shows nothing visible when the command begins
with the name of a known agent.

To verify, start a plain command from the Command tab, end it and read the help of the greyed Restart.

Fix: for a session started from a command without an agent type, say: "This command was started without an agent type,
so Farhelm didn't track a conversation. To run it with one, use Replace with... and choose the agent type." In the
launcher, show the consequence of None as visible text.

Suggested bucket: other. The wrong reason hides a simple setting that would help next time. Confidence: confirmed from
source.

Possible cover: R-Z3TQ4 (`CONTRACT/session-creation.md`) says Farhelm never reads the command to find out which agent it
runs, so it cannot name Claude here. It does not cover telling the user that the agent is unsupported.

Found by the whole-product user-experience review of the commit above, by reading source and rules; nothing was run.
