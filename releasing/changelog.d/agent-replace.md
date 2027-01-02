---
kind: added
---

An agent can now use `farhelm agent replace` to start a fresh session in another session's folder and managed checkout, then delete the old session. The old session's saved output is lost, and you can no longer use Restart on it to resume the conversation. Each replacement needs its own approval unless you've allowed the agent to manage those sessions without asking.

Without launch flags, Replace copies the old launch and applies the host's current folder trust setting. With launch flags or a template, it uses a new launch, including the new agent's default permissions if you leave them out. If a reply is lost, check the session list: treat the replacement as finished only if the old session is gone and the replacement is listed; otherwise stop and tell the user rather than retrying or deleting the old session.

A template used with `farhelm agent replace` can name the same folder through `~` or a symlink on the session host.

Farhelm's instructions tell agents to delete the old session after a replacement only when the command's own message says to. Context for curation: v0.49.0-rc.8 told them to delete it whenever it was still listed.
