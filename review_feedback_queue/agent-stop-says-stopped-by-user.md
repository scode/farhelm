# A session that another agent stopped without asking reads "stopped by user"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user has allowed agents on a host to manage sessions there without asking. Later one agent stops another session,
which also closes that session's terminal tabs. No question appears, because the user turned them off. The user comes
back, finds the session ended and reads "stopped by user". They did not stop it. They conclude that they did so by
mistake, or stop trusting the status. Nothing in the app points to the agent that did it.

## Details

This came from the whole-product user-experience review. It rests on reading the source; nothing was run.

With a standing permission, the approval step returns before anything is shown or logged
(`crates/farhelm-helm/src/approvals.rs:502-506`). The helm then sends an ordinary stop
(`crates/farhelm-helm/src/agent_requests.rs:654`) and writes no notice when it succeeds. The stop message does not say
who asked. The supervisor writes one of two fixed texts, chosen only by whether the program had finished starting
(`crates/farhelm-supervisor/src/store.rs:494-503`), and the row shows it.

By contrast, R-3SVK0 saves the cleanup notices of a Delete that an agent asked for, because "the asking agent may not
pass the notice on".

To verify, follow an agent's stop request with the permission on, from the approval step to the stored annotation.

Fix: carry the requester with the stop and say "stopped by an agent", ideally naming the asking session. A smaller fix
is wording that is always true. The Stopped icon is chosen by comparing the annotation with the exact constants
(`crates/gui/farhelm-gui/src/session_list/status.rs:239-243`), so both must change together.

Confidence: confirmed from source.

Suggested bucket: `other`. It is wrong information about who acted, limited to users who granted the permission. The
stop itself was allowed.

Possible cover: R-ZKTPS specifies "stopped by user" for a user's stop and does not discuss an agent's. R-1K60C, R-M77NW
and R-050NV describe the agent's stop and the permission. None says how such a stop is shown, and none accepts this.
When the user approved the stop on a card, "by user" can be defended.
