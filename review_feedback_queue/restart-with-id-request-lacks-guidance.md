# Restart with demands a conversation ID without saying where to find one or what to do without it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A session stopped before Farhelm learned its conversation. The user opens Restart with and reads "Farhelm doesn't have a
saved conversation to resume. Enter its ID or session file to restart it here." Most users do not know that their agent
has such an ID, or where it would be shown. The line does not say. It also offers "ID or session file" to everyone,
although each agent takes only one of them. Someone who has no ID is not told that Replace with starts over in the same
folder, so the dialog looks like a dead end.

## Details

Bucket: `other`. The user can cancel and find Replace, and nothing is lost.

The line is `required_conversation_help` in `crates/gui/farhelm-gui/src/launcher/view/more_options.rs:352-361`. The
field's own label is specific to the agent (`conversation_label`, 366-379): Session file for Pi and OMP, Session ID for
Goose and OpenCode, Conversation ID for the rest. The variant for directly integrated agents does say where to look: "if
an earlier start or restart failed, check its error message for the ID". The card in the session pane for an interrupted
session already tells the user to choose Replace (`session_pane/card.rs:684-691`), so the advice exists in the app but
not here.

Verify: open Restart with for a stopped terminal session with no captured conversation and read the line under the
field.

Fix: name only what this agent takes, say in a few words where the agent shows it, and add that Replace with starts a
new conversation in the same folder if there is no ID.

Possible cover: R-0B625 says that the field is then required and explains why. The line does explain why, and the rule
does not address what a user without an ID should do. `trailing-restart-with-hardcodes-conversation-id.md` covers two
other strings with the wrong noun, the refusal and the Reset tooltip; its planned fix does not change this line, and
doing both together would be sensible.

Confidence: confirmed from source.

This finding came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. It rests
on reading the source; nothing was run.
