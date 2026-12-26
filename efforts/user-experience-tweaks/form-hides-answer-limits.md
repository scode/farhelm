# A question form doesn't say what it accepts until the user gets it wrong

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent can limit an answer: at most two choices, a number from 1 to 10, a date in one notation. The form knows the
limit but doesn't show it. The user picks four options under the words `Select all that apply` and is then told to
choose no more than two, or types `Friday` and is then told to enter a date as YYYY-MM-DD.

## Details

`dock_body` in `crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs` (the `let hint = match` block near line
1392) chooses the hint from `takes_many` and `required` alone. `sync_field` (577-586) sets the placeholder to
`Your answer` or `Your answer (optional)` for every kind of field. The limits are in `QuestionFieldKind`
(`crates/farhelm-proto/src/direct_agent/question.rs:110-166`), and the words for them exist only as errors
(`QuestionProblem`, 556-586). `Form::problem` in `crates/gui/farhelm-gui/src/direct_agent/question.rs` holds every
problem back until the user tries to go on, except a text that is too long. A number with two bounds names one bound per
try.

A fix would derive the hint from the field: `Select up to 2`, `Select 1 to 3`, `A date, YYYY-MM-DD`,
`A whole number from 1 to 10`. Verify with a form for each limit.

Confidence: confirmed from source for the form. Unverified premise: that an agent in use sends such limits. The recorded
Antigravity questions are choices and plain text without any, but R-FW5K0 lists the limits as part of a supported form.

Suggested bucket: `other`. The refusal is clear and nothing entered is lost.

Possible cover: R-2TX7X says that problems show once the user tries to go on. R-YC4WY says that Farhelm adds nothing the
request doesn't say, and these limits are in the request. Neither accepts hiding them.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
