+++
summary = "Reaching supervisors: one host-access route shared by transport, provisioning and environment-host credential delivery; system ssh with shared masters, the -- guard, bounded stderr relay and pre-hello diagnoses; interactive SSH sign-in via askpass; Tailscale SSH; Podman exec layering; and the helm's client half of the protocol (one multiplexed connection per supervisor, the 64-frame writer FIFO, bulk permits, answer slots, relay and download channels)."
depends = ["crates/farhelm-common","crates/farhelm-helm/src/agent_requests","crates/farhelm-helm/src/environment","crates/farhelm-helm/src/manager","crates/farhelm-helm/src/session_list","crates/farhelm-helm/src/store","crates/farhelm-helm/src/tensorlake","crates/farhelm-proto","crates/farhelm-proto/src/grid","crates/farhelm-proto/src/gui_api","crates/farhelm-proto/src/direct_agent"]
wire_depends = ["crates/farhelm","crates/farhelm-supervisor","crates/farhelm-supervisor/src/service"]
implements = ["hosts-connection","durability-and-upgrades","security","file-links","open-url-and-tunnels","environments-containers","tensorlake-hosts","agent-cli-core","agent-cli-environments","sessions-restart","sessions-lifecycle","sessions-delete","session-list","destructive-consent","environments-sandbox-sessions","agent-cli-approvals","environments-credentials"]
implements_rules = ["R-632BV","R-48MNQ","R-H9Y9G","R-X59H1","R-7VNHE","R-Q8HQG","R-V9SA6","R-EH4TX","R-A2RY0","R-1AZV3","R-4KYS3","R-QWGG7","R-2ZTGW","R-H2AN6","R-YKTKW"]

[[owns]]
path = "crates/farhelm-helm/src/access.rs"
tag = "move"
reason = "(from transport) machine execution routes shared by transport and provisioning"

[[owns]]
path = "crates/farhelm-helm/src/askpass.rs"
tag = "move"
reason = "(from transport) askpass rendezvous for sign-in questions"

[[owns]]
path = "crates/farhelm-helm/src/client.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/farhelm-helm/src/ssh_sign_in.rs"
tag = "move"
reason = "(from transport) interactive sign-in that leaves a shared master"

[[owns]]
path = "crates/farhelm-helm/src/ssh_sign_in/tests.rs"
tag = "move"
reason = "(from transport) sign-in tests"

[[owns]]
path = "crates/farhelm-helm/src/ssh.rs"
tag = "move"
reason = "(from transport) ssh argv and shared masters; belongs at src/transport/ssh.rs"

[[owns]]
path = "crates/farhelm-helm/src/ssh/startup_banner.rs"
tag = "move"
reason = "(from transport) the SSH login shell's stdout boundary"

[[owns]]
path = "crates/farhelm-helm/src/ssh/tailscale.rs"
tag = "move"
reason = "(from transport) Tailscale SSH route and ControlMaster naming"

[[owns]]
path = "crates/farhelm-helm/src/transport.rs"
tag = "move"
reason = "(from transport) host transports to local sockets and routed child processes"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "about 52 consumer rules across host-access routes, ssh, sign-in, Tailscale, Podman, diagnostics, tunnels and downloads; splitting the module into submodules is a redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "54 rule summaries come to 10.1 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "21 rule summaries come to 3.5 KB, over the 3.0 KB summary cap for a module INTERNALS; left for summary maintenance"
+++

# Reaching supervisors: the client

What the rest of the helm may rely on when it reaches a supervisor or runs a command on a host: the host-access route,
the ssh invocation and its shared masters, sign-in, the Tailscale and Podman routes, connection diagnostics, and the
helm's client half of the protocol (closing, answer slots, tunnels and downloads). The product promises these serve are
in the hosts-connection, security, environments-containers, open-url-and-tunnels and file-links parts; a rule here that
starts "Beyond R-..." adds only what the client does past that product rule.

## Summary

**Host-access routes**

- R-7NBWR: Supervisor transport and provisioning resolve every host through one host-access representation: SSH, or
  Podman exec over a local or SSH base route.
- R-231M2: Credential delivery to environment hosts, installation, builder shells and preparation all build remote
  commands with the one shared remote-command constructor; ordinary SSH hosts' credential delivery runs no remote
  command (R-26B5T).
- R-YFKMM: Host routes are resolved from the store on each attempt, joining the current place row; a discovery or place
  check that prepared its command before an edit may still use the old path (R-XRANJ).
- R-3GXKQ: Builders and preparers get their route from the provider, since they have no registered host row.
- R-52NYZ: Provisioning's remote target keeps its existing serialized SSH-case spelling in confirmation plans.
- R-A4PAR: Podman routes add a local or SSH-nested exec pipe to the same transport; the SSH layer's sharing,
  authentication and framing rules still apply, and container routes share the child-process connection's diagnostics.

**The ssh invocation**

- R-SKG2F: The helm reaches hosts through the user's own `ssh` binary with connection sharing (`ControlMaster`,
  `ControlPersist`), except where R-G3SZD turns sharing off.
- R-07TAA: Every ssh invocation carries `-o` overrides for agent, X11 and port forwarding, `RemoteCommand`,
  `RequestTTY`, `PermitLocalCommand`, `SessionType`, `StdinNull` and `ForkAfterAuthentication` that win over the user's
  config; the minimum OpenSSH is the supported client's (R-8VFFN).
- R-J37MS: Every ssh argv puts `--` before the destination; that placement is the security boundary against
  option-shaped destinations, for callers that never go through the registry too.
- R-X2H20: The host registry never takes an SSH host destination that is empty, starts with `-`, contains a NUL byte or
  starts with `podman:`, whether typed, listed in an ensure-hosts file or imported. A newly entered one written as
  `host:port` is refused too, because SSH would read it as a host name. Refusals where a destination is entered say what
  to enter instead. The `host:port` refusal explains how to give a port. Destinations saved earlier as `host:port` keep
  working (detail).
- R-QT6FT: The supervisor is reached by running `farhelm internal stdio` on the remote side, which proxies stdio to the
  supervisor's Unix socket, its connection doorway.
- R-FY6S1: The protocol's innermost command is `farhelm internal stdio`; Podman argv is never put into the configured
  remote Farhelm program.
- R-6E396: Every environment stdio route and every ordinary SSH supervisor dial passes `--stdin-idle-limit-secs 120`;
  provisioning probes on ordinary SSH hosts never do. A dial that passes it also enables the 30-second writer heartbeat.
  An ordinary SSH host that refuses it is dialed once more without it, only to learn its version. Never claim tunnels on
  a connection without the watchdog.

**Shared masters**

- R-0NXFM: Each host gets two shared ssh masters, supervisor (`<state dir>/%C`) and provisioning (`<state dir>/p%C`):
  the split is unconditional, on every host (either connection can run unshared under R-G3SZD).
