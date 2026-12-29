# Entering fullscreen before the first save loses the window’s opening maximized state

Reviewed commit: 1286efdb8cf133048acde8036d8f522ce89baa65

## TLDR

If Farhelm opens maximized on first use and enters fullscreen immediately, it can reopen unmaximized next time.

## Details

Review launch-6/l6 at 1286efdb8cf133048acde8036d8f522ce89baa65

crates/gui/farhelm-gui/src/desktop.rs:482-499,517-535 reports opening immediately and replaces the pending report before
settling. crates/farhelm-desktop/src/window_state.rs:349-352,381-388 seeds only normal for an already maximized opening.
If fullscreen arrives before the first flush, :427-429 applies only fullscreen. At :248-252,269-274,407-421 the prior
flag is still false by default, so Farhelm writes the fallback rectangle with false. R-6M63Z requires preserving
maximize through fullscreen. Compare the settled test at :826-849 with the immediate case at :983 onward. Seed
MaximizeState along with the fallback for a nonfullscreen maximized opening. Cover fullscreen before settling without
retaining intermediate zoom geometry.

Suggested bucket: other, window convenience. Confidence: confirmed conditional route at the frame keeper interface.
Discovery 2 checked desktop.rs:398-407,482-499,517-535. An opening maximized observation is an expressly supported input
(window_state.rs:984-1017). Each new report replaces the timer, and settlement resamples fullscreen before flushing.
Given fullscreen before settlement, no platform-specific intermediate observation has to occur. No frequency claim about
window managers or measured timing.

Possible coverage: none
