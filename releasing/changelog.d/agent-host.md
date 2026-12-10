---
kind: none
---

Infrastructure only: a new background process (`farhelm internal agent-host`) that will keep a directly integrated
agent and its output alive across supervisor restarts, plus uninstall and cleanup that also stop it. Nothing starts one
yet; the experimental Antigravity (ACP) agent type added later in the same plan is the first user, and its own fragment
describes the user-visible change.

The one visible trace: a host's uninstall plan now names its stopping step "Stop the supervisor and its terminal and agent
hosts" (it was "... and its terminal hosts"), since that step ends both kinds. The fragment stays `kind: none` on
purpose: a label that names a kind of host nothing starts yet seemed too small to list. The curator decides whether to
list it after all.
