# Check for updates in Settings never shows its result there

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Someone who presses Check for updates in Settings gets no answer there. The button says Checking and then returns to its
old label, whether Farhelm is up to date, installed an update, or failed. The answer appears in the sidebar behind the
dimmed dialog, for five seconds when up to date, so the check looks as if it did nothing.

## Details

`busy_status` (`crates/gui/farhelm-gui/src/settings/app.rs:83-86`) passes on only the spinning statuses, so a finished
check falls back to the plain label (`:103`). The Version row draws the version and the button and nothing about a
waiting restart, a failure or a needed reinstall. The only pointer to the sidebar is the button's hover text
(`CHECK_HELP`, `:39`).

The outcome is drawn beside the sidebar version (`crates/gui/farhelm-gui/src/update_readout/view.rs`). Up to date goes
away after five seconds. A failure's reason is only in that control's hover, and the dialog's veil blocks hovering
anything behind it. From the size constants, the 760 pixel dialog leaves the sidebar's version text just visible above
it at the default window size, dimmed.

To verify, read `busy_status` and its test `app_version_checks_once_and_follows_the_updaters_busy_state`, which pins the
return to the plain label.

Fix: show the same outcome under the Version row from the same readout: up to date, the failure with its reason, or
installed and waiting for a restart.

Confidence: confirmed from source that Settings never shows the outcome. How much of the sidebar stays visible is
computed, not observed.

Suggested bucket: `other`. An ordinary action gives no visible answer where it was asked for, but the answer exists
nearby and nothing is lost.

Possible cover: R-A2W40 (the result appears beside the version in the sidebar), R-2NWB4 and R-M0TFZ specify the
placement. None says that the missing answer in Settings is accepted.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
