# A question form or command menu that doesn't fit gives no sign of more

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In a small window an agent asks a question with a long explanation and several options. The last options and the `Other`
box are below the edge, and nothing says so. The buttons stay in view, so the form looks complete, and the user picks
from what they see. If the agent suggested an option that is out of view, Enter sends it unseen. The menu of slash
commands cuts off a long list of commands in the same way.

## Details

`question_dock` (`crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:1205-1235`) draws the form's body in a
plain `overflow_y_scroll` box inside `focus::scroll_region` and `scroll_stop_on`. Neither draws a scrollbar or another
cue. The command menu in `crates/gui/farhelm-gui/src/direct_agent/slash.rs:2250-2256` is limited to 260 px and does the
same. A row cut in the middle can hint at more, but only by chance.

A new form starts scrolled to its top, and only moving the highlight or picking scrolls to a row, so a suggested option
below the edge isn't brought into view. `dock_enter` (778-800) lets Enter in the empty prompt editor submit it once the
400 ms pause is over. `dock_ready` doesn't ask whether the marked option was visible. A permission request does require
that its option was shown whole (R-K1HWE).

Main now has `components/more_mark.rs`, which draws `N more lines` beside a scrolling box and was made for approval
cards. A fix could use it for both boxes, or the thumb that the upload strip has. It could also scroll a marked option
into view when the form opens, and hold Enter until that option has been in view.
`permission-request-cut-off-unmarked.md` reports the missing mark for permission requests.

Confidence: confirmed from source that no cue is drawn and that visibility isn't checked. Not measured: how often forms
overflow. No recorded Antigravity question has a suggested option.

Suggested bucket: `other`. It would be `high` if agents often suggest an answer.

Possible cover: R-YC4WY says that in the smallest window only the form's own text scrolls. It doesn't speak about a cue.
FILTER.md's filter on dialog explanations out of view doesn't match, since options and commands are concerned and not an
explanation.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
