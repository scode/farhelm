# Quitting Farhelm ends a running snapshot build without a warning

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user starts a snapshot build, which can take many minutes, and closes the window or accepts an update. Farhelm says
everywhere that sessions keep running, so they expect the build to go on too. It dies at once and its paid work is lost.
On return the recipe says that the build 'stopped when the helm stopped', in words a desktop user may not connect with
closing the window. It also says that Farhelm 'couldn't delete' a temporary sandbox, although it never tried.

## Details

Closing the main window quits the app (`crates/gui/farhelm-gui/src/desktop.rs:80-104`), and the quit handler only stops
the recorder and shuts down (`crates/gui/farhelm-gui/src/bootstrap.rs:400-416`). The update menu says 'Your sessions
keep running' (`crates/gui/farhelm-gui/src/update_readout/view.rs:603-609`). After a restart, a recorded build without a
live job reads as interrupted, and a recorded build sandbox counts as awaiting cleanup whether or not a deletion was
tried (`crates/farhelm-helm/src/environment/build.rs:226-246`). The two sentences are at
`crates/gui/farhelm-gui/src/settings/recipes.rs:400-407` and `:414-420`. The abandoned sandbox bills for up to 15 more
minutes (`crates/farhelm-helm/src/tensorlake/build.rs:131-135`).

To verify, read the quit path for any question about builds. A fix says on the building row that Farhelm must stay open,
asks before quitting or restarting while a build runs, and words the two later lines as 'stopped when Farhelm quit' and
'left a temporary sandbox behind'.

Confidence: confirmed from source.

Suggested bucket: `other`. The loss is a build that can be repeated and a small charge, and the row offers Retry.

Possible cover: R-E7GT6, R-0JKHE and R-M56KF specify how an interrupted build is shown and cleaned up. None accepts the
missing warning. R-W5BYY accepts that quitting interrupts file transfers, not builds.

This came from the whole-product user-experience review. It rests on reading the source; nothing was built or run.
