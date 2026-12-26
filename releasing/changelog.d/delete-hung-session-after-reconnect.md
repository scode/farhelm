---
kind: fixed
---

You can delete or replace a session whose terminal has stopped responding, even after Farhelm has tried and failed to
reconnect to it. Before, the desktop app refused from then on.

This covers a session shown with no open shell tabs. If Farhelm can't rule out an open tab, or restarted and never
reached the main terminal's process, that Delete is still refused.

In a rarer case, Delete could also act on the wrong process. If a different terminal had taken over the session's address
after the failed reconnect, Delete looked at that one instead, and could refuse, or end it and leave the original
running. It now ends the process Farhelm first connected to and leaves the other one alone. If that other terminal is one
of the session's own shell tabs, its shell keeps running after the session is gone.
