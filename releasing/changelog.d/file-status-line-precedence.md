---
kind: fixed
---

A terminal's file status line no longer loses a copy's "Copy failed" message when a download in the same terminal
finishes behind it; the failure stays until your next click there. And while a download is still running, the line
goes back to "Downloading…" once a copy's "Copied to clipboard" fades or a failure is clicked away, instead of going
blank as if nothing were in progress.

A download or copy that succeeds while a failure is showing does not announce itself; the file is still saved to
Downloads, or the contents are still on the clipboard.
