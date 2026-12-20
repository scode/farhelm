---
kind: fixed
---

Farhelm now waits up to 30 seconds for your login shell to return `PATH`, even if the shell prints a lot of diagnostic
output. If that fails, the app stops and explains what to check, including the shell's exit status and a short excerpt
of its error output when available.
