# An uninstall that fails after it started says so only in the Hosts panel

Reviewed commit: dec019413019b07ae7dc5b7ba799df62b8dffc2f

## TLDR

Uninstall Farhelm from a host using the rail, with the Hosts panel closed. The sidebar shows "Uninstalling". If the
uninstall then fails, that row goes away and nothing takes its place. The user can easily believe that Farhelm was
removed. Only opening Hosts shows that it failed and what is left. A failed setup or update does leave a warning.

## Details

Bucket: `other`. The host stays listed, Hosts has the full failure, and the uninstall can be run again. `high` is
defensible, since the user may wrongly believe that Farhelm is gone from the machine.

Found while planning the triage outcomes and recorded at the maintainer's request on 2026-12-24. Source and contract
reading only; nothing was executed.

Coverage check when recorded: not covered.

- The plan `host-setup-questions-hold` says outright that an uninstall that starts and then fails is not covered.
- The plan `host-uninstall-is-complete` doesn't change where a failure is shown. The plan `host-settings-keep-edits`
  covers only an uninstall stopped by a launch before it starts (`confirmed-uninstall-dropped-by-quick-launch.md`).
- `automatic-update-reverses-failed-uninstall.md` is another consequence of the same state. There an automatic update
  can replace the failed run, which would also remove the only record of the failure.
- No TODO.md or BUGS.md entry covers it. For R-6V03Q, see "Possible cover".

Location: `crates/gui/farhelm-gui/src/hosts/status.rs:258` (no warning for an uninstall run) and
`crates/gui/farhelm-gui/src/hosts/uninstall.rs:483` (`follow`)

The warning mark on the host's avatar, and the attention list row "Setup or update needs attention", both come from
`HostWarning`. It tracks setup and update runs only: `ProvisioningOperation::Uninstall` maps to `None`. The module docs
say that Uninstall "keeps its own notices and never warns".

Those notices cover success only. When the host is gone, `follow` shows the removal notice. When the run failed, it
withdraws the notice it owed and shows nothing instead. The failure remains as the run's steps on the host's row in
Hosts. A host that becomes unreachable has its connection state shown as usual, but that doesn't mention the uninstall.

What the rules say: R-6V03Q promises a warning mark for a setup or update that fails while Hosts is closed, and doesn't
mention uninstall. R-C8FF5 keeps a partly uninstalled host listed with its remaining steps. R-TK8NV says that Hosts
never opens by itself, so something else has to lead there. R-0GZCQ wants every failed operation to surface an error in
the client. An error in a closed panel arguably doesn't.

Verify: with Hosts closed, accept an uninstall, then push a failed uninstall run. Check the avatar, the attention list
and the window notices: none should mention it at this commit.

Fix: raise the avatar's warning mark and the attention row for a failed uninstall too, or show a notice that opens Hosts
at the host. The mark needs R-6V03Q and the words "Setup or update needs attention" changed. Decide at the same time
what an uninstall whose outcome is unknown should do.

Confidence: confirmed from source. Not executed.

Possible cover: R-6V03Q leaves uninstall out, and one of its tests,
`a_run_that_ends_unseen_is_uncertain_and_uninstall_never_warns` (`hosts/status/tests.rs`), pins that. The behavior is
therefore deliberate in the code, but the rule neither gives a reason nor accepts the silence.
