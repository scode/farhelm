---
kind: fixed
---

A group's menu in the sidebar now closes if its choices change while it is open. Before, when the group below
disappeared just as you went to click Move down, Ungroup took its place, and your click dissolved the group without
asking. Its sessions were not affected.

Context: the same change as for a session's menu (`session-menu-closes-when-it-changes.md`), and the two may read better
as one entry. Found by code review and not reported by a user. (Plan `menus-act-on-what-you-chose`.)