- R-G3SZD: Each connection decides its own socket fit and, where its socket cannot fit or the state path holds a literal
  `${`, runs with sharing explicitly off instead of failing, which is the accepted outcome for the longest supported
  macOS usernames.
- R-G3NY6: On ordinary SSH hosts both masters use `ServerAliveInterval=15` and `ServerAliveCountMax=3`, so a master
  exits after about a minute of silence; Tensorlake keeps its own 30-second interval.
- R-1F7R3: A master opened before the keepalive overrides existed keeps the options it was started with until it exits
  (known gap).

**Sign-in**

- R-9RGY3: With no live master on an ordinary SSH host, the sessions actor and setup's sign-in preflight (R-V13MW) sign
  in through an interactive client that leaves an authenticated master behind; every other client keeps `BatchMode=yes`.
- R-Q7XMP: Container routes leave sign-in to the host owning the connection; an over-long or `${` socket path takes the
  unshared batch path with no sign-in, and a failure before reaching the host names the state-directory constraint.
- R-MX1T3: The sessions actor shows the waiting stage while a sign-in question is open. Cancellation, expiry or failure
  after a question freezes the attempt until Retry or a connection settings edit, even across a helm restart. An actor
  that knows the wait has ended tries to clear a leftover saved mark on its next connection attempt without another
  Retry.
- R-CGPVE: SSH preflight starts with 20 seconds for sessions or 15 for setup. Each question or notice gets two minutes,
  except that replacement browser-check links share the first link's deadline. After an answer or a notice ending while
  SSH continues without another link, SSH keeps the longer of the remaining question time and its ordinary allowance.
  Expiry before any question or notice is an ordinary failure. Expiry afterwards ends the attempt and stops automatic
  retries.

**Tailscale**

- R-DZNEH: An ordinary SSH host row stores a `tailscale` bit, false by default, that travels with the destination
  through the handshake's identity write guard, the container place check and plan confirmation.
- R-4B4CD: With Tailscale on, each SSH boundary resolves the peer with a bounded local `tailscale status --json`
  (planning a setup, Update or Uninstall prepares it once for its commands, and confirmation once for the run's,
  R-HG9BC) and reaches userspace peers via `tailscale nc` (falling back to
  `~/Applications/Tailscale.app/Contents/MacOS/Tailscale` then `/Applications/Tailscale.app/Contents/MacOS/Tailscale` on
  macOS and unconditionally setting `TAILSCALE_BE_CLI=1` on every Tailscale child), and OpenSSH verifies the host key
  against a private known-hosts snapshot under the helm's state directory. A `Match host` block that names the host
  doesn't apply then (accepted, in detail).
- R-B9B3D: A missing Tailscale peer or advertised key stops the connection or provisioning attempt before SSH runs. A
  peer Tailscale reports as offline is still tried and the report never affects peer comparison. If the interactive SSH
  sign-in client times out or exits 255 without a shared connection before any question or notice, mention the offline
  report after any specific SSH error.

**Podman and nested environments**

- R-HV1Q8: Podman exec runs with `-i` as the recorded login user in the home directory, with explicit HOME, USER,
  LOGNAME and XDG_RUNTIME_DIR, then `sh -c`; a remote base route wraps that in the ordinary SSH command.
- R-SJP4K: Container exec channels ride the place host's supervisor master, preserving logins that need an interactive
  second factor.
- R-1PCRK: Releasing a route's shared connections never closes the container host's masters on behalf of a nested
  environment.
- R-HGS6F: sshd's default `MaxSessions` of ten limits a host that needs interactive approval for each login to about ten
  concurrent container connections (known gap).
- R-3WMEJ: When the fallback login fails, the launch refusal or the connection-unavailable message names the container
  host's SSH session limit.

**Connection diagnostics**

- R-D97SY: SSH routes through `RemoteRoute` and `BaseRoute` skip up to 64 KiB of shell startup output before a
  per-command marker (R-XTWEW). Local routes and Tensorlake builder shells stay unmarked. Silence keeps the ordinary
  exit diagnosis. Remaining startup noise gets an explanation and advice to silence it. Only Hosts and Copy can quote
  stdout from a failed supervisor connection (R-H3RQE). A login forced to run a fixed command cannot connect (accepted
  gap in detail).
- R-PY2WX: The ssh child's stderr is piped and relayed as bounded, control-escaped tracing events attributed to the
  host, never inherited.
- R-GZX6D: The host manager bounds and escapes diagnostic copies of peer text; identity checks and protocol operations
  use the original values.
- R-M7MR8: Host-manager diagnostics may be noisy and repeat indefinitely; a collision check emits one summary event per
  refresh (known gap).
- R-SGMFC: Failure display shows at most 128 raw bytes per stderr line, then the bounded control-escaped normalization;
  live Connecting detail never shows the attempt's stderr, whose only part shown while SSH runs is Tailscale's
  browser-check link, in the sign-in notice (R-REZPK).
- R-V5KSH: Before hello, natural ssh exit 255 means a connection or login failure, 126 and 127 a remote Farhelm that
  could not be executed or found, 75 no supervisor running, and any other status a failed remote command (known gap in
  detail). On a direct SSH connection whose entry Update accepts, 75, 126 and 127 say what is wrong without a start
  command, and the user is pointed to **Update** once the host reads Unreachable (R-NH767). On other direct SSH entries
  75 gives the start command when it can be shown exactly, otherwise a description, and 126 and 127 say only what
  failed. For a container these statuses report only that running the command in it failed. Over SSH, statuses other
  than 255 mean this only when the start marker was seen or the host printed nothing (R-18MN3).
- R-18MN3: A missing status, a signal or a failed wait never invents a numeric exit code. Malformed or partial binary
  protocol data keeps its diagnosis. Before hello, SSH exit 255 takes precedence over startup noise, an unmarked reply
  and unexpected text after the marker (R-V5KSH, R-3WMEJ). On direct and nested SSH session connections, keep specific
  SSH failures first. For a generic 255 also explain output received without a start marker, without quoting it in the
  refusal. See detail for a broken hello write.
- R-WAPH7: Without a current connected marker or a pre-hello stdout diagnosis under R-18MN3 on an SSH route, a timeout
  stays uncertain between logging in and an older remote, unless this helm process already saw the marker for the same
  destination, program and state directory.
- R-9T0QR: A completed hello outranks the stderr marker and always keeps the attempt in final setup.

**The supervisor client**

- R-58HTW: The helm's supervisor client closes its transport when its last owning handle drops, even with an unanswered
  upcall.
- R-RMEXQ: The manager closes a withdrawn connection explicitly, even while callers still hold obsolete handles.
- R-Y967T: Neither the last-handle close nor the manager's withdrawal cancels a mutation that has started; only
  read-only answers are registered for abort.
