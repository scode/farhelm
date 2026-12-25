# The dictation key does nothing and says nothing while an agent's question form is open

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In an Antigravity (Farhelm) session the agent asks a question, and a form with a text box takes the place of the prompt
editor. A user who normally dictates clicks the text box, holds the dictation key and speaks the answer. Nothing
happens: no recording indicator, no message, no text. They cannot tell whether the microphone, the shortcut or the form
is at fault.

Other places where dictation cannot start do say why, for example a shell tab.

## Details

`DirectAgentView::voice_focused` is false whenever the form is open
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:5602-5609`). `press_shortcut` returns false when the surface is not
focused (`crates/gui/farhelm-gui/src/voice/controller.rs:404-406`), before the code that shows reasons such as "Voice
dictation works only in the main tab of an agent session." The end of
`a_dictated_prompt_stays_a_draft_while_a_form_waits` (`direct_agent/tests/questions.rs:1391`) pins that nothing starts.

Minimizing the form brings dictation back in the prompt editor, but a prompt cannot be sent from there until the
question is answered.

Fix: when a form is open and holds the focus, show a message such as "Dictation can't answer a question. Type your
answer." For the default lone modifier key, show it only on a clean tap or hold, so that typing a symbol with Right
Option in the text box does not raise it (see `trailing-lone-modifier-chord-leaves-voice-error-pill.md` in
`TRIAGE_OUTCOMES_ARCHIVE.md`).

Confidence: confirmed from source. Suggested bucket: `other`, since typing works and nothing is lost.

Possible cover: R-6VHWT (`CONTRACT/voice-dictation.md`) says "It starts nothing in a direct agent's open form (R-YC4WY),
whose text field takes no dictation." That settles that nothing records. It does not mention the silence, and its next
sentences ask for a visible refusal in a shell tab.

It came from the whole-product user-experience review, by reading the source. Nothing was run.
