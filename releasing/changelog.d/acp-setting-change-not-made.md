---
kind: fixed
---

A `/model` or `/effort` change the agent answers without an error but does not make (it reports the old or another
value) now shows a warning naming the value the agent reports, instead of the prompt's settings quietly showing the
agent's value; an answer that drops the setting, or no longer offers the value, warns that the agent no longer offers
it. The same goes for a model or effort a `/clear` carries over: if the new conversation answers but keeps its own
value, a warning says so. When two changes of the same setting are in flight, only the latest one is judged, so a change
superseded by a newer one does not warn; this assumes the agent answers changes in the order they were sent, and one
answered out of order can warn about the newer value. An answer that lists the setting without saying its value now
shows the value asked for, as an answer with no settings at all already did, instead of the setting's first choice; if
the answer no longer offers the value, it warns. Whether any real agent answers a refused setting this way rather than
with an error is unverified.

This fixes Antigravity (ACP) sessions, which v0.47.0 shipped as experimental, and the bug shipped in v0.47.0. The PR
wrote it as curator context in that feature's fragment; the landing moved it into a fragment of its own because the
v0.47.0 release had already used up that one. (Plan `direct-agent-clear-recovery`.)
