---
kind: fixed
---

You can now start Pi or OMP on a session file by a path of up to 4096 characters, in the session launcher and with
`--conversation`. Paths longer than 128 characters were refused, and the message didn't say that the path was too long.
When Farhelm refuses a conversation ID or a session file path, it now says which rule it broke.

Conversation IDs of other agents keep their limit of 128 characters. Paths with characters outside ASCII are still
refused, now with a message that says so. Settles the review finding `session-file-selector-length-limit.md`. (Plan
`restart-finds-the-conversation`.)
