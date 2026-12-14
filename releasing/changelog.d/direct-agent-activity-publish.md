---
kind: fixed
---

Sessions running a directly integrated agent no longer make the app refresh its session list and write to the database
about once a minute each while the agent works, instead of once for all sessions. Their last-active time is now batched
with every other session's, and it still updates as soon as the agent stops working or asks a question.

While such an agent keeps working, its shown last-active time can lag by up to about two minutes, as it already could for
other agents. The refresh churn grew with the number of working directly integrated agents.
