# The version's hover promises to point out new versions when nothing looks for them

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user who switched automatic updates off reads, on hovering the version, that it will light up when a newer version is
ready. Farhelm no longer looks for one by itself, so they may stay on an old version while believing it is current. The
same sentence also stands in the middle of the warnings that say updates are paused, so one paragraph says both that
updates have stopped and that they will arrive.

## Details

`activity_readout` always calls `idle_tooltip(&state.running, true)` when nothing is going on
(`crates/farhelm-desktop/src/updater.rs:639`), and `idle_tooltip` adds the promise
(`crates/gui/farhelm-gui/src/update_readout.rs:266-278`). The published state has no field for the setting. With the
setting off, the startup and daily checks do not run (R-0HWDW) and withdrawals are not read in the background (R-K3NRV).
Settings words it correctly (`crates/gui/farhelm-gui/src/settings/app.rs:53`).

`readout()` puts the same text into the middle of the warnings for an interrupted install, an interrupted uninstall, an
update that cannot be verified and an installation that is too old (`crates/farhelm-desktop/src/updater.rs:560-590`),
between what is wrong and the command that repairs it.

Already planned: `app-updates-keep-choices`, PR 1, corrects the words `automatic updates are paused` and `disabled` in
those warnings and keeps the rest of each text, so this sentence remains.

Fix: carry the setting in the published state and say that automatic updates are off. Leave the idle sentence out while
a warning stands.

Confidence: confirmed from source.

Suggested bucket: `other`. The same hover says how to check by hand, and the warning states are uncommon.

Possible cover: R-VCW6N specifies the idle hover without considering the setting.
`trailing-updater-warnings-claim-only-automatic-paused.md` covers other words in the same warnings.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
