# After the app is moved, the uninstall command is a dead link and stays behind

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Many Mac users move apps to the main Applications folder. After that, the only uninstall command that the documentation
names points at nothing and fails. The guide's steps by hand name the old place too. Someone who finds the program
inside the moved app can uninstall with it, but the broken command stays behind, described as no longer being a link to
this installation.

## Details

The installer writes `~/.local/bin/farhelm` as a link with an absolute target in `~/Applications`. `inspect_link`
(`crates/farhelm/src/uninstall/app.rs:430-457`) counts it as Farhelm's only when the folder of its target resolves to
the running app's own folder. For a moved app that folder does not exist, so the plan is to keep the link. The preview
then says that it is no longer a link to this installation's app (`crates/farhelm/src/uninstall.rs:124-128`).

`inspect_app` itself accepts the app anywhere, and a comment in `crates/farhelm/src/uninstall/locks.rs` (about
`:155-158`) says that a moved app is meant to be uninstallable. The advice after a partial failure also names the dead
command (`crates/farhelm/src/uninstall.rs:200-204`).

Fix: treat a link whose target spells this installation's recorded place and no longer exists as this installation's to
remove, and name the running program's own path in the retry advice. The website's guide could say where to look when
the app was moved.

Confidence: confirmed from source for the handling of the link. The shell's exact message was not observed.

Suggested bucket: `other`. The move is plausible, but what stays behind is harmless.

Possible cover: R-5M9VZ fixes the app's location and R-92HBN says when the link is kept. Neither accepts this outcome.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
