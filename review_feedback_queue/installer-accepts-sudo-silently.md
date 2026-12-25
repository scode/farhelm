# Running the installer with sudo reports success and leaves a broken installation

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Many people put sudo in front of an install script. Farhelm's installer accepts that and reports success, but everything
it wrote then belongs to the administrator account. On a new Mac the app probably cannot create its own data folder and
does not open. On others it opens but can never update or be uninstalled. Running the installer again normally fails
too, and none of the messages says that sudo was the reason or how to repair it.

## Details

`main` (`scripts/install.sh:701-740`) checks the home folder and the system but never the user id, and nothing in
`crates/farhelm-supervisor/src/installation` does either.

On a Mac without `~/.local`, root then owns `~/.local`, `~/.local/bin` and `~/Applications`. The app must create
`~/.local/state/farhelm` (`crates/farhelm-common/src/lib.rs:81-90`) and is refused. A normal rerun of the installer
stops at `mktemp` with a bare permission error (`scripts/install.sh:1017`).

Where those folders already belonged to the user, the app opens, but its ownership record can be read only by root. The
installer treats an unreadable record as none (`crates/farhelm-supervisor/src/installation/install.rs:400-420`) and says
that the app is not one it built. Uninstall answers `bundle directory ... is not owned by the effective user`
(`crates/farhelm/src/uninstall/ownership.rs:365-370`, and `:246-248` for files), without a cause, a remedy or a word on
whether anything was removed.

Fix: refuse to run as root, with one line that says to run the command without sudo. For installations that are already
in this state, let uninstall and the installer say that the app belongs to another account, probably because the
installer was run with sudo, and how to change its owner back. The updater's own tests know this state
(`crates/farhelm-desktop/src/updater.rs:2691-2693`).

Confidence: likely. The missing check and all messages are confirmed from source. Unverified is that sudo on macOS keeps
the user's home folder. If it did not, the app would land in root's home folder, where the user cannot see it, also
after a success message.

Suggested bucket: `high`. A common habit leads to a lasting broken state with misleading advice. Nothing is lost, and
changing the owner repairs it.

Possible cover: R-NW21E says that the installer runs as the current user without root. The website says that root is not
needed, not that it breaks things.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
