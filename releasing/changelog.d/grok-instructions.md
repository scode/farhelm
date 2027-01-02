---
kind: added
---

Grok Build 2.x now understands `$farhelm` requests, such as `$farhelm help`, and can tell you when it's blocked, like most other agents. This works in new Grok conversations. Ones you already had don't get it, even after a restart.

Farhelm now uses Grok's `--rules` option for this, so it no longer accepts `--rules` or `--append-system-prompt` in Custom permission flags for Grok. Grok's rules files still work.

Grok saves these instructions with each conversation. Turning off "Ask agents to notify when blocked" or changing "What counts as blocked" only affects new conversations, and a conversation started in Farhelm keeps them when you resume it in Grok without Farhelm.
