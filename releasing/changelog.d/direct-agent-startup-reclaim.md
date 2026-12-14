---
kind: fixed
---

When the supervisor starts, its cleanup of leftover directly integrated agents is safer and more thorough. It no longer
touches an agent whose interrupted Restart cleanup is being finished at the same moment, it now clears the leftover
records of an agent whose session is no longer in the database once that agent has ended, and a stuck or failing
cleanup can no longer delay or stop the supervisor's start. A Restart now also refuses, rather than going ahead, when a
record of an earlier run of the agent was written by a newer Farhelm or is damaged, since that run may still be going.

The leftover records were harmless on their own but kept a forgotten session's name around at every start. The Restart
refusal names the record it could not read and says to try again; Delete refuses such a record too, so when a newer
Farhelm wrote it, updating Farhelm on that machine is the way out.
