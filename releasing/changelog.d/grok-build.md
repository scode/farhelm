---
kind: breaking
---

New Grok sessions require Grok Build 2.x. Farhelm refuses `--agent grok`, so scripts need `--agent grok-build`.

Running sessions stay attached as **Grok (old)**, but Restart is unavailable because Farhelm can't verify that the
saved command will reopen the same conversation with the same permissions.

You can switch to 2.x with `grok update --channel unified` on the host running Grok. Templates that specify old Grok
need an edit before you can use them again. If you registered a custom agent called `grok-build`, it remains available
in the app, but scripts that use `--agent grok-build` now start the built-in agent.

If Grok shows a lookup error on Restart, it can open a new conversation. Continuing there makes Restart follow the new
conversation. You can reopen the original in Grok.
