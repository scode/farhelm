---
kind: fixed
---

In an Antigravity (ACP) session, the warning that a prompt "is back in the editor" after a dropped connection now goes
away once the prompt box no longer holds that prompt's text or attached files, or once you run `/clear`. It used to
stay over an empty prompt box, and into the cleared conversation, until you sent another prompt.

The bug shipped in v0.47.0. The same goes for the matching warnings about a prompt the agent's host did not take or one
taken back from the queue. When other prompts came back to the prompt history at the same time, the warning keeps
counting those instead of disappearing.
