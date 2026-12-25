# A postponed restart opens a version that Farhelm already knows is outdated

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user leaves an installed update waiting for some days because their agents are busy. In the meantime newer versions
come out. Farhelm sees them and shows nothing. The user finally picks a quiet moment and restarts, and a little later
the update mark is back, asking for another restart. They could have had the newest version with one restart, had they
been told.

## Details

An automatic check that finds an update waiting ends without installing anything
(`crates/farhelm-desktop/src/updater.rs:1171-1181`), although it has just read which release is the latest. It only
writes a log line. The hover and the menu keep saying that the installed version is ready. A check by hand does install
the newer release over the waiting one, but the version itself now opens the restart menu, which has no such item. The
user would have to think of the ? menu or Settings.

Several releases within a week do happen: the changelog dates v0.40.0 to v0.44.1 between 17 and 22 November 2026.

To verify, read that block. An existing test pins that the newer release is not installed.

Fix, keeping the rule: when a check finds a release newer than the waiting one, say so in the hover and the menu, and
offer to install it before restarting.

Confidence: confirmed from source.

Suggested bucket: `other`. An avoidable second interruption, with nothing lost.

Possible cover: R-03PZA specifies holding back and gives a reason: installing a third version could replace the folder
of the one still running. It does not discuss telling the user.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
