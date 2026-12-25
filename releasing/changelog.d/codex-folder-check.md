---
kind: fixed
---

When Codex starts through a wrapper that asks for a password or other input, the error now says that such a question
can't be answered during Farhelm's check before the start, and suggests a custom command instead.

With `sudo` asking for the password, such a launch could also hang without any error. It now fails after about half a
minute.

When a wrapper fails during that check, a helper it started in the background no longer keeps running.
