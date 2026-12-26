# Enter tells the user to wait for a reconnect that only a button starts

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The connection to a chat session was refused, taken over by another window, or failed several times in a row. A band at
the top says so and offers a Reconnect button. The user types a prompt at the bottom and presses Enter. The note there
says 'Not connected to the agent, so this wasn't sent. Try again once it reconnects.' Farhelm has stopped trying, so the
user waits for nothing until they notice the button.

## Details

Bucket: `other`. The button is in the same pane and the draft is kept.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

`NOT_CONNECTED_TEXT` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:911`) is used by the prompt send (`view.rs:4108`)
and by the slash commands (`view.rs:5350`) for every state that is not live. `status_line` (`view.rs:2732`) already
tells the cases apart: `crates/gui/farhelm-gui/src/terminal/chrome.rs:154-180` offers Reconnect for a detached stream, a
refused one and a fault past the restart bound, which all wait for the user, and offers no control for a closed stream.

Verify by reading those places. A view test can put the stream in the detached state, press Enter and read the note.

Fix: keep today's words while Farhelm is reconnecting by itself. When the band offers Reconnect, say to press Reconnect.
When it offers nothing, do not promise a reconnection.

Confidence: confirmed from source. Possible cover: `R-ATSYP` (`CONTRACT/direct-agents.md`) says that Enter refuses and
says why; it does not set these words.
