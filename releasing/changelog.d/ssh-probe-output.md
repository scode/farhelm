---
kind: fixed
---

If a host prints a greeting before SSH exits with status 255 during Setup, Update or Uninstall, Farhelm now shows a
short excerpt in the app alongside the SSH error. This can help you spot a shell startup file that interrupted the
check for a supervisor.
