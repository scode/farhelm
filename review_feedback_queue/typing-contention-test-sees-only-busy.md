# The test that no request holds up typing only sees several requests refused as busy

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm promises that a slow operation on one session never freezes typing in the others. The one test meant to guard
that for every kind of request cannot notice a regression for renaming, opening or closing a tab, browsing a folder,
prompt details or the trash dialog. Nothing is wrong for users today.

## Details

Bucket: `other`. A test that cannot fail for its stated reason; the shipped handlers are correct.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-handlers-1/l16`, `sup-handlers-3/f1`. Source and contract analysis only,
unless the text says otherwise.

declared_nonblocking_requests_process_the_following_frame_under_contention says every request with a reader-progress
promise must pass while management slots and the lifecycle, intent, directory, agent-request and list gates are held,
that the following echo 'distinguishes a worker's wait from an inline wait', and that 'no request has an exception' (its
doc comment, just above handlers.rs:11128). It holds all management slots for every case (BusyHost::initialize,
handlers.rs:10801-10822; assert_conformance_gates, 11112). admit_or_refuse takes a slot with try_acquire_owned and
otherwise answers busy at once (connection.rs:1211-1235). Requests that take their slot on the reader therefore return
before any lifecycle, intent or directory wait, and an inline wait placed after admission is never run. A code comment
elsewhere says so: reconciliation_wait_keeps_the_reader_moving is written 'with admission free, avoiding the
busy-refusal shortcut exercised by the all-held conformance pass'.

All AdmittedConnectionTask requests go through spawn_admitted, and RenameHandoff through admit_or_refuse. Both use
try_acquire and answer HOST_BUSY_REFUSAL when full (connection.rs:1211-1236, 1254-1272; handlers.rs:2602, 2673, 2696,
665, 3030, 3063).

Tests that cover some requests with slots free: Create (handlers.rs:5550), Reconcile (6217, 6224), Stop (all eight Stops
must reach one held claim, 10801-10820), Prompt (6365), Restart (5218, whose claim poll after dispatch fails if the
restart was awaited inline) and Delete (6478, 6584). Delete also takes its fence before a slot, so the conformance test
does cover it.

Not covered at the connection level: RenameSession, OpenTab, CloseTab, BrowseDirectory, PromptTargetInfo,
ListCheckoutTrash and DeleteCheckoutTrash. Two tests hold a session's lifecycle claim with slots free, for rename
(core.rs:37989) and tab close (ticker.rs:3031), but they call the Supervisor method directly, so there is no connection
reader that an inline wait could freeze. The per-request saturation tests (11624-11737) see the same busy refusal. The
rename e2e test (crates/farhelm/tests/e2e/session_rename.rs, concurrent_renames_past_the_admission_slots_all_answer)
points at one of them as proof that a rename does not wait in the read loop.

release_slots (10963-10993) is documented as leaving the fixture ready 'for a later admitted-contention observation',
but its only caller is release (11000).

How to verify: follow one case, for example RenameSession, from the held slots to the return at handlers.rs:2607.

Fix: after the saturated observation, call release_slots with the target's gates still held and send the request again
on the same connection. Require the typed marker that follows it to arrive. For requests that take the lifecycle claim,
also require claims_reached_for_test on the target.

Confidence: confirmed from source by two reviewers; not executed.

Possible cover: none known.
