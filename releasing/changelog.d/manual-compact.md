---
kind: added
---

In supported Codex (Farhelm) and Claude (Farhelm) sessions, choose `/compact` to summarize the conversation. You can
keep editing while you wait. When the agent reports enough information, the context meter shows an estimate without
another message. Claude also updates the estimate after ordinary replies.

Compaction itself can use tokens. Codex estimates currently require 0.180.0 and a single unambiguous report. Claude
sessions started with the older adapter keep running without this action.
