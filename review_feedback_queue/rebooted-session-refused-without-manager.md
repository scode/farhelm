# After a reboot, a session can't be deleted while the systemd user manager is unusable

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If a Linux host reboots and Farhelm there can no longer reach the user's systemd manager, sessions from before the
reboot show as Interrupted but cannot be deleted. Farhelm says that it cannot check the session's scope, although it has
already recorded that the reboot ended that run. Retrying does not help until the manager works again.

## Details

Bucket: `other`. The session cannot be removed while the manager is unusable, but nobody has shown a supported setup
where the manager works before a reboot and not after. It would be high once that is shown. No work is lost.

Plan `require-systemd-linux` has since made Restart refuse on such a host by design (R-CEY1Z), so only Delete and Stop
are left here. The Restart paths named below are kept as found.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `sup-teardown-1/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: CONTRACT/process-cleanup.md R-TMNM3 refuses to skip 'a scope that such a launch or tab may
have' when the manager is unusable. A launch from before a reboot cannot have one, so the rule does not clearly accept
this. The filter for a hung user manager does not match, since here the manager is unusable from the start of the boot.

reload marks every row launch_boot_ended = true when the boot id changed (core.rs:7213-7214) but still derives the
entry's scope from row.launch_scoped alone (core.rs:7808). launch_scoped is written only by restart/restore updates in
store.rs, not by the reboot path. Delete: prepare_teardown puts that unit in ScopeUnits::recorded
(delete_scope_selection, core.rs:15007-15012). With the manager unusable after the one re-probe, units_matching errors
and, because units.has_recorded() is true, teardown returns TabScopeEnumeration (teardown.rs:499-522). Restart: with no
live agent, the leftover reap uses ScopeUnits::recorded(entry.scope) and its error is returned with ? before relaunching
(core.rs:13687-13703). Stop of an ended agent does the same (handlers.rs:1219-1229) and replies with the error. In both,
reap_process_tree adds 'scope ... could not be checked' for each recorded unit when the manager is unusable (sweep.rs,
about 1578-1600), and that is an error even when the process sweep found nothing (sweep.rs, about 1660). A direct
agent's Restart starts from the same ScopeUnits::recorded(entry.scope) (core/direct_agents.rs:2545), and
restart_direct_session returns that error before claiming a new generation (:3536), so it refuses too. A transient scope
unit and its processes cannot outlive a reboot, so there is nothing to confirm; R-M2A6W also says the system never
presumes the old process survived a reboot. entry.run.launch_boot_ended is available and none of these paths consult it.

Verify by reading, or with a never-usable fake manager and a row with launch_scoped and launch_boot_ended both set.

Fix: when launch_boot_ended is set, do not treat the launch's scope as recorded evidence; keep it as a derived name and
keep the sweep.

Confidence: likely. Source confirms the refusals; the unverified premise is a supported setup where the manager worked
before a reboot and not after.

What would move it to `high`: a supported install that reaches this state, because the session can then not be removed.
A supervisor that itself runs as a user unit implies a working manager.

Possible cover: R-TMNM3 (CONTRACT/process-cleanup.md): "A current belief that the host has no usable systemd user
manager does not excuse skipping a scope that such a launch or tab may have". It covers a scope the launch may still
have, which a rebooted launch cannot. R-EJ80N covers only the minute after a timed-out probe.
