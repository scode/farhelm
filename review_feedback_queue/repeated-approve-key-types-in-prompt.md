# Pressing y again a moment too early turns off the answer keys

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks for several permissions one after another, and the user approves each with `y`. On a remote host the
answered request stays for a moment, or the next one appears at once, and the user presses `y` before it takes answers.
The letter lands in the prompt editor. From then on `y` only types more letters, the arrows no longer pick an answer,
and Enter sends `y` to the agent as a prompt. The user has to notice the stray letter and delete it.

## Details

`ask_ready` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:4491-4513`) refuses while an answer is on its way and for
400 ms after a request is shown. `ask_key` (4552) then returns nothing, and `key_down` (4607-4656) lets the letter
through to the editor. `has_draft` (4458) counts any text, so the plain keys and Enter's choice are off from then on.
The key line changes to `Alt+1–3 answers while you type`, which is the only hint.

A fix could take and drop a lone answer key pressed while a request is dimmed and the editor is empty, in the first
moment after the user answered with such a key. It must not swallow the first letter of a message, which is what the
present rule protects. If the plain letters stop answering (`first-letter-answers-permission-request.md`), this goes
away with them.

Confidence: confirmed from source. Suggested bucket: `other`: the look says that the request isn't ready, and deleting
the letter puts it right. It would be `high` if approving in a run is common.

Possible cover: R-N40W8 says that what the user types during the pause goes to the editor. Its purpose is that a message
isn't lost, and it doesn't speak about an answer key pressed twice.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
