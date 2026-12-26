# Clicking an unavailable button hides the explanation of why it is unavailable

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A session's Restart button is grey. The user moves to it and clicks at once, and nothing happens. Farhelm's reason is
hover help that would have appeared after a third of a second, but the click cancels it. Keeping the pointer there,
moving it within the button or clicking again brings nothing. Only leaving the button and coming back shows why it is
unavailable. A user who was reading the help and clicks to try anyway sees it vanish.

## Details

The window-wide press listener in `focus::root` (`crates/gui/farhelm-gui/src/focus.rs`) calls `layers::pointer_pressed`
for every press, without asking whether a control under it is available. (At the reviewed commit each control's own
listener in `with_hover_help` made the call.) `pointer_pressed` (`crates/gui/farhelm-gui/src/layers/tooltip.rs:622`)
puts the help away and marks the pressed control as the one already decided for. After that `settle_hover` (line 659)
sees no change, and `hover_moved` (line 535) restarts only a wait that is still pending.

The test `a_press_puts_a_controls_help_away_while_the_pointer_rests_on_it`
(`crates/gui/farhelm-gui/src/components/tests/hover_help.rs`) gives the reason: help came back over the page a Settings
button had just opened. A press on an unavailable control opens nothing. The launcher's main button writes its reason
beside it when pressed, so it is less affected.

Fix: do not put help away for a press on a disabled or busy control, or show it at once on such a press.

Suggested bucket: `other`. It is common, but leaving and returning cures it. Confidence: confirmed from source; not
observed running.

Possible cover: R-MJM9P (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`) says a press puts away help shown by keyboard
focus. It says nothing about unavailable controls. The opposite fault, focus help that stayed after a press on empty
space, is fixed.

This comes from the whole-product user-experience review at the reviewed commit, by source reading. Nothing was built or
run.
