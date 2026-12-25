# crates: how the crates fit together

This file holds the rules about how the workspace's crates relate: who may depend on whom, where the helm, the
supervisor and the GUI meet, how long the helm and the supervisor hold their state directories, and the shared rules of
the test-support crates, which have no spec files of their own. Rules about one crate live in that crate's files.

The crate map, one line each (`scripts/spec-for --map` prints the full module tree):

- `crates/farhelm`: the `farhelm` multi-call binary, the one artifact provisioning moves (R-F84Q2).
- `crates/farhelm-desktop`: the desktop app's process (R-9ET1B, R-PYF94).
- `crates/farhelm-helm`: the host registry (the helm's record of registered hosts and their SSH destinations), SSH
  transport, aggregation and the HTTP API.
- `crates/farhelm-common`: the local-machine plumbing the helm and the supervisor share without linking each other
  (R-8F135), and the private-file helpers the GUI's voice module uses.
- `crates/farhelm-helm-client`: the GUI's network I/O and its one async runtime.
- `crates/farhelm-proto`: wire types and protocol version shared by both ends and by tests, plus the few HTTP tokens the
  GUI branches on and the bodies of HTTP routes it calls outside the UI channel.
- `crates/farhelm-supervisor`: session management, the terminal hosts' client and runtimes, agent-kind integrations and
  SQLite state.
- `crates/farhelm-terminal-emulator`: the supervisor's terminal emulator for terminals in terminal hosts and their
  snapshot format, over the patched crates in `vendor/`.
- `crates/terminal-host`: the terminal host, with its own specification (`crates/terminal-host/SPEC.md`).
- `crates/agent-host`: the agent host, the terminal host's sibling for a program on plain pipes, with its wire contract
  in `crates/agent-host/CONTRACT.md`.
- `crates/gui/`: the GPUI app and its framework-free crates.
- `crates/farhelm-fixtures`, `crates/farhelm-teststate`, `crates/farhelm-testtrace`, `crates/farhelm-testtrace-macros`:
  test support, governed by this file.

## Summary

**Layering**

- R-C3KTG: GUI crates do not depend on the helm crate, directly or transitively.
- R-07KG1: The GUI and the desktop window learn about the helm only over the UI channel, a terminal stream or plain
  HTTP, never through the helm's internals, even with the helm in the same process.
- R-9ET1B: The desktop binary that embeds the helm is the only place the GUI and the helm meet: `farhelm-desktop` is the
  only crate that depends on both.
- R-PYF94: The desktop binary (helm embedding, bootstrap, menus, quit) stays outside `crates/gui/`; it and the helm
  client deny `unwrap_used` and `expect_used` like the GUI crates.
- R-8F135: The helm and the supervisor talk to each other only over the wire, through the proto crate's types, even
  in-process, and neither crate links the other as a library outside tests.
- R-3P6FJ: The terminal host crate depends on no other Farhelm crate.
- R-M6VSZ: The agent host crate depends on no other Farhelm crate; only its tests may use the terminal host crate.
- R-K4WGF: In the host list and desktop updater, which build is newer is decided by `farhelm_helm::build_is_newer`
  (upgrade-floor checks use R-DV5XJ and the installer keeps its own comparison).
- R-M19G2: No dependency comes from a git source.
- R-N5DRS: GPUI is pinned exactly to gpui 0.3.0 and GPUI Kit to 1.1.0, with the lockfile committed (exception in
  detail).
- R-47XMQ: GPUI and GPUI Kit upgrades happen only at milestones, as a dedicated change.

**State directories**

- R-FXRS8: The helm and the supervisor each keep their state-directory claim until their runtime has dropped, including
  on unwind, so no successor shares state with teardown work still running.

**Test support**

- R-B7SE2: `farhelm-teststate` ends the terminal and agent hosts of owned run directories with version 1's lifecycle
  frames as fixed bytes, and keeps a directory it cannot confirm (refusal window and which suites use it in detail).
- R-1W173: In agent-relay tests everything on either side of one link is the real product; the only stand-in is the fake
  agent, which decides that a conversation started.
- R-TPVZ8: Rust integration tests exercise the supervisor with real terminal hosts and the framing protocol with golden
  cases; farhelm-proto keeps wire compatibility testable.

**Lints**

- R-WKWRY: `cargo clippy --all-targets -- -D warnings` stays green.

## Rules

### R-C3KTG: No path from the GUI to the helm

Why: Keeps the helm/UI split real: a remote helm stays possible, and the GUI cannot grow a dependency on helm internals
that would make it impossible.

enforced_by: check:scripts/check-crate-layering.py,
test:scripts/test-check-crate-layering.py::test_a_transitive_helm_dependency_fails_and_names_the_chain

### R-07KG1: The GUI learns about the helm only over the wire

This holds in the desktop app too, which runs the helm in its own process. Plain HTTP carries the file transfers.

Why: Keeping that split is what leaves a remote helm possible.

Coverage: the layering check refuses a dependency edge; using only the API across an allowed edge is review.

enforced_by: check:scripts/check-crate-layering.py, review

### R-9ET1B: The desktop binary is the only meeting point

Why: Keeps the helm/UI split real: a remote helm stays possible, and the GUI cannot grow a dependency on helm internals
that would make it impossible.

enforced_by: review

### R-PYF94: The desktop binary and the helm client follow the GUI's no-unwrap rule

Each denies the two lints in its own `[lints]`, with tests exempt through its `clippy.toml`. The GUI crates' own rule is
R-G645K.

Why: Nearly all GUI code runs inside platform callbacks, where a panic aborts the app on macOS.

enforced_by: check:scripts/check-crate-layering.py,
test:scripts/test-check-crate-layering.py::test_a_named_crate_outside_gui_without_the_table_fails, review

### R-8F135: The helm and the supervisor meet over the wire

The proto crate is their seam: it keeps the helm and the supervisor honestly decoupled. The rule covers the build as
well as the running programs: neither crate depends on the other, and code both sides need lives in a crate both build
on (the proto crate, or a shared crate of its own), not inside the supervisor. The one allowed link is a test-only one:
the helm may list the supervisor as a dev-dependency for tests that run the supervisor's own runtime in-process (a real
supervisor serving a connection, real terminal hosts), since those tests have nothing to share but the runtime itself,
and for tests that pin names the supervisor owns against the helm's own text (the session markers the supervisor unit
strips).

