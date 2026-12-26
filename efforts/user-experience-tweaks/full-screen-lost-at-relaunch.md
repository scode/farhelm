# Farhelm forgets full screen at every relaunch, including Restart to update

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A Mac user keeps Farhelm in its own full screen space. They press "Restart to update" and Farhelm comes back as an
ordinary window on the desktop, at the size it had before full screen or at the default size. They press the full screen
keys again. The same happens after every quit or reboot. Farhelm remembers a maximized window, so forgetting this looks
like a fault.

## Details

The saved record (`WindowState`, `crates/farhelm-desktop/src/window_state.rs:54`) holds the ordinary frame and a
maximized flag. `FrameKeeper::apply` (line 379) keeps the earlier frame while the window is full screen and saves
nothing about it. `bounds_of` (`crates/gui/farhelm-gui/src/desktop.rs:426`) opens only an ordinary or a maximized
window. The test `maximize_keeps_the_ordinary_frame_and_fullscreen_is_not_saved` (`window_state.rs:802`) pins this.

Fix: save the flag and enter full screen once the window is open. Doing so at least after "Restart to update" would
cover the case where Farhelm itself asked for the relaunch.

Suggested bucket: `other`, since one key press per launch repairs it. Confidence: confirmed from source; not observed
running.

Possible cover: R-63YFC (`CONTRACT/desktop-chrome-and-ui.md`) says "Native fullscreen is not persisted across launches."
It gives no reason and does not call it accepted. If it is intended, the rule should say why.

This comes from the whole-product user-experience review at the reviewed commit, by source reading. Nothing was built or
run.
