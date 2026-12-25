---
kind: fixed
---

Restart works for Grok on hosts where the login shell takes up to 10 seconds to start, prints a lot, or leaves a
background program running. If the shell or `grok --version` takes too long, the message now says which one, instead of
suggesting an upgrade.

Before Restart stops a Grok session it checks the installed version through the login shell. Shell startup and the
version check shared 5 seconds and 4 KiB of output. Startup now has its own 10 seconds and its output isn't counted.
Shells that need longer are still refused, and nothing is stopped then. Settles the review findings
`grok-restart-refused-by-slow-shell.md` and `trailing-grok-restart-version-4k-rc-stdout-cap.md`. (Plan
`restart-finds-the-conversation`.)
