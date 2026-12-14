---
kind: fixed
---

In a direct agent session, Enter in the slash-command menu no longer runs the menu's default command while that row is
scrolled out of view. Before, typing `/` and scrolling a long command list with the mouse wheel left Farhelm's `/clear`
highlighted off screen, and Enter ran it, discarding the prompts waiting behind it without anything on screen saying
that was about to happen.

Now Enter runs the default only once you have seen it highlighted on screen; otherwise it scrolls the default back
into view if needed and does nothing else, and a second Enter runs it. A command you moved to with
the arrow keys still runs on Enter even when you have scrolled it out of view, since you chose it yourself.
