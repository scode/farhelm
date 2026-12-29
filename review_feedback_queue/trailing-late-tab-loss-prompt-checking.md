# Late tab loss can prompt before checking a direct agent's pinned child

Reviewed commit: 03786dece6f715fffaaa2c71efa7b7b0e25bff62

## TLDR

If a terminal tab loses contact late in Delete, the app can ask for broader consent even though the supervisor cannot
check the main agent process. Confirming then fails again.

## Details

Review launch-8/l2 at 03786dece6f715fffaaa2c71efa7b7b0e25bff62

Source analysis under crates/farhelm-supervisor/src/service/. For a direct agent with a no-tabs guard, an exited tab
runtime can become unavailable between core.rs:16240-16256 and teardown.rs:531-534. session_hosts.rs:1479-1485 returns
DeleteNeedsUnconditional after checking recorded roots. The ? at teardown.rs:534 skips the active direct child recheck
at :544-551 (direct_agent/runtime.rs:4727-4737 under supervisor src can fail reading the process table). :458-460 still
checks the manager, then handlers.rs converts this into an offer. With unconditional consent the tab no longer refuses,
so the direct child check fails. Compare the earlier loss path at core.rs:16264 which checks with unconditional consent
first. Defer the typed refusal until all roots have been checked or move the direct and leftover checks first.

Suggested bucket: other, unnecessary confirmation only. Confidence: likely, assumes overlapping loss of a tab connection
and persistent inability to inspect an adopted direct child. No execution.

Possible coverage: R-JTD92 and R-4QCZA refer to known blockers. This one is discoverable during preflight but missed.

Synthesis clarification. hosts/terminal.rs:496-500,505-508 permits Exited to become Unavailable while the runtime still
knows the peer, independently of any Close. session_hosts.rs:1379-1405 defers that refusal only within sweep_roots.
core/tests/host_terminals.rs:452-486 covers late tab loss without a direct child blocker. lifecycle-8's Close retry
concerns GUI attribution. Close itself serializes with Delete (handlers.rs:1380-1383, core.rs:16986), and terminal-2's
delayed publication does not alter supervisor roots. R-XJFA6 lists specific accepted outcomes, none concerning extra
warnings. Scope limited to the ordinary app offer. No broader consent on agent approval or destructive action before the
retry.
