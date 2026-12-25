---
kind: changed
---

On a Mac, files you save from a session are now marked as downloaded, like files from a browser, so macOS gives its
usual warning before it opens a program or script that came from a host. If the drive with your Downloads folder can't
hold that mark, the save fails and says why.

The mark's value follows what browsers write. Neither the mark nor the warning was seen on a Mac when this was written.
Saving to exFAT and FAT drives is expected to work with the mark. Saving to a network drive that has hard links but can't
store the mark in the file itself is expected to fail, and worked before.
