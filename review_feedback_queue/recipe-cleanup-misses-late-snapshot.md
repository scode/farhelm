# Cleaning up a recipe's build sandbox can miss a snapshot still being written, which keeps billing

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If the user deletes a recipe while its snapshot is being taken, or retries a build while the previous build's leftover
sandbox is suspending, Farhelm can report the cleanup as done while Tensorlake is still writing a snapshot. That
snapshot then exists in the account, billed, and no Farhelm screen shows it: Sandboxes not on this helm lists sandboxes,
not snapshots.

## Details

Bucket: `high`. Ongoing billing that no Farhelm screen shows, with no loss of user-owned work. The window is short, and
the timing at Tensorlake is stated in the spec but not recorded as observed.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-tensorlake-2/f2`, `helm-tensorlake-1/f2`. Source and contract analysis
only, unless the text says otherwise.

Coverage check when recorded: R-D6B9J describes the builder sweep ('Sweeping lists every snapshot and deletes those
whose `sandbox_id` is the builder's') without mentioning a wait, and accepts nothing.

Location: `crates/farhelm-helm/src/tensorlake/build.rs:1228`.

`sweep_owned_sandbox_with_limit` calls `terminate_sandbox`, immediately calls `list_snapshots`, deletes the matches,
then clears `builder_sandbox_id` or `preparer_sandbox_id`, the only record that attributes the sandbox's snapshots. Both
sibling paths wait first: host removal (`hosts.rs:679`, reason at `hosts.rs:44-49`: 'a suspend that was in flight when
the sandbox was terminated can still be writing its snapshot, and sweeping before it exists would leave that snapshot
billing') and leftover cleanup (`orphans.rs` `sweep_orphan`). R-PEHDG states the same reason.

Routes in shipped code: (1) Settings > Recipes > Delete during the Snapshotting step. `take_snapshot` runs
`create_snapshot` and its polls under remote(), which drops the request on cancellation; the delete then reconciles and
sweeps the recorded builder. A `create_snapshot` the server accepted but has not listed yet is missed. (2) A build
interrupted by a helm quit leaves a recorded builder that suspends after its 900 s idle timeout (R-B0VDK); Retry while
it is suspending terminates and sweeps at once. (3) The same function serves the preparer.

How to verify: with the API fake, make terminate leave the sandbox in Suspending for one poll and add a snapshot sourced
from it when it reaches Terminated; assert the sweep deletes it or keeps the builder recorded.

Fix: call `hosts::wait_until_terminated` (or an equivalent that honors the sweep's own limit) between terminate and
list, and keep the owner recorded when it does not finish.

Confidence: likely. By source the wait is absent and the record is cleared. Unverified premise: Tensorlake can list a
snapshot only after terminate has returned; `hosts.rs` and R-PEHDG assume exactly that.

Which route matters most: `create_snapshot`'s reply carries the ID before the snapshot is ready, so a checkpoint that
has answered already has an identity. Route 1 therefore needs the delete to cancel the request while it is unanswered
(`build.rs:1161-1171`, 1874-1882) and Tensorlake to go on with it after accepting the terminate. Farhelm never learns an
ID for a suspend snapshot, so route 2 is the main one. Another way into it: a live build has no SSH channel open while
it polls its snapshot for up to 30 minutes (`build.rs:1159-1194`), so its builder can go idle and start suspending
before the finishing sweep. Builders and preparers get their 900-second idle timeout at `build.rs:945` and 1983.

`terminate_sandbox` returns on any 2xx with the body ignored, so its return means accepted, not finished. The sweep
deletes by source without looking at a snapshot's status, so one that is already listed but unfinished is attempted, and
a refusal keeps the owner recorded. The gap is only a snapshot not yet listed at that moment.

Rules this breaks: R-0JKHE, 'Whatever a failed deletion or a helm stopping mid-build leaves behind is therefore deleted
by the next build or by deleting the recipe'; R-ZT96Z for a failed build; R-G6YCY for recipe deletion. R-BY75T requires
the wait for leftovers and R-PEHDG for hosts. No reason for skipping it here is recorded in the code, the spec files or
their history: the sweep landed first (744ea4122) and the wait arrived with hosts (88bf83e26).

No test can show the gap, because both fakes terminate at once (`crates/farhelm-helm/src/tensorlake/e2e.rs:270-274`).
The lore measurements of 2026-11-03 record only that suspend snapshots outlive the sandbox and that a checkpoint
completes about 4 s after it is taken.

Possible cover: R-D6B9J describes the builder sweep ('Sweeping lists every snapshot and deletes those whose `sandbox_id`
is the builder's') without mentioning a wait, and accepts nothing.
