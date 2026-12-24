---
kind: fixed
---

In a direct agent session, a click in the slash-command menu no longer runs a command you did not aim at when the menu
changes just before you click. If the agent withdrew a command and you pressed a key at that moment, Farhelm's `/clear`
could end up under the pointer before the screen showed it there, and the click then discarded your queued prompts and
started a new conversation. Such a click now does nothing.

The same goes for a menu that has just scrolled or moved. Click again once the change is on screen. When the whole menu
has moved, for example because the agent finished a turn, clicks count again after 0.4 seconds.

Context: this is about Antigravity (ACP) sessions, which v0.47.0 shipped as experimental, and the bug shipped in
v0.47.0. The plan expected no release note; this entry is here because it changes what users see. (Plan
`slash-menu-click-unshown-frame`.)
