# Retrying an interrupted create can hide the session's first new warning

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Suppose a crash cuts a session's creation short and the user dismisses a warning on the leftover session. When the
command line or an agent then retries that same creation, the agent can start, but the first new warning about it is
hidden, because the app takes it for the one already dismissed. If the first one was only read, the new one is shown as
already read.

## Details

Bucket: `other`. One warning is hidden or shown as read after a crash in a short window. No data or process is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-store-1/l7`, `sup-store-4/l2`. Source and contract analysis only, unless the
text says otherwise.

Coverage check when recorded: R-XJFA6 excludes 'a supervisor crash that lands at one exact moment of an operation', but
its list of accepted results doesn't name a hidden notice. FILTER.md, 'Rare, self-correcting glitches and imprecise
diagnostics', is close (a rare trigger and a lost diagnostic), but the lowered numbering and the marks are both durable,
so it was not applied.

Location: `crates/farhelm-supervisor/src/store.rs:4767`

restart_pending_launch replaces the row with `DELETE FROM sessions` and an insert under the same id. The trigger
session_notifications_follow_sessions (store.rs:1948) then deletes that session's notifications, and nothing copies them
or their highest number. record_notification_within (store.rs:7185) numbers from MAX(seq) over the remaining rows, so
the next notice is seq 1 again. The helm's marks belong to host and session id, only rise (helm store.rs:7943) and are
dropped only when the helm deletes the session (helm sessions.rs:4445); apply_notification_marks (helm aggregate.rs)
hides every seq at or below the cleared mark, and the app shows those at or below the read mark as read. This
contradicts R-X3CFR (service/status/INTERNALS.md): "a per-session sequence number that only grows".

Route: `farhelm agent` creates and clones take an idempotency key (farhelm/src/agent_client.rs:422, main.rs:818); the
app itself sends none (R-B403W). spawn_agent_in_host records the hook-not-added notice (service/core/host_launch.rs:689)
before the create is confirmed in the database (service/core.rs, after CreateStage::DuringLaunch). If the machine goes
down between the two, the row comes back as interrupted, generation 0, no address, no report, with the notice stored and
listed. The user reads or clears it. After the reboot the recorded host is gone, so a retry with the key finds no launch
evidence (host_launch_evidence, host_launch.rs) and takes the row over. The first notice of the new launch is seq 1 and
is hidden or shown as read. If it is the same hook notice, the user has at least seen that text; if it is another kind,
such as the warning that the agent never reported its conversation, the user is not told. The window is short, and only
the first notice is affected, since at most this one notice can precede confirmation as far as the producers read show.

How to verify: read the four places above. No store test covers notifications across a takeover among those read.

Fix: keep the notifications across the takeover (update the row in place, or save and reinsert them), or continue
numbering above the old highest value.

Confidence: likely. Every step is from source; nothing was run. The unverified premise is that a crash lands between the
two commits.

The store's test `session_notifications_cap_once_per_launch_and_follow_the_session`, which enforces R-X3CFR and R-7WX44,
does not exercise a takeover. The helm drops notifications with a number at or below the cleared mark in
`crates/farhelm-helm/src/aggregate.rs:155`. Also unverified: that no later step raises the notice again under a higher
number.

possible_cover: R-XJFA6 (`CONTRACT/durability-and-upgrades.md`): its rules 'do not extend to a supervisor crash that
lands at one exact moment of an operation'. Its list of accepted outcomes does not name this one.
