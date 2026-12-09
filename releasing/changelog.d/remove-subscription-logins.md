---
kind: breaking
---

Farhelm no longer stores or hands out Claude Code or Codex subscription logins. Settings → Credentials no longer has an
agent subscription logins list, and a recipe's agent credentials can now only be None or API endpoint. If a recipe used
Subscription, sign in to Claude Code or Codex yourself on the host, or switch the recipe to an API endpoint.

Context for curation: the maintainer made this decision for terms-of-service reasons. This fragment was written for the
settings half of the change; the follow-up PR in the same stack removes the logins from the helm, upgrades the helm
database so saved logins and Subscription choices are dropped, and stops placing the stored Claude Code token on hosts.
It is expected to rewrite this fragment to cover the whole change.
