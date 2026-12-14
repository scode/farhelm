---
kind: none
---

Groundwork for taking back a prompt queued for an experimental Antigravity (ACP) agent. The supervisor now gives each
prompt it holds an id, tells the desktop app about every change to its queue as it happens, and accepts a request to take
a waiting prompt back. Nothing in the app sends that request yet; the next PR of the same plan moves the app's own queue
to the supervisor and describes the visible change in its fragment. The message changes raise the helm-supervisor
protocol version, which on its own is no entry.

Small visible differences already ship here: a prompt the supervisor holds now shows as queued at the agent as soon as
it is held, not only after a reconnect; the notice after `/clear` now counts "waiting" prompts rather than prompts
"queued at the agent"; and the warning after a lost connection to the agent's host also covers prompts taken back from
the queue. Neither seems worth an entry on its own; the curator may fold them into the next PR's entry.
