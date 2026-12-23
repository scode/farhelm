---
kind: changed
---

In Antigravity (Farhelm) sessions, everything the agent does between your prompt and its answer now folds into one line,
such as `13 reads · 2 commands · 1 failed`, which becomes `Worked for 48s` when the turn ends. Clicking it shows the
individual thoughts, commands and edits. What failed, what you rejected and cancelled commands start open there.
Requests for your approval stay visible outside it.

The line starts closed. While it is open, new output doesn't scroll the conversation until you close it, go to the
bottom or send a prompt. An answer that took no work no longer shows how long its turn took. A message the agent writes
in the middle of a turn stays visible and divides the work into two lines. This replaces the earlier behavior where only
reads and searches folded together and running commands stayed open, some of which is described in
`direct-transcript.md` and `antigravity-transcript.md`.
