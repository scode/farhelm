# A window slightly past the screen edge reopens at the default size

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A Mac user has Farhelm at 1400 by 850 with its right or bottom edge a little off the screen, which macOS allows and
people do routinely. They quit, or restart to update. Farhelm comes back as a smaller window in the middle of the
screen, as if it had forgotten them. They resize it, nudge it over the edge again, and the same happens at the next
launch.

## Details

`usable_rect` (`crates/farhelm-desktop/src/window_state.rs:153`) accepts a saved rectangle only when all four edges lie
inside one display. Otherwise `restore_frame` (line 75) goes to `safe_fallback` (line 188), which caps the size at 1100
by 760 without looking at the saved size. On Wayland `restore_rectangle` (line 173) keeps a size that fits and only
centers it, so the gentler behavior already exists in the file. The next settled report is saved as the ordinary frame
(`apply`, line 379), so the old size is then gone.

Verify: a saved frame with x 1000 and width 1000 on a display 1920 wide has its right edge at 2000 and yields 1100 by
760, centered. The test `restore_frame_picks_default_saved_or_fallback_by_record` (`window_state.rs:447`) covers the
fallback.

Fix: when the saved size fits the display, keep it and shift the origin just far enough to bring the window on screen.
When it does not fit, clamp the size to the display.

Suggested bucket: `other`. It recurs for people who place windows this way, and a resize repairs it. Confidence:
confirmed from source; not observed running.

Possible cover: R-PQG7D (`CONTRACT/desktop-chrome-and-ui.md`) and R-CXWY8 (`crates/farhelm-desktop/INTERNALS.md`)
specify the whole-frame fit check and the safe fallback. Neither says that losing the size is accepted, or why. The same
function drops the size when a window comes back from a second display, which is recorded in
`mac-window-forgets-second-display.md`.

This comes from the whole-product user-experience review at the reviewed commit, by source reading. Nothing was built or
run.
