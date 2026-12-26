---
kind: fixed
---

In chat, sending another prompt while the agent is working leaves the earlier turn's counts in place without
`Turn complete` or a completion time. Tools still running stay active and show their results in place, even after a
reconnect.

`Turn complete` disappears whenever a prompt comes right after a turn, even if that turn came to nothing. Turns saved
before the update still show their recorded times. A thought still in progress also keeps saying `Thinking` when an
ordinary notice appears below it.

(Findings `overtaken-prompt-shows-turn-complete` and `notice-mid-thought-ends-thinking-label`, plan
`direct-transcript-reads-right`.)
