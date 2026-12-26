---
kind: changed
---

In Farhelm's chat view, typing `/` now highlights `/model`, and the rows stay put if the agent changes its commands.
Typing `/review` in full highlights it even if the agent lists `/review-pr` first.

Farhelm lists `/model`, `/effort` and `/clear` in that order. If the agent's first list arrives while the menu is open,
its commands appear below Farhelm's without moving the highlight.
