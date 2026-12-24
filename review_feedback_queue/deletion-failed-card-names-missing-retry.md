# After a sandbox fails to delete, the session's card says "Choose Retry" but has no Retry

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When deleting a session's sandbox or container fails, the session's card says "Choose Retry to try deleting it again."
There is no Retry on that card, and nothing there says to look in Hosts.

## Details

Bucket: `other`. Misleading wording; the retry exists in Hosts and nothing is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-session-pane-3/f5`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/gui/farhelm-gui/src/session_pane/unavailable.rs:293`.

Deleting { failure: Some(_) } comes only from the helm's seal record (crates/farhelm-helm/src/manager.rs:3262), whose
failures are recorded for an environment session's Delete (crates/farhelm-helm/src/sessions/sandbox.rs:353-355). A
standalone host's failed removal instead releases its hold and reconnects (hosts.rs, forget_host_locked), so it never
shows this. notice() takes the explanation from phase::remedy, whose arm for that state is "Choose Retry to try deleting
it again." (crates/gui/farhelm-gui/src/hosts/identity/phase.rs, end of remedy()), a sentence written for the Hosts
panel. draw() adds only a Resume or a sign-in button, and environment_notice rewords only Deleting { failure: None }.
The row is stale in this state, so this card is what the user sees. R-4S0RT (CONTRACT/environments-sandbox-sessions.md):
Hosts "waits for Retry", and the attention area "offers Details to open Hosts for retry"; the card does neither.
Elsewhere the GUI words it "Open Hosts to retry deleting it." (session_deleting_help(true)).

Fix: use that sentence here. The only card test for deletion, a_cached_session_card_explains_deletion_in_progress, uses
failure: None.

Confidence: confirmed from source.
