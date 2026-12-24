# After an uninstall fails partway, an automatic update can put Farhelm back on the host

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The user confirms uninstalling Farhelm from a host running an older version. The uninstall fails partway, for example
because the SSH connection drops after the background service's file was removed but before the service was stopped. The
host stays listed for a retry, as intended. With automatic updates on (the default), Farhelm can then update that host
without being asked: it installs the program again, writes the service file back and starts the service, and the failed
uninstall's steps are replaced by the update's.

## Details

Bucket: `high`. It undoes part of a removal the user confirmed, without asking, and hides what the uninstall left
undone. Nothing is lost and Uninstall can be chosen again; one of four reviewers would put it in `other`.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-provisioning-3/f3`, `helm-provisioning-2/l10`, `helm-provisioning-5/l2`,
`helm-provisioning-6/l4`. Source and contract analysis only, unless the text says otherwise.

Coverage check when recorded: `R-39HEM`, `R-1JVBZ`, `R-NNKM3` and `R-RTNHX` schedule automatic updates without
mentioning a failed uninstall. None accepts the reinstall, and `R-C8FF5` promises that the host's steps show what is
left.

Location: `crates/farhelm-helm/src/provisioning/automatic.rs:237`

`fail_action` publishes Failed and `end_run` clears busy and bumps the fleet feed
(`crates/farhelm-helm/src/provisioning/service.rs:3936-3969`, 3238-3253), which wakes the scan (`automatic.rs:67-81`).
The scan and `eligible_memory` look at kind, busy, the manual sign-in handoff, `automatic_runs`' failed incarnation and
the listener's own attempts (`automatic.rs:219-262`, 288-301); `start_automatic_update` repeats only those
(`service.rs:2255-2275`). None reads the host's last run, so a Failed Uninstall in memory.runs does not count.
`claim_run` then overwrites that view (`service.rs:2852-2855`), including its instruction to 'choose uninstall again',
which is the only on-screen record that the removal is unfinished. The Update plan rewrites the unit, enables and starts
it (action list in `crates/farhelm-helm/src/provisioning.rs:1251-1290`). `remember_automatic_failure` ignores uninstall
runs, since it matches automatic run ids only (`service.rs:3816-3824`).

Route: Linux uninstall disables the unit, removes its file, reloads, then stops the supervisor (R-69HF6: up to the unit
file's removal 'the host stays connected'; its reason is that removing the file first 'keeps the supervisor answering
until nothing can start it again'), so a failure before the stop leaves the supervisor connected with its older build.
The host must not have spent its automatic attempt on the current connection: either it was still waiting its turn
behind another host's automatic update (one at a time, R-R4XDT), or its earlier attempt failed and the connection was
re-established, which the same network drop causes. Not affected: a host already on the helm's version, or one whose
supervisor stopped.

Tests: `a_failed_uninstall_keeps_the_host_and_a_retry_finishes_it` (`provisioning.rs:9397`) covers the retry with no
scan in between, and the tests in `crates/farhelm-helm/src/provisioning/tests/automatic_sign_in.rs` and the part of
`provisioning.rs` that was read never scan after an uninstall run, so nothing would notice.

Verify: by source, or with `FakeBackend` failing 'daemon-reload' during uninstall on a host reporting an older build,
then one scan.

Fix: skip a host whose latest run is a failed Uninstall, in the scan and under the same memory lock at admission, until
the user starts another operation.

Confidence: confirmed by source; not executed.

Possible cover: R-1JVBZ ('starts the same authorized Update for every host the update badge marks') and R-39HEM's
exclusion list, which does not mention this state; R-C8FF5 promises that choosing uninstall again continues from what is
left. No rule found that accepts the reinstall.

Further points from three other reviewers:

- A more direct route is a shared sign-in. The automatic update opens a sign-in question and the user's Uninstall joins
  it. The answer goes to the uninstall, and the automatic attempt is dropped rather than recorded (`retain_for`,
  `ReadyForManualAction`, `automatic.rs:120`). Confirming clears the handoff (`service.rs:2843`). When that uninstall
  fails, the next scan finds the host eligible at once.
- Every reconnect gets a new connection incarnation (`crates/farhelm-helm/src/manager.rs:7449-7454`), which clears the
  earlier-attempt suppression. An app restart does too, for example into a newer version, which makes every host older.
- The failure must leave the supervisor answering: failures at disable, remove-unit, reload, or a stop that did not take
  effect. After a successful stop the host is disconnected and not eligible.
- `R-NNKM3` says that after a shared question the automatic update waits for the user's run, and `R-RTNHX` that a fresh
  attempt waits for the explicit run to settle. Neither says what happens when that run was an uninstall that failed.
  The fix should say so in `R-39HEM` and `R-RTNHX`.
- Progress lives in memory, so after a helm restart the suppression needs evidence from the host or a stored mark.
- `a_shared_uninstall_answer_defers_automatic_update_until_expiry` (`tests/automatic_sign_in.rs:1015`) covers an
  uninstall that was planned but never confirmed. Extending it to confirm the uninstall, fail it at the reload step and
  scan would verify the finding. `manual_update_uses_a_shared_answer_before_automatic_update` shows that a failed manual
  Update deliberately leaves the host eligible.
