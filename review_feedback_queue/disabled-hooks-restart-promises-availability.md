# With conversation hooks turned off on a host, Restart still promises to become available

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm's conversation hooks can be turned off on a host with an environment variable. Sessions there can then never be
restarted into their conversation. The greyed Restart button does not say so. It promises, for example, that Restart
becomes available once the user submits the first prompt, and asks for feedback if it does not. Users wait for something
that will not happen and then report a bug.

## Details

The switch is `FARHELM_AGENT_HOOKS` in the supervisor's environment, set to `none` or to a list that leaves the agent
out. `AgentHooks::silences` (`crates/farhelm-supervisor/src/agent_kind/mod.rs:3326-3343`) knows for each agent whether
its hook is off. The function that decides what Restart offers (`mod.rs:2478-2566`) does not take that into account and
answers "not captured". The app then shows the agent's normal timing
(`crates/gui/farhelm-gui/src/session_list/restart.rs:254-300`).

No notification is raised for a deliberate setting (`mod.rs:1040-1059`), which is reasonable. It leaves the Restart help
as the only place in the app that could give the reason. The person using the session may not be the one who configured
the host.

To verify, start a test supervisor with `FARHELM_AGENT_HOOKS=none`, start Codex, submit a prompt and hover over Restart.

Fix: carry a separate reason for these launches and say, for example: "Conversation tracking is turned off for Codex on
this host (FARHELM_AGENT_HOOKS), so Restart can't resume it." Leave out the invitation to send feedback.

Suggested bucket: other. It needs an uncommon, deliberate setting. Confidence: confirmed from source.

Possible cover: R-MN1BR excludes only the notification. R-1DHJ0 explains its words with Farhelm being unable to tell a
late report from one that never comes, and here Farhelm can tell. The guide's page on hook injection does say that
Restart is unavailable with hooks off.

Found by the whole-product user-experience review of the commit above, by reading source and rules; nothing was run.
