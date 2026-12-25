# Half the steps of a multi-question form are named only Other

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks three questions, each with room for an own answer. Farhelm shows six steps. Every second one is named
`Other`, in the step buttons and in the review before sending. The user sees `Other: Skipped` three times and has to
work out from the order what each belongs to. On the page with the options nothing says that an own answer can be typed
on the next one. If they pick an option and also type an answer, both are sent, and nothing warns them as it does in a
form with one question.

## Details

`dock_steps` (`crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:1256-1333`) names each step by the field's
title and gives every step the help `Go to this question`. `review_row` (1596-1653) draws the title and the answer. The
agent's description, such as `A custom answer to: Where should the export appear?`, is drawn only on the step itself.
`Form::sends_both` (`crates/gui/farhelm-gui/src/direct_agent/question.rs:469-471`) is limited to forms of exactly two
fields.

This is the ordinary form of a request with several questions: `efforts/direct-agent-experience.md`, "What Antigravity
actually sends", records one with three choices and three optional text fields titled `Other`, and `export_batch` in
`tests/questions.rs` copies it.

A fix without pairing fields would show the field's description under its title in the review and in the step's help and
spoken name, at least where titles repeat. Verify by staging `export_batch` and opening the review.

Confidence: confirmed from source and the recorded shape. Suggested bucket: `other`: the order gives a hint, and the
review shows all that goes out.

What a rule covers: R-YC4WY says that 'two fields are never paired by their names' and that any other form 'shows one
field at a time', and the approved design chose one property per step. So the six steps themselves are settled. Neither
accepts equal names with the agent's own explanation left out.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