- R-5G46G: At most four agent answer tasks run per host connection: with four cards waiting, every other agent request
  from that host, listings included, is refused as too many in flight (accepted).
- R-M1NZM: The helm's four-frame allowance bounds bulk payload queued ahead of a keystroke to 128 KiB; this is not a
  latency promise.
- R-26B5T: `sync_credential_file` delivers an ordinary SSH host's credential file over the open connection with the
  caller's order; only `CredentialFileSynced` means the content was applied, `CredentialFileBehind` returns the slot's
  last tried order, `CredentialFileReplaced` returns `Replaced`, a refusal keeps the supervisor's typed error, and no
  error carries the content.
- R-T8BX6: A request to a supervisor whose frame would exceed the frame ceiling (R-069ZK) is refused as an invalid
  request before anything is registered or sent; the host's connection and its other requests carry on.

**Tunnels**

- R-37Z8X: The helm, never the supervisor, picks an accepted tunnel connection's destination (from its own snapshot of
  the recipe or ordinary SSH host's tunnels) and its channel id, or refuses the acceptance.
- R-8GDN4: Accepted outbound-tunnel connections are capped at 256 on each side: a supervisor-wide budget whose excess
  sockets close at once, and an independent helm permit pool held from event ingress; a helm refusal waits for the send
  queue rather than ending the host connection (bound in detail).
- R-ES0QW: The Mac app's localhost tunnels carry at most 256 connections at once per host, counted by the helm across
  its sessions and apart from outbound tunnels (R-8GDN4); one past the cap is closed at once, the app shows nothing, and
  only the first on a host connection is logged.
- R-FFT4P: Session-authenticated peers cannot claim tunnel ports or manage either kind of relay.
- R-NY8B8: The tunnel claim and accept messages and directional EOF require a protocol bump.

**Downloads**

- R-5NSZ7: Downloads use the upload's chunk size and credit window reversed; acknowledgements are cumulative, monotonic
  and never exceed the bytes sent.
- R-99B7G: Download frames share a bounded bulk writer queue drained after terminal and control traffic; the connection
  reader never waits on a download's consumer.
- R-M53EJ: A helm-side guard owns a download from before Begin through EOF; dropping it retires any pending admission
  and sends Abort, and connection death reports failure.
- R-7K7FY: Download channel ids stay reserved for the connection's lifetime, including against attachment and upload
  reuse.
- R-PRFPG: Downloads on the supervisor wire have no upload staging, publication phase, admission cap or progress timer.
- R-MCZDY: Session-authenticated connections cannot stat or read files.

## Rules

### R-7NBWR: One host-access representation

Both supervisor transport and provisioning resolve through one host-access representation. Its remote route is either an
SSH destination and access, or Podman exec through a local or SSH base route.

enforced_by: review

### R-231M2: One remote-command constructor

Credential delivery to environment hosts, installation, builder shells and preparation all use the same remote-command
constructor (R-Y082R). Ordinary SSH hosts receive their credential files over the supervisor connection instead
(R-26B5T).

enforced_by: review

### R-YFKMM: Routes are resolved per attempt

Each attempt resolves the host's route from the store, joining the current place row. An SSH command that earlier
discovery or a place check already prepared may still use its old path (R-XRANJ).

enforced_by: test:/crates/farhelm-helm/src/access.rs::container_access_joins_the_current_place_destination

### R-3GXKQ: Builders and preparers take the provider's route

Those machines have no registered host row, so their route comes from the provider.

enforced_by: review

### R-52NYZ: The plan keeps the SSH-case spelling

A wire-compatibility constraint: provisioning's remote target keeps the existing serialized spelling of its SSH case in
confirmation plans.

enforced_by: review

### R-A4PAR: Podman layers on the same transport

Podman routes add a local or SSH-nested exec pipe to this same helm-supervisor transport (the disposable-environment
providers are in the environments-containers part). The SSH sharing, authentication and framing rules of this module
continue to apply to the SSH layer. Container routes share the child-process connection's diagnostic handling (R-YAGP2).

enforced_by: test:/crates/farhelm-helm/src/access.rs::local_and_nested_exec_preserve_each_argv_layer,
test:/crates/farhelm-helm/src/manager.rs::local_container_exit_does_not_claim_an_ssh_failure, review

### R-SKG2F: The user's ssh binary, shared

