---
kind: fixed
---

Saving a file works when your Downloads folder is on a drive without hard links, such as one formatted as exFAT or FAT,
or on some network shares. Before, every save there failed at the end.

On such a drive the file's name first appears as an empty file, for a moment. If Farhelm crashes or is force-quit right
then, the empty file stays. A file that another program creates under the same name in that moment can be lost. A file
that was there before the save is never overwritten.

For the curator: this was tried on exFAT and FAT drives on Linux only. No Mac and no network share was available, so what
is said about those rests on tests that make the hard link fail.
