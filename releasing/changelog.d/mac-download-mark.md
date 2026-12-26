---
kind: changed
---

On a Mac, files you save from a session are now marked as downloaded, like files from a browser, so macOS gives its
usual warning before it opens a program or script that came from a host. If the drive with your Downloads folder can't
hold that mark, the save fails and says why.

The mark's value follows what browsers write. Neither the mark nor the warning was seen on a Mac when this was written.
On a drive that keeps the mark in a separate file, Farhelm checks the mark again after saving and removes the file if
it can't confirm the mark. If the drive drops the mark and Farhelm crashes or is force-quit before it can remove the
file, an unmarked file can remain. This hasn't been tried on SMB or NFS on a Mac.
