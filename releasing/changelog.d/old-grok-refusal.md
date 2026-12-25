---
kind: fixed
---

When the app refuses an old Grok template or session, it now tells you to choose Grok Build 2.x instead. It used to name
`--agent grok-build`, which is an option of the command line. `farhelm agent create` and `farhelm spawn` still name it
when you pass `--agent grok`.
