---
kind: fixed
---

Typing only a command such as `/model` in a new Codex or Muse session no longer brings a warning a minute later that the
agent should have reported its conversation. Farhelm now waits until it sees the agent working. A session whose agent
has already ended gets no such warning either.

In an Antigravity terminal session the notification can still follow such a command, because Farhelm does not recognize
when Antigravity is working there. It now says that the report is missing only if you have sent a prompt.

Context for curation: a first Codex or Muse turn that ends within a few seconds can go unnoticed. The warning, where it
is due, then waits for a later turn.
