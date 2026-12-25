---
kind: fixed
---

A session you unmark just before pressing Delete, Stop or Restart/Replace for the marked sessions is now always left
out. Before, if the app was too busy to redraw between the two clicks, the action still included that session, and
Delete could remove it without asking.

Context: found by code review and not reported by a user. Only the way the Linux app collects clicks was read to
confirm that both can arrive before a redraw; the Mac was not checked. (Plan `menus-act-on-what-you-chose`.)
