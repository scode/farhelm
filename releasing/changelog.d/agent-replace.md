---
kind: added
---

An agent can now use `farhelm agent replace` to start a fresh session in another session's folder and managed checkout, then delete the old session. The old session's saved output is lost, and you can no longer use Restart on it to resume the conversation. Each replacement needs its own approval unless you've allowed the agent to manage those sessions without asking.

Without launch flags, Replace copies the old launch and applies the host's current folder trust setting. With launch flags or a template, it uses a new launch, including the new agent's default permissions if you leave them out. If you lose the reply, check the session list before trying again. The new session can exist even if the old one is still there.
