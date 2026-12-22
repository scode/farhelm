---
kind: fixed
---

Claude, Codex, Muse and OMP sessions whose Custom flags contain a bare `--` now keep track of their conversation and can
be resumed, and such Codex sessions use the effort, trust and API endpoint selected for them. Sessions created before
this update keep their old command; a new session, Clone or Replace with gets the fix.

Before, these agents got Farhelm's own options behind the `--` and read them as prompt text. A new Codex session with
such flags now uses the API endpoint and credential selected for it, where before it ran with whatever Codex was set up
with on the host. Muse's folder trust option was read as prompt text too.

Copies of an older session's command keep it too: plain Replace, `farhelm agent clone` and
`farhelm spawn --inherit-agent`. Restart with also works once you change a setting or enter the conversation's ID. It
asks for the ID when Farhelm never recorded the conversation.
