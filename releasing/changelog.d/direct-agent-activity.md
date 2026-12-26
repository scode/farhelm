---
kind: fixed
---

Quick answers can now turn a session unread even within a minute of its last activity. Antigravity (Farhelm)
sessions count a prompt as activity when it starts a turn, including when it interrupts another turn.

After updating, an Antigravity (Farhelm) session whose last answer was quick can turn unread once, even if you had
already read it.

The quick-answer fix also covers terminal sessions. In Antigravity (Farhelm), changing the model of an idle agent
no longer makes its session look freshly active or turn unread, and neither does the agent's own housekeeping while
idle or waiting for your answer.

If the agent died mid-turn while Farhelm's service on that machine was down, the session keeps its last recorded
activity time. If it finished a turn and kept running, the answer still counts when Farhelm comes back. A question
asked while the service was down can show an age from before the question, and a session you had read can stay read.
