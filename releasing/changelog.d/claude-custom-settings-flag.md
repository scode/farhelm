---
kind: changed
---

Starting a Claude session with `--settings` in Custom permission flags is now refused, with an explanation. Farhelm passes Claude its own `--settings`, so yours could be ignored without a word. The same settings still work from Claude's own settings files.

Context, not a separate entry: existing sessions that already have the flag still restart, Replace without changes still works, and `farhelm agent clone` and `farhelm spawn --inherit-agent` still copy it. Clone, Replace with…, Restart with…, saved templates and recent setups are refused with the same message until the flag is removed. Which of the two settings Claude honors when it gets both was not checked. Commands and wrappers you write yourself are not affected.
