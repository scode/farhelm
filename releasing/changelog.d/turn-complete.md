---
kind: fixed
---

In the Farhelm interface, a prompt that you follow up while the agent is still working on it no longer says
`Turn complete`. The line is gone whenever another prompt comes right after a turn, even if that turn came to nothing.
A thought still in progress also keeps saying `Thinking` when an ordinary notice appears below it.

(Findings `overtaken-prompt-shows-turn-complete` and `notice-mid-thought-ends-thinking-label`, plan
`direct-transcript-reads-right`.)
