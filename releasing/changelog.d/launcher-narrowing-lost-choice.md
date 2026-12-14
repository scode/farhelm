---
kind: fixed
---

If the launcher window narrows and hides the side column of recent setups and templates just as you press Enter on a
highlighted one, the launcher now says "That choice is no longer available; choose a current result" instead of doing
nothing. Before, the Enter was silently dropped, and a second Enter ran the launcher's main action with the unchanged
form, which in Replace with also removes the session being replaced.

Context for curation: Restart with gained the same notice in an earlier, still unreleased fix (fragment
`restart-template-enter.md`); the two read best as one entry covering every launcher mode.
