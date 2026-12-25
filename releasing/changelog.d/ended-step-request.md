---
kind: fixed
---

In the Farhelm interface, a permission request about a step that Farhelm had marked cancelled, because the agent had
finished its answer, no longer appears without the command the agent described earlier. Farhelm cancels the request and
shows a warning. You can be asked again once the agent starts the step anew.

After Farhelm restarts, or loses its connection to the agent for a moment, this goes for every step that had already
ended. An agent that asks about a finished step's ID without announcing a new step first is then refused.

Context: found by code review and not reported by a user. No recorded session shows an agent asking this way.
(Plan `tests-direct-agent`.)