The shared crate is `crates/farhelm-common`, which depends on no other Farhelm crate (R-MVW53).

enforced_by: check:scripts/check-crate-layering.py,
test:scripts/test-check-crate-layering.py::test_the_helm_reaching_the_supervisor_fails_even_transitively,
test:scripts/test-check-crate-layering.py::test_the_supervisor_reaching_the_helm_fails, review

### R-3P6FJ: The terminal host stands alone

It is a self-contained process per terminal, specified by `crates/terminal-host/SPEC.md`.

enforced_by: check:scripts/check-crate-layering.py,
test:scripts/test-check-crate-layering.py::test_a_host_crate_reaching_a_member_fails_even_transitively, review

### R-M6VSZ: The agent host stands alone

It is a self-contained process per directly integrated agent, specified by `crates/agent-host/CONTRACT.md`. No normal or
build dependency of it reaches another workspace crate. Its tests may depend on the terminal host crate, to prove that
the connection frames the two hosts share are the same bytes (R-6Z86Z).

Why: a running host outlives every release that started it, as a terminal host does.

enforced_by: test:scripts/test-check-crate-layering.py::test_a_host_crate_reaching_a_member_fails_even_transitively,
test:scripts/test-check-crate-layering.py::test_the_real_shape_passes, check:scripts/check-crate-layering.py, review

### R-K4WGF: The host list and the desktop updater share one newer-build comparison

