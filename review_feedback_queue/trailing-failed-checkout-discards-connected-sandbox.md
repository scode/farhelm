# Failed checkout discards on a still-connected sandbox can leave Trash and its Retry notice missing until a manual read

Reviewed commit: 4e2fd8981795217a48ca3417b528893791c6e5a8

## TLDR

When another session keeps the sandbox alive, deleting a session can leave its checkout stuck without updating the Trash
count or offering Retry in the bell. Opening Trash or reconnecting reveals it.

## Details

Review environment-3/l3 at 4e2fd8981795217a48ca3417b528893791c6e5a8 (incomplete surfacing of the new retained failure,
pre-existing notification path)

Trace a connected sandbox whose first idle Trash read completed, two sessions and an unshared managed checkout.
crates/farhelm-supervisor/src/service/handlers.rs:1742-1761 uses Discard, and service/teardown.rs:1111-1165 now retains
a failed move. crates/farhelm-helm/src/sessions/sandbox.rs:348-355 returns the immediate notice with archived false.
Neither it nor the late handler at :382-393 advances the Trash epoch. sessions.rs:5451-5490 only forgets the session.
Contrast :5410-5413. crates/gui/farhelm-gui/src/trash.rs:249-304,399-426 leaves an idle host unread on ordinary pushes.
The dedicated bell notice needs a listing (sessions.rs:472, notices.rs:533-565), unlike the session Delete diagnostic.
Advance the epoch and wake the fleet for non-final environment deletions that may have discarded a checkout, including
late answers, without playing an archive cue. Source only.

Suggested bucket: other, delayed discovery and recovery, immediate Delete diagnostic still available. Confidence:
confirmed for the idle connected case.

Possible coverage: R-20W3N, R-KVBZ1, GUI session_list/INTERNALS.md R-BYVTG omits this trigger and explains why cleanup
from outside the window needs an epoch. R-GV0F6 discusses changes through another helm only.
