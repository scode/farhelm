# A permission request takes the keyboard from a half-typed answer and doesn't give it back

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user is writing an answer to the agent's question and stops for a second to think. A permission request takes the
form's place. They type on with `and not production`. The `a` allows the requested command always, and the rest lands in
the prompt editor. If they had not paused, the whole rest of the sentence would land there. After they have dealt with
the request, the form does not come back. They have to find the Answer button to see that the first half is still there,
and join the halves by hand.

## Details

`follow_dock` (`crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:490-493`) puts an open form away as soon
as a permission request waits. `shrink` (242-246) clears `open` and `engaged` but leaves `decided` set, and nothing
remembers that Farhelm and not the user put the form away. So the form stays a line with an Answer button after the
request is settled. The test `a_permission_request_takes_the_place_of_an_open_form` (`tests/questions.rs:987-1013`) pins
this, and that focus is then in the prompt editor.

That editor is empty, since the text was in the form. So `ask_key`
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:4552-4596`) takes a plain `y`, `a`, `n` or digit as an answer once the
400 ms pause is over. A letter typed within the pause goes to the editor instead and stops later letters from answering,
so it takes a short pause in typing to approve by accident.

A fix has two parts. While a request has displaced a form that was in use, plain letters should not answer it until the
user acts on the request. When the last request is settled and the editor is still empty, the form should come back
where it was, with its own pause. The fix for `first-letter-answers-permission-request.md` would cover the first part.

Confidence: confirmed from source and tests for a form whose options have focus. Unverified: that focus moves from the
form's text box in the same way, and how often Antigravity asks for permission while its question waits.

Suggested bucket: `highest`, uncertain, for the accidental approval, as with the first-letter item. The displaced form
alone would be `other`, since nothing entered is lost.

Possible cover: R-N40W8 says that an open form gives way to a request, 'so no key can mean an answer to either'. R-YC4WY
says that nothing the user clears or finishes while they stay opens a waiting form. Both speak about which one is shown
and about opening by itself, not about a user in the middle of an answer. A test comment explains staying away by a
prompt begun since, which doesn't apply to an empty editor.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
