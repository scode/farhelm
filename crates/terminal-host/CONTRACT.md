+++
summary = "A tiny long-lived process that keeps one terminal and its program alive and journals output; its own SPEC.md is its contract, binding on the host and on code that starts or talks to one, and this file holds what the rest of Farhelm promises about it. Root-spec rules routed here: permanent surfaces, no Farhelm dependencies, the higher test bar."
implements = ["terminal-core","durability-and-upgrades","sessions-restart","hosts-provisioning"]
+++

# Terminal host: how Farhelm relies on it

NOTE: The host's own contract is `crates/terminal-host/SPEC.md` (what it is, its protocol, its journal and its "Change
policy"), which `spec-for` lists in full for any change here. This file does not repeat it. It holds what the rest of
Farhelm promises about the host: how it is started, which surfaces around it outlive every release, and what a
supervisor does with a host it cannot read.

A terminal host is a tiny long-lived process that owns one pty and the program in it, journals the program's output in
memory, and serves the journal, input and resizes to one client over a unix socket.

## Summary

**Starting a host**

- R-EPFWC: The host runs as `farhelm internal terminal-host`, takes no version lock, and runs before anything starts a
  thread.

**Surfaces that outlive every release**

- R-66XZH: The terminal host's own protocol only grows, and every later supervisor must speak it with every host ever
  shipped.
- R-906SP: Beyond R-66XZH, every client release, not only the supervisor, keeps working with every host ever shipped.
- R-57NB0: The client tag's encoding and every terminal snapshot format are read for good by every later supervisor,
  with golden fixtures per version.
- R-MAH6H: `farhelm internal stop-terminal-hosts`'s command line and its exit status 0 are a permanent surface a newer
  helm relies on from an older installed `farhelm`.
- R-F9ZKP: Beyond R-D8EV6, the grid stream is part of the helm-supervisor protocol, not a permanent host surface; a helm
  below protocol 68 shows a supervisor at 68 as `Too new` and must itself be upgraded.

**Older supervisors and downgrades**

- R-X6EM7: A supervisor that cannot read a host, client tag or snapshot leaves the host running and its terminal
  unavailable, never gone. With consent to stop the agent whatever its state, a user's Delete can still end the agent's
  host through its known process (R-JTD92). So can an in-place Replace with consent to end an agent Farhelm can't judge
  (R-FWBYQ).
- R-AY60M: Beyond R-DKVDX, supervisor downgrades across host terminals are fenced by the database: schemas 32 and 33
  make every build that could misread a host row refuse the database.

## Rules

### R-EPFWC: How the host is started

The host ships inside the `farhelm` binary as `farhelm internal terminal-host`. That command takes no version lock, and
it runs before anything starts a thread.

Why: a host lives for weeks and must keep neither pruning nor uninstall waiting, and the host forks.

enforced_by: review

### R-66XZH: The host protocol only grows

Terminal hosts add version surfaces that the helm-supervisor protocol version does not govern. The host's own protocol
is one of them: it only grows, and every later supervisor must speak it with every host ever shipped (the host
specification's "Change policy" says how).

Why: a running host outlives every release.

enforced_by: test:crates/terminal-host/tests/protocol_codec.rs::version_one_bytes_match_the_golden_fixtures,
test:crates/terminal-host/tests/protocol_codec.rs::every_message_has_a_golden_fixture_and_every_fixture_a_message,
review

### R-906SP: Every client works with every host

Beyond R-66XZH: the promise covers every client release that talks to a host, not only the supervisor's runtime.

Why: running hosts outlive every update.

enforced_by: test:crates/terminal-host/tests/protocol_codec.rs::version_one_bytes_match_the_golden_fixtures, review

### R-57NB0: Tag and snapshot formats are permanent

The client tag's encoding and every snapshot format are read for good by every later supervisor, with golden fixtures
per version. The tag's own rules are R-263MH and R-NFG8B; the snapshot half is stated by the emulator as R-N3SAM (every
shipped format stays readable forever) and R-HJRFR (golden fixtures are added to and never regenerated).

Why: a running host outlives every release.

enforced_by: test:crates/farhelm-supervisor/src/hosts/tag.rs::version_one_tags_match_the_golden_fixtures,
test:crates/farhelm-supervisor/src/hosts/tag.rs::v2_golden_fixtures,
test:crates/farhelm-supervisor/src/hosts/tag.rs::v3_golden_fixtures,
test:crates/farhelm-terminal-emulator/tests/snapshot_golden.rs::golden_blobs_restore_to_their_recorded_state, review

### R-MAH6H: The stop command is permanent

A newer helm runs `farhelm internal stop-terminal-hosts` through an older installed `farhelm`, so the command line and
the meaning of exit status 0 must stay as they are.

enforced_by:
test:crates/farhelm/tests/terminal_host_stop.rs::live_hosts_are_shut_down_and_their_programs_get_the_hangup,
test:crates/farhelm/tests/terminal_host_stop.rs::an_unconfirmed_host_fails_the_run_and_others_still_stop, review

### R-F9ZKP: The grid stream changes with the protocol

Beyond R-D8EV6 (the grid stream format changes with ordinary protocol bumps): the grid stream is not one of the
permanent host surfaces but part of the helm-supervisor protocol, and its skew is handled as for any protocol bump. An
older helm shows a supervisor at protocol 68 as `Too new` and must itself be upgraded, never the supervisor downgraded;
a helm at 68 shows an older supervisor as `Needs update`.

enforced_by: review

### R-X6EM7: An unreadable host is left running

This covers an older supervisor after a downgrade meeting a newer host, tag or snapshot: the host keeps running and its
terminal shows as unavailable; it is never treated as gone.

With consent to stop the agent whatever its state, a user's Delete can still end the agent's host through its known
process (R-JTD92). So can an in-place Replace with consent to end an agent Farhelm can't judge (R-FWBYQ).

enforced_by: test:crates/farhelm-supervisor/src/hosts/tag.rs::an_unknown_version_is_unreadable,
test:crates/farhelm-supervisor/src/service/core/tests/replace_lost.rs::replace_ends_a_terminal_with_an_unreadable_tag,
review

### R-AY60M: The database fences supervisor downgrades

Beyond R-DKVDX: a downgrade of the supervisor itself is fenced by its database rather than by the host surfaces. Schema
32 stores each session's terminal kind, and schema 33 came with the flag that turns hosts on, so every build that could
misread a host row refuses the database.

Why: a supervisor from before host terminals would take a host row's socket name for a tmux pane, record a live session
as exited, and leave the process keeping its terminal running with nothing to end it; builds at schema 32 decode the
kind but do not act on it everywhere, so they would misread such a session the same way.

enforced_by: review
