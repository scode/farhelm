# Uninstall and the installer send a damaged installation back and forth

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A small hidden file inside the app proves that Farhelm's installer put it there. If that file is lost or unreadable, for
example after a restore that skipped hidden files, uninstall tells the user to run the installer again to repair it. The
installer says that it did not build this app and refuses to touch it. Neither explains that the app can simply go to
the Trash, because the user's data is kept elsewhere.

## Details

Uninstall's text is `repair_refusal` (`crates/farhelm/src/uninstall/ownership.rs:190-195`), used for a missing or
invalid record in `crates/farhelm/src/uninstall/app.rs:184-198`. It also offers to upgrade once to a release that writes
uninstall metadata, which means nothing for a current app.

The installer's `inspect` (`crates/farhelm-supervisor/src/installation/install.rs:400-420`) turns every failure to read
the record into no record, including a permission error, and answers that the app
`exists and is not an app bundle this installer built`. Its advice is to remove or rename the bundle, which does work.
`docs/install_uninstall.md` also sends people to the installer to repair an installation.

Fix: let the installer name the real cause (the record is missing, damaged or cannot be read) and say that moving the
app to the Trash and installing again is safe, because the data is elsewhere. On a Mac, let uninstall print those steps
by hand instead of naming the installer. Repairing an app of exactly the installer's shape would also work, but is a
decision about ownership.

Confidence: confirmed from source for both refusals. How often a record goes missing is not known.

Suggested bucket: `other`. It is a rare state, and the installer's own advice to move the app aside does get past it.

Possible cover: R-7E97J lets the installer change the app only when it can show that it built it. R-JY5EJ makes the
documented steps by hand cover an app without a record, but no message points there. The planned Linux wording in
`host-uninstall-is-complete` keeps `rerun the installer` for macOS because `there the advice is right`, which this
contradicts.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
