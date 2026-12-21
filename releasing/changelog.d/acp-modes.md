---
kind: changed
---

Guarded sessions with Antigravity (ACP) now stop before sending a prompt if Antigravity accepts a permission mode
change during launch or `/clear` without confirming which mode is active.

The `antigravity-acp-mode-config` plan called for no release note. This entry flags a compatibility change that can
prevent a session from starting. Guarded now needs Antigravity to report the `mode` configuration option, including
in a successful switch reply. The deprecated modes interface alone no longer suffices, and the IDs `auto` and
`default` must match exactly. Which Antigravity versions meet these requirements is unverified.
