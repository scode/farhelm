# Everything typed into a question form is lost when the form goes away

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user spends minutes writing an answer in an agent's question form. The agent takes the question back, or its turn
ends, and the form is replaced by an empty prompt editor. The text is nowhere, although it would be just what to send as
the next prompt. One click does the same: `Cancel question`, read as closing the form for now, discards every answer and
tells the agent that the question was dismissed. `Decline` stands beside it and seems to mean the same.

## Details

`follow_questions` (`crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:374-411`) drops the form as soon as
it no longer waits and calls `drafts::forget_question` (`crates/gui/farhelm-gui/src/drafts.rs:492`). The host takes a
form back when the turn is cancelled or ends, when the agent asks for it, and when output is lost (`withdraw_questions`
in `crates/farhelm-supervisor/src/direct_agent/acp.rs`). `respond` (`question_dock.rs:997-1032`) sends Decline and
Cancel question at once, whatever has been entered. Focus moves to the prompt editor, so the rest of a sentence being
typed lands there.

Prompts are treated the other way. One cleared with Ctrl+C goes to the prompt history (`interrupt`,
`view.rs:4294-4305`), and an unsent one comes back into the editor (R-A70GF).

The two buttons look alike and stand side by side (`dock_footer`, from 1658). Only their hover texts differ,
`Dismiss this question without an answer` and `Tell the agent you won't answer`, and the row left in the transcript uses
a third word, `Question dismissed`. The button the user wanted, Minimize, is on the activity line.

A fix could put the typed text of a dropped form in the prompt history and say so, and ask first, or offer Minimize,
when a form with answers is cancelled or declined. The labels could say what the agent is told. Take care not to keep
more than the user's own text (R-FW5K0 keeps it out of logs).

Confidence: confirmed from source. How often a real agent takes a question back while it waits was not observed; the
buttons don't depend on it.

Suggested bucket: `other`. The bucket rules say that unsent form input is not user-owned work. It would be `high` if
long written answers are common.

Possible cover: R-YC4WY says that an unanswered form 'shows nothing of what had been entered, since the agent never got
it' and that Cancel question 'dismisses the question without saying so'. That explains the transcript row and the
protocol, not the loss of the user's own copy.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
