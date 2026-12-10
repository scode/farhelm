---
kind: fixed
---

Farhelm reads the current Claude Code, Codex and Antigravity screens correctly again. Opening Claude Code's model picker
(`/model`) no longer lists the session as waiting for you, Codex's question about trusting its folder brings up
Farhelm's hint about the Codex trust setting again, and Antigravity's trust question is no longer sometimes missed (the
session listed as idle, with no hint).

Context for curation: each agent recently redrew one screen. Seen in live drift runs with Claude Code 2.1.341 (the
picker's key hints), Codex 0.175.0 (a new "^c quit" key hint on the trust question) and Antigravity 1.5.27 (the model
and effort drawn on a row of their own below the trust question). The screens of older versions are still recognized.