The desktop updater and the host list share `farhelm_helm::build_is_newer` (in `crates/farhelm-helm/src/hosts.rs`,
re-exported from the helm crate's root). Other version comparisons keep their own code, among them the upgrade-floor
check `farhelm_proto::version::below_upgrade_floor` (R-DV5XJ) and `farhelm internal install`'s SemVer check in
`crates/farhelm-supervisor/src/installation/install.rs`, which cannot depend on `farhelm-helm`.

enforced_by: test:crates/farhelm-helm/src/hosts.rs::the_newer_than_order_mirrors_the_older_than_one, review

### R-M19G2: No git dependencies

Why: cargo-deny cannot check a git repository's license (R-WT484).

enforced_by: lint:deny.toml::allow-git = [], lint:deny.toml::unknown-git = "deny"

### R-N5DRS: Exact pins

GPUI is pinned to gpui 0.3.0 and GPUI Kit to 1.1.0 exactly, in the root `Cargo.toml`, with the lockfile committed.

Exception: the early macOS checks may force a change.

enforced_by: review

### R-47XMQ: Upgrades at milestones

Kit pins its GPUI exactly, so the two are upgraded only together (the root `Cargo.toml`'s comment says so).

enforced_by: review

### R-FXRS8: The state-directory claim outlives the runtime

The supervisor owns its runtime and keeps its claim on the state directory until that runtime has dropped, including on
unwind, so a successor cannot share the state directory with blocking work still finishing during teardown. That work
includes the startup sweep of cached state and prepared checkouts, and a failed create's file cleanup.

The helm keeps the same discipline for its own state directory (its embedded runtime in `crates/farhelm-helm/src/lib.rs`
joins started blocking work before the claim can be released).

enforced_by: review

### R-B7SE2: Test harnesses end their terminal and agent hosts

`farhelm-teststate` ends every host whose socket is in a `hosts` or `agents` directory within an owned run directory
(terminal hosts and agent hosts, whose connection frames are the same), in its dead-run sweep and on every `TestDir`
drop, through a small blocking client: take over, `Shutdown`, then wait for the end of the connection and for the host's
socket file to go. Its request is version 1's lifecycle frames as fixed bytes, not a host crate's codec, so no later
protocol version can change what it sends. It keeps the directory for a later sweep when it cannot confirm a host ended
or could not read the whole tree. A socket that only refuses connections counts as left by a killed host after three
seconds of refusals, never sooner, and then only when no process of the same user still serves that socket by its
command line. The command line may name the socket's directory as the sweep found it or with its symlinks resolved: a
supervisor resolves its state directory before it starts hosts, and `/tmp` is a symlink on macOS. The e2e fixtures and
the supervisor's own unit tests keep their state in such directories.

Why: The three-second wait exists because on macOS a live host with a full backlog refuses connections too.

Coverage: the tests pin ending a host, the refusal window, keeping the socket on brief refusals and while a process
serves it under its resolved directory, finding sockets in both directories, and the sweep ending a real agent host;
which suites use owned run directories is review.

enforced_by: test:crates/farhelm-teststate/src/hosts.rs::a_host_that_shuts_down_is_ended,
test:crates/farhelm-teststate/src/hosts.rs::a_stale_socket_is_gone_and_removed_after_the_window,
test:crates/farhelm-teststate/src/hosts.rs::brief_refusals_keep_the_socket,
test:crates/farhelm-teststate/src/hosts.rs::a_process_serving_through_the_resolved_directory_keeps_the_socket,
test:crates/farhelm-teststate/src/hosts.rs::the_walk_finds_sockets_in_hosts_directories_within_its_depth,
test:crates/farhelm-teststate/src/hosts.rs::the_shutdown_request_is_the_hosts_lifecycle_frames,
test:crates/farhelm/tests/agent_host_entry.rs::the_test_state_sweep_ends_agent_hosts, review

### R-1W173: One stand-in in relay tests

The fake agent's `agent-relay` script stands in for a vendor agent: deciding that a conversation started is the part CI
cannot have.

enforced_by: review

### R-TPVZ8: Integration tests use real terminal hosts and framing golden cases

The framing protocol's golden cases are the proto crate's.

enforced_by: review

### R-WKWRY: Clippy stays green

The command lints the workspace's default members, which leave out `farhelm-desktop`, the testtrace crates and
`lint-demo`: `farhelm-desktop` is linted by its own `-p farhelm-desktop` runs, and `lint-demo` violates the GUI bans on
purpose. The GUI bans the command enforces are kept in the GUI's own files (R-WRGZB).

enforced_by: review
