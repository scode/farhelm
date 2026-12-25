# If Restart to update cannot start, the menu closes and nothing visible happens

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user chooses Restart to update, the menu closes and Farhelm just stays open. Nothing on screen says that the restart
failed or that quitting and reopening by hand would finish the update. The explanation exists only for someone who rests
the pointer on the version number.

## Details

`start_relaunch` (`crates/farhelm-desktop/src/updater.rs:285-310`) publishes `Activity::RestartFailed` when the helper
cannot be started. `restart_with` (`crates/gui/farhelm-gui/src/desktop/updates.rs:155-161`) quits only on success and
otherwise returns. `inline_status` in `crates/gui/farhelm-gui/src/update_readout.rs` shows nothing for this state, and
the test `a_failed_restart_shows_nothing_inline` pins that. The useful sentence,
`Farhelm could not restart itself. Quit and reopen it to finish updating`, is only in the hover
(`crates/farhelm-desktop/src/updater.rs:628-630`).

A second branch publishes nothing for the press at all: when the waiting update was withdrawn after the menu was drawn,
`start_relaunch` returns at `:289-291`.

Fix: show `Restart failed` beside the version, as `Check failed` is shown, or post a window notice with the hover's
sentence. Give the withdrawn case words too.

Confidence: confirmed from source.

Suggested bucket: `other`. The helper rarely fails to start, and quitting by hand gets past it.

Possible cover: R-ZD7S5 says that this failure stays in the hover only, with no reason. R-0GZCQ asks that failed
operations surface, and its listed exceptions do not include this one.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
