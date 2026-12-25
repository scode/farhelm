# After a failed first start, Restart's help asks for a conversation ID that does not exist

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A first start fails, for example because the agent was not signed in. The user signs in, comes back and points at
Restart, which is greyed out. Its help tells them to open Restart with… and enter a conversation ID, and that 'if an
earlier start or restart failed, its error message includes the ID'. An earlier start did fail, so they search the
error. It has no ID, because no conversation was ever opened. Restart with… will not go on without one. What works,
Replace, is named last.

## Details

Bucket: `other`. The working choice is in the text and its button is beside it, but the detour follows the most ordinary
first-run failure.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Source analysis only:
nothing was run.

`not_captured_clause` uses `restart_with_pointer` (`crates/gui/farhelm-gui/src/session_list/restart.rs:246-287`,
`:324-333`) for every directly integrated agent without a captured conversation. Its doc comment considers failed
Restarts and starts that named a conversation, not a plain first start. Only `cannot_continue`
(`crates/farhelm-supervisor/src/direct_agent/acp.rs:2094-2116`) writes an ID. The errors of a plain start do not
(`acp.rs:3628-3646`, `direct_agent/runtime.rs:240`). Restart with… requires the field in this state
(`crates/gui/farhelm-gui/src/launcher/request.rs:467-470`), and its help repeats the hint
(`launcher/view/more_options.rs:350-362`).

Verify by reading the text pinned in the tests of `restart.rs` (about line 624) beside those errors.

Fix: when the session shows an error and never opened a conversation, say so and lead with Replace. If the app can't
tell, limit the hint to errors that name a conversation.

Confidence: confirmed from source, not observed. Possible cover: `R-1DHJ0` (`CONTRACT/session-view.md`) specifies one
explanation for all states, because 'Farhelm cannot tell a report still to come from one that never will'. It does not
contain the claim about the error message.
