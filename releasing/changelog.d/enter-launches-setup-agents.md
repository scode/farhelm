---
kind: fixed
---

In the session launcher, pressing Enter on Grok Build 2.x or Antigravity (TUI) now launches, as it does on any other
agent. The press was ignored while Farhelm checked whether to offer Restart setup, and Launch did nothing then either.

If the setup offer opens, it still decides. A change made in that moment cancels the launch, and the launcher says so.
With Replace with, the same press confirms that the old session is deleted, as for other agents.

Pressing Enter on a recent setup that can't be used now also ends an earlier launch that is still waiting for its checkout
folder. Before, that launch could still start after the launcher had refused the later press.
