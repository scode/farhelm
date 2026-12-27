# Restart can stop the agent when the previously probed systemd-run path is already gone

Reviewed commit: 473bfaf492cde2f29a39f2655a1b040586b09cbf

## TLDR

If the scope launcher moves or disappears while the supervisor runs, Restart still stops the running agent before
discovering that it cannot launch the replacement.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `systemd-1/l4` at `crates/farhelm-supervisor/src/service/core.rs:16369`.

Source only. crates/farhelm-supervisor/src/scope.rs:1474-1497 resolves the two programs independently. With the original
systemd-run path removed but systemctl still present, :970 returns cached tools, :1174-1200 checks only systemctl.
service/core.rs:13980-14011 passes the new check then stops. :16683-90 and scope.rs:1101-1129 reuse the missing path.
Further source confirmation in crates/farhelm-supervisor/src/launch.rs:1434-1449 shows the post-stop exec and error
recording, also covered by the wrapper error test at :4010. Verify by tracing cached tools with only systemctl still
available. Check the cached wrapper is still executable before the stop. This is an incomplete guard over a pre-existing
failure, not a regression in wrapper lookup.

Suggested bucket: highest, live agent process lost with no replacement.

Confidence: confirmed on source for disappearing executable, interpretation of promised check narrower under R-YR8KD.

Possible cover: R-CEY1Z allows a manager that fails between check and launch. Here the wrapper was already missing.
R-YR8KD requires only one manager question and caches success but does not explicitly accept an already missing wrapper.

Proposed drop: none.

### Related checks

restart-1/c3 (crates/farhelm-supervisor/src/service/core/direct_agents.rs:3785). Separate restart-group attribution
refuted. service/core.rs:16341–16369 and scope.rs:970,1174–1200 only ask systemctl after cached success.
direct_agents.rs:3994,4087–4100,1761–1770 sweeps then uses prepare_launch (service/core.rs:16683–16690). This extends
the affected callers of systemd-1/l4, not a separate change in these four patches. Potential live process loss. Undo can
restore access to history but cannot revive the stopped agent.

restart-2/c3 (crates/farhelm-supervisor/src/service/core/direct_agents.rs:3785). Separate regression refuted. #6182 uses
is_disabled for adoption (service/core.rs:7477) and leaves scope preflight untouched. Restart still calls
check_restart_scope before stopping, but service/core.rs:16364-16369 and scope.rs:1174-1201 check systemctl alone. A
missing cached wrapper can cost the running process as in systemd-1 l4. R-CEY1Z's later failure allowance does not
establish acceptance for a wrapper missing beforehand.
