---
kind: changed
---

Restart/Replace on marked sessions now asks once before it closes open terminal tabs. The question lists every session and says whether it restarts or is replaced, and what that ends. With session confirmations on, sessions with open tabs used to be left out; now they are included once you confirm. With "Skip session confirmations" on, their tabs used to close without asking.

Context, not part of the entry: a session that would be replaced also brings up the question if Farhelm has permanently lost its status. Restarted sessions keep their tabs and never cause the question. With confirmations on, a session whose agent may still be running is still left out and points to its own Replace.
