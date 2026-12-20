---
kind: fixed
---

Claude Code can now send prompts to a custom API endpoint without a configured token. The endpoint must ignore the placeholder header `Authorization: Bearer farhelm-tokenless`.

This applies to endpoints set on recipes and SSH hosts. Existing hosts pick up the change when they reconnect to the upgraded helm. Claude Code sessions already running need a restart to use it.
