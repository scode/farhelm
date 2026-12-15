---
kind: fixed
---

When an agent has reported an effort (or model) as current without listing it among its choices, a `/clear` whose new
conversation reports no settings now carries that value over instead of warning that the new conversation does not offer
it. This needs an agent that reports settings in that unusual way, so few users will have seen the false warning.

This fixes Antigravity (ACP) sessions, which v0.47.0 shipped as experimental, and the bug shipped in v0.47.0. The PR
wrote it as curator context in that feature's fragment; the landing moved it into a fragment of its own because the
v0.47.0 release had already used up that one. (Plan `direct-agent-clear-recovery`.)
