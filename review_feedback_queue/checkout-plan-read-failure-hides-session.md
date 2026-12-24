# A failed checkout-plan read leaves a saved managed-checkout session out of the list

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the database read just after a new managed-checkout session is recorded fails, the create reports an error and the
session it recorded does not appear in the list. On a retry of an interrupted create it is worse: a session that was
listed disappears. It cannot be selected or deleted until the same create is retried or the supervisor restarts.

## Details

Bucket: `other`. It needs a database read that fails right after a successful write. Nothing is lost, and a retry with
the same key or a supervisor restart brings the session back.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-core-8/f1`, `sup-core-3/l8`. Source and contract analysis only, unless the
text says otherwise.

Coverage check when recorded: R-DCCV6 (`CONTRACT/global.md`) may cover the trigger where the failed read is a local
filesystem error: "the outcomes are accepted, not defects". It speaks of not adding recovery complexity, while this is
one exit that skips an existing helper. R-PHCN9 (`CONTRACT/checkouts.md`) requires a visible error session after a
different interruption. R-XJFA6's two-fault exception does not fit one fault. FILTER.md's first filter excludes a wrong
state that needs a restart to clear.

In `launch_reserved` (`crates/farhelm-supervisor/src/service/core.rs`) the retry takeover commits the replacement row
and removes the session's entry from the in-memory map (about 11810-11825, `self.sessions.lock().await.remove(&id)` in
the RetryClaim::Acquired branch), and a new create commits its row, key and checkout plan through
`insert_session_with_plan` (11916-11919). The next step for a fresh checkout is
`self.store.origin_working_copy(&id).await.context("reading the fresh create's working-copy plan")?` (11972-11976). That
`?` leaves the function with no publish call. Listing and every lifecycle operation read the in-memory map, so the
durable Launching row has no handle in this process. This contradicts the function docs at publish_retained_launch
(core.rs, about 11357: 'Every create exit that retains such a row publishes through this helper') and
abandon_launching_record (about 16411-16415: an unpublished row 'could not be seen, stopped, or deleted until the next
restart'). Every other fallible step between the commit and the host start that I read (allocation,
accept_working_directory, the preparation publication, artifact clearing) goes through a publishing exit;
launch_session, the caller, only returns the error. Nothing has been allocated or started at this point, so no process
or new folder is lost; on a retry the earlier attempt's allocated folder may exist and its session is the one hidden.
Verify by reading launch_reserved from the takeover to the match on plan_row.allocation_state. Fix: on this error
publish retained_snapshot (publish_retained_stored_session(snapshot, true)) and leave the reservation pending.

Delete answers "no such session" for an ID missing from the live map (`handlers.rs`, the sessions lookup under the
lifecycle claim). No reload of the map was found in shipped code apart from the supervisor's startup paths (callers near
`core.rs:6780` and `8807`). To verify, also compare this exit with its neighbors at `core.rs:12023-12045` and
`12075-12105`.

Confidence: confirmed from source for the code path; the read failure that triggers it was not observed.