Beyond R-6DKB4 and R-R70J7 (transport and provisioning ride the user's own SSH access and config): the helm shells out
to the user's `ssh` binary (tokio::process) with connection sharing (`ControlMaster`, `ControlPersist`). R-Q6J97 says
why it is not replaced by a library.

Why: interactive latency stays low and reconnects are cheap.

enforced_by: review

### R-07TAA: Connection overrides win over the config

Beyond R-R70J7 (the config governs only reaching and authenticating to the host): every ssh invocation carries `-o`
overrides (`CONNECTION_OVERRIDES` in `crates/farhelm-helm/src/ssh.rs`) for agent, X11 and port forwarding,
`RemoteCommand`, `RequestTTY`, `PermitLocalCommand`, `SessionType`, `StdinNull` and `ForkAfterAuthentication`, which win
over the config file. The last three keep a config written for a tunnel from cutting Farhelm off from its remote
command. An unknown `-o` keyword is fatal to ssh, so an override may use only keywords every supported client has
(R-8VFFN). `ClearAllForwardings` leaves ProxyJump working, because the jump runs as its own `ssh -W` child; that was
checked with a real connection through a jump on localhost.

enforced_by: test:/crates/farhelm-helm/src/ssh.rs::every_connection_overrides_forwarding_and_the_remote_command, review

### R-J37MS: The option terminator precedes the destination

The ssh argv puts its option terminator (`--`) before the destination, and that placement is a security boundary rather
than a style choice: a destination is user-supplied text, and one shaped like `-oProxyCommand=...` is read by OpenSSH's
own option parser and executed locally (a command injection with no ssh connection involved at all) for as long as the
terminator sits anywhere after it. The argv ordering is the actual guard, since it also covers callers that never go
through the registry (R-X2H20 is the friendlier second line).

enforced_by: test:/crates/farhelm-helm/src/ssh.rs::ssh_args_terminate_options_before_the_destination,
test:/crates/farhelm-helm/src/ssh.rs::oneshot_args_never_share_and_keep_the_terminator_before_the_destination,
test:/crates/farhelm-helm/src/ssh.rs::both_shared_connections_build_the_same_argv_apart_from_the_socket

### R-X2H20: Destinations the registry refuses

The registry refuses these destinations up front, so the user gets a clear error rather than a puzzling ssh failure. The
`host:port` check applies to Add host, to a changed destination in Host settings and to a new ensure-hosts entry, and
its refusal explains how to give a port. IPv6 addresses aren't mistaken for it. Earlier versions could save such a
destination, so configuration export and import, unchanged saves, Set up again, Update and already-registered
ensure-hosts entries don't apply that check. An import's refusal stays a fixed sentence that doesn't repeat the value
(R-XQSR9).

enforced_by: test:/crates/farhelm-helm/src/store.rs::option_shaped_destinations_are_refused_at_both_entry_points,
test:/crates/farhelm-helm/src/store.rs::the_bare_port_check_leaves_ipv6_uris_and_other_suffixes_alone,
test:/crates/farhelm-helm/src/store.rs::a_saved_bare_port_can_stay_but_cannot_be_added_again

### R-QT6FT: The remote end is `farhelm internal stdio`

The stdio proxy connects to the supervisor's Unix socket, which is the supervisor's connection doorway.

enforced_by: review

### R-FY6S1: The innermost command

The configured remote Farhelm program setting is not a place for the Podman wrapper.

enforced_by: review

### R-6E396: The stdin deadline

The remote `internal stdio` proxy has no input deadline by default (R-D7275). Every supported environment helper accepts
the option. An ordinary SSH host older than 0.36.0 rejects it before hello, so discovery, Update and Uninstall probes on
ordinary SSH hosts always keep the default. The saved confirmation plan stays unchanged.

When the remote command of an ordinary SSH supervisor dial ends before hello with status 2, which is how an older
Farhelm refuses an unknown option, the same attempt dials once more without the option. That dial's version refusal or
failure is the attempt's result, so a stopped supervisor is still named (R-V5KSH). Its hello only checks ownership, as a
provisioning probe's does (R-SJNQK), so it never claims or takes over the host. If its hello matches after all, the helm
closes it and reports the first dial's failure, so no connection without the deadline is ever used.

The option and the heartbeat go together: a connection with a deadline and no heartbeat would end while idle.

Why: killing a Podman exec client does not reliably end its in-container process, and an SSH server can keep a dead
connection long after a network change, so the helper's own stdin watchdog supplies the bound.

enforced_by: test:/crates/farhelm-helm/src/ssh.rs::tensorlake_stdio_always_passes_the_idle_option,
test:/crates/farhelm-helm/src/provisioning/backend.rs::saved_ssh_host_tunnels_never_enable_the_probe_watchdog,
test:/crates/farhelm-helm/src/access.rs::environment_stdio_is_unconditional_and_inner_exec_is_quoted,
test:/crates/farhelm-helm/src/manager.rs::a_host_too_old_for_the_input_deadline_still_shows_its_version,
test:/crates/farhelm-helm/src/manager.rs::an_old_host_without_a_running_supervisor_says_so,
test:/crates/farhelm-helm/src/manager.rs::no_other_failed_dial_is_repeated_without_the_input_deadline,
test:/crates/farhelm-helm/src/manager.rs::a_connection_without_the_input_deadline_is_closed_even_if_it_matches,
test:/crates/farhelm-helm/src/manager.rs::only_an_ordinary_hosts_status_two_reads_as_a_refused_deadline, review

### R-0NXFM: Two shared masters per host

Beyond R-S63TE (two shared connections per SSH host, one for sessions and one for setup and updates): the long-lived
supervisor connection's master socket is the helm's state directory plus OpenSSH's own `%C` (a hash of the resolved
host, port and user) and nothing else, and every provisioning step rides a second master at the same directory plus
`p%C`. The split is unconditional, so both paths run on every host; on an ordinary host it costs one more login when
provisioning starts with no provisioning master open.

Why: every ssh command is one session on its master; on a host whose sshd allows one session per connection, a single
shared master would spend that session on the supervisor connection and refuse every provisioning command, and OpenSSH's
fallback to a fresh connection cannot succeed under `BatchMode` where every new login needs interactive approval.

enforced_by: test:/crates/farhelm-helm/src/ssh.rs::the_supervisor_connection_and_provisioning_use_different_sockets,
test:/crates/farhelm-helm/src/ssh.rs::both_shared_connections_build_the_same_argv_apart_from_the_socket

### R-G3SZD: Where a socket cannot fit

Provisioning's socket name is one character longer than the supervisor's, and each connection decides its own fit. Where
a socket cannot fit, or the state path contains a literal `${` (which OpenSSH would expand even inside the quoted
`ControlPath`), that connection runs with connection sharing explicitly off (`ControlMaster=no`, `ControlPath=none`)
instead of failing; such a connection cannot sign in interactively (R-Q7XMP).

With the default state directory the supervisor socket fits usernames up to 22 characters on Linux and 17 on macOS, and
provisioning's up to 21 and 16. So every supported Linux username keeps both shared masters, a 17-character macOS
username has no shared provisioning master, and an 18- to 20-character one has neither shared master and no interactive
sign-in. R-6HYTC and R-VE1SC accept that fallback within the supported 20 characters.

Why: fitting both sockets for the longest macOS usernames would cost complexity out of proportion to how rare such names
are.

enforced_by: test:/crates/farhelm-helm/src/ssh.rs::sharing_is_used_where_the_socket_fits_and_turned_off_where_it_cannot,
test:/crates/farhelm-helm/src/ssh.rs::each_shared_connection_decides_its_own_socket_fit,
test:/crates/farhelm-helm/src/ssh.rs::literal_environment_references_disable_connection_sharing

### R-G3NY6: Master keepalives

On ordinary SSH hosts, both shared connections override `ServerAliveInterval` to 15 seconds and `ServerAliveCountMax` to
3. The master probes the host over the encrypted connection so it can exit after about a minute of silence, even while
its local control socket still responds to checks. Tensorlake keeps its own 30-second interval.

enforced_by: test:/crates/farhelm-helm/src/ssh.rs::the_supervisor_connection_and_provisioning_use_different_sockets,
test:/crates/farhelm-helm/src/ssh.rs::tensorlake_access_adds_its_options_before_the_terminator

### R-1F7R3: Masters from before the keepalives

Known gap: a master opened before the keepalive overrides of R-G3NY6 keeps the options it was started with until it
exits.

enforced_by: review

### R-9RGY3: Interactive sign-in leaves a master

Beyond R-REZPK (sign-in asks its questions through OpenSSH askpass): the sessions actor checks for a live shared socket
before dialing. With no master on an ordinary SSH host, it starts an interactive client in its own process group, with
`ControlMaster=auto`, `SSH_ASKPASS_REQUIRE=force`, one password attempt and `LogLevel=INFO`; a short remote command
leaves the authenticated master behind. The log level overrides the user's config, for sessions and setup alike, because
a quieter one would hide Tailscale's browser-check link (R-REZPK). Other clients keep `BatchMode=yes`.

