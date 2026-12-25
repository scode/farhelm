# The 'install didn't finish' warning stays after the user has finished the install

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When an install was interrupted, Farhelm warns about it and gives a command to finish it. The user runs the command and
it succeeds. The warning stays, telling them to do again what they just did, possibly beside a mark saying that the new
version is ready. It goes at the next daily check, or when they happen to press Check for updates. A reasonable user
concludes that the repair failed.

## Details

`wake_once` (`crates/farhelm-desktop/src/updater.rs:904-918`) looks every minute, but only at which version is
installed. The interrupted state is cleared only inside `check_and_install`, which runs once a day (`automatic_due`,
`:923-934`) and never by itself with automatic updates off. The readout puts the interrupted text first, whatever else
is true (`:558-584`).

To verify, read those functions. The test `an_interrupted_installation_pauses_updates_with_a_notice` advances a whole
check interval before it expects the mark to go.

Fix: while the warning is shown, also read the installation's record at each minute's look and clear the warning when
the record is complete. That needs no network. Use the read that does not wait for the installation lock.

Confidence: confirmed from source; nothing was run.

Suggested bucket: `other`. Misleading, but one check by hand clears it.

Possible cover: R-D93D2 says that the mark shows until a check finds the installation complete, and R-NS21G until a
complete record is read. Both specify the moment and give no reason for the stale advice.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
