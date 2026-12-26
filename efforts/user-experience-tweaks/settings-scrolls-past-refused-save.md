# Settings scrolls a failed save out of view

Reviewed commit: ca52fce61a389d03d6dd0e6e7a7bf5eb61419f71

## TLDR

Closing Settings after a switch fails to save brings back the right page. On a tall page the explanation can still be
off the bottom of the window.

## Details

Start with a test in `crates/gui/farhelm-gui/src/settings/tests.rs` with focus inside the departing page. A sidebar
button survives the switch and misses the problem. In `crates/gui/farhelm-gui/src/settings.rs`, `SettingsDialog::render`
requests the scroll before focus settles. Follow Host settings in revealing the refused control after focus recovery.
Keep scrolling to the top for questions above the control, including the Tensorlake key question.

This is the close path in R-FCTN5. The separate `refused-settings-save-shows-no-reason.md` covers the page’s Save
button.
