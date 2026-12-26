# After declining a question, the user can no longer read what was asked

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks three questions with described choices. None of them fits quite, so the user declines in order to answer
in their own words. The row left in the conversation repeats only the agent's introductory sentence. The user wants to
write that the second choice is right with a change, and can't see what the second choice was. They have to ask the
agent to repeat itself.

## Details

`question_body` (`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2736-2801`) prints the message and stops for
every outcome except an answered one. The outcomes Declined, Cancelled and Withdrawn carry no fields
(`crates/farhelm-proto/src/direct_agent/question.rs`), while Answered carries the title, the description and all fields.
The host still holds the fields when it settles the form. `QuestionWait::resolved`
(`crates/farhelm-supervisor/src/direct_agent/acp/elicitation.rs:1007-1025`) also shortens the message for these
outcomes, since such a form 'needs no more than enough to recognize it by'.

A fix would keep what was asked for unanswered forms too and draw it when the row is opened, without anything the user
had entered. That changes the stream and the saved history, within the size limits that answered questions have. Keeping
the fields in the app alone would lose them on a reconnect.

Confidence: confirmed from source. Suggested bucket: `other`: nothing of the user's is lost, and the agent can be asked
again.

Possible cover: R-YC4WY says that such a form 'says so with its message, and shows nothing of what had been entered,
since the agent never got it'. That reason is about the user's entries and not about the agent's questions.
`form-answers-lost-when-dropped.md` is about the entries.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.

The same happens without any action of the user. The agent puts up a form while they are away, the turn ends, and the
row says only that the question was withdrawn, followed by the agent's introduction.
`crates/gui/farhelm-gui/src/direct_agent/tests/questions.rs:1871-1900` pins the three rows. R-F20D9 says that an opened
form nobody answered shows "only its message", so that rule changes too.
