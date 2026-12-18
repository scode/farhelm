---
kind: fixed
---

In an Antigravity (ACP) session, the warning that a prompt "is back in the editor" after a dropped connection now goes
away once the prompt box no longer holds that prompt's text or attached files, including when you run `/model` or
`/effort` in its place, or once you run `/clear`. It used to stay over an empty prompt box, and into the cleared
conversation, until you sent another prompt.

The bug shipped in v0.47.0. The same goes for the matching warnings about a prompt the agent's host did not take or one
taken back from the queue. When other prompts came back to the prompt history at the same time, the warning keeps
counting those instead of disappearing.

Context for curation: two unreleased PRs built this. The second added the `/model` and `/effort` case (the warning
stays while the prompt's attached files remain) and clearing the warning when pasting over a command recalled from the
prompt history with Up. Replacing the returned prompt's whole text with other text in one step (Select All, then typing
or pasting) still leaves the warning until the prompt box is emptied; that limitation was accepted.
