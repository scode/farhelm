---
kind: fixed
---

When an Antigravity (ACP) session's host becomes unreachable, the dimmed reply view under the "unavailable" card is now
fully out of reach: Tab no longer lands on the hidden "↓ new lines" button behind the card, so keys can no longer scroll
the replies under it, and rows you had selected are deselected.

The bug shipped in v0.47.0. The change also closes an open file or link card as soon as the card appears; before, it
closed on the next redraw in practice, because the dimmed overlay hides the replies from the pointer, so that part is
not worth an entry of its own.
