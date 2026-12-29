---
kind: changed
---

When an agent asks to stop a session, the approval card shows the session's status and open terminal tab count.
A summary above the answer buttons shows whether Stop will close all open tabs or refuse if any tab is open.

The answers pause briefly when those details change. If you approve while the card shows zero tabs, Farhelm refuses
to stop the session if any tab is open when it checks. Approval still covers a new main program that starts
while the request waits. The card now explains that a saved Always allow permission survives a refusal. A later Stop
it covers can close tabs without asking. Host settings explains which session actions each permission covers
and when Farhelm still asks.

In a short window, Page Up, Page Down, Home and End now scroll an approval card while one of its buttons has focus. If
scrolling hides that button, Enter or Space first brings it back into view instead of pressing it.
