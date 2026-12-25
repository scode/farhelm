# Clicking Back repeatedly in a question form ends on Decline

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user is on a later question and clicks Back several times to return to the first one, as in any wizard. The first
question has no Back button, and Decline now stands exactly where Back was. The next click declines the form. The agent
is told that the user won't answer, the form goes away, and everything entered is lost, without a question and without a
way back.

## Details

`dock_footer` in `crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs` (the `buttons` list from about line
1720) always puts Cancel question and Decline first and adds Back only when the step is above 0. The key line before
them takes the free width (`flex_1`), so the buttons are packed against the right edge. When steps 1 and 2 have the same
buttons to the right of Back, which is the case in Antigravity's all-optional forms of three or more steps, Decline's
right edge lands where Back's was.

`go` (957-998) starts the 400 ms pause over only when the form changes between its questions and its review (979-981).
Going from step 2 to step 1 leaves Decline ready at once, and `act_clicked` accepts any whole fresh click. When the form
is settled, `follow_questions` drops the kept answers (`drafts::forget_question`).

The buttons also shift in other moves: from an optional step back to a required one Skip goes away, and from the last
step back Review now appears.

A fix would keep Back in place and disabled on the first step, or give Cancel question and Decline a place of their own
at the left edge. Starting the pause over on every step helps only against a fast click. Verify by staging
`export_batch`, going to step 3 and clicking three times at Back's position.

Confidence: confirmed from source while the buttons fit on one line. In a pane so narrow that they wrap, the places
differ. Nothing was rendered.

Suggested bucket: `high`: ordinary clicking misinforms the agent and loses all the answers. It is not `highest`, since
the answers are unsent form input.

Possible cover: R-K1HWE starts the pause over between the questions and the review, 'where the button in that place
means something else', and does not mention moves between questions. The same reason applies here.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