enforced_by: test:/crates/farhelm-helm/src/ssh/tailscale.rs::all_shared_operations_keep_the_pinned_transport, review

### R-Q7XMP: When sign-in cannot ask

Container routes leave sign-in to the host owning the connection. A socket path that exceeds OpenSSH's limit or contains
a literal `${` takes the unshared batch path, with no interactive sign-in. A connection or host check that fails before
reaching the host names the state-directory constraint that prevented a prompt.

enforced_by: test:/crates/farhelm-helm/src/ssh.rs::sharing_is_used_where_the_socket_fits_and_turned_off_where_it_cannot,
test:/crates/farhelm-helm/src/provisioning/tests/new_address.rs::a_state_directory_too_long_to_sign_in_is_named_in_the_refusal,
review

### R-MX1T3: The waiting stage and a frozen attempt

Beyond R-K0SBY (after a cancelled, expired or failed sign-in the host shows Sign-in needed and waits for an explicit
retry): the actor publishes the waiting stage while a question is open. Cancellation, expiry or failure after a question
ends the attempt and freezes it until an explicit retry or an edit of the host's connection settings (R-SKZ9H). The
freeze outlives the running helm: a restarted helm starts such a host frozen, not trying it.

Clearing the saved **Sign-in needed** mark can fail after the wait ends. On its next connection attempt the running
actor tries to clear that stale mark again and proceeds with the connection even if the write fails. A newly started
helm has no evidence that the wait ended and honors the saved mark.

enforced_by:
test:/crates/farhelm-helm/src/ssh_sign_in/tests.rs::cancellation_kills_the_owned_process_and_revokes_the_question,
test:/crates/farhelm-helm/src/manager.rs::a_restarted_helm_keeps_a_frozen_sign_in_waiting_for_retry,
test:/crates/farhelm-helm/src/manager.rs::retry_reviving_a_retired_actor_lifts_the_persisted_freeze,
test:/crates/farhelm-helm/src/manager.rs::a_retry_reaches_an_actor_a_registry_sync_respawned_frozen,
test:/crates/farhelm-helm/src/manager.rs::a_stale_persisted_freeze_is_cleared_on_the_next_pass,
test:/crates/farhelm-helm/src/store.rs::a_persisted_sign_in_freeze_survives_reopen_and_lifts_on_retry_or_edit,
test:/crates/farhelm-helm/src/store.rs::schema_106_adds_an_unfrozen_sign_in_freeze_column, review

### R-CGPVE: SSH preflight deadlines

An interactive SSH preflight's deadline is its own: 20 seconds for the sessions connection, 15 for the setup connection.
Each SSH question or notice replaces it with two minutes, except that a further browser-check link (R-REZPK) gets only
what is left of the first one's. Once the answer is sent, or a notice ends while SSH goes on without showing another
link, SSH has at least that ordinary time again, or what is left of the two minutes if that is longer. Expiry before any
question or notice is an ordinary connection failure.

enforced_by:
test:/crates/farhelm-helm/src/manager.rs::silent_ssh_preflight_keeps_the_retry_ladder_and_limits_startup_origin,
test:/crates/farhelm-helm/src/ssh_sign_in/tests.rs::a_silent_peer_expires_without_a_sign_in_question,
test:/crates/farhelm-helm/src/ssh_sign_in/tests.rs::a_late_answer_leaves_ssh_its_ordinary_time,
test:/crates/farhelm-helm/src/ssh_sign_in/tests.rs::whatever_ssh_does_next_replaces_a_browser_check, review

### R-DZNEH: The Tailscale bit travels with the destination

An ordinary SSH host row stores a `tailscale` bit, false by default. It travels with the destination: through the
supervisor handshake's identity write guard, the container place check, and confirmation of a provisioning plan.

enforced_by:
test:/crates/farhelm-helm/src/provisioning.rs::tailscale_setup_plan_keeps_the_mode_and_refuses_a_stale_confirmation,
review

### R-4B4CD: Tailscale resolution per SSH boundary

