---
kind: fixed
---

Text you select in a terminal right after its scrollback was cleared (by `clear`, for example) now stays selected when
new output scrolls the screen. Before, the highlight jumped to other lines, and copying took text you hadn't selected.
On a remote host this needs the new version there too.
