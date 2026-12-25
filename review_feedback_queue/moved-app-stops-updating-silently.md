# Farhelm moved to the main Applications folder never updates again and does not say so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm installs into the Applications folder inside the user's home folder, which many Mac users don't know. Someone
who tidies it into the usual Applications folder gets an app that opens normally and never updates again, security fixes
included. Nothing says so. The update controls are simply gone. Running the installer again, as a remedy, leaves two
copies of Farhelm on the Mac.

## Details

`active_bundle` (`crates/farhelm-desktop/src/updater.rs:205-213`) returns nothing unless the running program is inside
`Applications/Farhelm.app` in the home folder. `start` (`:379-383`) then returns nothing, without a log line. Without an
updater every update surface is hidden: the version is plain text whose hover says only which version it is, Settings
has no App section, and the ? menu has no `Check for updates`. A development build and a Linux build take the same path,
so the interface cannot tell the cases apart.

The installer does not help. It finds nothing at the fixed place and treats the run as a fresh install
(`crates/farhelm-supervisor/src/installation/install.rs:377`), so a second app appears beside the moved one. Its closing
text and the website's install page do not say to leave the app where it is. The website says only that Farhelm updates
itself when run from `~/Applications/Farhelm.app` (`website/src/content/docs/docs/using/update-and-uninstall.md:13`).

To verify, read `active_bundle` and `start`, and follow the missing updater to the version readout and the settings
page.

Fix: when a release build with the versioned layout runs from another place, show the warning mark on the version and
say that Farhelm updates itself only from the Applications folder in the home folder, and how to move it back. Say in
the installer's closing text to keep it there. If `/Applications/Farhelm.app` exists and carries Farhelm's record, the
installer could name it in place of adding a second copy.

Confidence: confirmed from source for the updater, the hidden controls and the installer. That moving the app is common
is general knowledge of the Mac, not measured.

Suggested bucket: `high`. The loss is silent and permanent, and the step that causes it is ordinary. It is not
`highest`, since nothing is lost at once.

Possible cover: R-5M9VZ fixes the location. R-PVVC8 and R-K1TMQ say that without an updater there are no update
surfaces. None accepts the silence. `update-check-silent-after-app-moved.md` covers only the time until the moved app is
next opened.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
