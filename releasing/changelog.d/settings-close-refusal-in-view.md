---
kind: fixed
---

When Settings stays open because a close met a refused save or a credential that missed hosts, it now scrolls to the
reason instead of showing the page from the top. Before, in a short Settings window, a refused switch, choice or field
low on its page (Checkouts' "Keep a checkout ready for faster launches" switch or its command field, Notifications'
announcements switch, or the choice of how terminal web links open, say) or the list of hosts a replaced credential
missed could be out of view, so Close or Escape looked like it did nothing. A refused Sounds switch on Notifications no
longer scrolls the page to an older notification error at its bottom.

When a credential save made while closing missed hosts, keyboard focus no longer moves to that list's Add button, since
that would scroll the list of missed hosts away. It stays where it was, or moves to Settings' Close button when it was
in the credential editor, unless, while the close was under way, you pressed a key or clicked anything other than Close,
Escape or the question's Save. A credential's own Save outside a close still moves focus to Add.
