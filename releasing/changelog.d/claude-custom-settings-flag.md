---
kind: changed
---

Farhelm now refuses `--settings` in Claude's Custom permission flags. When Farhelm sees `--settings` in a custom Claude command or an older session, it keeps your settings and skips conversation tracking, so Restart may be unavailable.

Claude Code 2.1.358 silently used only the last `--settings`, which could drop your deny rules. Farhelm can see the flag only when it appears directly in the command before `--`. A wrapper script or variable can still hide it. Claude's own settings files work with conversation tracking.

Existing sessions keep the flag on plain Restart, plain Replace, `farhelm agent clone` and `farhelm spawn --inherit-agent`. Clone, Replace with…, Restart with…, saved templates and recent setups require removing it from Custom permission flags.

The Command tab and template editor explain the effect of `--settings` when you choose Claude.
