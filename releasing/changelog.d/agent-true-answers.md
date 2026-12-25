---
kind: fixed
---

A message file over the 64 KiB limit is now always refused as too long. In a language whose letters take more than one byte, `farhelm agent create --prompt-file` and the other commands that read such a file could say instead that it was not valid UTF-8.

Three smaller corrections for agents: the `--json` listings write hidden and direction-changing characters as JSON escapes, so a session's title can't look different from what it is (a program reads the same values as before). The help of `farhelm agent clone` says that an omitted title or folder comes from the session being copied. The agents' instructions say that opening a link can wait for your approval.
