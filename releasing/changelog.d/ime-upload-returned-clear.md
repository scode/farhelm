---
kind: fixed
---

If a file finished uploading while you were composing text with an input method, cancelling the edit could turn a
returned `/clear` message into a command. Pressing Enter now sends the original message and keeps other undelivered
prompts in history.
