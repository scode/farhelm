# A refusal under the launcher's command box stays after the user has fixed its cause in the form

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has New sandbox chosen, types a folder in the command box and is told "New containers and sandboxes always start
in their home folder". They switch Host back to an ordinary machine and set the folder in the form. The warning is still
there, above a form that is ready to launch, so they doubt whether the folder will be used.

## Details

The message is `search_box.refusal`. It is cleared by typing in the box, by an arrow key, by the next pick from search
(crates/gui/farhelm-gui/src/launcher/view/search.rs:295, 315, 325 and 458) and by a successful pick of a recent setup in
the side list (crates/gui/farhelm-gui/src/launcher/view/search/start.rs:154). Every edit of the form ends in `changed()`
(crates/gui/farhelm-gui/src/launcher/view.rs:1116-1133), whose comment says it clears messages "so the user is never
told about a draft they already changed". It clears the others and not this one. Choosing a host ends there too.

To verify, choose New sandbox, take "Use this path" for `/srv/app`, then choose an ordinary host.

A fix would clear `search_box.refusal` in `changed()`, after checking that no refusal is set and followed by `changed()`
in the same action.

Confidence: confirmed from source. Bucket: `other`; the message is stale and nothing else goes wrong. No rule or record
was found that covers it. This finding came from the whole-product user-experience review and was read from source, not
run.
