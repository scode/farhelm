---
kind: fixed
---

The session launcher now suggests the Gemini models the current Antigravity CLI accepts for Antigravity sessions: Gemini
4 Neon, Gemini 4 Carbon and Gemini 4 Hydrogen. Gemini 4 Argon and Gemini 3.8 Flash are gone from the suggestions, since
Antigravity no longer recognizes them.

A saved template, recent setup or `farhelm agent create` / `farhelm spawn` request that names one of the old models
together with Antigravity still passes that model, which Antigravity refuses; one that names only the old model is now
refused with "needs an agent type, and none is chosen", since the model no longer implies Antigravity.

Context for curation: the work started from a report of Antigravity printing "--effort is not supported for the current
model" with a high effort. Investigation on Antigravity CLI 1.5.27 found that effort works with an explicit model, and
that the warning comes from Antigravity itself when no model is chosen (a startup race, or a saved Orchestrator model
that takes no effort). Farhelm still passes the effort in that case; the Antigravity docs page now explains the caveat
and that picking a model avoids it. The plan carries no release note, so this belongs in the folded full list only.
