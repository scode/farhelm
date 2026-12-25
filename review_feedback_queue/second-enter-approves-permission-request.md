# Pressing Enter again after replying in words approves the request

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks to run a command in the wrong folder. The user types `please use the other folder` and presses Enter. The
message goes to the queue, the prompt editor is empty again, and the request is still there. After a second or two the
user presses Enter once more to make something happen. That approves the command they had just objected to. Their
message reaches the agent only afterwards.

## Details

With an empty prompt editor, `submit` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:3950-3965`) answers the waiting
request with the highlighted option as soon as `ask_ready` passes. A new request starts with its first option
highlighted (`ask_bar`, near 8357), which is the agent's own order and normally allow once. The message before it goes
to the queue, since only a question form holds a prompt back (`send_prompt`, 4082-4117).

The maintainer has already met this case. The test `an_emptied_editor_pauses_the_answers` (`tests.rs:6218-6250`) says
that a user who answered in words and pressed Enter twice approved the request with the second. The remedy is a 400 ms
pause after the editor empties, which stops only a quick second press. The test also pins that Enter answers once the
pause is over.

The same happens without a message: Up and then Enter, the shell habit for repeating the last command, moves a highlight
that is already on the first answer and then approves.

A fix could require a deliberate choice, such as an arrow, a digit or a click, before Enter answers once a message has
been sent past the waiting request. It could also start a request with no option highlighted.
`reply-to-permission-waits-unexplained.md` covers why the user presses Enter again.

Confidence: confirmed from source and tests for the behavior. That users press Enter again after a pause is likely, not
observed.

Suggested bucket: `highest`, uncertain. The action approved is one the user had just refused. It would be `high` if an
unintended approval doesn't count as a security consequence.

Possible cover: R-N40W8 states the pause 'so a quick second Enter after sending a message doesn't approve what the
message was about'. It doesn't speak about a later one. R-P8XKC specifies that Enter answers when the editor is empty.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
