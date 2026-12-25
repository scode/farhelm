---
kind: fixed
---

Changing the model of an idle agent in the Farhelm interface no longer makes its session look active just now or turn
it unread, and neither does an agent's own housekeeping while it is idle or waiting for your answer. After Farhelm's
service on a machine restarts, sessions there keep the time of their last activity.

If an agent finished while that service was down, its session still turns unread, and its age counts from when Farhelm
came back rather than from when the agent finished. If it asked something in that time, the session can show an age from
before the question, and one you had already read can stay read.

Context for curation: this affects agents used through the Farhelm interface (Antigravity), not agents in a terminal.
