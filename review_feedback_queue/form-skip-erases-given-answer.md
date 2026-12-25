# Skip erases an answer that the question already has

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user has typed a paragraph for one question, goes on, and later comes back to reread it. To move on they press Skip,
meaning past this one. The next question appears, and the paragraph is gone. The review shows Skipped, and the answer
has to be written again.

## Details

`Form::skip` (`crates/gui/farhelm-gui/src/direct_agent/question.rs:532-535`) clears the field on screen and then goes
on. The footer offers Skip on every optional question, with or without an answer
(`crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:1742-1748`), and all of Antigravity's fields are
optional. The only sign is the hover text `Leave this one without an answer`.

A fix could leave Skip out once the question has an answer, since Next is beside it, or name it `Clear and skip`. Verify
by typing in one step of `export_batch`, going on, coming back and pressing Skip.

Confidence: confirmed from source. Suggested bucket: `other`: the loss is small, and the review shows it before anything
is sent.

Possible cover: R-YC4WY lists 'Skip for an optional field' and that a skipped field is shown as such in the review. It
doesn't mention an answer already there. `form-double-click-skips-question.md` is another way to press Skip on such a
question.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
