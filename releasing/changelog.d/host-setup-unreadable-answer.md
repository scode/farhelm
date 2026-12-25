---
kind: fixed
---

When a host's answer to Farhelm's setup check can't be understood, for example because a login script there prints a
banner, the error now says what was wrong with the answer. Before, it said that the connection had closed.

The error doesn't name the login script. A very short banner can still be reported as a closed connection.
