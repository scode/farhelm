---
kind: fixed
---

You can delete or replace a session whose terminal has stopped responding, even after Farhelm has tried and failed to
reconnect to it. Before, the desktop app refused from then on.

This holds for sessions with no open shell tabs. Delete still refuses when a shell tab can't be read, or when Farhelm
restarted and never reached the terminal's process. The plan's release note entry said no release note was needed.

In a rarer case, Delete could also act on the wrong process. If a different terminal had taken over the session's address
after the failed reconnect, Delete looked at that one instead, and could refuse, or end it and leave the original
running. It now ends the process Farhelm first connected to and leaves the other one alone. If that other terminal is one
of the session's own shell tabs, its shell keeps running after the session is gone.
