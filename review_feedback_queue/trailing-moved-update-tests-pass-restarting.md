# The moved update tests can pass without restarting the supervisor

Reviewed commit: de5b4884fd265709f9fcda393bdd731ef7c521a6

## TLDR

A broken update that leaves the old supervisor running could pass the checks intended to prove that a session survives a
restart.

## Details

Review hosts-5/l4 at de5b4884fd265709f9fcda393bdd731ef7c521a6 (moves and retains an existing coverage gap)

crates/farhelm/tests/provisioning_real.rs:1101-1103 appends a marker without changing the version. Lines 1140-1173 check
upload and installation or disk bytes, then session operability. If restart were omitted, the live service would keep
its old executable and answer the fresh connection. crates/farhelm-helm/src/provisioning/service.rs:4808-4815,4876-4931
explicitly accepts a new connection, which does not require a new process. The fixture implements only path
(provisioning_real.rs:210-214), so payloads.rs:92-94 and service.rs:4819-4822 skip the version check.
manager.rs:1138-1152 defines incarnation per connection. The later SSH uninstall reads the current MainPID and state
directory (backend.rs:4209,4516), without comparing a pre-update process. Verify by tracing those assertions with the
restart action omitted. The current backend does issue restart at backend.rs:4003-4016. Compare the nonce unit’s systemd
InvocationID before and after Update through the appropriate transport and require it to change before checking the
terminal. Also preserve a shell variable across the update so a newly created shell with the same session ID cannot
satisfy the check. The Mac test already checks both process replacement and session continuity
(crates/farhelm-helm/src/provisioning/tests/macos_real_tests.rs:685-697,708-714).

Suggested bucket: other, test coverage only. Confidence: confirmed by source, no execution.

Possible coverage: crates/farhelm-helm/src/provisioning/CONTRACT.md:936-942,978-983 R-K532M and R-VN3V4 cite these
tests.
