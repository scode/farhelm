---
kind: fixed
---

If a session showed no open terminal tabs when you chose Delete or Replace, Farhelm now refuses to close a tab that
opened in the meantime. If Farhelm can't tell whether a tab is open, the action can keep failing until it can check.

This also applies to marked sessions and when you skip confirmations. After a supervisor restart, even a session
with no tabs can be affected while Farhelm can't reach its terminal.
