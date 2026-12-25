# When a sandbox does not answer a Delete, the message gives no next step

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user deletes a session in a sandbox and clicks another session while it runs, which is the normal thing to do. The
connection to the sandbox drops. The session's row then says "the connection to this environment's own Farhelm ended
before it answered, so Farhelm cannot tell whether the session was deleted".

The user knows one Farhelm and calls the thing a sandbox or container. They are not told to try again after it
reconnects, nor that Hosts can delete the whole sandbox. The marked bar's Delete always ends this way. If the sandbox
still counts as connected, another Delete can return the same sentence.

## Details

Bucket: `other`. Nothing is lost and a later Delete usually works.

The three texts are in `delete_environment_session` (`crates/farhelm-helm/src/sessions/sandbox.rs:234`, `:263` and
`:273`). The window has a good answer to them: it asks whether to delete the whole environment instead. It opens that
question only when the user has not moved on, and never for marked sessions (`settle`,
`crates/gui/farhelm-gui/src/session_list/environment_delete.rs:315`). Otherwise the helm's words stay on the row,
without the name of the action, because Delete refusals carry none (`prefix`, `session_list/outcome.rs:76`). The module
documentation of `environment_delete.rs` says that "Hosts' Delete sandbox is the way out" while the environment stays
connected but does not answer. No text tells the user.

Fix: say "sandbox" or "container" and end with the way out, for example "Try again when the sandbox has reconnected, or
delete the whole sandbox in Hosts." The helm knows the provider. Keep the marker that opens the follow-up question.

Rule: R-0GZCQ (`CONTRACT/global.md`) asks for an actionable error.

Confidence: confirmed from source; nothing was run. Found in the whole-product user-experience review.
