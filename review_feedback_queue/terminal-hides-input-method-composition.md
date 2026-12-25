# Text being composed with an input method is invisible in a terminal

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

People who write to an agent in Chinese, Japanese or Korean use an input method: they type sounds or parts of a
character, see the result build up at the cursor, and pick from a list. In a Farhelm terminal the text being built up is
not shown at all, and Farhelm does not tell the system where the cursor is, so the list cannot be placed beside it. The
person types blind until each phrase is committed, on every prompt.

The committed text does reach the agent. Until then it can look as if the terminal is ignoring the keyboard. In Korean
the last syllable stays invisible until something commits it. On a Mac, the waiting accent of a dead key is hidden in
the same way.

## Details

Suggested bucket: `high`. It affects every prompt for these users and nobody else.

Confidence: confirmed from source that nothing is drawn and no position is given. How each input method looks without a
position was not observed.

- `mark_text` (`crates/gui/farhelm-gui/src/terminal/attached.rs:4550`) records only the length of the composition. Its
  comment says 'recorded, neither drawn nor sent'.

- `TerminalInputHandler::bounds_for_range` (`attached.rs:4653`) returns `None`. On a Mac,
  `first_rect_for_character_range` (`vendor/gpui_platform_macos/src/window.rs:3878`) then answers with an empty
  rectangle at the screen's origin. On X11 the window reports no position
  (`vendor/gpui_platform_linux/src/linux/x11/window.rs:1301`).

- `a_composition_reaches_the_program_only_when_it_commits` (`terminal/attached/tests.rs:10649`) covers the committed
  text.

Possible cover: the module docs (`attached.rs:213`), the comment on `TerminalInputHandler` and
`docs/gpui/parity/terminal.md:1012` say that input method support stays at what GPUI gives, 'decided by the maintainer
on 2026-11-12', during the migration from the old app. No rule in the specification says so. `R-CAP7W` promises what
works over plain SSH, and `R-PT2FR`'s list, 'the whole set of accepted divergences', does not name it. Triage should
either confirm the decision and add it to `R-PT2FR`, or reopen it.

Verify: focus a terminal with a Japanese input source on a Mac and type a phrase without committing it.

Fix, in two independent steps. Returning the cursor cell's bounds from `bounds_for_range` is small and lets the system
place the candidate window. Drawing the marked text underlined over the cells from the cursor on shows what is being
typed.

This came from the whole-product user-experience review at the reviewed commit. It is based on reading source.
