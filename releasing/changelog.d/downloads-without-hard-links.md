---
kind: fixed
---

Saving a file works when your Downloads folder is on a drive without hard links, such as one formatted as exFAT or FAT,
or on some network shares. Before, every save there failed at the end.

On such a drive, and on a Mac drive that keeps the download mark in a separate file even if it supports hard links, the
name first appears as an empty file for a moment. If Farhelm crashes or is force-quit right then, the empty file stays.
A file that another program creates under the same name in that moment can be lost. A file that was there before the
save is never overwritten.

For the curator: shares with hard links that keep the mark separately worked in v0.47.0. Only the unreleased change to
mark downloads refused saves there. Only exFAT and FAT on Linux were tried. Tests simulate a separate download mark,
including on a drive with hard links. Whether SMB and NFS keep the mark when the file moves hasn't been verified on a Mac.
