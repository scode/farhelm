---
kind: fixed
---

If a directly integrated agent restarts while the app still shows Error, Stop, Delete and Replace no longer stop
the new run. Farhelm refuses the action if it can't identify the failed run.

After an update or a lost connection, a fresh listing may let you try again. If the supervisor can't establish
which run failed, the action stays unavailable even after the list updates.

The later plan `acp-failed-session-uninstall` narrows this (context for curation): once the session list shows that the
failed agent has ended, Stop, Delete and Replace no longer need the failed run and act as for any ended session, so the
refusal above applies only while the agent may still be running. Curate this together with that plan's amendment of the
Antigravity (ACP) entry (`antigravity-acp.md`).
