+++
summary = "The multi-call farhelm binary: CLI conventions, the hidden internal namespace (incl. internal stdio), supervisor run, licenses; and the whole-system e2e tests (isolation, real hosts, opt-in drift tests)."
depends = ["crates/farhelm-common","crates/farhelm-helm","crates/farhelm-helm/src/launches","crates/farhelm-proto","crates/farhelm-proto/src/direct_agent","crates/farhelm-proto/src/grid","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/launch","crates/farhelm-supervisor","crates/farhelm-supervisor/src/agent_kind","crates/farhelm-supervisor/src/grid","crates/farhelm-supervisor/src/hosts","crates/farhelm-supervisor/src/hosts/terminal","crates/farhelm-supervisor/src/installation","crates/farhelm-supervisor/src/launch","crates/farhelm-supervisor/src/service","crates/farhelm-supervisor/src/service/capture","crates/farhelm-supervisor/src/service/core","crates/farhelm-supervisor/src/service/status","crates/farhelm-supervisor/src/service/sweep","crates/farhelm-supervisor/src/store","crates/farhelm-terminal-emulator","crates/farhelm/src/agent","crates/farhelm/src/hook","crates/farhelm/src/uninstall","crates/agent-host","crates/terminal-host","vendor","website"]
wire_depends = ["packaging/installer","crates/farhelm-supervisor/src/direct_agent","crates/farhelm-helm/src/client"]
implements_rules = ["R-RXATZ","R-CEY1Z"]
implements = ["agent-cli-core","install-local","durability-and-upgrades","hosts-connection","harness-custom","checkouts","direct-agents","hosts-supported-setup","environments-sandbox-sessions","environments-containers","agent-integration","hosts-provisioning","app-updates"]
mixed = ["crates/farhelm/src","crates/farhelm/tests/cli_support","crates/farhelm/tests/terminal_host_support"]

[[owns]]
path = "crates/farhelm/src/main.rs"
tag = "permanent"
reason = "stays in crates/farhelm/src; shared until the agent verbs and hook dispatch move out (follow-up)"
shared_with = ["crates/farhelm/src/agent","crates/farhelm/src/hook"]

[[owns]]
path = "docs/harness-drift-tests.md"
tag = "permanent"
reason = "(from e2e) procedure for the real_agent_capture/drift tests; a Flows entry names this path"

[[owns]]
path = "scripts/dependency-notices.py"
tag = "permanent"
reason = "generates crates/farhelm/notices/dependencies.txt that farhelm and farhelm-desktop embed; repo tooling stays in scripts/"

[[owns]]
path = "scripts/test-dependency-notices.py"
tag = "permanent"
reason = "tests of the notices generator"
+++

# farhelm: the multi-call binary

What the rest of Farhelm relies on from the `farhelm` binary as a whole. It is the one artifact provisioning moves to a
host (R-F84Q2), so the supervisor, the in-session agent CLI, the hook reporters, uninstall and the internal commands the
helm and the supervisor run are all subcommands of it. The agent CLI's promises are in
`crates/farhelm/src/agent/CONTRACT.md`, the reporters' in `crates/farhelm/src/hook/CONTRACT.md` and uninstall's in
`crates/farhelm/src/uninstall/CONTRACT.md`.

## Summary

**Commands**

- R-HC5E9: Internal commands live under a help-hidden `farhelm internal` namespace; `farhelm internal stdio` is the
  ssh-exec stdio proxy.
- R-BBSA6: `farhelm helm checkout-config` inspects and edits existing helm checkout settings, globally or per registered
  host with `--host`, and shows a host's name beside its id wherever it prints the id (verbs in detail).
- R-AT403: `farhelm internal build-info` exits 0 and writes exactly two `key=value` lines with no spaces
  (`version=<version>` matching `farhelm --version`, then `release-build=yes` for a build carrying the release mark
  (R-DT3KE), else `release-build=no`), compared byte for byte by release validation before signing (R-Q0D7T).
