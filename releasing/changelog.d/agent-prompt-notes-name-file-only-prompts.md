---
kind: fixed
---

In an Antigravity (ACP) session, the warnings about a prompt that never reached the agent or whose delivery is
uncertain after `/clear` now name a prompt of attached files alone by its file (or say how many files it had), and a
prompt that starts with a blank line by its first words. They used to end with nothing after the colon or dash. The
`sending…` and `queued` rows above the prompt box name such prompts the same way.

The bug shipped in v0.47.0. The warnings covered are the ones shown when the agent exits, fails to start or loses its
connection with a prompt still on its way, when a restart replaces the run, when a prompt comes back while the prompt
box already holds a draft, and when a reconnect cannot tell whether a prompt sent before `/clear` went.
