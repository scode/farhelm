---
kind: fixed
---

When an Antigravity (ACP) session's agent never gets started, the error keeps quoting the agent's last error output
after its background process has gone.

A Restart at the very moment that process ended could carry over the old transcript, which Farhelm drops on purpose in
that case, or be refused with a request to try again.

Restart also keeps a model or effort picked just before the background process ended unexpectedly. That amends the
unreleased change in `acp-restart.md`, so it needs no entry of its own.
