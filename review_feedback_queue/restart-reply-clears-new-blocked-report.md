# A blocked report made right as a session starts or restarts can be erased, with its phone alert

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If an agent says it is blocked in the first moments after its session starts or restarts, Farhelm can treat the report
as left over from the previous run. The session ends up not marked blocked and the phone alert still in its grace period
is withdrawn, so the user is not told.

## Details

Bucket: `other`. A lost request for attention in a narrow window; no work is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-manager-1/f4`, `helm-manager-2/f3`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: R-KAMR0 clears the mark when a session restarts or ends and R-X79PX item 4 describes the
listing clear; neither mentions or accepts clearing a report newer than the evidence. The filter for rare,
self-correcting glitches does not match: the mark and the alert do not come back unless the agent reports again. R-X79PX
item 4 describes the listing clear as built ('clears a session reported ended or, when the listing is not truncated, one
it does not contain'). It neither mentions nor accepts a listing older than the mark. The filter for rare,
self-correcting glitches does not match, since nothing restores the mark.

Location: `crates/farhelm-helm/src/sessions.rs:3788`

Two clears use evidence older than the mark. Both go through `crates/farhelm-helm/src/attention.rs:304-328`, which also
cancels the held blocked alert (`crates/farhelm-helm/src/ntfy.rs:838`).

1. Restart. `crates/farhelm-helm/src/sessions.rs:3785-3788` clears the mark after the restart reply arrives, meaning to
   drop the previous run's mark. The supervisor puts the new run into its session map before it finishes and sends that
   reply (`crates/farhelm-supervisor/src/service/core.rs`, relaunch tail: `sessions.insert`, then two awaits for
   notifications, then return). An agent request is handled on its own connection, so the new run's report can be marked
   first and is then cleared.
2. Listing. `crates/farhelm-helm/src/manager.rs:6928-6967` reads the set of marks after a listing was accepted and
   clears any whose session is ended or absent in it. The supervisor snapshots the map, then awaits a database read,
   then sends from a spawned task (`crates/farhelm-supervisor/src/service/listing.rs:94-147`, `handlers.rs:576-603`), so
   a report relayed meanwhile can reach the helm first. The seed epoch (`manager.rs:7151`) discards such a listing only
   once the create or restart reply has been recorded, so a report from a session whose create reply is still on its way
   is exposed.

R-KAMR0 (`CONTRACT/session-status-row.md`) clears the mark when a session restarts or ends. It does not say that a new
run's report may be lost.

How to verify: in a harness, deliver the notify upcall between the supervisor's publication of the restarted session and
its reply, and check the mark after the reply.

Fix: record when the restart request was sent, or the listing was requested, and clear only marks whose `blocked_at` is
older, inside the clearing transaction.

Confidence: likely. The ordering is established from source. The unverified premise is that a real agent reports within
that window: an agent that reports blocked normally does so at the end of a turn, seconds or more after its launch, so
the window needs a script-like agent or a slow host link. Nothing was executed.

Second route, merged when recorded: An older session list can clear a new blocked mark and withdraw its phone alert

Location: `crates/farhelm-helm/src/manager.rs:6928`

`HostActor::serve` passes the listing's observations to `clear_finished_blocks` (`manager.rs:6784-6787`). That function
reads the CURRENT set of blocked sessions (`may_be_blocked_on`, 6933) and clears every one that the listing shows as
ended or, in a complete listing, does not contain (6950-6966), through `attention::clear`, which also cancels a held
blocked alert (`crates/farhelm-helm/src/attention.rs:335-341`). Nothing checks that the mark was set before the listing
was read. `refresh_once` orders a listing against create and restart replies through the seed epoch (7000, 7110-7111,
7150-7151), but that check ends when the cache write commits, and `notify_blocked`
(`crates/farhelm-helm/src/agent_requests.rs:1369-1383`) writes its mark without taking the cache lock or moving the
epoch.

Sequence: (1) the supervisor builds a listing without session S, or with S exited; (2) S is created or restarted and its
agent runs `farhelm agent notify`; (3) the listing reaches the helm and passes the epoch check before the create or
restart reply has been recorded (that reply's own write waits for the same lock); (4) the notify request stores the mark
before the actor reaches `clear_finished_blocks`; (5) S is absent or ended in the listing, so the mark is cleared. A
link that stalls and then delivers the listing, the reply and the notify request together makes the steps coincide,
since the supervisor sends all three over one connection. The next listing shows S running but does not restore the
mark.

Why it is wrong: R-KAMR0 (`CONTRACT/session-status-row.md`) clears a mark when the session stops, restarts, ends or 'no
longer appears in its host's complete listing'. S has done none of these since the report. The rule's one accepted gap
is about a switch in the app.

How to verify: read the lines above. A test can hold the refresh at `before_refresh_publication` (6735) after a listing
without S, mark S blocked, release the gate and check the mark. The existing test
`a_refresh_clears_the_marks_of_ended_and_vanished_sessions_only` (`attention.rs`) sets its marks before the refresh it
checks.

Fix: take the set of blocked sessions, with their report times or a counter, before the drain starts, and clear only
marks that were already there and have not been renewed since. R-X79PX item 4 should say the same.

Restart has the same fault by another route: `crates/farhelm-helm/src/sessions.rs:3785-3788` clears the mark after the
restart reply arrives, but the new run is already in the supervisor's map before that reply is sent, so its own report
can be marked first and is then cleared. The same age check fixes both.

Confidence: confirmed from source for the missing ordering; how often the timing occurs was not measured.

Possible cover: R-X79PX item 4 (`crates/farhelm-helm/src/session_list/CONTRACT.md`) says each accepted listing on the
current connection 'clears a session reported ended or, when the listing is not truncated, one it does not contain'.
That describes the mechanism as built; it does not mention or accept a listing older than the mark.
