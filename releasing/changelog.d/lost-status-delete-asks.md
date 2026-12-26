---
kind: changed
---

Deleting or replacing a session whose status Farhelm has permanently lost now always asks first, even with "Skip session confirmations" on. Its agent may still be running.

This includes Delete and Restart/Replace of marked sessions. Restart alone doesn't ask about lost status. With confirmations on, Restart/Replace still leaves out such a session if it would need replacing. A session waiting for its first status after an update or a restart behaves as before.
