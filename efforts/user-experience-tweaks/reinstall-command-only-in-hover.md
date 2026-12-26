# The command that repairs a broken updater exists only in hover text that can't be copied

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An amber warning beside the version means that Farhelm can no longer update itself. The way out is a command to run in a
terminal, but it is shown only in the hover text. The user cannot select or copy it, it disappears when the pointer
moves, and clicking the version just runs another check. One variant tells the user to quit Farhelm and uninstall first,
and quitting takes the rest of the steps away.

## Details

`readout()` (`crates/farhelm-desktop/src/updater.rs:556-600`) ends the texts for an interrupted install, an interrupted
uninstall, an update that cannot be verified and an installation that is too old with `REINSTALL_COMMAND`
(`crates/gui/farhelm-gui/src/update_readout.rs:15`). The last one comes from `upgrade_floor_reinstall_tooltip`
(`:312-318`), whose comment expects someone to read the command from the hover and type it into a terminal.

The text reaches the screen only through `readout_help` (`crates/gui/farhelm-gui/src/update_readout/view.rs:657-666`), a
tooltip with no selectable text. The check button's click calls `updates::check_now` (`:330`). Settings, App shows
neither the warning nor the command. The only component that writes to the clipboard,
`crates/gui/farhelm-gui/src/components/copy_button.rs`, is not used here.

Fix: let the warned version open a small panel or dialog with the ordered steps, a Copy button on the command and a link
to the documentation page, and repeat it under Settings, App. The documentation link matters because it survives
quitting the app.

Confidence: confirmed from source; not observed running.

Suggested bucket: `high`. The states are uncommon, but each one stops all updates, and this is the only way back that
the app offers. `other` is defensible because the command is short and is also on the website.

Possible cover: R-D93D2, R-E5MAA, R-VJ0SC and R-922JP put the advice in the readout's hover. None accepts that it cannot
be copied or that it disappears. A comment at `crates/gui/farhelm-gui/src/update_readout/view.rs:657-663` records that
the maintainer chose the wider hover on 2026-11-16 so that the command is not cut off, which is a different question.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
