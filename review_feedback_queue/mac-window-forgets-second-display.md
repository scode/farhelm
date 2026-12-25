# On a Mac the window always reopens on the primary display

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user with a MacBook and an external monitor that is not the primary display keeps a large Farhelm window on that
monitor. After quitting and reopening, or after "Restart to update", the window opens on the laptop screen even though
the monitor is still connected. If the large size does not fit there, the size is thrown away too and the window opens
small and centered. The user drags it back and resizes it at every launch. No setting changes this and nothing explains
it.

## Details

`facts` (`crates/gui/farhelm-gui/src/desktop.rs:349`) reports only the primary display on macOS and marks positions as
untrusted while the window is on another one. `current_normal` (`crates/farhelm-desktop/src/window_state.rs:213`) then
saves the window's new size together with the last origin it had on the primary display. At the next launch
`usable_rect` (`window_state.rs:153`) requires that combined rectangle to lie wholly inside the primary display. When it
does not, `safe_fallback` (`window_state.rs:188`) opens at most 1100 by 760, centered. The window options name no
display (`window_options_at`, `crates/gui/farhelm-gui/src/bootstrap.rs:191`), so the toolkit uses the primary one. The
comment above `facts` calls this a recorded deviation from the old app, which saved global positions.

Verify: read those functions, or on a Mac with two displays move the window to the secondary one, quit and reopen.

Fix: save a stable display identity with the frame, open on that display when it is connected, and keep the size when
only the position is unusable.

Suggested bucket: `high`. The annoyance is moderate, but it repeats at every launch for everyone with this common setup.
Confidence: confirmed from source; not observed running.

Possible cover: R-19MF7 (`crates/farhelm-desktop/INTERNALS.md`) says "Gap: a window last moved to a secondary display
reopens on the primary display." It explains the cause, does not say the gap is accepted, and does not mention the lost
size. R-PQG7D (`CONTRACT/desktop-chrome-and-ui.md`) promises the opposite: the rectangle comes back when it fits a
currently connected display. `unfitting-frame-reopens-maximized.md` concerns only the maximized state, and its decided
change edits R-PQG7D as well.

This comes from the whole-product user-experience review at the reviewed commit, by source reading. Nothing was built or
run.
