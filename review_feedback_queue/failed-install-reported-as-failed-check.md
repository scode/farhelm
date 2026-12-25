# An update that was found but could not be installed is reported as Check failed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm finds a new version, starts to install it and fails. Beside the version it says Check failed, and the hover says
that the update check failed because installing failed. The user looks at their network and checks again, although the
check worked and something on their Mac stopped the installation.

## Details

`CheckResult::activity` (`crates/farhelm-desktop/src/updater.rs:866-875`) turns a failed probe, a failed installation, a
withdrawn release and a failed verification into the same `Activity::Failed`. `activity_readout` starts every one of
them with `The update check failed` (`:614-624`), and `InlineStatus::Failed` has the single text `Check failed`
(`crates/gui/farhelm-gui/src/update_readout.rs`).

Fix: keep the kind of failure in the activity and say `Update failed` for an installation, and `Not installed` for a
withdrawn or unverified release. Plan `app-updates-keep-choices`, PR 4, announces these same words to screen readers, so
both need the new text.

Confidence: confirmed from source.

Suggested bucket: `other`. The visible words mislead, but the hover does name the stage that failed.

Possible cover: R-68QRQ and R-M0TFZ specify `Check failed` beside the version for an install failure too. They give no
reason, so a fix changes rule text.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
