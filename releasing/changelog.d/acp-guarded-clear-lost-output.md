---
kind: fixed
---

If a Guarded Antigravity (ACP) session loses some of the agent's output at any point while `/clear` is setting up the new
conversation, the session now shows an error, takes no more prompts and drops the ones waiting for that conversation.
Before, it could send them after the agent had left Guarded, if the lost output was what said so.

This is a rare case: it needs more output than Farhelm keeps, or a single answer over 4 MiB, in the moment `/clear` takes
to finish. No real agent is known to have hit it. If the output is lost before the agent opens the new conversation, the
old one still goes on with a warning. The plan (`guarded-clear-gap-fail-closed`) called for no release note.
