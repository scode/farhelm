# In an agent's question form, Enter ignores the highlighted option

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

When an agent asks a multiple-choice question, a keyboard user moves the highlight to an option and presses Enter, as
they do in Farhelm's permission request and command menu. The highlighted option is not chosen. In a form with several
questions the form moves on and the question stays unanswered, which only the final review shows, as Skipped. In a form
with one question it says that nothing is filled in. If an option was already marked, by the user or by the agent's
suggestion, that other option is sent at once and can't be taken back.

## Details

`crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:872` passes Enter on the options to `advance` (939-953).
That submits a one-screen form or calls `Form::next`. Neither looks at the highlight. Up and Down only change `cursor`
(`move_cursor` in `crates/gui/farhelm-gui/src/direct_agent/question.rs`), while `Form::value` reads the chosen rows,
which Space, a digit or a click set. `option_rows` (`question_dock.rs:1479` on) draws the highlighted row with an accent
edge and a filled background, so it looks selected. The key line says `Space Select` and does not say what Enter does.

Antigravity's own questions have no required field (`efforts/direct-agent-experience.md`, "What Antigravity actually
sends", and `export_batch` in `tests/questions.rs`), so `Form::next` accepts the empty question and the silent skip is
the ordinary result. Sending the wrong option needs an earlier pick or an agent that declares a default. No recorded
request has a default.

To verify, open `export_batch`, press Down and Enter on each choice, and read the review. Then pick option 1 in a
one-screen form, press Down and Enter, and look at what is sent.

A fix for a single choice could let Enter take a highlight that the user has moved, or let the arrows choose as in a
radio group. For several choices, Enter could stay on the question while the highlight has moved and nothing is chosen,
and say that Space selects.

Confidence: confirmed from source. Suggested bucket: `high`, since a common keyboard habit leaves answers out or sends a
wrong one for good.

Possible cover: R-YC4WY says that the arrows move the highlight, that Space, a number or a click picks, and that Enter
goes on or submits. The approved design chose these keys. Neither discusses a highlight that differs from the choice.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