- R-1ABB0: `farhelm --version` exits 0 and prints exactly `farhelm <version>`, with the version the supervisor reports
  in its hello; released helms read it from newer hosts, so the format stays.
- R-S4XJZ: `farhelm supervisor run` can be told to run Linux sessions without systemd scopes only in a build with debug
  assertions; release, `dist` and devbuild binaries do not contain the switch.
- R-99TQH: When `farhelm supervisor run` ends with an error, the last thing it writes to stderr is that error: a line
  starting with `Error: `, then its causes if it has any. The desktop app quotes it (R-WEQAE).

**The stdio proxy**

- R-H2BKR: After its socket connect succeeds, `farhelm internal stdio` writes one exact
  `farhelm-supervisor-connected-v1` line to stderr before copying; the line proves only that the socket accepted.
- R-XWR3K: `farhelm internal stdio` exits 75 when its initial socket dial finds no socket or is refused, and 1 on any
  other initial dial failure. Positive absence requires empty command stdout, measured after the stdout start marker
  over SSH. Every wrapped probe also needs its stderr start marker and a tagged exit 75.
- R-4KHFN: Only stdin bytes reset `farhelm internal stdio`'s input watchdog, which runs outside the copy pump; expiry
  exits with status 1 and closes the socket.
- R-39S58: Clean stdin EOF disables the stdio proxy's watchdog, half-closes the socket and drains pending replies.

**License notices**

- R-DB6QY: `farhelm licenses` and `farhelm-desktop --licenses` print the notices for the supervisor's xterm.js port and
  the terminal emulator's Unicode-derived tables.
- R-BT1JW: Third-party crate notices are generated from `Cargo.lock` into the checked-in
  `crates/farhelm/notices/dependencies.txt` and printed by both binaries' license commands.

## Rules

### R-HC5E9: The internal namespace

Why: an explicit `internal` namespace is self-describing and gives future internal commands a home.

enforced_by: review

### R-BBSA6: helm checkout-config

The verbs are `show`, `set-root <path>`, `clear-root`, `set-post-clone <command>` and `clear-post-clone`. Each accepts
`--state-dir`; `--host <id>` selects a registered host's override instead of the global value. Output about one host
gives its name beside the id, and the refusal of an unregistered id lists every registered host that way. A positional
value that starts with `-` goes after `--` (R-T5BK9). What the command never does (initialize or migrate state, create
directories, run the hook) is R-YBCRR.

enforced_by:
test:crates/farhelm/tests/checkout_config_cli.rs::checkout_config_set_show_clear_round_trip_through_the_binary,
test:crates/farhelm/src/main.rs::checkout_config_cli_parses_all_verbs_with_hyphen_leading_values,
test:crates/farhelm-helm/src/checkout_config.rs::checkout_cli_reports_absent_database_and_renders_show

### R-AT403: The build-info output

`farhelm internal build-info` prints `version=<CARGO_PKG_VERSION>\nrelease-build=yes|no\n`, the mark reflecting
`farhelm_helm::RELEASE_BUILD` (R-DT3KE), with exit status 0 and nothing else. `.github/workflows/sign-sums.yml` compares
those bytes exactly (R-Q0D7T), so a change to the format updates that check in the same change.

enforced_by: test:crates/farhelm/src/main.rs::build_info_renders_a_marked_build_exactly,
test:crates/farhelm/tests/build_info_cli.rs::build_info_reports_an_unmarked_test_build, review

### R-1ABB0: The version output

Setup of an SSH host and Update ask a host's installed program for its version when nothing answers there (R-V0PFN). A
helm that can't read the output goes ahead, so a changed format would silently turn that refusal off in every helm
already released. Release validation checks the same format (R-Q0D7T).

enforced_by: test:crates/farhelm/tests/build_info_cli.rs::version_output_is_what_released_helms_read, review

