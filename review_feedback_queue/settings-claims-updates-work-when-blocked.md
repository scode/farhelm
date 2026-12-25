# Settings says Farhelm updates itself while a warning says that it cannot

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The version in the sidebar warns that Farhelm cannot update itself. The user opens Settings to put that right and finds
automatic updates switched on, with a text saying that Farhelm installs new releases in the background. They may switch
it off and on, which changes nothing, or decide that the warning is out of date.

## Details

`HELP_ON` and `HELP_OFF` (`crates/gui/farhelm-gui/src/settings/app.rs:47-53`) are chosen by the saved choice alone.
Nothing on the page reads the readout's `needs_reinstall` or `withdrawn`. The warnings themselves come from `readout()`
(`crates/farhelm-desktop/src/updater.rs:538-600`).

The planned rewording of the warnings (`app-updates-keep-choices`, PR 1) removes the claim that automatic updates are
disabled but leaves this page as it is.

Fix: while a warning stands, show it with its remedy under the switch. This can share one element with a copyable repair
command in Settings and with the missing result of a check started there.

Confidence: confirmed from source.

Suggested bucket: `other`. It misleads only in uncommon states.

Possible cover: R-VJ0SC specifies the readout's warning and R-WJQWR the section's contents. Neither covers this state in
Settings.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
