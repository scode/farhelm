# A session whose terminal Farhelm can no longer read keeps showing its old status as current

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm can lose sight of one session's terminal while its host stays connected, for instance when the process holding
the terminal hangs or cannot be read after Farhelm's service there restarts. The session's row then keeps its last mark.
"Running" goes on pulsing, which reads as an agent hard at work, and "Waiting" says that the agent needs an answer. No
later change can arrive, so the row says this for as long as the terminal stays unreadable. The user leaves the first
one alone for hours, or opens the second and finds nothing to answer.

If the agent had already ended when this happened, the row says "Exited", but Delete fails every time with a message
that the terminal is unavailable. It does not say that only restarting Farhelm's service on that host would help.

## Details

This came from the whole-product user-experience review. It rests on reading the source; nothing was run.

An unreadable terminal without a recorded ending is listed as Unknown
(`crates/farhelm-supervisor/src/service/status.rs:334`). The supervisor marks an Unknown as final only for a directly
integrated agent that was refused for good (:726) and, since pull request 6182, for any agent whose later launch can't
be read after an older database was restored. Otherwise an agent in a terminal is always provisional, even when
`Unavailability::may_pass` (`crates/farhelm-supervisor/src/hosts/terminal.rs:633`) says that the reason cannot pass. The
helm treats a provisional Unknown as no news and keeps the status it had (`merged_status`,
`crates/farhelm-helm/src/session_cache.rs:146-160`, and the full listing in `crates/farhelm-helm/src/store.rs`, about
lines 10470 to 10490). The docs of `merged_status` justify this by the gap being brief. That does not hold when every
later refresh gives the same answer.

The Delete refusal has the same origin. A row shown as Exited without tabs makes Delete ask the supervisor for proof
that nothing is running (`crates/farhelm-proto/src/lib.rs:3525-3533`). The check cannot read the terminal and turns that
into an error (`crates/farhelm-supervisor/src/service/core.rs:15058-15065`). The exception that postpones the check
(`crates/farhelm-supervisor/src/service/teardown.rs:149`) applies only to a different guard.

To verify, list a session whose terminal is unavailable for a reason that cannot pass, and compare the supervisor's
Unknown with the status the helm keeps.

Fix: mark the Unknown as final when the terminal's reason cannot pass, as is done for directly integrated agents, and
give the row visible words such as "Status unknown", since an unknown status draws nothing today. Let the Delete refusal
say what would help, or offer a Delete that ends whatever is left.

Confidence: confirmed from source. How often a terminal becomes unreadable for good is not known.

Suggested bucket: `other`, because the state is rare. `high` can be argued for whoever meets it, since the open session
also misreports the problem as a lost connection.

Possible cover: R-PR742 and R-8F034 specify keeping the previous status for a provisional Unknown, and R-GPJJR accepts a
short gap after a reload. None accepts it for a terminal that stays unreadable. R-NNGTQ says that such a session is
listed as unknown, which is not what the user sees, and it specifies that a guarded Delete refuses. The plan
`status-follows-the-agent.md`, PR 6, changes this only for directly integrated agents.
