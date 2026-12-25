---
kind: fixed
---

If a chat session failed to start and Farhelm can't tell whether its agent ended, a Stop sent while the app showed the
agent as ended is now refused with the reason. It used to go ahead.

No case is known in which an agent that still worked was stopped this way.
