# A screen reader can repeat an old Update ready announcement

Reviewed commit: ca52fce61a389d03d6dd0e6e7a7bf5eb61419f71

## TLDR

Long after a manual check, a screen reader can encounter the hidden Update ready message again. The version button
already says the update is ready.

## Details

In `crates/gui/farhelm-gui/src/update_readout/view.rs`, `announcement` can keep returning Update ready after the check.
Clear the hidden message after about five seconds per request, as for Up to date. Keep the visible mark and the button’s
spoken label until the update stops waiting. Verify that another manual check announces its own result (R-CN3TN).
