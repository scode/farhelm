---
title: Existing Cursor sessions
description: Farhelm no longer starts new Cursor sessions; how existing Cursor sessions behave and how to move on.
---

Farhelm no longer offers Cursor as an agent for new sessions or custom-command declarations. Existing Cursor sessions
stay readable in your [session list](/docs/using/session-list/) without conversion, and recent setups for Cursor are
hidden.

## What happens to existing sessions and templates

- Running Cursor sessions keep running until you stop or delete them, with generic activity status (**running** while
  output changes, **idle** when quiet).
- **Restart**, **Restart with**, and plain **Replace** are unavailable for Cursor sessions.
- If a Cursor session was interrupted, Farhelm offers **Replace with…** and **Delete**.
- Saved templates that select or declare Cursor stay readable in [Templates](/docs/using/launch-templates/), but cannot
  be saved or applied until you change or remove the Cursor choice.

## Start another session

To keep working in the same folder, use **Replace with…** (to replace the session in place) or **Clone** (to start a new
session alongside it). Both open the [session launcher](/docs/using/start-a-session/) with the folder and saved choices
pre-filled so you can pick another agent from [Agents](/docs/agents/) or switch to a command before launching.

If you still want to run `cursor-agent` inside Farhelm, launch it as an ordinary
[custom command](/docs/agents/custom-commands/) without declaring Cursor as its agent, or register it as a
[custom agent](/docs/agents/custom-agents/).

Next: see [Agents](/docs/agents/), [Custom commands](/docs/agents/custom-commands/), or
[Custom agents](/docs/agents/custom-agents/).
