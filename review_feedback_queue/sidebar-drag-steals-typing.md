# Resizing the sidebar with the mouse takes the keyboard away from the agent

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user is typing a prompt to an agent, drags the sidebar's edge to give the terminal more room, and types on. Nothing
appears: the thin edge now holds the keyboard and drops the keys. If they press Left to correct a word, the sidebar
shrinks by 10 pixels and that width is saved. A single stray click or right-click on the edge does the same. Nothing on
screen shows that the terminal lost the keyboard until a key has been pressed. They have to click the terminal to go on.

## Details

The grip's press handler (`crates/gui/farhelm-gui/src/components/divider.rs:259-261`) moves focus to the divider for a
press of any mouse button. The end of a drag and the double-click reset (`Sidebar::drag` and `Sidebar::reset`,
`crates/gui/farhelm-gui/src/sidebar.rs:214` and `:260`) only write the width. The divider takes unmodified Left and
Right (`divider.rs:207-221`), and other keys have nowhere to go. The terminal takes focus back only when nothing holds
it (R-S0XCJ, R-QTNR6 in `CONTRACT/keyboard-focus.md`). The focus ring is drawn only after a key press.

The module documentation gives parity with the old web handle as the reason. Two tests in
`crates/gui/farhelm-gui/src/sidebar/tests.rs` pin the behavior:
`a_press_on_the_grip_focuses_the_divider_under_either_click_rule` and
`a_right_or_middle_press_on_the_grip_focuses_the_divider_and_starts_no_drag`.

Verify: with a session open, drag the edge and check which element holds focus.

Fix: leave focus alone on a pointer press and keep Tab as the way to reach the edge for the arrow keys. Alternatively
return focus to where it was when the gesture ends.

Suggested bucket: `high`. It is common and silently breaks typing to an agent. One reviewer suggested `other`, since
only a few keystrokes are lost and a click recovers. Confidence: confirmed from source; not executed.

Possible cover: R-CG77E (`CONTRACT/desktop-chrome-and-ui.md`) says the focused separator steps with Left and Right. No
rule says that a mouse press should leave focus there.

This comes from the whole-product user-experience review at the reviewed commit, by source reading. Nothing was built or
run.
