# On a Mac, a file that no app can open is reported with an exit status

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

On a Mac the user Cmd-clicks a file whose type they added to the list of types to open, but no installed app is set to
open it. The file is saved and the line says "not opened: the default-app opener exited with exit status: 1", then fades
after five seconds. The user cannot tell whether the file is damaged, an app crashed or no app is chosen. They will
probably click again, which saves another copy.

## Details

On macOS, `open_saved_file` (`crates/farhelm-desktop/src/lib.rs:76-88`) runs the system's `open` command with its error
output discarded (`:81`) and reports only the exit status (`:87`). The helm passes that on, and the window shows it
after "not opened: " as part of the fading success line.

Fix: keep a limited amount of the command's error output and show its first line, or say that no app on this Mac could
open the file and that one can be chosen in Finder. To verify on a Mac, add an extension that no app claims and
Cmd-click such a file.

Confidence: confirmed from source for the discarded output and the wording. Not verified: that `open` exits with status
1 and prints a reason when no app is set. Suggested bucket: `other`; the save succeeds.

Possible cover: R-EDXZZ (`CONTRACT/file-links.md`) requires that a failed opening "says why it was not opened". An exit
status does not do that. A type that is not on the user's list is a different case, in
`unlisted-file-type-hides-setting.md`.

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.
