# The test that a timed-out host command is killed checks only the error text

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Farhelm promises that when a setup command times out or floods its output, the local process behind it is stopped before
the next step may start. The test written for that promise only reads the error text. If the kill were removed, the test
would still pass and nobody would notice.

## Details

Bucket: `other`. Test strength only; the shipped code behaves as intended today.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-provisioning-1/f3`, `helm-provisioning-5/l1`. Source and contract analysis
only, unless the text says otherwise.

Location: `crates/farhelm-helm/src/provisioning.rs:9922`

`child_capture_bounds_output_and_reaps_timeouts` (`provisioning.rs:9920-9955`) says capture 'fails closed ... returning
only after the offending process has been killed and reaped'. Its assertions are only context.contains("exceeded") and
context.contains("timed out"). `capture_child_with_status` (`crates/farhelm-helm/src/provisioning/backend.rs:2399-2440`)
calls `terminate_child` at 2429 and 2434; without those calls `join_orphaned_readers` still gives up after its grace and
the same contexts are returned, and the child is dropped with `kill_on_drop`. Every ordinary provisioning step goes
through this function, and the per-host lock's safety rests on the kill (doc of `terminate_child`, `backend.rs:2685`).
`transfer_capture_stall_kills_descendants_despite_output` checks real process death, but only for the upload path
(`capture_transfer_child`, `stop_transfer`); no equivalent was found for the fixed-deadline path.

How to verify: read the test's assertions, or remove the `terminate_child` call at `backend.rs:2434` and run it (not
done in the review).

Fix: have the timeout fixture spawn a descendant that would write a marker, record its pid, and assert after the failure
that the group is gone and the marker never appears, as the transfer test does.

Confidence: confirmed from source; the removal was not tried.

Also: `kill_on_drop` on the direct child would hide most live leftovers even if the calls were removed.
`dropped_planning_reaps_group` (`provisioning.rs:12996`) covers only the dropped probe, and
`child_capture_does_not_wait_for_a_lingering_pipe_holder` (`provisioning.rs:9965`) only a normal exit. `capture_child`
is also the path for the sandbox shell, the container probe and the build script
(`crates/farhelm-helm/src/tensorlake/shell.rs:170`, `crates/farhelm-helm/src/environment/podman_probe.rs:755`,
`crates/farhelm-helm/src/tensorlake/build_script.rs:568`).
