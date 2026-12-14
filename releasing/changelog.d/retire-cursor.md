---
kind: breaking
---

Farhelm no longer offers Cursor for new sessions because
[Cursor is part of Grok Build](https://grok.com/news/cursor-is-now-grok-build). Running sessions stay open, but you’ll
need to choose another agent in “Replace with…”, in Cursor templates and in scripts that use `--agent cursor`.

Commands that run `cursor-agent` still work if they don’t declare Cursor as their agent type; one that runs on its own
also has to drop `{farhelm_args}` and any resume command, which need a declared agent type. Farhelm keeps saved
templates and their shortcuts so you can edit them.

When you restart or replace several marked sessions at once, a Cursor or old Grok session, or one from an older Farhelm,
whose sandbox or container is suspended or stopped points you to Replace with instead of asking you to resume the
environment first.

In Clone and Replace with of a Cursor or old Grok session, a template that sets an initial prompt is refused until you
choose another agent, so the prompt can't be sent without being shown.
