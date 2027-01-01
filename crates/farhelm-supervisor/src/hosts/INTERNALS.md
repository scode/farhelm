# Terminal hosts: internals

Rules for changing the supervisor's side of terminal hosts: socket names, the bounds on discovery's process searches,
how a host terminal's runtime reads its host, the replay policy, checkpoints and encodes, the paste-closing marker, and
the test seams for starting hosts.

## Summary

**Sockets**

- R-R41GB: Host socket names are 8 random base32 characters, so a terminal host socket path is always shorter than the
  supervisor's own socket path, and an agent host's never longer.
- R-S6111: Host socket names carry no meaning; what a host is for is in its client tag.

**Discovery's bounds**

- R-SSKFZ: Discovery classifies up to 16 hosts at once, each within the connect and reply deadlines plus one
  process-table walk bounded at ten seconds; an unfinished walk is never "no process".
- R-Q2G7M: Process-table walks run one at a time in the supervisor; while one is stuck, later searches fail at once
  (sockets stay unavailable, not gone).

**Test seams**

- R-F5S2N: Test-seam builds start hosts from the launch shim program (or `SupervisorSeams::host_program`); a real
  `farhelm supervisor run` always starts them the shipped way.
- R-4WXB4: The unit-test host initializer is registered on glibc Linux and macOS only; elsewhere host starts from unit
  tests are refused, so those tests fail by name.

## Rules

### R-R41GB: Socket names fit where the supervisor's socket does

Socket names are 8 random base32 characters. `hosts/` plus 8 is one byte shorter than `supervisor.sock`, so a terminal
host socket path is always shorter than the supervisor's own. `agents/` plus 8 is exactly as long as `supervisor.sock`,
so an agent host socket path is never longer than it, which is all the limit needs.

Why: every state directory that works for the supervisor's socket then works for hosts under macOS's 104-byte socket
path limit.

enforced_by: test:names.rs::names_are_eight_random_base32_characters,
test:names.rs::a_host_socket_path_fits_wherever_the_supervisor_socket_does,
test:names.rs::an_agent_socket_path_fits_wherever_the_supervisor_socket_does,
test:crates/farhelm/tests/e2e/host_processes.rs::a_state_directory_at_the_socket_path_bound_holds_its_hosts

### R-S6111: Names mean nothing

enforced_by: review

### R-SSKFZ: Discovery's concurrency and deadlines

Up to 16 hosts are classified at once, each within the client's connect and reply deadlines plus at most one
process-table walk, itself bounded (ten seconds; a walk that does not finish is never read as "no process").

enforced_by: review

### R-Q2G7M: One process-table walk at a time

Walks run one at a time in the supervisor. While a stuck walk is still stuck, every later search fails at once, which
leaves sockets unavailable rather than gone, instead of stranding one more thread each.

Why: a walk that runs out of time cannot be cancelled and keeps its thread, and whatever stalled it (a process stuck in
the kernel) stalls later walks too.

enforced_by: test:process.rs::a_stuck_walk_fails_later_searches_at_once,
test:process.rs::a_search_waits_for_a_healthy_walk

### R-F5S2N: Starting hosts in test-seam builds

A supervisor inside a test binary cannot start a host from its own executable. In builds with test seams, a supervisor
whose launch shim program is not its own executable starts hosts from that program (the built `farhelm` for the e2e
suite's in-process supervisors), unless `SupervisorSeams::host_program` names another program. A real
`farhelm supervisor run` starts hosts the shipped way (from its own executable) even when built with test seams.

enforced_by: test:spawn.rs::the_host_program_is_the_running_executable, review

### R-4WXB4: The unit-test host program

The loader initializer that lets the supervisor crate's unit test binary act as a host program
(`crates/farhelm-supervisor/src/hosts/test_program.rs`) is registered on glibc Linux and macOS only. Elsewhere every
host start from a unit test is refused (libtest rejects the arguments).

Why: so tests that need a host fail by name rather than run on another kind of terminal.

enforced_by: review
