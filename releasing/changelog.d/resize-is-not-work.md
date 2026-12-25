---
kind: fixed
---

Opening an idle session or resizing its window could make it look busy: it showed as running for a moment, moved to the
front of its group, said it was active just now and could turn unread. That no longer happens. It affected shells and
agents whose screens Farhelm does not recognize, such as Grok, Pi, Goose and Cursor.

Context for curation: when such a session starts work within a few seconds of a resize, its running status appears a few
seconds later than before, and work that also ends within that time is not noticed.
