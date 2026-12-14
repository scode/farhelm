---
kind: fixed
---

A Command template can no longer be saved declaring Antigravity (ACP), Bash or Zsh as its agent type. These can never
run as a command launch, so such a template was refused every time it was applied. **Templates** now shows why on the
agent type and keeps the template from saving until you choose another agent type, and `farhelm agent template create`
and `edit` refuse the request before asking you to approve it.

Context for curation: a template saved this way before the fix still loads, and its editor now offers **Delete
permanently** (no Undo) instead of **Delete**, as for any stored template that fails the save check. Choosing another
agent type and saving repairs it. Switching it back to Agent also works once its command fields are removed; until
they are, Save names the agent type rather than those fields. The desktop editor already refused Bash and Zsh on a
Command template; the new case there is Antigravity (ACP) after switching an Agent template to Command.
