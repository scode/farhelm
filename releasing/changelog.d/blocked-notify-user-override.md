---
kind: fixed
---

Agents asked to notify you when they get blocked now accept being told not to. If you tell an agent in conversation not
to notify you, or to ignore Farhelm's notifications, it follows that instead of insisting it must still run
`farhelm agent notify`. This applies to sessions started or restarted after upgrading.

Context for curation: the plan this came from (`override-blocked-notify-instruction`) recorded "No release note needed"
as its release note, so this probably belongs only in the folded full list. An agent had refused such a request,
saying the instruction came from the session's configuration and a chat message could not override it. The change is
to the wording of the instruction Farhelm gives agents while **Ask agents to notify when blocked** is on, and it applies
whether the user uses Farhelm's "What counts as blocked" wording or their own.
