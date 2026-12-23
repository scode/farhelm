---
kind: fixed
---

- With **Skip session confirmations** on, replacing several sessions at once no longer deletes an Antigravity (ACP)
  session that shows a launch error while its agent is still starting. Farhelm keeps the original and asks you to try
  again, since the agent could still begin a conversation that would be lost. Replacing that session on its own still
  works.
- When Restart is refused because the background process it found belongs to another run, the message no longer leaves
  out that deleting the session is blocked too if it shows Error.

With confirmations on, the app already left such a session out of the replacement. Both problems were found in code
review; no report of either is known.
