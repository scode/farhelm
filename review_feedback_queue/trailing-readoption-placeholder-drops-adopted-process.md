# Failed re-adoption turns adopted terminals into placeholders and drops adopted_process on Delete

Reviewed commit: 09e33b77ce0d6223e95b51a95810c531dcdc192e

## TLDR

After an adopted session or shell tab loses its terminal connection and one automatic reconnect retry fails, deleting
the session stops using the original terminal host's pinned process identity and instead acts on whatever process now
serves the socket path, which can signal a different process or delete the session while leaving the original host
orphaned.

## Details

Bucket: `highest`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Failed re-adoption (HostTerminal::unavailable_again) marks adopted terminals as placeholders, causing Delete to ignore adopted_process and signal/settle whatever now serves the socket (violating R-FYA95)

Reviewer record `tab-protect/f1` (finding, log line 3); location:
`crates/farhelm-supervisor/src/hosts/terminal.rs:2015`.

Reviewed commit: 09e33b77ce0d6223e95b51a95810c531dcdc192e Suggested bucket: highest (violates R-FYA95 process-identity
boundary during Delete: can signal a replacement process at the socket instead of the adopted host, and delete the
session while the original adopted terminal host stays running orphaned) Confidence: confirmed Proposed drop: none
Possible cover: none TLDR: After an adopted session or shell tab loses its terminal connection and one automatic
reconnect retry fails, deleting the session stops using the original terminal host's pinned process identity and instead
acts on whatever process currently occupies the socket path, which can signal a different process or delete the session
while leaving the original host running. Details:

- Root cause:
  1. `HostTerminal::unavailable_again` (`crates/farhelm-supervisor/src/hosts/terminal.rs:2015-2026`, added in
     `09e33b77ce`) preserves `self.adopted_process()` and `child_pid`/`child_start` across failed re-adoption retries,
     calling `Self::ended(...)` (`terminal.rs:2031-2084`). However, `Self::ended` unconditionally sets
     `placeholder: true` (`terminal.rs:2080`), flipping an already-adopted runtime
     (`placeholder: false, adopted: Some(P1)`) into a placeholder (`placeholder: true, adopted: Some(P1)`).
     `HostTerminal::gone(socket, adopted)` (`terminal.rs:1989-1991`) likewise sets `placeholder: true` while keeping
     `adopted: Some(P1)`.
  2. Re-adoption calls `old.unavailable_again(reason, peer)` automatically after 1 second (`R-WQRM7`) on any passing
     unavailability (`Busy`, `Connect(Timeout|Closed|NotAccepting|Io)`, `Request`, `ChildUnpinned`, `Unstable`,
     `EmulatorLost` — `hosts/terminal.rs:612-625`): for agent terminals in `Supervisor::install_readopted`
     (`crates/farhelm-supervisor/src/service/core/host_handover.rs:1703-1711`), and for tab terminals in
     `HostTab::after_retry` (`crates/farhelm-supervisor/src/service/core/host_tabs.rs:251-255`).
  3. During Delete, `Supervisor::session_hosts` (`crates/farhelm-supervisor/src/service/session_hosts.rs:245-254`)
     partitions both `agent` and `tabs` solely by `host.is_placeholder()`: a handle with `placeholder: true` is excluded
     from `held` / `self.tabs` (tabs go into `self.placeholder_tabs`), so its launch record is settled against whatever
     currently occupies `socket`.
  4. Then `SessionHosts::end` (`crates/farhelm-supervisor/src/service/session_hosts.rs:742-775`) explicitly discards
     `agent` when `agent.is_placeholder()` (`session_hosts.rs:743-756` -> `None`) and never iterates
     `self.placeholder_tabs` (`session_hosts.rs:767` loops only over `self.tabs`). It therefore never calls
     `end_launch_host(Some(&host), ...)` / `end_adopted_process(P1, socket)` on any handle that passed through
     `unavailable_again` (or `HostTerminal::gone`), acting only on `self.hosts` (the process currently at `socket`).
- Concrete trigger routes (verified in source at `09e33b77ce` and tip `fca597bc`):
  - Route A (agent or tab host replaced at socket after a passing unavailability): An adopted host `P1` hits a passing
    unavailability (e.g. `Unstable`/`Timeout`/`Busy`); 1s later re-adoption fails and installs
    `old.unavailable_again(...)` (`placeholder: true, adopted: Some(P1)`). Another process `P2` now occupies `socket`
    while `P1` is still running. On unconditional Delete (e.g. CLI/REST Delete, or GUI Delete when tabs are open so
    guard is `Unconditional`), `session_hosts` settles the launch record against `socket` and finds `P2`. If `P2` is
    unreadable with known peer, `SessionHosts::end` calls `signal(&P2, &socket, ...)` instead of signalling `P1`,
    violating `R-FYA95` ("the verified signal to the process the runtime adopted, which the runtime keeps from its
    adoption whatever happens to it since. Never whatever now serves the socket"). If `P2` exits (or answers with a
    matching tag), Delete succeeds and removes the session and launch records while `P1` keeps running. If `P2` answers
    with another session's tag, `classify` (`session_hosts.rs:426-430`) refuses Delete, making the session undeletable
    even though `adopted_process` still holds `P1` (breaking the recovery contract of
    `delete_ends_the_adopted_host_and_never_one_that_replaced_it`).
  - Route B (tab found gone after failed retry, Delete races reap): `readopt_tab_one` installs
    `HostTerminal::gone(socket, Some(P1))` (`placeholder: true`). If Delete runs before the reap pass confirms `P1`
    ended, `t1` lands in `placeholder_tabs` and `SessionHosts::end` never confirms `P1` ended via `end_adopted_process`.
- Why existing tests missed it: `delete_ends_the_adopted_host_and_never_one_that_replaced_it`
  (`crates/farhelm/tests/e2e/host_terminals.rs:1089`) triggers `Unavailability::Replaced` (`may_pass() == false`), so
  re-adoption never runs `unavailable_again`; `readoption_keeps_agent_process_pins_when_its_socket_disappears`
  (`host_terminals.rs:2683`) tests `Absent` directly without a prior `Unavailable` retry and never runs Delete;
  `readoption_keeps_a_tabs_adopted_process_through_a_failed_retry_then_gone` (`host_terminals.rs:3453`) asserts
  `adopted_process()` is preserved on the placeholder but never calls Delete.
- Fix direction: Either keep `placeholder: false` (or track startup-placeholder vs adopted-runtime separately, e.g.
  `adopted_process().is_some()`) so a previously adopted handle that failed a retry is never confused with a startup
  placeholder that never verified the host, OR ensure `SessionHosts::end` always ends `adopted_process` via
  `end_adopted_process` whenever `agent` or any entry in `placeholder_tabs` carries `Some(adopted)` (and does not signal
  a different process at `socket` when `adopted_process` is known).

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `tab-protect/f1` (finding), group `tab-protect`, findings log line 3
