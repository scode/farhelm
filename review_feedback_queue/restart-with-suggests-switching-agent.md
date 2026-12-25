# Restart with tells the user to switch agent, which that dialog does not allow

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user opens Restart with on a Codex session and types a Claude model. The field answers that the model belongs to
Claude and to switch to Claude to use it. Restart with keeps the agent fixed, so there is nothing to switch. The dialog
does not mention Replace with, which is the action that can start another agent in the same folder. The Restart button
stays blocked until the field is cleared.

## Details

Bucket: `other`. It is a dead-end instruction; nothing is lost.

`model_enter` (`crates/gui/farhelm-gui/src/launcher/view/model_field.rs:231-233`) shows `owned_elsewhere_message`
(`launcher/model.rs:237-252`) without looking at the dialog's mode. In Restart with the agent is drawn as a fixed value
(`launcher/view.rs:2204-2220`), and the model list leaves out other agents' models (`model_field.rs:103-116`), so the
code already knows that switching is impossible there. While the field has an error, the restart is refused with "Choose
a model before restarting" (`view.rs:1403-1408`).

Verify: in a Restart with draft for Codex, apply a listed Claude model ID and read the field's error.

Fix: in Restart with, say that a restart keeps the agent and that Replace with can start another one.

Possible cover: R-0WA5C specifies the message that names the owning agent. It does not consider a dialog where the agent
is fixed. `model-refusal-outlives-its-fix.md` is about the message staying after the problem is solved.

Confidence: confirmed from source.

This finding came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. It rests
on reading the source; nothing was run.
