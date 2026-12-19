---
kind: fixed
---

In an Antigravity (ACP) session, the warning that a prompt "is back in the editor" after a dropped connection now goes
away once the prompt box no longer holds that prompt's text or attached files, including when you run `/model` or
`/effort` in its place. It also goes away when you run `/clear` or the agent closes and the prompt box disappears.

The bug shipped in v0.47.0. The same goes for the matching warnings about a prompt the agent's host did not take or one
taken back from the queue. When other prompts came back to the prompt history at the same time, the warning keeps
counting those instead of disappearing. Once the prompt box is gone, the count no longer suggests pressing Up.

Three unreleased PRs built this fix. The second added the `/model` and `/effort` case (the warning stays while the
prompt's attached files remain) and clearing the warning when pasting over a command recalled from the prompt history
with Up. The third covers exit, Stop, setup failure and loss of the agent's session, even with a kept draft. Replacing
the whole text in one step (Select All, then typing or pasting) can still leave the warning until the prompt box
empties, a prompt or command clears the warning, or the box disappears when the agent closes.
