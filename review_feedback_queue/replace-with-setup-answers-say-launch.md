# In Replace with, the setup question's answers say Launch although they replace the session

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Replace with starts a new session and then deletes the current one. If the user switches the agent to Grok Build or
Antigravity there, Farhelm asks whether to set up Restart. The answers read "Set up and launch" and "Launch without".
Either one carries out the whole replacement, including the deletion, while the form's own button says "Replace". When
nothing is running in the old session, no warning about the deletion is shown.

## Details

The question's words are fixed for every use of the launcher (`ask` in
`crates/gui/farhelm-gui/src/launcher/view/hook_question.rs`, near line 277). After either answer, the launcher continues
exactly as if its main button had been pressed. That button is labelled "Replace" here (`launcher/view.rs:2108-2114`),
and its help says "Start this session, then delete the old one and its state" (`view.rs:3307`). While the question is
open the main button does not respond, so the user has to answer or press Cancel first.

A session with something still running gets a visible warning
(`crates/gui/farhelm-gui/src/session_list/replace.rs:139-152`). A session with nothing running gets none. What remains
is the hint in the empty search box and the hover help of the main button.

To verify, open Replace with on an ended session, pick Grok Build with its setup off and read the answers.

Fix: take the verb from what the launcher is about to do, as the message about saved settings already does
(`view.rs:3185-3191`). For example "Set up and replace" and "Replace without", with help that names the deletion.

Suggested bucket: other. The user chose Replace with, so the deletion is expected in general. What is unclear is that
this answer performs it. It would be highest only if the question were held to be the confirmation of the deletion,
which it is not today. Confidence: confirmed from source.

Possible cover: none found that accepts the wording.

Found by the whole-product user-experience review of the commit above, by reading source and rules; nothing was run.
