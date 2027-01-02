# Grok Build sessions can show as waiting

- The Grok guide (`docs/agents/grok.md`) says that approval prompts and questions do not show as waiting, and that status
  only follows changing output. Neither is true for Grok Build 2.x any more (R-R817Q, R-E7RV8).
- Easy to miss: it does not depend on the Grok hook setting. Folder trust, approvals, questions and plan approvals all
  count.
- A background command that outlives its turn keeps the session running, not idle.
- Old Grok 1.x sessions and command launches that don't declare Grok Build keep the old behavior.
- Check any page that lists which agents trigger waiting sounds or ntfy alerts.
