---
kind: fixed
---

A session's menu in the sidebar now closes if its choices change while it is open. Before, when an agent finished by
itself just as you went to click Stop, Delete could move under the pointer, and an ended session with nothing else open
was deleted without a question. If Farhelm had made its checkout and no other session used it, the checkout went to the
trash.

The menu also closes when an item changes its name or the text under it, for example when Mark read becomes Mark unread,
and when a longer or shorter title moves the choices. It stays open through other updates.

Context: found by code review and not reported by a user. A test of the menu's layout shows Delete moving over the lower
half of where Stop was, when the menu fits below its button; nobody saw it happen in the app. (Plan
`menus-act-on-what-you-chose`.)
