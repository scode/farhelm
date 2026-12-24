# A refused create retry can delete a session whose agent had already run

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

After an unusual pair of failures while the command line or an agent creates a session, followed by Stop and a reboot,
repeating the same create can be refused. That refusal then removes the session from the list, although its agent had
run. The agent's files and its own transcript stay.

## Details

Bucket: `high`. A session disappears from the list although its agent ran. What is lost is Farhelm's record and its
notices, not agent files, processes or the vendor's transcript, and no conversation had been captured. If that record
counts as user data, this is highest. Several faults must coincide.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-store-2/f3`, `sup-core-7/c2`. Source and contract analysis only, unless the
text says otherwise.

Coverage check when recorded: R-XJFA6 excepts 'two independent rare faults coinciding', but its list of accepted results
doesn't name a deleted session record. R-DCCV6 accepts 'losing durable state' only when the failed write comes from a
filesystem fault, not from a busy database. R-XJFA6 (CONTRACT/durability-and-upgrades.md) covers coinciding rare faults,
but its list of accepted outcomes doesn't include deleting a session's record. FILTER.md's 'Session status and history
after a crash or a partly failed operation' excludes a session that 'can no longer be opened, stopped, restarted, or
deleted'. The route is established though unlikely, so the unestablished-route filter doesn't fit either.

Location: `crates/farhelm-supervisor/src/store.rs:7078`

rollback_delete's untouched_only check requires a pending reservation for the session and generation 0
(store.rs:7078-7085). It does not look at the outcome, although restart_pending_launch, which guards the accepted form
of the same retry, also requires launching/interrupted/error, an empty address and no conversation report
(store.rs:4886-4893). Source route: (1) a keyed create starts its host, the ConfirmRunning write fails, and the host
cannot be confirmed ended, so the session is published Launching with its terminal, an empty stored address and its key
still pending (service/core.rs:12790-12825). (2) Stop is allowed, because service/handlers.rs:848 refuses only an entry
without a terminal; it records Exited through StopCompleted or ObservedExit, neither of which carries an address
(store.rs:601). (3) While the entry is published with a terminal, or its host still answers, host_launch_evidence says
Present (service/core/host_launch.rs:910) and nothing is deleted. After a reboot the host is gone, startup settles only
from an address, a found terminal, a live scope or a sentinel (service/core.rs:8022-8057), so the key can stay pending.
(4) A retry then reads no evidence, is refused by validation, and record_refused_create deletes the row
(service/core.rs:11314). A conversation report during the run closes the route, since conversation_source counts as
evidence (service/core.rs, reserved_launch_evidence). A managed checkout's last reference is also protected
(store.rs:7088-7098). What is lost is the session's row and its notifications; no loss was found of agent files or of
the vendor's transcript.

Verify: compare the two predicates, then follow the four steps. Fix: make the untouched check require the same row shape
restart_pending_launch does, inside the same transaction.

Confidence: likely; every step is from source and none was observed running.

possible_cover: R-XJFA6 (CONTRACT/durability-and-upgrades.md); R-DCCV6 (CONTRACT/global.md) when the failed write comes
from a filesystem fault.

On the cover: R-XJFA6 says that its rules 'do not extend to ... two independent rare faults coinciding', though its list
of accepted results does not name a lost session record. R-DCCV6 accepts filesystem errors and says that 'accepted
outcomes include losing durable state'; it does not cover a write that failed because the database was busy. The
reviewer proposed a drop on R-XJFA6 and left the call open.

Second route, merged when recorded: A refused create retry can delete the list entry of a session that already ran and
ended

Location: `crates/farhelm-supervisor/src/store.rs:7060`

When validation refuses a retry of an interrupted create, `delete_untouched_retry` deletes the session row in the same
transaction that settles the key as failed. `rollback_delete` calls the row untouched if the reservation is still
pending and the generation is 0 (`store.rs:7080-7087`). It doesn't look at the outcome or the terminal address.

The takeover of the same kind of row is stricter. It replays the session instead unless the address is empty, the
outcome is launching, interrupted or error, no conversation was reported, the generation is 0 and the terminal kind
matches (`store.rs:4886-4893`). A row recorded as exited passes the first check and would fail the second.

Route to such a row:

1. A terminal session's create starts its host, but the database write that confirms the launch fails.
2. Ending that host fails too. Its shutdown does not finish in time and the verified kill of its process also fails
   (`end_launch_host` and `end_adopted_process`, `crates/farhelm-supervisor/src/service/core/host_launch.rs`, from about
   736).
3. The create is reported as failed, and the session is kept as Launching with its terminal
   (`crates/farhelm-supervisor/src/service/core.rs:12814`). Its row has no address and its key stays pending.
4. The run ends or is stopped. Stop's guard refuses only a launching session with no terminal
   (`terminal_less_launch_may_be_live`, `core.rs:5862`), so it passes this one and records an exit. Stop's transitions
   carry no address (`Transition::address`, `store.rs:601`).
5. The host goes away and the supervisor restarts. While a terminal is published or a host is still there, that is
   evidence of a launch and the retry is replayed (`reserved_launch_evidence`, `core.rs`, about 11047-11150). That
   function deliberately doesn't treat an ended outcome as evidence by itself.
6. The same key is retried and validation refuses it. The refusal deletes the row and removes the session from the map
   (`core.rs`, about 11300-11340).

The loss is the list entry, title and launch settings. A session with a recorded conversation counts as launched and is
replayed. The last reference to a managed checkout blocks the delete (`last_reference`, same transaction). The route
goes through terminal agents only: a failed direct-agent create keeps no runtime, so Stop refuses it.

How to verify: seed a row at generation 0 with an exited outcome, no address and a pending reservation, then retry the
key with a request that validation refuses.

Fix: give the rollback the takeover's conditions, and when they don't hold, keep the row and answer that the outcome was
not recorded, as the restarted-meanwhile case already does.

Confidence: confirmed from source that the two checks differ and that the steps above connect; not executed. Very
unlikely in practice, since steps 1 and 2 are separate failures and the retry must also be refused.
