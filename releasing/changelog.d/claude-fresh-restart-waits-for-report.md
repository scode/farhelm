---
kind: fixed
---

After **Restart** starts a Claude Code session fresh because Claude had saved nothing, **Restart** now stays unavailable
until the new Claude reports its conversation. Before, a new Claude that never reported (its conversation hook turned
off, say) left **Restart** pointing at the old, never-saved conversation, so each later **Restart** started yet another
blank Claude and silently dropped the conversation you had been working in.

Context for curation: a new Claude whose hook works reports as it starts, so **Restart** comes back almost at once.
Because the session now holds no conversation until that report, Farhelm's warning that an agent's conversation hook
has not reported can now fire for a fresh run whose hook stays silent, which the old behavior suppressed. A rare case;
probably only the folded full list.
