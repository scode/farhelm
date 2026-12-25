# The first letter of a message can approve a waiting permission request

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In a session with Antigravity (Farhelm), a permission request appears above the prompt editor, which keeps focus and
looks ready for typing. The user wants to say something about the request first and types `also run the tests`. The `a`
is not typed. It answers the request with allow always, so the command runs and the agent may not ask about such
commands again. `yes, but only in src` allows the command before the condition is written, and
`no, use the other folder` rejects at the first letter. Nothing asks first and nothing takes it back.

## Details

`ask_key` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:4552-4601`) turns an unmodified `y`, `a`, `n` or digit into
an answer whenever the editor has no text and no attachment and `ask_ready` (4491) passes. `key_down` (4607-4660) takes
the key before the editor sees it. The only protection is the 400 ms pause after the request is shown or the editor
empties, which covers a key already on its way but not a user who read first and then began a sentence. A capital letter
types, since a modified key is no answer.

The bar does show `y allow · a always · n reject` in small dim text, and the shortcuts page of the docs lists the keys.
Writing a prompt at that moment is a supported act, since prompts are queued while a request waits. The question form in
the same place avoids the problem: until the user takes it up, what they type stays their prompt (R-YC4WY).

The effect of allow always belongs to the agent. It works only if the agent offers such an option, as the requests in
the test fixtures do. Which options an installed Antigravity offers was not checked.

A fix could let plain letters type and keep Alt with a digit, the arrows with Enter, and the buttons. Smaller steps
would be to drop the plain key for allow always, or to let a letter only move the highlight. The test
`an_empty_editors_single_keys_and_arrows_answer_with_the_drawn_option` pins the present keys.

Confidence: confirmed from source for the keys. How often users start typing at that moment is a judgement.

Suggested bucket: `highest`, uncertain. An approval the user didn't intend lets an agent run a command, and allow always
lets later ones run unasked. It would be `high` if that is not counted as a security consequence, since harm also needs
the agent to do something unwanted.

Possible cover: R-N40W8 and R-K1HWE specify the keys, the empty editor and the pause. Their reasons concern keys pressed
too early, held keys and input methods. Neither mentions the first letter of a message or accepts that it answers.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
