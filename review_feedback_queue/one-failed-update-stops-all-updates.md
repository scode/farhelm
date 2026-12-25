# One background update that fails partway stops all updates until a terminal repair

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A short problem during an automatic update, such as a full disk, is treated like an install that someone abandoned. When
the problem has passed, Farhelm still does not try again. It says that a previous install didn't finish, to a user who
never ran one, and even their own Check for updates installs nothing. They have to paste a command into a terminal,
which many won't do, and they stay on the old version.

## Details

`update` marks the installation as being installed before it does anything else
(`crates/farhelm-supervisor/src/installation/install.rs:657-659`). Each later step returns early on an error
(`:745-845`), and nothing puts the earlier state back, even when only a temporary copy had been made. The updater reads
that mark as an interrupted install and returns before it looks for a release, for automatic checks and for the user's
own alike (`crates/farhelm-desktop/src/updater.rs:1074-1119`).

The warning is visible and its hover names a working command, so the user can get out, but only through a terminal. A
nearly full disk is a plausible trigger: the download and the unpacked programs are already on the disk when the same
files are copied again into the app.

Running the installer again is already a safe repair: the update-only mode accepts an unfinished record on purpose
(`crates/farhelm-supervisor/src/installation/install.rs:513-519`), and a repeated run repairs every step (R-6WB2Y).

To verify, read `update` and look for a place that writes the finished record after an error.

Fix: let the updater finish an unfinished install by running the installer again, at least when the user presses Check
for updates, and ask for the terminal only if that fails too. Or put the earlier record back when a run fails before it
changed the version folder or the main program. An unfinished uninstall must keep its present handling.

Confidence: confirmed from source; the full disk case was not reproduced.

Suggested bucket: `high`. One passing failure becomes a lasting loss of updates, security fixes included. It is not
`highest`, because the app keeps working and the warning names the repair.

Possible cover: R-D93D2 (`Nothing is installed, automatically or on demand`) and R-NS21G specify this stop for an
interrupted install and would have to change. Neither gives a reason, and neither mentions an update that failed by
itself. R-DCCV6 accepts not recovering from a full disk on a host; here the disk has space again and Farhelm still does
not continue.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