Beyond R-8NGCK and R-FQ3VN (the helm resolves a Tailscale host through Tailscale on its own machine and checks its key
against Tailscale's advertised keys): enabling the bit makes each SSH boundary prepare its access from a bounded local
`tailscale status --json` request. Setup, Update and Uninstall are the exception. Planning prepares the access once for
its own commands, and confirmation prepares it once more for all of the run's (R-HG9BC). A sign-in that planning starts,
and the sessions connection that ends a setup or Update, still prepare their own. Discovery checks `PATH` for
`tailscale` and, on macOS, falls back to `~/Applications/Tailscale.app/Contents/MacOS/Tailscale` (when `HOME` is set to
a non-empty absolute path) and then `/Applications/Tailscale.app/Contents/MacOS/Tailscale`, matching Apple's standard
user-before-local Applications domain precedence. OpenSSH receives the resolved address and verifies the host key
against an immutable, private known-hosts snapshot under the helm's state directory. OpenSSH still reads its config for
credentials and ports, with an accepted limit: Farhelm passes the peer's address as `HostName`, and OpenSSH compares
`Match host` with that address. A `Match host` block written for the host's name then doesn't apply, so sign-in can fail
or use the wrong user name, port or key. `Host` and `Match originalhost` blocks compare the name as entered and still
apply. Even in those blocks, `%h` expands to the Tailscale address, so a key or certificate path built from it can point
at the wrong file. Use an explicit path or, where supported, `%n` for the name as entered. In Tailscale's userspace
networking mode, OpenSSH reaches the peer through `tailscale nc`. Every Tailscale child invocation (`status --json` and
`nc`) unconditionally sets `TAILSCALE_BE_CLI=1`, regardless of whether the executable came from `PATH` or the macOS
app-bundle fallback and independent of login-shell `PATH` discovery, so a unified macOS `Tailscale.app` binary runs in
CLI mode without a wrapper or terminal variables.

Why that limit is accepted: such blocks are uncommon, and writing the block as `Host` or `Match originalhost` avoids it.

enforced_by: test:/crates/farhelm-helm/src/ssh/tailscale.rs::finds_peers_by_ip_and_name,
test:/crates/farhelm-helm/src/ssh/tailscale.rs::discovers_executable_cli,
test:/crates/farhelm-helm/src/ssh/tailscale.rs::macos_app_fallbacks_try_the_users_applications_first,
test:/crates/farhelm-helm/src/ssh/tailscale.rs::prepares_private_key_snapshots,
test:/crates/farhelm-helm/src/ssh/tailscale.rs::status_request_runs_the_app_executable_in_cli_mode,
test:/crates/farhelm-helm/src/ssh/tailscale.rs::userspace_proxy_runs_the_cli_in_cli_mode_from_every_login_shell, review

### R-B9B3D: A missing peer or key stops before SSH

Beyond R-FQ3VN (an unverifiable Tailscale host gets an actionable error): a missing peer or a missing advertised key
stops the connection or provisioning attempt before SSH runs.

Tailscale's offline report can lag. It never stops an attempt or affects peer comparison (R-HG9BC, R-8T5AV). Before any
question or notice, if the interactive SSH sign-in client times out or exits 255 without leaving a shared connection,
append the offline report after any specific SSH failure.

enforced_by: test:/crates/farhelm-helm/src/ssh/tailscale.rs::requires_one_node_with_a_key,
test:/crates/farhelm-helm/src/ssh_sign_in/tests.rs::tailscale_online_status_never_stops_sign_in_or_changes_the_peer

### R-HV1Q8: The Podman exec login environment

Podman exec uses `-i`, the recorded login user, the home working directory, explicit HOME, USER and LOGNAME and
`XDG_RUNTIME_DIR=/run/user/<uid>`, then `sh -c` for the script. A remote base route wraps that invocation in the
ordinary SSH command.

enforced_by: test:/crates/farhelm-helm/src/access.rs::local_and_nested_exec_preserve_each_argv_layer

### R-SJP4K: Container channels ride the place host's master

Exec channels for containers ride the place host's supervisor SSH master, preserving logins that need an interactive
second factor.

enforced_by: review

### R-1PCRK: Nested releases leave the place host's masters

Releasing a route's shared connections must never close the container host's SSH masters on behalf of a nested
environment.

enforced_by: review

### R-HGS6F: The container host's session limit

Known gap: sshd's default `MaxSessions` of ten shares the place host's master connection among the ordinary supervisor
and environment channels. After a full master refuses a channel, OpenSSH can open another noninteractive login. Hosts
that require interactive approval for each login therefore allow about ten concurrent container connections, with actual
capacity depending on their configuration and other channels.

enforced_by: review

### R-3WMEJ: Naming the session limit

When the fallback (second) login fails, the launch refusal or the connection unavailability names the container host's
SSH session limit.

enforced_by: test:/crates/farhelm-helm/src/manager.rs::nested_container_channel_refusal_names_the_place_host,
test:/crates/farhelm-helm/src/provisioning/backend.rs::nested_setup_paths_preserve_mux_refusal_without_masking_remote_failure,
test:/crates/farhelm-helm/src/provisioning/backend.rs::a_refused_upload_whose_cleanup_fails_too_names_the_session_limit

### R-D97SY: The login shell's stdout

R-N62D5 leaves protocol framing and the input deadline (R-6E396) unchanged. SSH failure at exit 255, including R-3WMEJ,
takes precedence over startup noise. Local Podman never gets SSH advice (R-A4PAR). Live Connecting detail never includes
stdout or stderr (R-SGMFC).

On failure Hosts and Copy can quote the first 128 bytes of unexpected text ahead of the invocation and up to 1 KiB in
the command detail. Each stops before the first NUL, escapes controls and marks truncation. A partial start marker at
the end is discarded. Successfully skipped text stays out of both excerpts.

Accepted gap: an SSH server that forces a fixed command for this login skips the start marker, even when set up by hand
to run the stdio proxy (R-HNJRC). An unmarked binary reply gets an explanation that the host didn't run Farhelm's
command (R-EF0DR), without advice to silence startup files.

enforced_by: test:/crates/farhelm-helm/src/transport.rs::direct_and_nested_ssh_skip_a_greeting_before_the_first_frame,
test:/crates/farhelm-helm/src/transport.rs::failed_dial_keeps_text_but_never_the_following_frame,
test:/crates/farhelm-helm/src/manager.rs::local_container_exit_does_not_claim_an_ssh_failure,
test:/crates/farhelm-helm/src/manager.rs::an_overlong_greeting_has_two_bounded_private_excerpts,
test:/crates/farhelm-helm/src/manager.rs::a_forced_proxy_without_the_start_marker_cannot_connect, review

### R-PY2WX: The ssh child's stderr is relayed, never inherited

The relay drains continuously (a full stderr pipe would wedge the child), caps each line, stops logging after a
per-connection budget while still draining, and Debug-escapes what it does log.

Why: inheriting is defensible for a single host the user started by hand, but for a registered host it hands a remote
party a direct, unbounded write channel to the operator's terminal, escape sequences included.

enforced_by: test:/crates/farhelm-helm/src/transport.rs::a_newline_free_stderr_flood_stays_bounded,
test:/crates/farhelm-helm/src/transport.rs::observation_continues_after_the_warning_budget, review

### R-GZX6D: Peer text in host-manager diagnostics

The helm bounds and escapes diagnostic copies of peer text in the host manager, including identities in host connection
traces, and session and tab identifiers in successful attachment traces. Identity checks and protocol operations use the
original (unescaped) values.

enforced_by: test:/crates/farhelm-helm/src/manager.rs::peer_text_bounds_and_escapes,
test:/crates/farhelm-helm/src/manager.rs::a_hostile_error_message_is_bounded_escaped_and_logged_repeatedly, review

### R-M7MR8: Noisy diagnostics

Known gap: every failed attempt and refresh remains in the stderr trail, including a peer that returns the same error on
every refresh. A collision check still emits one summary event for that refresh, rather than one event per colliding
row. The SSH stderr relay's separate per-connection budget (R-PY2WX) still bounds which child lines it logs while it
continues draining the pipe.

enforced_by: test:/crates/farhelm-helm/src/manager.rs::a_hostile_error_message_is_bounded_escaped_and_logged_repeatedly,
review

### R-SGMFC: What a failure shows of stderr

Failure display uses at most 128 raw bytes per stderr line, followed by the existing bounded, control-escaped
normalization of the assembled diagnostic. Live Connecting detail carries only the closed stage vocabulary, never the
current attempt's stderr. While SSH still runs, the one thing taken from its stderr for display is Tailscale's
browser-check link, which goes into the sign-in notice (R-REZPK).

enforced_by:
test:/crates/farhelm-helm/src/manager.rs::ssh_failure_tail_is_bounded_escaped_and_does_not_hide_the_io_error, review

### R-V5KSH: Exit statuses before hello

Before hello, natural SSH exit 255 identifies an SSH connection or login failure, 126 and 127 a remote Farhelm that
could not be executed or found, and 75 Farhelm with no supervisor running. On a direct SSH connection whose entry Update
accepts, the diagnosis names the problem and gives no start command. Hosts, the session card and refusals point to
Update once the host reads Unreachable (R-NH767). On other direct SSH entries 75 supplies the start command, or
describes it when the shown command would not be exact (too long, or altered by the diagnostic's escaping), and 126 and
127 say only what failed. For a container, whether local or behind a container host, these statuses report only that
running the command in it failed. Other numeric statuses, including zero before hello, report a failed remote command.

Over SSH a status other than 255 has these meanings only when the start marker was seen or nothing was printed.
Otherwise the status may be a startup file's own (R-18MN3), including status 2, so R-6E396's second dial doesn't apply.

Known gap: an SSH server that loses exit statuses can leave this live connection with that generic failure detail.

enforced_by: test:/crates/farhelm-helm/src/manager.rs::ssh_natural_exit_categories_preserve_the_remote_evidence,
test:/crates/farhelm-helm/src/manager.rs::startup_output_without_a_marker_belongs_to_the_shell,
test:/crates/farhelm-helm/src/manager.rs::nested_container_channel_refusal_names_the_place_host,
test:/crates/farhelm-helm/src/manager.rs::an_old_host_without_a_running_supervisor_says_so,
test:/crates/farhelm-helm/src/manager.rs::no_other_failed_dial_is_repeated_without_the_input_deadline,
test:/crates/farhelm-helm/src/manager.rs::a_host_too_old_for_the_input_deadline_still_shows_its_version

### R-18MN3: No invented exit codes

A missing status, a signal or a failed wait does not invent a numeric exit code. Already observed malformed or partial
binary protocol data keeps its protocol diagnosis. Startup noise means output beyond the skip limit, or readable text
without a start marker at EOF or the deadline. Other nonempty output without a marker means the host didn't run
Farhelm's command. Both diagnoses outrank any exit except SSH's 255. On direct and nested SSH session connections, give
any specific SSH failure first, including a container host's session limit. For an otherwise generic 255 also give the
applicable explanation above without quoting stdout in the refusal. Hosts and Copy keep their separate command evidence
(R-D97SY).

Readable text after the marker is unexpected protocol data. A natural exit that already explains a broken hello write
keeps its diagnosis. Once the reader rejects the text, only SSH exit 255 takes precedence. Other malformed bytes keep
their protocol error.

enforced_by: test:/crates/farhelm-helm/src/manager.rs::ssh_unknown_termination_never_invents_an_exit_code,
test:/crates/farhelm-helm/src/manager.rs::unexpected_text_after_the_marker_keeps_its_protocol_diagnosis,
test:/crates/farhelm-helm/src/manager.rs::startup_output_without_a_marker_belongs_to_the_shell,
test:/crates/farhelm-helm/src/manager.rs::ssh_status_classification_does_not_mistake_midframe_eof_for_clean_close,
test:/crates/farhelm-helm/src/manager.rs::ssh_failure_uses_the_highest_boundary_and_hedges_only_without_proof,
test:/crates/farhelm-helm/src/manager.rs::ssh_exit_preserves_only_pre_marker_advice_before_hello

### R-WAPH7: An unmarked timeout stays uncertain

Without a current connected marker, a timeout remains uncertain between connecting or logging in and an older remote
that cannot report progress, unless this helm process already observed the marker for that host's current connection
configuration. That knowledge is memory only, scoped to the existing destination, program and state-directory snapshot;
a retarget does not borrow another endpoint's evidence. When stdout already explains the pre-hello failure on an SSH
route (R-18MN3), the timeout reports that diagnosis instead.

enforced_by:
test:/crates/farhelm-helm/src/manager.rs::ssh_failure_uses_the_highest_boundary_and_hedges_only_without_proof,
test:/crates/farhelm-helm/src/manager.rs::ssh_capability_is_reset_by_every_dial_coordinate,
test:/crates/farhelm-helm/src/manager.rs::a_timeout_during_shell_startup_keeps_the_private_excerpt,
test:/crates/farhelm-helm/src/manager.rs::startup_noise_outranks_connected_lines_until_hello,
test:/crates/farhelm-helm/src/manager.rs::ssh_marker_publishes_live_hello_and_refines_the_next_unmarked_timeout

### R-9T0QR: Hello outranks the marker

A completed hello is stronger evidence than the independently scheduled stderr marker.

enforced_by:
test:/crates/farhelm-helm/src/manager.rs::ssh_failure_uses_the_highest_boundary_and_hedges_only_without_proof

### R-58HTW: The last handle closes the transport

Answer tasks hold writer senders of their own, so closing the client's sender alone cannot make a quiet connection reach
EOF; the destructor therefore aborts its registered answer tasks and signals the existing reader and writer cancellation
paths (R-01V2W).

enforced_by: test:/crates/farhelm-helm/src/client.rs::dropping_the_last_client_handle_closes_the_transport,
test:/crates/farhelm-helm/src/client.rs::dropping_the_last_client_with_a_pending_upcall_closes_the_transport

### R-RMEXQ: Withdrawn connections close explicitly

The manager retires a withdrawn connection itself: it must close while callers still retain obsolete handles, rather
than waiting for final-owner cleanup.

enforced_by: test:/crates/farhelm-helm/src/client.rs::retiring_a_connection_drains_a_request_the_queue_already_took,
review

### R-Y967T: Closing never cancels a started mutation

Neither the final-handle close (R-58HTW) nor the manager's explicit retirement (R-RMEXQ) cancels a mutation that has
started: only read-only answers are registered for abort.

enforced_by: test:/crates/farhelm-helm/src/client.rs::a_started_mutation_finishes_after_its_connection_is_retired,
test:/crates/farhelm-helm/src/client.rs::an_answer_spawned_into_a_retirement_never_runs

### R-5G46G: Four answer slots per host connection

Beyond R-EAHTC (a host's sessions can keep only a few cards waiting): the helm admits at most four agent answer tasks
per host connection (`client::AGENT_ANSWER_SLOTS`), and a waiting request holds one. A host therefore has at most four
cards up at once, and while it does, every other agent request from that host, listings included, is refused with the
slots' ordinary "too many in flight" message.

Why: four waiting requests from one host is already more than a user answers at once, and a separate cap would only move
the refusal.

enforced_by: test:/crates/farhelm-helm/src/client.rs::concurrent_agent_answers_are_capped_per_connection,
test:/crates/farhelm-helm/src/client.rs::an_answers_slot_is_held_until_the_writer_sends_it

### R-M1NZM: The bulk allowance ahead of a keystroke

The four upload and relay enqueue permits (R-YRG4X) bound the bulk payload queued ahead of a keystroke to 128 KiB. This
is no latency promise: bytes already accepted by the pipe, ssh or TCP buffers remain in flight.

enforced_by: test:/crates/farhelm-helm/src/client.rs::a_control_frame_does_not_queue_behind_a_whole_upload_burst

### R-26B5T: Credential files over the connection

Delivery relies on `Synced` (a `CredentialFileSynced` reply) meaning the supervisor has this request's content durably
in place (or the file gone), and on `Behind` (a `CredentialFileBehind` reply) meaning it wrote nothing because the
request's order was not above `tried`, the slot's last tried order it names (R-4FXJF), which the caller resends above
(R-0FYHC). `Replaced` (a `CredentialFileReplaced` reply, R-YRX91) means it wrote nothing, whatever the order, because a
helm connection it admitted after this one has delivered since; the caller leaves the slot to a newer lease of the host
if one is live and otherwise reports a failure (R-0FYHC). An `Error` reply surfaces as the supervisor's typed error, and
any other reply is a wrong-reply transport error. Using the open connection rather than a second SSH session is what
lets delivery work for a host that signed in interactively and for a server that allows one SSH session.

enforced_by: test:/crates/farhelm-helm/src/client.rs::credential_file_sync_succeeds_only_on_its_own_reply

### R-T8BX6: Oversized requests are refused before they are sent

Why: the writer cannot send such a frame, and a writer failure ends the connection for every session on the host.

enforced_by: test:/crates/farhelm-helm/src/client.rs::an_oversized_request_is_refused_and_the_connection_carries_on

### R-37Z8X: The helm picks every tunnel destination

`TcpTunnelAccepted` names only the claimed port and a connection-local accepted id. The helm selects a destination from
its own snapshot for that supervisor connection (R-DP4DG), dials it with a bounded timeout, and either sends
`BeginAcceptedTcpRelay` with its own fresh channel id or refuses that acceptance. The supervisor never chooses a
destination or a channel.

enforced_by: review

### R-8GDN4: Accepted connections are bounded on both sides

A supervisor-wide 256-connection budget covers accepted sockets still waiting for an answer and active accepted relays;
excess sockets close at once. The helm, for each host connection, independently reserves one of its 256 permits at event
ingress, keeping it through queued events, destination dialing and active relays.

A refusal the helm cannot send yet waits for room in the send queue. As many refusals can wait as there are permits. A
supervisor that goes past that has broken its own budget, and the helm drops its connection.

Accepted gap: Linux's open-file limit is left alone (R-HS9EM). With its usual soft limit of 1024, the Linux desktop app
can run out of descriptors when about four hosts fill their outbound tunnels at once.

Why: so an untrusted supervisor cannot exceed the helm's bound, and so a burst of connections does not itself end the
host connection (an agent refusal that cannot be queued still does, R-XKS48).

enforced_by:
test:/crates/farhelm-helm/src/client/tcp_relays.rs::accepted_admission_cap_includes_queue_and_cancelled_pending_relay,
test:/crates/farhelm-helm/src/client/tcp_relays.rs::unadmitted_refusal_waits_for_writer_capacity,
test:/crates/farhelm-helm/src/client/tcp_relays.rs::exhausted_refusals_retire_the_connection,
test:/crates/farhelm-supervisor/src/service/tcp_relays.rs::host_cap_counts_pending_and_admitted_sockets_across_connections,
test:/crates/farhelm-proto/src/lib.rs::accepted_tcp_tunnel_messages_have_pinned_tags_and_classification

### R-ES0QW: Localhost tunnel connections are bounded

A connection counts from the moment the helm asks the host for it until its close is queued. The helm alone counts,
since a supervisor has one owning helm (R-PKF9T) and trusts it (R-BN9KY). The warning for the first refusal names the
host and the cap. The app shows nothing (a best-effort exception to R-0GZCQ): the browser shows the failed connection,
as it does while a host is disconnected (R-PSNSB). The listener and its other connections are not affected.

Why: separate caps keep a busy program on the host from locking the user out of their own tunnels, and the reverse.

enforced_by:
test:/crates/farhelm-helm/src/client/tcp_relays.rs::localhost_relays_past_the_cap_close_without_asking_the_host,
test:/crates/farhelm-helm/src/client/tcp_relays.rs::a_localhost_relay_cancelled_before_the_answer_returns_its_slot,
test:/crates/farhelm-helm/src/client/tcp_relays.rs::admitted_relay_cancellation_waits_for_writer_capacity,
test:/crates/farhelm-helm/src/client/tcp_relays.rs::a_full_tunnel_budget_leaves_the_other_kind_working, review

### R-FFT4P: Sessions cannot tunnel

Session-authenticated peers cannot claim ports or manage either kind of relay (helm-initiated or supervisor-accepted).

enforced_by:
test:/crates/farhelm-supervisor/src/service/handlers.rs::restricted_dispatch_refuses_an_off_list_message_and_any_create,
review

### R-NY8B8: The tunnel messages are protocol-versioned

These messages (`ClaimTcpTunnelPorts`, `TcpTunnelAccepted`, `BeginAcceptedTcpRelay`) and directional EOF (`TcpRelayEof`)
require a protocol bump.

enforced_by: review

### R-5NSZ7: Download credit

The helm's side of R-YQ1ZW and R-HPH6N. Download data uses the attachment upload's chunk size and credit window
reversed. Acknowledgements are cumulative bytes consumed, monotonic and no greater than bytes sent.

enforced_by: test:/crates/farhelm/tests/e2e/file_downloads.rs::stat_and_credit_paced_download_use_the_session_host,
test:/crates/farhelm-supervisor/src/service/downloads.rs::credit_paces_read_and_growth_past_limit_fails

### R-99B7G: Downloads queue behind terminal traffic

The helm's side of R-NVBSA. Begin, data and end share a bounded bulk writer queue, drained after terminal and control
traffic; the connection reader never waits for a download's consumer.

enforced_by:
test:/crates/farhelm/tests/e2e/file_downloads.rs::paused_download_allows_control_and_abort_allows_a_fresh_read, review

### R-M53EJ: The download guard

A helm-side guard owns routing and cancellation from before Begin is sent through EOF. Dropping it retires any pending
admission reply entry and sends Abort, which need not produce a reply; connection death reports failure.

enforced_by: test:/crates/farhelm-helm/src/client/downloads.rs::cancelled_download_eof_cleanup_retires_its_route,
test:/crates/farhelm-helm/src/client/downloads.rs::cancelled_download_admission_retires_only_its_pending_request

### R-7K7FY: Download channel ids are never reused

Queued frames can outlive an aborted producer, so a download's channel id stays reserved until the connection ends. The
production helm allocates each id only once.

enforced_by: test:/crates/farhelm/tests/e2e/file_downloads.rs::queued_download_bytes_cannot_enter_a_reused_channel,
test:/crates/farhelm-helm/src/client.rs::allocate_channel_fails_instead_of_recycling

### R-PRFPG: No upload machinery for downloads

enforced_by: review

### R-MCZDY: Sessions cannot read files

Beyond R-MCW64 (only the helm can ask the supervisor for file reads): session-authenticated connections remain behind
the restricted operation allowlist and cannot stat or read files.

enforced_by:
test:/crates/farhelm-supervisor/src/service/handlers.rs::restricted_dispatch_refuses_an_off_list_message_and_any_create,
review
