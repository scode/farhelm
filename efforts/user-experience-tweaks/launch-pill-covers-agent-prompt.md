# The launch progress box covers the bottom of the terminal the user went back to

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Making a new container or sandbox can take minutes, and the app is meant to let the user carry on in another session
meanwhile. The progress box, however, is painted over the bottom middle of the window until the launch ends. That is
where an agent usually shows its input line and newest output, so the user types without seeing part of the text. The
box shows a step, an explanation and two lines of build output, so it hides several rows. It has no close button, and a
click on it goes to whatever is underneath.

## Details

`crates/gui/farhelm-gui/src/layers.rs:3146-3163` (`LateBox::WindowBottom`) centers the pill across the window with its
lower edge 20 px above the bottom, over the page and nearly every layer, and nothing reserves room for it. The open
session's terminal runs down to a details bar at least 30 px high (`session_pane/details.rs:119`), so about 10 px of the
box lie over the bar and the rest over the terminal. `launcher/pill.rs` gives it an opaque fill, a text column of up to
480 px (`WORDS_WIDTH`), a step, a wrapped explanation and up to two lines of build output (`MESSAGE_LINES`). It appears
after two seconds and goes only when the launch settles. The test
`the_launch_pill_sits_at_the_windows_bottom_and_a_press_passes_through` in `layers_tests.rs` pins the place.

The same box lies over the footer of a tall dialog, where a click can reach a button the user cannot see.

Fix: show the report where it takes its own space, such as the foot of the sidebar, or shrink it to one short line once
the user has moved on.

To verify, launch into a container whose image must be built, switch to a session that runs an agent and type.

Confidence: confirmed from source for the place, the duration and the missing control. It is likely, not verified, that
the input line is hidden: that depends on the agent drawing it in the last rows and on the window's width. Suggested
bucket: `high`, because the wait is common for container and sandbox users and gets in the way of typing for its whole
length. If it turns out to hide little, `other` fits.

Possible cover: R-T05PQ and R-E733N specify the place, and R-FQ0R9 that pills take no input. None accepts hiding the
terminal. A code comment on `show_launch_pill` in `layers.rs` is about dialogs.

Found by the whole-product user-experience review. Source reading only; nothing was run.
