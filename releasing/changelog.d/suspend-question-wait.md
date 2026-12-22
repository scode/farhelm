---
kind: fixed
---

Pressing Enter just as the **Suspend** or **Stop and suspend** question for a session opened no longer confirms it before
you can read it, which could freeze its sandbox or container, or stop the agent and close its terminal tabs. The question
now starts on **Cancel**, and confirms only once it is on screen.

The question opens after Farhelm checks what is running, so a key meant for something else could land on it. Suspending a
host from Hosts already started on **Cancel**, but a click or a Tab and Enter could still confirm it early, and now
cannot. Suspending several marked sessions at once is separate work and is not covered here.
