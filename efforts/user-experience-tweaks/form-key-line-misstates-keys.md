# The key line of a question form leaves out or misstates the keys that matter

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The line under an agent's question says which keys work, and three times it leaves the user stuck. With options and an
`Other` box on screen, typing an own answer does nothing, a digit picks an option, and nothing says that Tab reaches the
box. In the box, which takes several lines, Enter sends the answer for good and nothing says that Shift+Enter starts a
new line. With focus on a button such as Decline, the line still says that Space selects, but Space presses the button.

## Details

`dock_keys` (`crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:1838-1851`) chooses its words from the
stage, from whether a choice is on screen and from whether the text box has focus.

The `Other` box: `focus_dock` puts focus on the options whenever there are any. `dock_key` (833-900) returns `false` for
a letter there, and with no text field focused the letter goes nowhere. `Tab Answer` is shown only on a screen without
options, so never on the screen that has both, which is how a single Antigravity question looks.

The line break: a text field without a format gets the prompt editor's kind of box (`sync_field`, 566-572), where Enter
submits and Shift+Enter breaks the line (`crates/gui/farhelm-gui/src/components/text_input.rs:958-985`). The prompt
editor's help names Shift+Enter (`view.rs:8733`). The form's help says only `Your answer to this question`.

Focus on a button: the arrows and Space act on the options only while the options have focus. `option_rows` (1483-1484)
hides the highlight in this state because it means 'here is what Space picks', so the line contradicts the drawing. On
Linux a click focuses a button, so clicking Submit too early and then following the line presses Submit again. After Tab
to Decline or Cancel question, Space ends the question.

A fix would name Tab for the other answer when a text box shares the screen, add Shift+Enter where the box takes lines,
and name the button's keys or none while a button has focus. Letting a printed letter move into the `Other` box and type
there would remove the first case.

Confidence: confirmed from source. Suggested bucket: `other`: the mouse works, focus is drawn on the button, and Enter's
own meaning is on screen.

Possible cover: R-YC4WY says what the keys do and R-40VYY says that focus goes to the options. Neither speaks about what
the line tells the user.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
