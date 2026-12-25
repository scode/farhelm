# Launching with a deleted custom agent says only that it is no longer registered

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user opens the launcher with an agent of their own that has since been deleted in Settings, for example from a recent
setup or a clone. Launch refuses with "The selected custom agent is no longer registered". It does not say that they can
choose another agent, or register this one again in Settings. "Registered" is also a word for the inner workings; the
rest of the app says the agent "was deleted".

## Details

Bucket: `other`. The refusal is correct and the way on is easy to guess; only the wording is poor.

The sentence is in `crates/gui/farhelm-gui/src/launcher/request.rs:424-430`. Two other places word the same state
better. The Command tab says "This custom agent was deleted. Choose Custom to keep running this command."
(`request.rs:366-375`), or, in Restart with, "Register it again in Settings before restarting." The agent button's hover
help says "This custom agent was deleted. Choose another agent to launch." (`launcher/view/choices.rs:444`).

Verify: read the refusal for an Agent tab draft whose registration is deleted. The golden
`launcher-agent-registration-deleted` pins the text and changes with it.

Fix: use the button's sentence for the refusal, so that both say the same. In Restart with, where the agent is fixed,
use the "Register it again in Settings" wording.

Possible cover: R-0GZCQ asks that errors say what the user can do, which this one does not. No queue item covers it.

Confidence: confirmed from source.

This finding came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. It rests
on reading the source; nothing was run.
