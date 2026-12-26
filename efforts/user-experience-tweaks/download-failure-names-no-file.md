# A failed contents copy does not say which file failed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The download failure line names the file now. When you copy a file's contents, "Copy failed: …" still gives only the
reason. If you've clicked several files it's hard to tell which one that refers to.

## Details

In `crates/gui/farhelm-gui/src/terminal/files/copy.rs`, `copy_failed` has the file name and uses it for the banner. It
could include the same name on the status line. Check both a terminal and a chat with a failed contents copy.

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.
