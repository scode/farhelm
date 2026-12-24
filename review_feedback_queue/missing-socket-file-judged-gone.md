# Three places treat a missing socket file as proof that a terminal ended, and one then ends a live shell

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If a shell tab's socket file goes missing while its shell still runs, and Farhelm's connection to that terminal then
breaks, Farhelm treats the tab as ended without looking for its process. The automatic cleanup then ends the terminal
and the running shell with it, with no user action. At a supervisor start, the same shortcut can make a session whose
agent runs read as ended, and can remove a checkout that a still-running launch is preparing.

## Details

Bucket: `other`. Ending a live shell is a loss of the highest kind, but every route here starts with a live terminal's
socket file being removed from outside, and no shipped code that does so was found. A shown removal would move it to
highest.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-core-hosts-3/f1`, `sup-core-hosts-2/f1`. Source and contract analysis only,
unless the text says otherwise.

Coverage check when recorded: R-ESHTV says "A missing socket file is gone", which R-HQRVS qualifies. R-7FHN1 and R-NN9S9
describe ending a tab found gone, and neither accepts a missing file as proof. R-XJFA6 may cover the ended shell as two
coinciding faults, but its list of excepted promises does not include automatic tab cleanup. R-XJFA6 may accept it:
among its accepted outcomes, a process "is later killed without the usual warning". It is unclear whether the scope
matches, because the rule limits its exceptions to named promises (leftover reaping before a relaunch, attachment after
recovery, failing visibly when cleanup is unconfirmed, and two others). Automatic tab cleanup (R-7FHN1, R-W9PAV) is not
among them. R-NN9S9 describes the gone handle without accepting that a live shell is ended.

When the runtime's reconnect fails on the missing file, `confirm_with_process`
(`crates/farhelm-supervisor/src/hosts/client.rs:1353`) finds the live process and reads the host unavailable, not gone.
Three later decisions drop that caution:

1. `probe_readopted_tab` (`service/core/host_tabs.rs:1292-1293`) turns `registry.by_name(..) == None` plus
   symlink_metadata NotFound into a gone() handle. HostRegistry::scan (hosts/registry.rs:519) lists directory entries,
   so a missing file never reaches the process check. HostTab::finished() then holds, and the reap closes the tab
   through end_launch_host -> end_adopted_process, which signals the still-running adopted host.
2. by_named_socket (service/core/host_handover.rs:1259-1260) reads a main terminal as absent at reload on the missing
   file alone, so the session can show as ended while its agent runs. Restart and Delete then settle the launch record,
   where one exists, with the process check, so no second agent was found to start.
3. host_may_remain (host_handover.rs:1160-1162), used by spare_claims_at_startup (service/core.rs:8659) for a session
   whose entry has no terminal, answers false on the missing file alone. The clone claim is then unprotected, and
   spare_checkouts.rs sweep_namespace (:539-552) discards the claimed directory, which the launch's still-running child
   may be filling. The function's own doc says it errs towards 'may'. What is lost there is a checkout in preparation,
   not finished user work.

Re-adoption of the main terminal keeps its unavailable handle (R-DK22X), and tab records at a start are settled with the
process check (settle_tab), so those two are safe.

For site 1, the sequence in detail: `may_pass` (`hosts/terminal.rs:633`) makes the unavailable tab eligible for a retry,
and the retry answers gone. `HostTab::finished` and `reap_due` are then true. The ticker's reap closes the tab with
`only_if_dead`, the sweep before the end already kills the marked or scoped shell, and `end_launch_host`
(`service/core/host_launch.rs:736`) signals the adopted host, whose command line still names the socket.

Rules it conflicts with: hosts/CONTRACT.md R-HQRVS, 'A socket is never judged gone ... while the process table shows a
live process of the same user whose command line ends with `--socket ...`'; service/sweep/CONTRACT.md R-FECXS, 'a
missing socket file does not prove its shell ended'; CONTRACT/terminal-tabs.md R-W9PAV, whose reason for not retrying a
user's failed close is that it 'would end a shell that is still running without a click'. The doc of
SessionHosts::untold (service/session_hosts.rs) states the tab behavior outright: re-adoption calls a tab gone 'without
looking for a process', and Delete's refusal 'lasts until the reap's close of the tab has ended the host'. So Delete
protects such a shell while the reap ends it.

Tests: readoption_of_a_gone_tab_keeps_its_adopted_process and
readoption_keeps_a_tabs_adopted_process_through_a_failed_retry_then_gone (host_terminals.rs) expect Liveness::Gone while
the stand-in's process, the test runner, is alive. That process does not name the socket on its command line, so R-HQRVS
does not forbid the result there, and neither test runs the reap. spare_claims_read_a_host_rows_own_host (:2059) pins
the release on a missing file with nothing running at that path.
closing_a_tab_whose_runtime_reads_gone_confirms_its_process_first says a missing file 'is not proof the host process
ended', but passes because the verified signal refuses the test runner; a real host would be signalled.
`readoption_keeps_agent_process_pins_when_its_socket_disappears` pins the safe behavior for the agent's terminal. No
test covers a real host whose file is missing.

How to verify: compare these three sites with confirm_with_process. Fix: before answering gone, Absent or false for a
missing file, run the same process search, and answer unavailable (or 'may remain') when a process is found or the
search fails.

Route limit: no shipped code that removes a live host's socket file was found. All removals read are guarded:
hosts/stop.rs finish() removes only after a confirmed stop, GoneHost::remove_socket judges the socket gone again with a
process search, and the others are the host's own on its way out. The missing file is an outside event.

Confidence: confirmed by source for the code paths and the rule conflict; nothing was executed. How often a healthy
host's connection fails was not established.

Possible cover: R-7FHN1 (`service/core/host_launch/INTERNALS.md`) and R-NN9S9
(`service/core/host_handover/INTERNALS.md`) describe ending a tab found gone; neither accepts a missing file as proof.
R-ESHTV says a missing socket is gone, which R-HQRVS qualifies. R-XJFA6 (`CONTRACT/durability-and-upgrades.md`) accepts,
for "two independent rare faults coinciding", that a process "is later killed without the usual warning"; the removed
file and the failed connection may count as two such faults.

Second route, merged when recorded: Automatic cleanup can end a live shell tab whose socket file has gone missing

With the file missing and the real host alive, the runtime's reconnect does not say gone: confirm_with_process
(hosts/client.rs:1353) finds the host by its command line and returns Unavailable NotAccepting, which may_pass
(hosts/terminal.rs:633) makes eligible for a retry. The retry, probe_readopted_tab, scans the directory; list()
(hosts/registry.rs) lists only entries that exist, so by_name gives None, and the None arm (host_tabs.rs, about 1304)
takes a NotFound on the file as gone without the process check the client had just made. HostTab::finished and reap_due
are then true, the ticker's reap closes the tab with only_if_dead, the sweep before the end already kills the marked or
scoped shell, and end_launch_host (service/core/host_launch.rs:736) signals the adopted host, whose command line still
names the socket. The code's own docs know the state: SessionHosts::untold (service/session_hosts.rs:996) says 'its
shell may still run, unseen by the user', and R-FECXS (service/sweep/CONTRACT.md) says 'a missing socket file does not
prove its shell ended'. The agent path keeps its unavailable handle here (R-DK22X, test
readoption_keeps_agent_process_pins_when_its_socket_disappears). The test
readoption_keeps_a_tabs_adopted_process_through_a_failed_retry_then_gone stops short of the reap, and its stand-in peer
is the test process, so no test states that a live tab is ended. To verify: follow the None arm to reap_due and
close_host_tab. A fix would keep the tab unavailable in the None arm while its adopted process or pinned child is not
confirmed gone, as for agents.

Route: no shipped control or code path that removes a live host's socket file was found. remove_socket in
hosts/registry.rs refuses while a live process names the socket, and the host removes its own file only as it ends. So
the first condition is an outside event.

Confidence: confirmed by source for the code path from those two conditions; nothing was run. How often a healthy host's
connection fails was not established.

Possible cover: R-XJFA6 (`CONTRACT/durability-and-upgrades.md`): "They do not extend to ... two independent rare faults
coinciding ... Under those conditions it is accepted that: a process on any host, the helm machine's own included, is
left untracked, is later killed without the usual warning". R-NN9S9 (`service/core/host_handover/INTERNALS.md`) says the
reap "confirms that process ended" without saying that a live shell may be ended by it. The maintainer may still want
the cheap fix, since the agent path has it.