### R-S4XJZ: The scope opt-out never ships

It exists for test harnesses whose supervisor cannot reach a user manager, such as the headless GUI runs on a private
session bus, and for tests that are not about scopes. A supervisor using it behaves as on a platform without scopes and
says so in its log.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::a_startup_scope_opt_out_turns_scopes_off,
test:crates/farhelm/tests/e2e/session_lifecycle.rs::the_scope_opt_out_reaches_a_real_supervisor_process, review

### R-99TQH: How a failed supervisor reports its error

This is how Rust prints an error that `main` returns, with a backtrace after it when `RUST_BACKTRACE` asks for one. The
desktop app finds the error in the supervisor's log by this form. Another form, or an exit that bypasses the return, can
leave the app without an error to quote (R-WEQAE).

enforced_by:
test:crates/farhelm/tests/supervisor_tether.rs::supervisor_startup_failure_is_not_held_open_by_the_stdin_tether, review

### R-H2BKR: The connected marker

The line is newline-terminated and is written after the socket connect succeeds, before either copy direction starts. It
establishes only that the proxy reached a supervisor socket that accepted the connection; the framed hello still has to
finish. Stdout stays exclusively the protocol stream, so the marker changes neither its framing nor its version. The
string is `SUPERVISOR_CONNECTED_MARKER` in `crates/farhelm-proto/src/io.rs`.

enforced_by:
test:crates/farhelm/tests/stdio_exit.rs::connected_marker_is_stderr_only_and_socket_eof_exits_with_stdin_open

### R-XWR3K: Exit statuses of the stdio proxy

A remote provisioning probe reads exit 75 from its tagged command status record. Over SSH, strip a bounded remote shell
startup banner before the per-invocation stdout start marker before checking that command stdout is empty. Non-empty
stdout without a matching start marker fails the probe even at exit 75.

enforced_by: test:crates/farhelm/tests/stdio_exit.rs::stdio_exit_75_is_reserved_for_positive_absence,
test:/crates/farhelm-helm/src/provisioning.rs::setup_ignores_a_banner_before_hello_absence_and_command_output,
test:/crates/farhelm-helm/src/provisioning.rs::a_startup_exit_is_neither_absence_nor_an_unreadable_version,
test:/crates/farhelm-helm/src/provisioning/backend.rs::a_probe_record_starts_on_its_own_stderr_line, review

### R-4KHFN: The input watchdog

The watchdog enforces the input-silence limit on environment and ordinary SSH supervisor connections (R-GFD8X, R-RXATZ).
Blocked supervisor writes or stdout backpressure cannot defeat expiry, which closes the socket even while a gateway
retains its TCP peer.

enforced_by: test:crates/farhelm/tests/stdio_exit.rs::silent_open_stdin_exits_at_the_idle_limit,
test:crates/farhelm/tests/stdio_exit.rs::helm_input_resets_the_stdio_idle_limit, review

### R-39S58: Clean EOF

enforced_by: review

### R-DB6QY: Ported-code notices

Beyond R-973H7 (a binary that links code ported or derived from another project carries that project's license notice):
`farhelm` embeds the notices for the supervisor's xterm.js port and the vendored terminal emulator's Unicode-derived
tables and prints them with `farhelm licenses`; the desktop app links both through the supervisor it embeds and prints
them with `farhelm-desktop --licenses`.

enforced_by: test:crates/farhelm/src/main.rs::licenses_prints_the_xterm_js_notice, review

### R-BT1JW: Dependency notices

The file holds the license notices of every third-party crate the shipped binaries link. It is generated by
`scripts/dependency-notices.py` (a pinned cargo-about) and checked in. `farhelm licenses` prints it after the
ported-code notices of R-DB6QY, and `farhelm-desktop --licenses` prints it too. R-JXKJC keeps it current.

enforced_by: test:scripts/test-dependency-notices.py::test_targets_and_binaries_match_what_a_release_builds, review
