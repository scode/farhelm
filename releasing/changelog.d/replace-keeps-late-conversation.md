---
kind: fixed
---

- Replacing several sessions at once no longer deletes an Antigravity (ACP) session that could still be resumed, when its
  agent named its conversation just as it exited. Farhelm now refuses to replace an ended Antigravity (ACP) session
  together with others whenever it hasn't saved the last conversation the agent named. You can still replace that session
  on its own, which gives up the conversation.

The window was a fraction of a second between separate reads of the agent's state, found in code review; no report of it
happening is known. The refusal is wider than that window: it doesn't depend on the timing. A conversation started by
`/clear` that was never saved ends with its host and is not a reason to refuse. Replace on a single session is unchanged.
