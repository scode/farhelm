# A required question with several choices can't be answered with none

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks which optional checks it should run and requires an answer, with no minimum number of choices. The user
wants none of them. With nothing selected, the form says `This answer is required`. There is no choice for none, and the
question can't be skipped. The review stays closed too, so the answers to the other questions can't be sent. The user
picks something untrue, or declines and writes everything again as a prompt.

## Details

`Form::value` (`crates/gui/farhelm-gui/src/direct_agent/question.rs:354-392`) treats an empty selection as no answer
unless the agent's declared default is itself an empty list (`empty_answers`). The shared check then reports `Missing`
(`crates/farhelm-proto/src/direct_agent/question.rs:559-561`). The host's side would take the empty list: a required
list without a minimum permits one, and `content` in `crates/farhelm-supervisor/src/direct_agent/acp/elicitation.rs`
writes an empty array.

A fix needs an explicit act, so that a question passed over by accident isn't sent as none. It could be a
`None of these` row for a required question with several choices and no minimum, shown in the review as an empty default
already is.

Confidence: confirmed from source. Unverified premise: that an agent in use sends a required question of this kind. The
recorded Antigravity requests have no `required` list. R-FW5K0 supports one, so a form relayed from another tool could.

Suggested bucket: `other`: it needs a particular form, and declining and writing a prompt gets around it.

Possible cover: R-2TX7X says that a user who toggles every option off gave no answer. It gives the difference between no
answer and an empty selection as the reason, and doesn't discuss a question that must be answered. R-YC4WY's 'A form
with nothing filled in is not submitted' is about a form without any answer.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
