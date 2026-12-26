---
kind: fixed
---

In chat, a shortened edit now shows the line counts for the whole change and says how many parts were left out. When a
changed line is too long to show, Farhelm shows where the two versions first differ if there's room.

Large edits could show untouched lines as removed and added, or no change at all. Short edits now leave more room for
longer ones. Older conversations keep the excerpts they saved. The summary says “partial” when Farhelm knows an edit was
shortened but has no full counts.

(Finding `cut-diff-shows-untouched-lines-changed`, plans `direct-transcript-reads-right` and
`chat-shortened-file-edits`.)
