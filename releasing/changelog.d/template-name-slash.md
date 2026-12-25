---
kind: fixed
---

A new template name can no longer contain `/` or `\`, and the editor, **Save as template** and the agent's
`template create` command now say so. Before, the app failed with an error about a command path that didn't mention the
name, while an agent could create such a template.

A template already stored under such a name, by an agent or an import, can now be changed, renamed and deleted in
the app, with Undo. Before, the app could do none of these, and renaming one left the old copy behind.
