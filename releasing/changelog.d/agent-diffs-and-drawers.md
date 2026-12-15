---
kind: fixed
---

In an Antigravity (ACP) session, an edit that only swaps a tab for spaces, changes line endings or adds or drops the
final line break now shows its changed lines in the tool's drawer and in the permission bar, where it used to show
`+0 −0` and nothing to approve. Adding lines to an empty file no longer shows a removed empty line, and clicking a tool
drawer always opens or folds the drawer you clicked.

The bugs shipped in v0.47.0. The same PR stops a long-open agent session from slowly using more memory as turns with
reasoning pile up, and stops a session that went away from keeping a one-second timer or a pending paste running; the
curator may leave those out as invisible. A whitespace-only change shows as a removed and an added line that look
alike, since tabs and line endings are still drawn as layout.
