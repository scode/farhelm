# A dictated prompt that Farhelm leaves unsent looks as if it had been sent

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Dictation is normally: speak, let go, sent. In several ordinary cases Farhelm puts the prompt in the agent's input but
does not send it. Examples are a menu or dialog the user opened while the recording uploaded, something they typed
meanwhile, a question or permission request that appeared, text already in the editor, or an agent whose status Farhelm
does not know. Holding it back is right, but nothing says that it happened. The upload line disappears exactly as it
does after a prompt that was sent.

The user turns to something else and finds out much later that the agent never started.

## Details

Terminal agents: `upload_input` (`crates/gui/farhelm-gui/src/terminal/attached.rs:1871-1895`) leaves out the carriage
return when the status is unknown, the input count changed, text was being composed or a focus-taking layer was open.
`attachment_uploaded` then sends the text and tells nobody.

Directly integrated agents: `voice_prompt` (`direct_agent/view.rs:5752-5768`) computes `send`, puts the text in the
editor and has no branch for the case where it does not send. The same function does explain itself when an input method
holds text (`view.rs:5739-5745`), and pressing Enter behind a question says to answer the question first
(`view.rs:4113-4117`).

`voice_during_an_ask_only_prepares_the_draft` (`direct_agent/tests.rs:10350`) and
`a_dictated_prompt_stays_a_draft_while_a_form_waits` (`direct_agent/tests/questions.rs:1391`) pin the draft and check no
message.

Fix: whenever a dictated prompt ends up unsent, say so where the upload was shown, for example "Dictated prompt added
but not sent. Press Enter to send it." Behind a question or permission request, name that instead. Clear it on the next
Enter or edit.

Confidence: confirmed from source. Suggested bucket: `other`. The prompt is visible in the input and nothing is lost.

Possible cover: R-D30DP and R-27FD6 (`CONTRACT/voice-dictation.md`) specify when Enter is withheld and the prompt stays
a draft. Neither asks for a message or says that silence is accepted. The website documents the cases; the app does not.
One case is covered elsewhere: the plan `keep-dictated-speech` keeps the recording, with a reason and Send, when the
user switched to another tab or session before the upload ended. This file is about the cases where the agent is still
on screen.

It came from the whole-product user-experience review, by reading the source. Nothing was run.
