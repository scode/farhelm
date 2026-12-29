# Automatic cleanup can end a live adopted tab after its socket disappears without any Close or Stop

Reviewed commit: 2c9f01ac89f8016e58154b4cb81546271c4780c2

## TLDR

A temporary disconnect followed by a missing socket can cause Farhelm to terminate a shell and its work on its own while
the original host is still alive.

## Details

Review terminal-3/l10 at 2c9f01ac89f8016e58154b4cb81546271c4780c2

Static trace at range end, under crates/farhelm-supervisor/src/. service/core/host_tabs.rs:1763-1820 re-adoption maps a
missing socket to HostTerminal::gone with the old handle. hosts/terminal.rs:2145-2151 preserves its adopted process, so
:2322-2324 excludes this placeholder from the new settlement path. Gone yields Absent at :977, making the tab finished
and due (service/core/host_tabs.rs:216-242, service/ticker.rs:2217). service/core/host_tabs.rs:1491-1509,1537-1547,1579
skips the live restoration at :1375-1421 and sweeps the tab's scope or marked jobs, then
service/core/host_launch.rs:905-926 can end the still-live adopted process. R-7FHN1 requires checking and restoring live
work. The old automatic path already swept Gone handles. This patch's new safeguard misses retained identities. Compare
service/core/tests/host_terminals.rs:9490-9516, which passes None to gone. Check a retained live adopted identity before
any automatic sweep, restore the tab or back off if uncertain, and preserve manual Close authority. Further source
checks establish how this can happen. hosts/client.rs:1355-1375 turns a missing socket with a found process into
NotAccepting on reconnect. hosts/terminal.rs:4521-4536,717-733 makes that retryable.
service/core/host_handover.rs:1976-1985,2058-2061 schedules the retry. hosts/registry.rs:547,744-762 lists existing
entries only, so the retry misses that process. service/core.rs:17078-17110,17171-17202 accepts the hidden handle and
runs the tab cleanup even without a root. This is an incomplete fix against the new R-7FHN1, not a claim that #6867
originated the old Gone handling. R-XJFA6 does not require a crash here or two unrelated rare faults. A dropped
connection to an already unlinked host suffices.

Suggested bucket: highest, loss of running processes without user action. Confidence: likely, requires a missing socket
during retry while its adopted host is alive.

Possible coverage: Further contract check found R-7KBNE at service/core/host_launch/CONTRACT.md:477-484 describes a
verified signal for runtime socket loss. It does not explicitly accept automatic loss of a live shell after re-adoption
creates a placeholder or explain why this would override R-7FHN1. The process check at core.rs:16301-21 protects guarded
Stop only. Distinct from l6, no Stop or sibling is required.

Discovery 2 interface clarification. Both outcomes are reachable, distinguished by adopted_process, not by whether gone
received an old handle. In service/core/host_tabs.rs:2084-2095 an unavailable startup scan (e.g. timeout with socket
present) creates a placeholder. hosts/terminal.rs:2129-2135 puts even a known peer in liveness only, leaving adopted
empty. If the socket disappears before the scheduled retry, gone(Some(old)) keeps None.
service/core/host_launch.rs:1231-1263 waits for the still-live process and returns NoAnswer,
service/session_hosts.rs:1134-1146,1176-1186 verifies it, and service/core/host_tabs.rs:1375-1421 restores on automatic
check. terminal-7/l9 is therefore distinct and reachable if Stop's first sweep fails without a mark. Socket already
absent on initial scan alone is insufficient because host_tabs.rs:2243-2256 maps NoAnswer to nonretryable Unidentified.
An old handle with an actual adopted process skips restoration as above. No execution.
