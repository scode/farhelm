---
kind: fixed
---

A click on a slash-command menu row that lands just as the session reconnects no longer runs that command against the
reconnected session before you have seen it. Before, clicking `/clear` in that moment could clear the conversation the
reconnect had just brought back; now such a click does nothing, with no message, the same as other clicks on something
no longer on screen, and a click once the menu is shown again works as usual. The window is short: a reconnect that
completes just before the click, before the screen shows the reconnected conversation, or a press held while the session
reconnects.

This fixes Antigravity (ACP) sessions, which v0.47.0 shipped as experimental, and the bug shipped in v0.47.0. The PR
wrote it as curator context in that feature's fragment; the landing moved it into a fragment of its own because the
v0.47.0 release had already used up that one. (Plan `direct-agent-clear-recovery`.) A key pressed between the
reconnect and the click could still let the click through until plan `slash-click-reconnect-presentation` closed that
gap too, so the entry covers both changes. That plan expected no release note of its own.
