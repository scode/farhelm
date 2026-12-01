+++
kind = "area"
scope = "What may wait on what on one host: management ops may queue or refuse as busy; terminal I/O, status, listing, other hosts and host removal never wait; long work never blocks other sessions"
+++

# Waiting between operations on one host

This part says which work on one host may wait for which other work, and which may never wait. Management requests
(create, restart, delete, agent-requested spawn, create and clone, host registration edits) may queue or be refused as
busy; terminals, status, the list, other hosts and host removal stay responsive. Waits a broken filesystem or a slow
host causes are the global part's, not this one's.

## Summary

**What may wait**

- R-EMX7P: Session-management operations on one host may queue behind each other, and behind teardown grace periods; no
  finer-grained locking is added to avoid it (accepted).
- R-F39XV: Editing a host's registration, except removing it, may wait for an install or update running on that host,
  for as long as it runs (accepted).
- R-V1P6N: Instead of making a management request wait, a supervisor may refuse it at once when the host is at its
  in-progress limit, saying it is busy, before the request changes anything.
- R-AJH9F: Busy refusals are accepted, even while requests that do wait keep the host at its limit for a while; nothing
  has to retry a refused request automatically.

**What never waits**

- R-N7GHQ: Terminals, session status and the list, other hosts and host removal (R-R9RPJ, R-1QVQG, R-AHFM9, R-09A25)
  never wait on session-management operations, a host install or update, or other slow work (exception R-NX4XQ).
- R-R9RPJ: Terminal input and output, attaching, detaching and resizing never wait on management operations, installs or
  updates, or other slow work, for any session (brief bounded local work excepted, R-NX4XQ).
- R-1QVQG: Session status and the session list never wait on management operations, installs or updates, or other slow
  work, including replies to operations that already took effect.
- R-AHFM9: Other hosts never wait on one host's management operations, install or update, or other slow work.
- R-09A25: Removing a host responds promptly whatever that host is doing, if only to refuse because it is busy.
- R-NX4XQ: Terminal input and output, attaching, detaching and resizing may wait briefly on bounded local work done
  under a lock the terminals share, such as a delete's renames, directory syncs and final database commit.
- R-T7TZV: Terminal input and output, attaching, detaching and resizing never wait on the long parts of those
  operations: a clone, an install or update, a download, or the grace period before a session's processes are killed.
- R-F7JYD: Work that is long even on a healthy host, one session's (a git clone) or the host's own (an install or
  update), never blocks another session's terminal input or output; this bounds the slow-host allowance.

**Scope**

- R-C77XD: Waits caused by a failing or hung filesystem fall under R-DCCV6, and waits caused by a slow host under
  R-2N1JJ, not under this part's rules.

## Rules

### R-EMX7P: Management operations may queue

The operations are create, restart, delete, and agent-requested spawn, create and clone on the same host. A supervisor
may run them one at a time, so one can be delayed by another's teardown, including its kill grace periods. These waits
are expected to last seconds. Queueing of this kind is not a defect on its own; do not add finer-grained locking solely
to remove it. R-N7GHQ bounds it.

enforced_by: review

### R-F39XV: Registration edits may wait for an install

Such a wait is not a defect on its own.

enforced_by:
test:crates/farhelm-helm/src/hosts.rs::registry_edits_behind_a_running_setup_answer_within_the_bound_and_land_after,
review

### R-V1P6N: Refusing as busy

The limit is as many management requests in progress as the supervisor allows. The refusal says the host is busy and to
try again, and it comes before the request has changed anything, so trying again is safe.

enforced_by:
test:crates/farhelm-supervisor/src/service/connection.rs::spawn_admitted_refuses_at_once_when_every_slot_is_taken,
test:crates/farhelm-supervisor/src/service/handlers.rs::create_shape_refusal_precedes_busy_admission_without_spawning

### R-AJH9F: Busy refusals are accepted

Like the wait it replaces, a busy refusal is not a defect on its own, including when requests that do wait (a large
batch of deletes, say) keep the host at its limit and everything else is refused until they drain.

enforced_by: review

### R-N7GHQ: The paths that never wait

Other slow work includes release downloads and clipboard writes. "Must not wait" concerns the length of those
operations; brief bounded local work under a shared lock is permitted (R-NX4XQ).

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::the_session_list_and_typing_work_while_management_slots_are_full,
review

### R-R9RPJ: Terminals never wait on management

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::the_session_list_and_typing_work_while_management_slots_are_full,
review

### R-1QVQG: Status and the list never wait on management

This holds for every session.

enforced_by:
test:crates/farhelm-supervisor/src/service/handlers.rs::the_session_list_and_typing_work_while_management_slots_are_full,
review

### R-AHFM9: Other hosts never wait

enforced_by:
test:crates/farhelm-helm/src/provisioning/tests/automatic_sign_in.rs::waiting_for_setup_sign_in_does_not_stall_other_hosts_and_ready_runs_update,
review

### R-09A25: Removing a host answers promptly

enforced_by: test:crates/farhelm-helm/src/provisioning.rs::removal_refuses_during_a_run_and_purges_after_it,
test:crates/gui/farhelm-gui/src/hosts/remove/tests.rs::a_busy_host_refuses_remove_with_a_reason,
test:crates/farhelm-helm/src/provisioning/session_launch_failure_tests.rs::a_container_host_removal_answers_at_the_reply_bound_and_finishes_after

### R-NX4XQ: Brief waits on bounded local work

"Must not wait" is about the length of the operations, not about every moment of them. The bounded work also includes
the bounded shutdown of the deleted session's own terminal connections. That work is expected to take moments on a
healthy disk.

enforced_by: review

### R-T7TZV: Never the long parts

enforced_by: review

### R-F7JYD: The boundary of the slow-host allowance

Beyond R-T7TZV: R-2N1JJ lets work that is brief on a healthy host hold up that host's other work, terminal input and
output included, but work that is long even on a healthy host never blocks another session's terminal input or output.
Failing or hung filesystems are governed by R-DCCV6.

enforced_by: review

### R-C77XD: Broken filesystems and slow hosts are elsewhere

enforced_by: review
