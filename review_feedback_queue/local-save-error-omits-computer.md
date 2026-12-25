# A download that fails on the user's own computer does not say which computer failed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user clicks a file on the host build-box while their own laptop's disk is nearly full. Farhelm says "Download
failed: No space left on device (os error 28)". The file is on build-box, so they go and free space there, and the next
try fails in the same way. A Downloads folder that cannot be written gives an equally bare "Permission denied", which
reads like a problem with the remote file.

On a Mac, a user who once refused Farhelm access to Downloads would probably see such an error on every download, with
nothing about where to allow it.

## Details

`NativeSave::create`, `write_chunk` and `publish` (`crates/farhelm-helm/src/downloads.rs:311`, `:335`, `:342`) return
the system's error unchanged, and `save_download` (`:376`) adds nothing. The helm sends the text as it is
(`crates/farhelm-helm/src/lib.rs`, near `:1895`), and the window puts "Download failed: " in front. Only the step that
creates the temporary folder names a path, and that is a hidden `.farhelm-download-` folder.

Fix: add context to every local step, for example "could not save to Downloads on this computer: the disk is full". For
a refused permission on macOS, name System Settings, Privacy & Security, Files and Folders. To verify, make a local
write fail and read the answer.

Confidence: confirmed from source for the full disk and the unwritable folder. Not verified: that macOS applies its
folder permission to this app and returns this error after a refusal. A download on a Mac with the permission denied
would settle it. Suggested bucket: `other`; the save fails cleanly and nothing is lost.

Possible cover: R-DCCV6 accepts that a full disk makes work fail and does not accept an unclear message. R-0GZCQ asks
for a concrete, actionable error.

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.
