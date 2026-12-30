+++
summary = "Discovery-first convergence of a supervisor installation on a machine (frozen plans behind one-use confirmation, action vocabulary, command status records, systemd and LaunchAgent contracts, remote uninstall, automatic updates, snapshot preparation) and the release trust boundary (payload sources, verification chain with the version in the signed comment, asset inventory, verification with the release ring)."
depends = ["crates/farhelm-common","crates/farhelm-helm/src/client","crates/farhelm-helm/src/credentials","crates/farhelm-helm/src/environment","crates/farhelm-helm/src/manager","crates/farhelm-helm/src/preferences","crates/farhelm-helm/src/session_list","crates/farhelm-helm/src/sessions","crates/farhelm-helm/src/store","crates/farhelm-helm/src/tensorlake","crates/farhelm-proto","crates/farhelm-proto/src/gui_api"]
wire_depends = ["crates/farhelm","crates/farhelm-supervisor","crates/farhelm-supervisor/src/service/core/host_launch","crates/farhelm-supervisor/src/service/status","crates/farhelm-supervisor/src/service/sweep"]
implements = ["hosts-provisioning","hosts-supported-setup","hosts-connection","host-operation-waits","durability-and-upgrades","environments-recipes","environments-sandbox-sessions","environments-containers","destructive-consent","security","tensorlake-hosts","hosts-ui","environments-credentials"]
implements_rules = ["R-VH2PB","R-C5RDQ"]
mixed = ["crates/farhelm-helm/src/provisioning"]

[[owns]]
path = "crates/farhelm/tests/provisioning_real.rs"
tag = "permanent"
reason = "Cargo builds farhelm and supplies CARGO_BIN_EXE_farhelm to integration tests in its own package"

[[owns]]
path = "crates/farhelm-helm/src/provisioning.rs"
tag = "permanent"
reason = "module file beside its directory"

[[owns]]
path = "crates/farhelm-helm/src/provisioning/assets.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/provisioning"

[[owns]]
path = "crates/farhelm-helm/src/provisioning/automatic.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/provisioning"

[[owns]]
path = "crates/farhelm-helm/src/provisioning/backend.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/provisioning"

[[owns]]
path = "crates/farhelm-helm/src/provisioning/command_status.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/provisioning"

[[owns]]
path = "crates/farhelm-helm/src/provisioning/e2e.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/provisioning"

[[owns]]
path = "crates/farhelm-helm/src/provisioning/farhelm-release-backup.pub"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/provisioning"

[[owns]]
path = "crates/farhelm-helm/src/provisioning/farhelm-release.pub"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/provisioning"

[[owns]]
path = "crates/farhelm-helm/src/provisioning/http.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/provisioning"

[[owns]]
path = "crates/farhelm-helm/src/provisioning/installation.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/provisioning"

[[owns]]
path = "crates/farhelm-helm/src/provisioning/macos.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/provisioning"

[[owns]]
path = "crates/farhelm-helm/src/provisioning/payloads.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/provisioning"

[[owns]]
path = "crates/farhelm-helm/src/provisioning/plan.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/provisioning"

[[owns]]
path = "crates/farhelm-helm/src/provisioning/release_payloads.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/provisioning"

[[owns]]
path = "crates/farhelm-helm/src/provisioning/service.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/provisioning"

[[owns]]
path = "crates/farhelm-helm/src/provisioning/session_launch_failure_tests.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/provisioning"

[[owns]]
path = "crates/farhelm-helm/src/provisioning/setup_sign_in.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/provisioning"

[[owns]]
path = "crates/farhelm-helm/src/provisioning/snapshot_preparer.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/provisioning"

[[owns]]
path = "crates/farhelm-helm/src/provisioning/ssh_stand_in.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/provisioning"

[[owns]]
path = "crates/farhelm-helm/src/provisioning/tensorlake_backend.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/provisioning"

[[owns]]
path = "crates/farhelm-helm/src/provisioning/uninstall_refusal.rs"
tag = "permanent"
reason = "stays in crates/farhelm-helm/src/provisioning"

[[owns]]
path = "crates/farhelm-helm/src/units.rs"
tag = "move"
reason = "systemd unit renderer; belongs in provisioning/"

[[owns]]
path = "crates/farhelm-helm/tests/fixtures/release/farhelm-aarch64-apple-darwin.tar.gz"
tag = "permanent"
reason = "the release verification chain on real bytes, signed permanently at 0.0.3, with refusal variants"

[[owns]]
path = "crates/farhelm-helm/tests/fixtures/release/farhelm-aarch64-unknown-linux-musl.tar.gz"
tag = "permanent"
reason = "the release verification chain on real bytes, signed permanently at 0.0.3, with refusal variants"

[[owns]]
path = "crates/farhelm-helm/tests/fixtures/release/farhelm-desktop-aarch64-apple-darwin.tar.gz"
tag = "permanent"
reason = "the release verification chain on real bytes, signed permanently at 0.0.3, with refusal variants"

[[owns]]
path = "crates/farhelm-helm/tests/fixtures/release/farhelm-x86_64-unknown-linux-musl.tar.gz"
tag = "permanent"
reason = "the release verification chain on real bytes, signed permanently at 0.0.3, with refusal variants"

[[owns]]
path = "crates/farhelm-helm/tests/fixtures/release/README.md"
tag = "permanent"
reason = "the release verification chain on real bytes, signed permanently at 0.0.3, with refusal variants"

[[owns]]
path = "crates/farhelm-helm/tests/fixtures/release/SHA256SUMS"
tag = "permanent"
reason = "the release verification chain on real bytes, signed permanently at 0.0.3, with refusal variants"

[[owns]]
path = "crates/farhelm-helm/tests/fixtures/release/SHA256SUMS.minisig"
tag = "permanent"
reason = "the release verification chain on real bytes, signed permanently at 0.0.3, with refusal variants"

[[owns]]
path = "crates/farhelm-helm/tests/fixtures/release/test-key.pub"
tag = "permanent"
reason = "the release verification chain on real bytes, signed permanently at 0.0.3, with refusal variants"

[[owns]]
path = "crates/farhelm-helm/tests/fixtures/release/variants/legacy-signature/SHA256SUMS.minisig"
tag = "permanent"
reason = "the release verification chain on real bytes, signed permanently at 0.0.3, with refusal variants"

[[owns]]
path = "crates/farhelm-helm/tests/fixtures/release/variants/other-version/SHA256SUMS"
tag = "permanent"
reason = "the release verification chain on real bytes, signed permanently at 0.0.3, with refusal variants"

[[owns]]
path = "crates/farhelm-helm/tests/fixtures/release/variants/other-version/SHA256SUMS.minisig"
tag = "permanent"
reason = "the release verification chain on real bytes, signed permanently at 0.0.3, with refusal variants"

[[owns]]
path = "crates/farhelm-helm/tests/fixtures/release/variants/two-member/farhelm-x86_64-unknown-linux-musl.tar.gz"
tag = "permanent"
reason = "the release verification chain on real bytes, signed permanently at 0.0.3, with refusal variants"

[[owns]]
path = "crates/farhelm-helm/tests/fixtures/release/variants/two-member/SHA256SUMS"
tag = "permanent"
reason = "the release verification chain on real bytes, signed permanently at 0.0.3, with refusal variants"

[[owns]]
path = "crates/farhelm-helm/tests/fixtures/release/variants/two-member/SHA256SUMS.minisig"
tag = "permanent"
reason = "the release verification chain on real bytes, signed permanently at 0.0.3, with refusal variants"

[[owns]]
path = "crates/farhelm-helm/tests/fixtures/release/variants/without-linux-aarch64/SHA256SUMS"
tag = "permanent"
reason = "the release verification chain on real bytes, signed permanently at 0.0.3, with refusal variants"

[[owns]]
path = "crates/farhelm-helm/tests/fixtures/release/variants/without-linux-aarch64/SHA256SUMS.minisig"
tag = "permanent"
reason = "the release verification chain on real bytes, signed permanently at 0.0.3, with refusal variants"

[[owns]]
path = "crates/farhelm-helm/units/farhelm-supervisor.service.in"
tag = "permanent"
reason = "canonical unit template kept as a reviewed file outside src/"

[[owns]]
path = "scripts/test-provision-centos.sh"
tag = "permanent"
reason = "the CentOS Stream 9 container harness that I0813 binds; repo tooling stays in scripts/"

[[allowance]]
file = "CONTRACT.md"
kind = "size"
reason = "about 91 consumer rules over setup, Update, Uninstall, two service managers, prepared snapshots and release trust; splitting needs a module redesign"

[[allowance]]
file = "CONTRACT.md"
kind = "summary"
reason = "91 rule summaries come to 15.2 KB, over the 2.5 KB summary cap for a module CONTRACT; left for summary maintenance"

[[allowance]]
file = "INTERNALS.md"
kind = "size"
reason = "about 53 rules on transport, status records, service-manager mechanics, uninstall path checks and automatic sign-in; splitting needs a module redesign"

[[allowance]]
file = "INTERNALS.md"
kind = "summary"
reason = "53 rule summaries come to 8.4 KB, over the 3.0 KB summary cap for a module INTERNALS; left for summary maintenance"
+++

# Provisioning

What the hosts UI, the helm's other modules, the supervisor, the Tensorlake host code, the desktop updater and the
release process may rely on from the helm's provisioning: setting up, updating and uninstalling a supervisor on a
machine, the service files it installs there, prepared sandbox snapshots, and where host payloads come from and why they
are trusted. The user-facing promises are in the hosts-provisioning, hosts-supported-setup and tensorlake-hosts parts; a
rule here that starts "Beyond R-..." adds to that product rule.

## Summary

**Plans and confirmation**

- R-FPR86: Add and Update keep their concrete plan behind an opaque one-use confirmation id; planning only inspects the
  host (on the helm's side it can also register a supervisor that answers and refresh the host's connection, see
  detail), and consuming the id first gets the files to install, then revalidates the facts the plan relied on before
  any planned action.
- R-89MR5: When a user-started Update's own check of a host finds a changed identity, or a user-started Update's or
  Setup's own check of a listed host finds that another Farhelm owns it, the refusal refreshes that host's connection
  once. Automatic updates and refusals while Hosts already offers Adopt or Take over never do.
- R-4G4QQ: If Add or Update finds no answering supervisor while revalidating, it repeats the reach checks, on a Mac
  including the desktop-app check, before any planned action.
- R-1NQV8: When Add or Update finds no answering supervisor while revalidating (R-4G4QQ), a changed native target, home,
  service folder or launchd user fails it; a new plan with those facts is needed.
- R-JG3W4: When setup asks for confirmation, it shows the helm's ordered action descriptions in a numbered dialog and
  consumes the plan id only on explicit confirmation; a saved choice to skip the question still applies (R-YPTV5).
- R-0GMZM: Setup plans supply each path's home-relative spelling where available, the full host path, and the exact
  plain-text confirmation.
- R-GR876: The helm derives the dialog's entries and the progress entries from the same frozen action list; the UI never
  supplies its own action wording.
- R-YG39B: A remote Update consumes its plan automatically after the Update click, which is the authorization; the plan
  stays single-use and the UI never replays a spent token.
- R-2S9FC: Remote plans report binary upload and installation as separate actions, both digest-checked, from one staged
  payload snapshot; local plans keep one install action.

**Signing in before provisioning**

- R-V13MW: Provisioning runs the same sign-in preflight against its separate setup master; Add's discovery, setup
  planning, manual Update or Uninstall planning and a container host's address change (R-S6JK2) can answer with a
  pending attempt (HTTP 202).
- R-MQHGT: The interactive sign-in task starts only if the 202 pending reply wins the route's reply deadline, so
  detached work after a 504 never opens a question.
- R-X5NMP: The GUI matches a setup attempt to its host or Add draft and repeats the same request once after a successful
  socket check: planning, or a container host's address change (R-S6JK2). The result grants no authority to provision or
  to change the address.
- R-B4PFN: Setup sign-in checks on the same registered entry and SSH route share one attempt, even when both callers
  prepared first; the 202 names it so the manual caller can focus its question.
- R-RF83A: Closing Add before a question appears cancels its setup check by attempt id, and so does giving up a
  container host's address change (R-S6JK2) while its sign-in waits; removing a host cancels its detached setup, Update,
  Uninstall and address-change checks after the row deletion commits.
- R-SWJ9D: Provisioning's Attach waits without interrupting a prompted sessions SSH sign-in, even if it was already
  underway and its question has closed. SSH keeps its own deadlines. The supervisor gets its full 30 seconds once
  sign-in succeeds. Cancellation, expiry or sign-in failure after a question or notice ends the run with Sign-in needed.
  Ordinary retries keep their limits.
- R-XERNH: A confirmed manual run signs in again before revalidating or changing its host; automatic Update revalidates
  in batch mode and may fail on an expired master without a second question.
- R-NS3AP: A Tailscale mode edit waits up to five seconds for the host's route guard, retiring automatic-only checks
  while a manually owned question stays answerable, and otherwise replies busy.

**Locks and admission refusals**

- R-320WH: An Update's confirmation does not wait: it takes the provisioning lock without waiting and is refused at once
  while another operation holds it; the automatic update still waits.
- R-HDW0V: Confirming setup for an existing entry takes its provisioning lock without waiting before saving paths or
  reconciling its connection; a suspended host refuses before either.
- R-C4QBW: Update and setting a host up again are refused for an environment shown suspended, stopped or changing state,
  before probing and again before a confirmed run's preflight. The panel offers neither then.
- R-WP8W5: Setup and Update refuse a deleting environment before using their own connection, including when rechecking a
  plan made before the seal.
- R-5PK8W: Provisioning bounds concurrent runs and planning probes across the fleet with automatic planning and
  replanning after sign-in isolated from interactive checks in their own bounded multi-slot budget and background runs
  kept in a separate 1-host-at-a-time budget (R-R4XDT) so automatic updates cannot starve interactive setups, manual
  updates, uninstalls or environment session launches; a scan's admission takes the automatic slot or declines like a
  busy host, consuming no attempt, while an update whose sign-in check has just succeeded (normally on the user's
  answer) starts beside a taken slot (in detail).

**Adding and re-registering hosts**

- R-9W7KC: Only the Add host dialog marks its probe `new_entry` (with the optional alias); an unmarked probe converges
  onto the existing row for its destination.
- R-945YG: Set up again names the row and the destination shown at the click; a setup replayed after sign-in is refused
  as stale if the row changed.
- R-NDRWS: With the Add marker, the helm refuses an existing destination, an alias equal to any display name, or, for a
  new host without an alias, a destination equal to another host's alias, at three points (list in detail).
- R-KT1WH: Destination and alias spellings are compared as given, without normalization.
- R-PHV9M: Discovery records the resolved supervisor binary, state directory and identity together; Update starts from
  those recorded coordinates, not from the standard layout.

**Protocol skew and Update's refusals**

- R-36WYV: A supervisor that answers the hello with a different protocol version is a distinct discovery outcome
  (present, build known, identity never confirmed), not a probe failure.
- R-DMXPN: On protocol skew, Add registers the host as discovered with an unknown identity; the user's Update proceeds,
  carrying the recorded identity forward unverified (automatic updates: R-39HEM).
- R-Z1TY7: The desktop's local discovery treats a protocol-skewed supervisor as answering: an ownership boundary,
  whatever its version.
- R-0AYHN: Update can't check which machine it reaches when nothing answers there, or when the answer is a
  wrong-protocol hello, which any peer can send. It then acts on whatever machine the entry reaches. That is accepted:
  the update itself gives away no more than the bounds in detail allow, but an entry with no recorded identity then
  takes that machine's identity and gives it what the user set up for the host, credentials included.
- R-7CJSB: Update refuses a host whose supervisor reports a database schema newer than the helm's supervisor can open,
  whatever the versions say; a host reporting no schema is not refused on this ground.
- R-T6BVF: The below-floor refusal's recovery advice uses the probed program and data paths and says to remove only
  Farhelm-owned files from a shared binary directory. Give each step its own numbered line and include Linux and Mac
  commands to stop a service Farhelm set up (R-KFY6N).

**Automatic updates**

- R-4VKET: Automatic remote-host updates are permitted when `auto_update_remote_hosts` is unset or true and the payload
  source permits unattended use; a false saved after the schema 91 migration persists until cleared.
- R-V7QP7: With a locally staged host build directory, automatic updates skip every host: the listener logs once at
  startup, scans return before probing, and admission declines.

**Installing on a host**

- R-7WGKD: Remote SSH provisioning probes, commands and uploads skip up to 64 KiB of shell startup output. Setup
  timeouts keep their existing diagnosis. Keep specific SSH failures first. For a supervisor probe on an ordinary SSH
  host, including Tailscale, report early startup text even on an otherwise unexplained SSH exit 255. Other SSH exits
  255 retain priority. Explain startup noise and advise silencing it. Never quote Farhelm's marker or status lines as
  host output or report a noisy `uname -s` as an unsupported operating system. For overflow, early EOF, transport
  evidence and unexpected text after the marker, follow the cases in the detail. Only the app may quote startup stdout
  for ordinary SSH hosts. Stop at the first NUL or 128 raw bytes, escape controls and mark a cut. Logs and environments'
  setup never have it. Secret-bearing uploads keep their fixed failure text.
- R-4V8Y6: Provisioning is discovery-first: it probes for a running supervisor with `farhelm internal stdio` before
  proposing setup, and, when setup asks for confirmation (R-YPTV5), shows the full action list before touching the host.
- R-0WK6P: On Linux, setup writes user-level systemd units, runs `systemctl --user enable --now`, and runs
  `loginctl enable-linger` as an optional step it skips when that needs privileges.
- R-9SSMC: Artifacts land under temporary names in their final flat directories and are renamed atomically; there are no
  version directories or `current` symlinks.
- R-K532M: A newly provisioned binary must accept whatever the old binary handed running sessions.
- R-GK76R: Rerunning provisioning converges: identical payloads are skipped by hash, service files are written only when
  their content differs, and matching content repairs mode drift.
- R-RQ8NG: The supervisor state directory is private to its user (`0700`).
- R-JSRGA: On a remote target, containers on this machine included, the shared uploader sets `umask 077` before creating
  its temporary file, and its finishing command applies the requested final mode. A credential goes to it from memory,
  never through a named file on the helm's machine outside the target container.

**The Linux supervisor unit**

- R-ZD5TB: The supervisor runs no tmux; the provisioned unit names no tmux and its `PATH` is the Farhelm program's
  directory, then `/usr/local/bin:/usr/bin:/bin`.
- R-VN3V4: The unit uses `KillMode=process`, so restarting or stopping the supervisor preserves terminal hosts, agent
  hosts and their sessions, except during Linux uninstall where removing the unit file and reloading systemd before
  stopping intentionally ends them (R-69HF6, R-VFTYR).
- R-JDFW5: The unit sets `TimeoutStopSec=90` explicitly, so the orderly stop keeps its grace on a user manager with a
  lowered default and the helm knows the number.
- R-MPCF5: The unit sets `ManagedOOMPreference=avoid`, asking systemd-oomd not to pick the supervisor's control group,
  which holds every terminal and agent host, when memory pressure is high; it is a preference, not a guarantee (limits
  in detail).
- R-AHQVJ: The unit sets `UnsetEnvironment=FARHELM_SESSION_ID FARHELM_AGENT_ID FARHELM_TAB_ID`, so a supervisor the unit
  started never inherits a session's markers and hands none on by inheritance.
- R-FF6BP: Supervisors started through the provisioned unit, the remote Mac's launchd job or the desktop app shed
  inherited session markers; one started by hand does not. Apart from the supervisor running it, a sweep has no
  protected process, and on Linux stopping a session's scope still ends a supervisor started inside it (accepted).
- R-K9ZR5: Uninstall's stop runs under the user manager's default stop timeout; a host that raised it can outlast the
  helm's bound and fail the step into a retry (accepted).

**The Mac LaunchAgent**

- R-KXYW8: A remote Mac's service is `~/Library/LaunchAgents/io.farhelm.supervisor.plist` loaded into `user/<uid>` of
  the SSH user; never a system daemon or a `gui/<uid>` job.
- R-GGEHB: The plist sets `LimitLoadToSessionType=Background`, `RunAtLoad`, and `KeepAlive={SuccessfulExit=false}`
  (restart after a failure, not after a clean exit).
- R-PRQAD: The plist runs `farhelm supervisor run --state-dir` through `/usr/bin/env -u`, stripping the session markers;
  arguments are XML strings, and `PATH` is the binary's directory, then Homebrew and system directories.
- R-NX6ZY: The plist sets `AbandonProcessGroup=true`, so terminal hosts, agent hosts, agents and tab shells survive
  launchd replacing or restarting the supervisor.
- R-5Z512: Setup bootstraps an absent job; an already loaded job must name the planned plist and is kickstarted without
  killing a running process.
- R-WV8T7: The plist sets `ExitTimeOut` to 60 seconds, launchd's observed maximum, so the orderly stop is not cut short.
- R-2XVNQ: A job loaded from an older plist keeps launchd's default `ExitTimeOut` until an Update reloads it, and that
  Update stops it under the old timeout (accepted).
- R-EM0JJ: A remote Mac's shutdown or reboot may wait for the supervisor's orderly stop; this was not measured
  (accepted).

**Uninstall**

- R-SX9JE: Uninstall uses the plan machinery: `POST /api/hosts/{id}/uninstall` plans without a body and consumes the
  plan id from a body, and the user confirms a numbered plan.
- R-69HF6: Linux uninstall disables the unit, removes its file, reloads the user manager, stops the unit with its
  terminal and agent hosts, removes the lib directory, then forgets the host, in that order.
- R-KZKK4: Mac uninstall removes the plist, boots out the frozen job and confirms it unloaded, stops the terminal and
  agent hosts, then removes the lib directory and forgets the host.
- R-WV2G8: On a Mac, a stop failure or an unconfirmed terminal or agent host keeps the lib directory and the host
  listed; the kept-data note and retries are as on Linux.
- R-HGJ51: Uninstall plans only the outstanding removals and treats finished work as a skip, so a failed run resumes
  where it stopped with no process-local memory.
- R-7AFVB: On Linux, a retry without a connection also needs the systemd unit not running (inactive or failed); probe
  evidence alone is not enough. A Mac retry needs the job absent, a loaded job counting as active (R-C8FF5).
- R-P5MAK: A host that is not connected is refused if an unusable supervisor answers; otherwise it needs positive
  evidence that none answers and its unit file or plist already gone, with the service stopped as R-7AFVB and R-C8FF5
  require.
- R-3ZEX9: Uninstall's checks run at planning and again under the run's lock at confirmation, by planning again and
  requiring the same plan.
- R-K8PV2: A connected host needs a fresh, untruncated session list (a live round trip, never the cache) with no unended
  session (a directly integrated agent's Error counts until the listing reports its agent ended) and no live tab
  (accepted gap in detail).
- R-Y1A56: A connected host needs its supervisor service running (the Linux unit or the Mac's loaded job) on the state
  directory of the supervisor the helm is connected to; any other case, an unreadable process or directory included, is
  refused (narrow accepted gaps in detail).
- R-G0382: For a connected host, Uninstall requires the fresh probe to report exactly the recorded identity, a missing
  one included.
- R-ESM6M: The unit systemd loaded, or the plist launchd loaded, must be the planned service file after home
  normalization and its same-file guard.
- R-8QYT7: The probed binary must resolve inside the lib directory and the state directory must not; a path the host
  cannot resolve refuses (exception in detail).
- R-VJ59Q: Planning refuses Uninstall for a host whose state directory is not absolute.
- R-HMDVC: Uninstall of a Tailscale host checks at confirmation that its access matches the peer inspected for the
  proposal, and uses that access for every step.
- R-8T5AV: The live session list may clear Uninstall only over a supervisor connection that opened with the same
  Tailscale peer and policy.
- R-2JS9V: Linux uninstall keeps its mountinfo mount check and refuses when it cannot read it; the ownership,
  canonical-path and shared-directory permission rules apply on both platforms.
- R-KKKEH: Mac uninstall refuses a failed mount listing at planning, confirmation and final removal, even if the command
  produced output. On success it refuses mounts unambiguously on or inside the lib directory. Ambiguous, malformed and
  non-absolute lines stay ignored, so uninstall can miss a nested mount and delete its files (accepted for ambiguous
  names).
- R-XFTKT: The helm keeps no result for a deleted host; the confirming client builds the success notice from the plan it
  holds.
- R-JB59X: Uninstall's host actions exist only over SSH: the local row is refused at planning, and the direct-local
  executor answers them with an error.
- R-7YS6V: Local `farhelm uninstall` keeps its separate scope and behavior; the remote uninstall rules do not apply to
  it.

**Prepared snapshots**

- R-G5B1P: Snapshot preparation reuses ordinary payload resolution, staging and host-independent Add actions, and never
  attaches a host.
- R-4ABD7: The preparer requires boot-capable linger and persistent unit enablement; login-only setup is not enough for
  a reusable snapshot.
- R-VVXMD: After installation the preparer stops the supervisor with its unit left enabled, removes the whole state
  directory and verifies that no state remains.
- R-1QQ4J: The preparer clears and verifies `/etc/machine-id` before returning facts; any failure in preparation
  prevents the checkpoint.
- R-J8T4P: Each clone of a prepared snapshot starts with an empty supervisor state directory and mints its own identity;
  there is no identity-reset operation.
- R-GWV9V: Authentication inherited from a custom base is outside R-RCF9H and stays in the prepared snapshot; prepared
  snapshots are not claimed free of inherited credentials.

**Payload sources and release trust**

- R-XK3WH: Host payloads are not embedded in the helm; a release-shaped build downloads them on demand from its own
  version's release on get.farhelm.io, verifies and caches them.
- R-T4J80: The default payload download always names the provisioning helm's own version, so a provisioned host runs
  exactly what that helm expects.
- R-GJFFP: A release-shaped build of main (the development sentinel version) refuses to provision by default (R-J5HCF
  gives the refusal's wording).
- R-J5HCF: That refusal says it is an unreleased build and to start the app with `FARHELM_HELM_PAYLOAD_DIR` naming
  payloads built from the same commit.
- R-0RBHE: A developer build defaults to no payloads at all rather than to a download.
- R-TNAMC: `FARHELM_HELM_PAYLOAD_DIR` selects an operator-staged directory, trusted without verification on any build
  and the only path that skips verification; Update from it must be user-initiated.
- R-6JSN8: The helm verifies its own version's release under R-5EK31 before provisioning;
  `farhelm_helm::verify_signed_sums` is the one entry point for those checks outside the helm's own downloads.

## Rules

### R-FPR86: One-use plans

Beyond R-WXT75 (remote updates use the same one-use plan mechanism): Add and Update both retain the concrete plan behind
an opaque, one-use confirmation id. Planning changes nothing on the host. On the helm's side it can start or take over a
sign-in check (R-V13MW, R-RTNHX), register a supervisor that already answers (R-5JEKM, R-DMXPN), and refresh the host's
connection after a user-started refusal (R-89MR5). Consuming the id revalidates the host and registry facts the plan
relied on before the run executes its planned actions. The files come before the final sign-in (R-XERNH) and the last
checks because a download can take minutes: a sign-in can expire meanwhile, and the host can change.

enforced_by:
test:/crates/farhelm-helm/src/provisioning.rs::positive_absence_returns_a_concrete_plan_without_touching_the_host,
test:/crates/farhelm-helm/src/provisioning.rs::confirmed_update_rechecks_identity_before_mutation,
test:/crates/farhelm-helm/src/provisioning.rs::an_update_notices_a_newer_host_after_its_download,
test:/crates/farhelm-helm/src/provisioning.rs::confirmed_mac_provisioning_refuses_a_new_app_or_changed_target,
test:/crates/farhelm-helm/src/provisioning.rs::confirmed_linux_provisioning_refuses_a_changed_target,
test:tests/automatic_sign_in.rs::a_confirmed_update_signs_in_after_its_download,
test:/crates/farhelm-helm/src/provisioning.rs::update_route_plans_confirms_and_enforces_in_flight_exclusion

### R-89MR5: Connection refresh after a refusal

A changed identity prompts the refresh even when a build or schema refusal takes precedence in the reply. If Hosts
already offers Adopt or Take over, the check leaves that offer alone even if it found something different. A refresh
would withdraw the offer while it dials (R-NEN0F, R-QPEP8).

The refresh requests one retry without asking for a fresh retry window. The actor keeps its ordinary retry rules,
including a fresh window after losing a live connection or reviving a retired actor (R-DG7E9, R-2K0SM). The refresh
preserves an open sign-in question and a saved sign-in wait (R-MX1T3). It never writes host state itself. Only the host
connection confirms the identity and owner for Adopt and Take over (R-B3258, R-3XSY1). A failed refresh does not replace
the refusal.

An add has no listed host to refresh before its setup is confirmed. After that it counts as user-started, an agent's add
included, because the user confirmed it (R-K4QZE). Whether a run is automatic is passed explicitly: planning resumed
after a sign-in looks like a manual run otherwise.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::update_planning_names_the_recorded_identity_as_the_hosts,
test:/crates/farhelm-helm/src/provisioning.rs::confirmed_update_rechecks_identity_before_mutation,
test:/crates/farhelm-helm/src/provisioning.rs::a_newer_replacement_still_prompts_a_connection_refresh,
test:/crates/farhelm-helm/src/provisioning.rs::automatic_confirmation_leaves_the_sessions_connection_alone,
test:/crates/farhelm-helm/src/provisioning.rs::setup_and_update_refresh_once_on_finding_another_owner,
test:/crates/farhelm-helm/src/provisioning.rs::a_late_refusal_keeps_the_connections_offer,
test:/crates/farhelm-helm/src/provisioning.rs::attach_waits_for_the_sessions_question_instead_of_retrying_it,
test:/crates/farhelm-helm/src/provisioning.rs::a_refusal_revives_a_retired_host_but_keeps_a_saved_sign_in_wait,
test:tests/automatic_sign_in.rs::automatic_planning_never_refreshes_on_refusal

### R-4G4QQ: A host with no supervisor is checked again

Beyond R-CAMDZ (the final probe finding no supervisor checks again for the desktop app before writing to the Mac): the
reach checks are repeated as well, on Linux and Mac hosts alike, before any planned action.

enforced_by:
test:/crates/farhelm-helm/src/provisioning.rs::confirmed_mac_provisioning_refuses_a_new_app_or_changed_target,
test:/crates/farhelm-helm/src/provisioning.rs::confirmed_linux_provisioning_refuses_a_changed_target

### R-1NQV8: Changed native facts need a new plan

When a supervisor answers, these facts are not compared. Add uses that supervisor as-is (R-5JEKM), or refuses when
another helm owns it. Update compares its identity instead, if one was recorded or reported at planning; R-DMXPN has the
skewed case.

enforced_by:
test:/crates/farhelm-helm/src/provisioning.rs::confirmed_mac_provisioning_refuses_a_new_app_or_changed_target,
test:/crates/farhelm-helm/src/provisioning.rs::confirmed_linux_provisioning_refuses_a_changed_target

### R-JG3W4: The numbered setup dialog

Beyond R-KTTYS (before touching a host for initial setup, the helm states exactly what it will do and proceeds only on
confirmation): the dialog shows the helm's own ordered action descriptions, numbered, and the plan id is consumed only
when the user explicitly confirms. A saved choice to skip the setup question for later additions (R-YPTV5) still
applies.

enforced_by: review

### R-0GMZM: Path chips and Copy plan

Beyond R-7FTA7 (each path chip shows the home-relative spelling where available, the full host path on hover, and Copy
plan copies the exact plain-text confirmation): the helm supplies each path's home-relative spelling where available and
its full host path, and the exact plain-text confirmation.

enforced_by: test:plan.rs::only_paths_within_the_host_home_get_tilde_spelling, review

### R-GR876: One action list for dialog and progress

Beyond R-R0M7T (the row and its hover use the helm's readable names for the plan's steps): the dialog entries and the
progress entries are both derived from the same frozen action list.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::update_confirmation_names_every_run_step_exactly,
test:/crates/farhelm-helm/src/provisioning.rs::per_step_progress_and_feed_transitions_are_observable, review

### R-YG39B: Update's click is the authorization

Beyond R-WXT75 (an Update click or the enabled automatic-update setting authorizes the update without a confirmation
prompt): the wire keeps the same single-consumption authority either way.

enforced_by:
test:/crates/farhelm-helm/src/provisioning.rs::update_route_plans_confirms_and_enforces_in_flight_exclusion, review

### R-2S9FC: Upload and installation are separate actions

Beyond R-CTVMY (remote binary upload appears as its own step before installation): upload verifies the nonce temporary's
digest, and installation checks it again before the atomic rename. Both actions use the same staged payload snapshot.
Local plans keep a single install action because they do not transfer over the network.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::remote_install_rejects_tampering_after_upload,
test:/crates/farhelm-helm/src/provisioning.rs::failed_remote_upload_stops_before_install_and_update_can_retry, review

### R-V13MW: The setup master's sign-in preflight

Provisioning uses the same sign-in preflight as the sessions connection, against its separate setup (provisioning)
master. After the local admission checks, Add's discovery, setup planning, manual Update or Uninstall planning and a
container host's address change (R-S6JK2) can return a pending attempt with HTTP 202.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::ssh_setup_preflight_returns_pending_then_allows_the_probe,
test:tests/new_address.rs::a_new_address_of_the_same_machine_is_saved_after_its_question

### R-MQHGT: Only a reply that won its deadline asks

Detached work from a 504 cannot open a question for a draft that stopped waiting. The UI channel can then carry the
answer while planning holds no slot.

enforced_by: review

### R-X5NMP: The GUI repeats the request once after sign-in

The GUI matches the setup attempt to the initiating host or Add draft and repeats the same request, planning or a
container host's address change (R-S6JK2), once the helm publishes a successful socket check. The result stays in memory
for a short time and grants no authority to provision or to change the address. A repeated address change goes through
every check again, the machine and account included.

enforced_by: test:tests/new_address.rs::a_new_address_of_the_same_machine_is_saved_after_its_question,
test:/crates/gui/farhelm-gui/src/hosts/settings/tests/new_address.rs::a_new_address_asks_under_its_field_and_is_saved_after_the_answer,
review

### R-B4PFN: One attempt per entry and route

enforced_by: test:tests/automatic_sign_in.rs::racing_preparations_return_the_single_winning_setup_attempt,
test:tests/new_address.rs::only_the_same_address_change_shares_the_question

### R-RF83A: Closing Add, giving up an address change or removing a host cancels its checks

The removal task publishes its cancel sender before looking up the row, so a check starting later sees the missing host.
All three paths drop the same interactive wait, ending its SSH process and closing its question.

enforced_by:
test:/crates/farhelm-helm/src/ssh_sign_in/tests.rs::cancellation_kills_the_owned_process_and_revokes_the_question,
test:tests/new_address.rs::giving_up_the_sign_in_leaves_the_address_as_it_was,
test:tests/new_address.rs::removing_the_host_ends_the_sign_in_and_saves_nothing, review

### R-SWJ9D: Attach and sessions sign-in

Attach waits through authentication, including between questions and after the last answer (R-CGPVE). A question or
notice counts even if it opens and closes between checks or the host still shows an ownership refusal. The 30 seconds
start when that sign-in succeeds. If the user's Retry interrupts it, they start at the Retry, unless the new attempt
asks again. An unprompted attempt, reuse of a shared connection, an ordinary redial or a change in reported progress
does not restart the clock.

enforced_by:
test:/crates/farhelm-helm/src/provisioning.rs::attach_waits_for_the_sessions_question_instead_of_retrying_it,
test:/crates/farhelm-helm/src/manager.rs::attach_sees_a_brief_notice_behind_an_ownership_refusal_until_retarget, review

### R-XERNH: A confirmed run signs in again

A confirmed manual run already has progress and performs the same sign-in before revalidating or changing its host, even
when the setup master used during planning has expired.

enforced_by: test:tests/automatic_sign_in.rs::an_automatic_run_with_an_expired_master_fails_without_asking_again,
test:tests/automatic_sign_in.rs::a_confirmed_update_signs_in_after_its_download, review

### R-NS3AP: The Tailscale mode edit's bounded wait

The edit queues for the host's route write guard and retires its automatic-only checks, while a question with a manual
owner stays available to answer. The editor returns a busy reply if the route guard is still held after five seconds.
Retiring an automatic-only check releases its guard at once, so the short wait is enough for that case.

Why: the bound stays well under the desktop's 30-second reply watchdog, since the edit travels in the desktop's ordered
command lane, where a longer wait would hold every later command (a sign-in answer included), and the reconnect that
follows has its own park bound of up to 15 seconds.

enforced_by:
test:tests/automatic_sign_in.rs::tailscale_route_edit_retires_automatic_only_checks_and_preserves_manual_questions,
review

### R-320WH: Update's confirmation never waits for the lock

An Update's confirmation (`POST /api/hosts/{id}/update` with its plan) needs no bound, because it does not wait: it
takes the host's provisioning lock without waiting and is refused at once while another operation (such as a Tensorlake
host's Suspend, Resume or removal, or a destination or alias change) holds it, saying to choose Update again once that
finishes, as a sandbox's setup rerun is. The refusal comes before the run is claimed, so a failed earlier run and its
Re-run stay as they were, and it carries no busy marker, since its plan is already spent. The automatic update still
waits for the lock.

enforced_by:
test:/crates/farhelm-helm/src/provisioning.rs::a_manual_update_confirmation_refuses_at_once_while_the_host_lock_is_held

### R-HDW0V: Confirming setup for an existing entry

Confirmation for an existing entry takes the host's provisioning lock without waiting (a try-lock) before saving planned
paths or reconciling its connection.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::a_plan_made_while_running_does_not_run_once_suspended,
review

### R-C4QBW: Environment states that prevent Update and setup reruns

Provisioning does not go through the connection actor's gate, so it checks the same state itself. The refusal says to
use Resume first for a suspended or stopped machine and to wait for the operation to finish for a changing one. Hosts
withholds Update and reruns of failed setup and Update operations in all three states.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::a_suspended_sandbox_is_never_probed_for_update_or_setup,
test:/crates/farhelm-helm/src/provisioning.rs::stopped_or_changing_environments_refuse_update_setup_and_confirmation,
test:/crates/farhelm-helm/src/provisioning.rs::a_plan_made_while_running_does_not_run_once_suspended,
test:/crates/gui/farhelm-gui/src/hosts/offers/tests.rs::a_suspended_host_is_not_offered_update_or_rerun,
test:/crates/gui/farhelm-gui/src/hosts/offers/tests.rs::a_stopped_host_is_not_offered_update_or_rerun

### R-WP8W5: A deleting environment refuses setup and Update

enforced_by:
test:/crates/farhelm-helm/src/provisioning.rs::a_deleting_environment_refuses_update_and_setup_before_dialing

### R-5PK8W: Automatic updates have a budget of their own

Beyond R-WWEPC: automatic checks, including replanning after sign-in, use only their own planning budget. At run
admission an automatic update takes only the automatic run slot, never one of the interactive slots that setups, manual
updates, uninstalls, Tensorlake setups and environment session launches share, and it takes that slot at admission.
While another host's automatic update holds it, the scan's admission declines the way it declines a busy host, consuming
no attempt, so a host never waits for the slot claimed and locked: its own Update, edits, removal and environment
actions stay available. The automatic scan plans no host while the slot is taken; the slot's release wakes the scan,
which plans the host again. An update whose SSH sign-in check has just succeeded (R-ZEAR5), normally on the user's
answer and also when the check succeeded without asking anyone, is R-R4XDT's exception: it is planned and admitted at
once, taking the slot when it is free and otherwise running beside the update that holds it, with no slot at all, so an
answered sign-in is never held open behind other hosts' updates or asked again. Interactive runs are confirmed first and
then wait for their shared slot on their own task, holding only their own host busy and locked.

enforced_by:
test:/crates/farhelm-helm/src/provisioning.rs::automatic_updates_run_one_at_a_time_without_taking_an_interactive_slot,
test:/crates/farhelm-helm/src/provisioning.rs::an_automatic_run_slot_is_free_by_the_time_its_drop_wakes_the_fleet,
test:/crates/farhelm-helm/src/provisioning/tests/automatic_sign_in.rs::an_answered_sign_in_updates_beside_a_running_automatic_update_without_a_shared_slot,
test:/crates/farhelm-helm/src/provisioning/tests/automatic_sign_in.rs::an_answered_sign_in_takes_a_free_automatic_slot

### R-9W7KC: The new-entry marker

The add host dialog marks its `POST /api/hosts/probe` as a new entry (`new_entry`, carrying the optional alias); no
other caller sends the marker. Without it, the probe keeps converging onto an existing row for the destination, which is
how a host row's "set up again", path repair, a confirmed add's own second registration and update confirmation work.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::an_add_of_an_existing_destination_is_refused_before_ssh,
test:/crates/farhelm-helm/src/provisioning.rs::confirmed_add_repairs_stale_registered_paths, review

### R-945YG: Set up again is bound to what was shown

A registered SSH host's "set up again" sends the `ssh-host` target, naming that row and the destination the desktop
showed at the click. A setup replayed after a sign-in is refused as stale when, by then, the row is gone, is not an SSH
host, or has another destination.

enforced_by:
test:/crates/farhelm-helm/src/provisioning.rs::remove_host_refuses_a_replayed_registered_setup_before_dialing,
test:/crates/farhelm-helm/src/provisioning.rs::stale_setup_confirmation_preserves_retargeted_host_paths, review

### R-NDRWS: Duplicate destinations and aliases on Add

Beyond R-0JSSM (adding an existing destination is refused, naming that entry, before anything contacts the destination):
with the Add dialog marker, the alias must pass the alias syntax rules, and the helm refuses a destination that already
has a row (naming that row's display name), an alias equal to any host's current display name, or, for a new host
without an alias, a destination equal to another host's alias or to the unaliased local host's name. It checks at three
points: a read before the probe contacts ssh; again when a pending setup confirmation is confirmed, before the run
claims the host; and inside the registration transaction, which is the only race-free check and writes the alias
together with the new row.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::an_add_of_an_existing_destination_is_refused_before_ssh,
test:/crates/farhelm-helm/src/provisioning.rs::an_add_with_a_taken_or_malformed_alias_is_refused_before_ssh,
test:/crates/farhelm-helm/src/provisioning.rs::a_duplicate_added_before_confirmation_is_refused_at_confirmation,
test:/crates/farhelm-helm/src/provisioning.rs::a_setup_confirmation_registers_the_dialogs_alias,
test:/crates/farhelm-helm/src/provisioning.rs::an_unnamed_add_of_another_hosts_alias_is_refused_before_ssh,
test:/crates/farhelm-helm/src/store.rs::a_new_entry_with_its_own_alias_may_share_a_destination_with_another_alias,
test:/crates/farhelm-helm/src/store.rs::a_new_entry_without_an_alias_may_be_spelled_like_a_container

### R-KT1WH: No normalization in duplicate checks

Beyond R-0JSSM (what counts is the destination exactly as typed): alias spellings are compared as given too.

enforced_by: review

### R-PHV9M: Update starts from what discovery recorded

Discovery records the three together so a later helm dials the same installation that answered the probe.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::update_plan_uses_registered_paths_without_mutation,
test:/crates/farhelm-helm/src/provisioning.rs::probe_registers_an_answering_supervisor_as_is

### R-36WYV: A skewed hello is its own discovery outcome

Presence is proven (only a live supervisor sends a hello). The skew payload names the build, the host identity the peer
reports and, from supervisors that report it, another helm that owns the host (R-FS03P). Discovery leaves out the owner
and the identity; only the connection manager uses them. Nothing after the refusal was exchanged. The reported identity
is never recorded or trusted; it only holds back automatic updates when it differs from the recorded one (R-39HEM).

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::a_skewed_hello_is_a_positive_supervisor_observation

### R-DMXPN: Add and Update against a skewed supervisor

Add registers such a host as discovered (identity unknown), so it surfaces with the manager's version-skew state and the
update action.

Why: a skewed peer may be too old to report an identity, and one it does report proves nothing (R-0AYHN), so demanding
proof would make exactly the host Update exists for permanently un-updatable.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::probe_registers_a_skewed_supervisor_for_update,
test:/crates/farhelm-helm/src/provisioning.rs::update_plans_and_executes_against_a_skewed_supervisor,
test:/crates/farhelm-helm/src/provisioning.rs::add_confirmation_registers_a_supervisor_that_turned_skewed,
test:/crates/farhelm-helm/src/provisioning.rs::a_user_can_update_a_skewed_host_that_another_farhelm_manages

### R-Z1TY7: Local discovery and a skewed supervisor

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::discover_local_treats_a_skewed_supervisor_as_answering

### R-0AYHN: What a machine Update can't identify gains

Nothing in a skewed hello proves the peer is old: any process at the ssh destination can send a wrong-protocol hello,
and doing so exempts it from the identity checks a healthy peer faces at update planning and confirmation.

A host where nothing answers skips the same checks: a supervisor that isn't running can't say which installation it is.
If the entry's address already leads to another machine when Update makes its plan, Update installs and starts Farhelm
there without saying that it couldn't recognize the machine. If the address moves after that, but before the run checks
the host again (R-4G4QQ), Update still stops when its Tailscale peer differs (R-HG9BC) or, if nothing answers there
either, when the new machine's processor, home, service folder or launchd user does (R-1NQV8).

In both cases, once the user starts an Update, only the end of the run can find a wrong identity, and only if the entry
has one recorded. If it has none, this is an ordinary first contact: the entry takes the new machine's identity
(R-W3F3H), and that machine then gets what the entry's host would get. That includes the credentials (R-HK5RP) and
outbound tunnels (R-4QT1V) the user chose for it, and the entry's permissions (R-G8CKR).

What a machine gains from the update itself is bounded, and these bounds must hold in both cases:

- the update pushes payloads to it (it learns nothing from the helm beyond the binaries), at paths it named or, where
  nothing answers, at the paths the entry records or the standard ones;
- ssh host-key verification is not weakened anywhere in this flow;
- an owner it reports is kept as a checked four-character tag on that host's own entry, where it only holds back
  automatic updates and is named where Farhelm explains the version difference (R-SRMYE); an identity it reports is only
  compared with the recorded one, and a difference holds back automatic updates too;
- adoption after the update still runs the full hello, so an identity other than the recorded one freezes the host as
  identity-mismatch and fails the run at attach rather than being taken over.

Why: the alternative, demanding identity proof an old peer cannot give, is not a mitigation; it is the bug the skew
outcome exists to fix. Refusing a host where nothing answers would likewise take Update away from the hosts it should
repair. SSH's own host-key check normally stops an unknown machine, and Update writes only Farhelm's own files.

enforced_by: test:/crates/farhelm-helm/src/manager.rs::a_skewed_host_keeps_who_manages_it, review

### R-7CJSB: Update refuses a newer database schema

Beyond R-XFK4F: version order is not Update's only guard. The refusal is `schema_refusal` in
`crates/farhelm-helm/src/provisioning/service.rs`.

Why: updating back from a development build passes the downgrade check yet leaves a supervisor that refuses its database
and restarts forever.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::update_refuses_a_host_whose_database_schema_is_newer

### R-T6BVF: Recovery advice below the upgrade floor

One refusal helper takes the floor as an input and uses the probed program and data paths in its manual recovery advice.
The advice puts each step on its own numbered line. It starts with stopping the host's supervisor service, including
R-KFY6N's Linux and Mac commands for a service Farhelm set up. It then tells the user to remove the dedicated Farhelm
installation directory, optionally remove the data directory if losing that data is accepted, and finally remove the
host from Farhelm and set it up again.

The reported executable can live in a shared or custom binary directory: its parent is not assumed to be Farhelm-owned,
and the advice says to remove only Farhelm-owned files there, preserving the shared parent. A missing data path stays
unknown rather than being inferred from the executable.

enforced_by:
test:/crates/farhelm-helm/src/provisioning.rs::upgrade_floor_advice_preserves_shared_directories_and_unknown_data,
test:/crates/farhelm-helm/src/provisioning.rs::upgrade_floor_commands_and_steps_survive_confirmation,
test:/crates/farhelm-helm/src/provisioning.rs::update_refuses_a_host_below_its_upgrade_floor

### R-4VKET: When automatic remote-host updates may start

Beyond R-TJ142 (on by default for new and upgraded installations; turning it off saves a persistent opt-out):
`preferences.auto_update_remote_hosts` is nullable and constrained to booleans. Automatic remote-host updates are
permitted when the choice is unset or true and the payload source permits unattended use. A false saved after the schema
91 migration survives reopening and prevents new starts. An explicit null clears that opt-out.

enforced_by: test:/crates/farhelm-helm/src/store.rs::schema_91_clears_previous_automatic_host_update_opt_outs_once,
test:/crates/farhelm-helm/src/preferences.rs::automatic_host_update_preference_is_sparse_and_announced,
test:/crates/farhelm-helm/src/provisioning.rs::automatic_updates_skip_off_and_busy_then_remember_refusals

### R-V7QP7: A staged directory turns automatic updates off

Beyond R-E14TW (with a locally staged host build directory, automatic updates skip all hosts): the automatic-update
listener logs the skip once at startup, scans return before probing for updates, and automatic admission also declines.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::staged_payloads_require_manual_updates, review

### R-7WGKD: Output from the login shell

Overflow ends the command at once. If stdout ends early, wait within the usual bounds for the exit and stderr. An SSH
session limit (R-3WMEJ) or other specific SSH failure wins. Exit 255 remains a transport failure. If an ordinary SSH or
Tailscale supervisor probe received startup text without evidence that the command started, report that text with an
otherwise unexplained 255 and the host’s stderr. Keep the excerpt in the app alone. In every other case SSH exit 255
wins. Otherwise unexpected output before the marker explains the failure before a missing command status record does.
Both keep the transport status and host stderr (R-2TYD7), except on secret-bearing uploads. Only bytes after the marker
count towards upload progress (R-6TQR6), settings file contents (R-JS8RW) or a probe reply (R-XWR3K).

An excerpt stops at the first NUL or 128 raw bytes. Escape controls and mark a cut. Agents can start environment setup,
so those failures never include the excerpt, even in the app. Text after the marker where a hello or OS name should be
can come from a job a startup file left running. Explain that possibility. An empty `uname -s` reply gives no evidence
of startup noise.

enforced_by:
test:/crates/farhelm-helm/src/provisioning.rs::setup_ignores_a_banner_before_hello_absence_and_command_output,
test:/crates/farhelm-helm/src/provisioning.rs::a_startup_exit_is_neither_absence_nor_an_unreadable_version,
test:/crates/farhelm-helm/src/provisioning.rs::tailscale_probe_quotes_only_startup_text_on_ssh_failure,
test:/crates/farhelm-helm/src/provisioning.rs::a_noisy_hello_omits_the_banner_and_probe_records,
test:/crates/farhelm-helm/src/provisioning.rs::setup_and_uninstall_refuse_noisy_or_empty_os_replies,
test:/crates/farhelm-helm/src/provisioning.rs::offline_uninstall_keeps_startup_failures_at_probe_and_inspection,
test:/crates/farhelm-helm/src/provisioning.rs::confirmed_uninstall_keeps_the_startup_excerpt_during_revalidation,
test:/crates/farhelm-helm/src/provisioning.rs::startup_output_reaches_manual_update_but_not_automatic_update_logs,
test:/crates/farhelm-helm/src/provisioning.rs::transfer_capture_uses_remote_bytes_after_slow_setup,
test:backend.rs::an_oversized_banner_fails_shell_upload_and_probe,
test:backend.rs::probe_overflow_keeps_an_observed_ssh_failure_first,
test:backend.rs::a_probe_transport_failure_after_login_keeps_the_exit_and_diagnostic,
test:backend.rs::sandbox_readiness_retries_a_connection_lost_during_shell_startup,
test:backend.rs::a_probe_record_starts_on_its_own_stderr_line,
test:backend.rs::startup_output_is_private_on_upload_and_environment_failures,
test:backend.rs::nested_setup_paths_preserve_mux_refusal_without_masking_remote_failure

### R-4V8Y6: Discovery first

Beyond R-KTTYS: the probe for a running supervisor is `farhelm internal stdio`, and the full concrete action list is
shown before the host is touched for initial setup. A saved choice to skip the setup question (R-YPTV5) still applies.

enforced_by:
test:/crates/farhelm-helm/src/provisioning.rs::positive_absence_returns_a_concrete_plan_without_touching_the_host,
test:/crates/farhelm-helm/src/provisioning.rs::probe_registers_an_answering_supervisor_as_is

### R-0WK6P: Linux setup's service steps

Beyond R-23V6X (an optional step that needs privileges is reported and skipped, never escalated): on Linux, setup writes
user-level systemd units and runs `systemctl --user enable --now`; `loginctl enable-linger` is that optional step.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::conditional_linger_reports_both_outcomes,
test:/crates/farhelm-helm/src/provisioning.rs::any_remote_linger_failure_degrades_instead_of_failing_the_run

### R-9SSMC: Flat directories and atomic renames

A failed transfer leaves the installed file intact, while a running binary keeps its old inode until the explicit
supervisor restart.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::local_atomic_install_converges_binary_and_unit_content,
test:/crates/farhelm-helm/src/provisioning.rs::install_step_failure_before_verification_removes_the_temporary, review

### R-K532M: A new binary accepts what running sessions hold

Sessions on the host keep whatever the old binary handed them, so the new one must accept it. What running sessions hold
across versions is the running-sessions shared contract.

enforced_by:
test:/crates/farhelm/tests/provisioning_real.rs::provisioning_and_update_over_ssh_preserve_an_operable_session,
test:/crates/farhelm/tests/provisioning_real.rs::local_provisioning_and_update_preserve_a_running_session, review

### R-GK76R: Reruns converge

Beyond R-R7GRE (provisioning is idempotent and doubles as recovery): rerunning provisioning converges from wherever an
earlier run stopped.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::local_atomic_install_converges_binary_and_unit_content

### R-RQ8NG: A private state directory

Beyond R-AQTS5 (provisioning may enforce permissions on the state directory): the mode is `0700`.

enforced_by: review

### R-JSRGA: Uploads are private from the start

Beyond R-CVCVV (credential files are private from the start of upload): because the umask is set before the temporary
file exists, even an existing mode-0755 agent directory cannot expose tokens during the upload or after an interruption.
Because a credential is sent from memory, neither Quit nor a crash can leave a staged copy of it outside the sandbox or
container it was going to. R-42X20 says when a copy left inside is cleaned up. Program payloads hold no secrets and are
still staged as files.

enforced_by:
test:/crates/farhelm-helm/src/provisioning/backend.rs::remote_credentials_stream_without_a_local_staging_file, review

### R-ZD5TB: No tmux in the supervisor unit

Beyond R-5E7BP (provisioning neither inspects, downloads, uploads nor installs any tmux): the supervisor itself runs no
tmux, and the unit names none and puts no tmux directory on `PATH`. The unit is rendered by
`farhelm_helm::units::render_supervisor_unit` (`crates/farhelm-helm/src/units.rs`).

enforced_by: test:/crates/farhelm-helm/src/units.rs::the_supervisor_unit_renders_to_its_exact_reviewed_text,
test:/crates/farhelm-helm/src/units.rs::a_bare_program_name_contributes_no_path_entry

### R-VN3V4: `KillMode=process`

Sessions started through Farhelm belong to their terminal hosts and agent hosts, which live in the unit's control group:
each terminal's terminal host, and each directly integrated agent's agent host. systemd's default `control-group` policy
would kill them, and every session, whenever an explicit Update restarts the supervisor. Limiting the unit stop to its
main process keeps the same ownership model as running `farhelm supervisor run` by hand: stopping the supervisor
detaches management, while those hosts keep owning the session processes until the user deletes them, the host reboots,
or Farhelm is uninstalled from the host, which ends them on purpose.

enforced_by: test:/crates/farhelm-helm/src/units.rs::the_supervisor_unit_renders_to_its_exact_reviewed_text,
test:/crates/farhelm/tests/provisioning_real.rs::provisioning_and_update_over_ssh_preserve_an_operable_session

### R-JDFW5: `TimeoutStopSec=90`

90 seconds is systemd's own default; the supervisor's orderly stop takes about 14 seconds by design. Setting it keeps
that grace even on a user manager whose `DefaultTimeoutStopSec=` was lowered, and lets the helm size its wait from a
known number.

enforced_by: test:/crates/farhelm-helm/src/units.rs::the_supervisor_unit_renders_to_its_exact_reviewed_text

### R-MPCF5: `ManagedOOMPreference=avoid`

systemd-oomd ends whole control groups. For a supervisor started through the unit, the unit's group holds every terminal
host and agent host on the host (R-SCDAF), so picking it would end every session at once, while each agent normally has
a scope of its own that can be picked instead.

Accepted gaps: systemd-oomd can still pick the group when it has no other candidate. For memory pressure it honors the
setting only when the group and the watched ancestor have the same owner, and for swap use only for groups owned by
root, so a user service is not covered there. A systemd that does not know the setting ignores it. A host set up by an
earlier release gets the setting when its unit is next written (R-GK76R). A supervisor the unit did not start does not
get the setting. That includes the one the desktop app starts on its own Linux machine (R-Y06B7) and one started by
hand.

enforced_by: test:/crates/farhelm-helm/src/units.rs::the_supervisor_unit_renders_to_its_exact_reviewed_text, review

### R-AHQVJ: The unit strips the session markers

The kill sweep claims every process carrying a session's markers, except the supervisor running it (R-SRER9). A tab's
startup file that runs a bare `systemctl --user import-environment`, or
`dbus-update-activation-environment --systemd --all`, copies that tab's markers into the user manager; a supervisor
started afterwards would inherit them. A systemd-managed supervisor never legitimately belongs to a session, so
stripping the markers costs nothing.

Why: a supervisor that inherited a tab's markers would hand them to the processes it starts, which a sweep of that
session or tab could then claim, and another supervisor's sweep could claim the marked supervisor itself.

enforced_by: test:/crates/farhelm-helm/src/units.rs::the_supervisor_unit_strips_the_sweeps_session_markers

### R-FF6BP: Which supervisors shed inherited markers

What the desktop app removes is in R-XRXV5. The app itself keeps what it inherited, so an app started from inside a
session ends with that session. On a Mac the supervisor it started stays when it is the one running the sweep (R-SRER9),
or once the app has exited; one for another state directory is swept while its app is still open.

Accepted: on Linux, stopping the systemd scope of the enclosing session's agent or shell tab (R-CEY1Z) ends a desktop
app and local supervisor started manually in it, along with any terminal or agent hosts the nested supervisor started in
that scope (R-SCDAF). Sessions with hosts outside that scope survive in their own scopes and reconnect when Farhelm
reopens.

Why: Starting the Farhelm desktop app or any other Farhelm component manually inside a Farhelm session is unsupported
(R-EF0DR). Farhelm avoids the complexity of isolating nested runs in separate scopes.

A supervisor started by hand from an environment carrying markers hands them to what it starts, and another supervisor
on the same machine can sweep it. Other user services that inherited markers are not protected either.

enforced_by: test:/crates/farhelm-desktop/src/lib.rs::the_started_supervisor_inherits_no_session_or_launch_variables,
review

### R-K9ZR5: Uninstall's stop and a raised default

Uninstall's stop runs after the reload that forgets the unit file, so systemd applies the manager's default there,
normally also 90 seconds.

enforced_by: review

### R-KXYW8: The LaunchAgent's place

Beyond R-24ZQJ (the plist and the SSH user's launchd domain): the domain is `user/<uid>` of the inspected SSH user.

enforced_by: test:macos.rs::builders_refuse_relative_paths_and_non_user_targets, review

### R-GGEHB: The plist's start keys

`LimitLoadToSessionType=Background` permits starting the job from an SSH-only login. `RunAtLoad` starts it at once;
`KeepAlive={SuccessfulExit=false}` restarts it after a failure without restarting a clean exit.

enforced_by: test:macos.rs::plist_preserves_children_and_escapes_arguments, review

### R-PRQAD: The plist's program and environment

`ProgramArguments` launch the same foreground `farhelm supervisor run --state-dir <state>`, with `/usr/bin/env -u`
removing `FARHELM_SESSION_ID`, `FARHELM_AGENT_ID` and `FARHELM_TAB_ID` as the Linux unit does (R-AHQVJ, for the same
reason). Arguments are XML strings, never shell command text. `PATH` starts with the binary's directory, followed by
`/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin`.

enforced_by: test:macos.rs::plist_preserves_children_and_escapes_arguments

### R-NX6ZY: `AbandonProcessGroup`

enforced_by: test:macos.rs::plist_preserves_children_and_escapes_arguments,
test:tests/macos_real_tests.rs::remote_macos_setup_update_crash_recovery_and_uninstall

### R-5Z512: Setup and an already loaded job

Beyond R-8P7CR (a loaded plist must be the planned plist before setup replaces a loaded job or uninstall stops it):
setup bootstraps an absent job, and kickstarts a loaded one that names the planned plist without killing a running
process.

enforced_by: test:macos.rs::refresh_refuses_a_foreign_loaded_plist_before_mutation, review

### R-WV8T7: `ExitTimeOut`

The supervisor's orderly stop takes up to about 14 seconds by design. The Linux unit sets systemd's 90-second default
explicitly (R-JDFW5); launchd records any larger value as 60 (observed on macOS 26 and 27), so 60 is the most a Mac can
get.

Why: launchd's default (about five seconds) cut the orderly stop short.

enforced_by: review

### R-2XVNQ: Older plists keep the old timeout

enforced_by: review

### R-EM0JJ: Shutdown may wait for the orderly stop

launchd.plist(5) ties `ExitTimeOut` to system shutdown as well, as systemd's stop timeout does on Linux.

enforced_by: review

### R-SX9JE: Uninstall uses the plan machinery

Beyond R-D9RM5: Uninstall is the third operation on the same machinery. Its route works like Update's, while the user
sees and confirms the same numbered plan as setup, with the kept-data note outside the action rail.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::uninstall_route_plans_confirms_and_refuses,
test:/crates/farhelm-helm/src/provisioning.rs::uninstall_plans_the_removals_and_names_the_kept_data

### R-69HF6: Linux uninstall's order

Up to the unit file's removal the host stays connected and the ordinary checks apply; after it, a retry may proceed
without a connection.

Why: removing the file before stopping keeps the supervisor answering until nothing can start it again.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::a_confirmed_uninstall_runs_in_order_and_forgets_the_host

### R-KZKK4: Mac uninstall's order

The job removed is the exact frozen job, with `launchctl bootout`. Bootout deliberately leaves the job's children alone,
so explicit termination of the terminal and agent hosts with the same installed `stop-terminal-hosts` command is
required.

enforced_by: test:plan.rs::mac_uninstall_removes_plist_before_stopping_and_keeps_data,
test:macos.rs::stop_waits_for_a_booted_out_job_to_disappear_before_stopping_hosts

### R-WV2G8: A failed Mac stop keeps the host

Beyond R-8TA7N. The Mac stop script runs the host stop when either `hosts` or `agents` exists, as on Linux (R-D5CQS).

enforced_by: test:macos.rs::an_agents_directory_alone_runs_the_host_stop, review

### R-HGJ51: Uninstall resumes where it stopped

Beyond R-C8FF5 (choosing uninstall again continues from there): only the removals still outstanding are planned (the
unit file's two steps when it exists, the lib directory's when it exists), and each host command treats work already
done as a skip.

Why: process-local memory of progress would not survive a helm restart.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::uninstall_host_commands_skip_finished_work,
test:/crates/farhelm-helm/src/provisioning.rs::a_failed_uninstall_keeps_the_host_and_a_retry_finishes_it,
test:/crates/farhelm-helm/src/provisioning.rs::a_retry_after_the_lib_directory_is_gone_still_finishes

### R-7AFVB: An offline retry needs a stopped unit

Beyond R-C8FF5 (an unconnected retry proceeds only while the systemd unit is not running): not running means `inactive`
or `failed` in the uninstall inspection.

Why: the probe reads a custom command name that stopped resolving as no supervisor answering, so its evidence alone
would let a retry stop a supervisor whose sessions were never checked.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::an_unconnected_host_is_refused_unless_its_unit_file_is_gone,
review

### R-P5MAK: Uninstalling a host that is not connected

Beyond R-C8FF5: an unusable supervisor means version skew or an identity problem. When the lib directory is gone too,
the registered binary is not checked, since there is nothing left to protect and the check would strand the retry.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::an_unconnected_host_is_refused_unless_its_unit_file_is_gone,
test:/crates/farhelm-helm/src/provisioning.rs::a_retry_after_the_lib_directory_is_gone_still_finishes

### R-3ZEX9: Uninstall checks twice with one piece of code

Beyond R-SJSYW (Uninstall refuses while sessions or tabs run, and checks again at confirmation): planning again and
requiring the same plan means one piece of code decides every fact the plan rests on. The confirmation check does not
lock out new sessions (R-K8PV2), or new containers and recipe images. Accepted gap: one registered after that check
makes the run fail at its last step, with Farhelm already removed, and choosing uninstall again is refused until it is
cleaned up (R-S6JK2).

enforced_by:
test:/crates/farhelm-helm/src/provisioning.rs::a_session_started_after_planning_fails_the_run_before_any_change

### R-K8PV2: A connected host's session list

Beyond R-SJSYW: the list must be fresh (a live round trip, never the cache) and one the supervisor did not truncate.

Accepted gap (R-SJSYW): a session started between the confirmation check and the stop is not locked out and may be ended
with the unit.

A directly integrated agent's Error counts as unended while its `agent_ended` is false or absent, since its agent may
still run (the supervisor's R-N0Z5E); the refusal names it like any other unended session. Once the listing reports that
its agent ended (after the user's Stop, say, or an exit on its own), it counts as ended like any other ended session,
and blocks uninstall only while a terminal tab is open.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::uninstall_refuses_running_sessions_and_live_tabs_by_name,
test:/crates/farhelm-helm/src/provisioning.rs::uninstall_refuses_a_truncated_session_list

### R-Y1A56: A connected host's service must be running

A connected supervisor whose service is absent was started some other way, and removing its lib directory would leave it
running from deleted files. If the service runs on another state directory, it is a different supervisor: uninstall
would stop that one and end sessions it never checked. The service's directory is the one its main process (on a Mac,
the loaded job) was started with, and the two are compared as the host resolves them, with the home normalization of
R-F8F56. A service with no running process, or whose directory cannot be read or resolved, is refused.

Accepted gap: a service that is just failing to start on the directory a hand-started supervisor already holds can match
for a moment.

Remote uninstall also accepts the risk of stopping the wrong supervisor if someone repoints the running service's state
directory symlink and starts a second supervisor by hand on the new target. Inspection resolves the service's
`--state-dir` through today's symlink. It can therefore check the second supervisor's sessions and stop the first
supervisor.

On macOS, `launchctl bootout` leaves the first supervisor's terminal and agent hosts running (R-KZKK4, R-NX6ZY). On
Linux, the unit's control-group stop after `daemon-reload` ends those hosts and hangs up their sessions (R-69HF6,
R-VFTYR, R-SCDAF). Running two supervisors on one account while repointing a live state directory symlink is unsupported
(R-S2AWK). Verifying the live lock remotely across platforms would add disproportionate complexity for that setup.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::uninstall_refuses_hosts_whose_removal_farhelm_does_not_own,
test:macos.rs::inspection_reads_the_running_jobs_state_directory, review

### R-G0382: The probe must report the recorded identity

Why: the probe dials the destination again, and uninstall must not act on a machine it has not verified.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::uninstall_refuses_a_host_with_an_identity_problem,
test:/crates/farhelm-helm/src/provisioning.rs::uninstall_refuses_an_identity_reported_for_a_host_with_none_on_record,
test:/crates/farhelm-helm/src/provisioning.rs::uninstall_refuses_an_unverified_peer_and_a_foreign_unit

### R-ESM6M: The loaded service file must be the planned one

Beyond R-8P7CR: for systemd the loaded unit is its `FragmentPath`. The comparison uses the home normalization of
R-F8F56, including its full-path same-file guard, so neither "no unit file left" nor the removal can miss a unit loaded
from elsewhere.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::uninstall_refuses_an_unverified_peer_and_a_foreign_unit,
test:/crates/farhelm-helm/src/provisioning.rs::uninstall_inspection_refuses_hard_linked_unit_elsewhere_in_home

### R-8QYT7: Binary inside the lib directory, state outside it

Beyond R-X4H7J: the binary checked is the one the probe dialed, and both are compared as canonical paths the host
resolves (`readlink -f`), since the lib directory is removed with `rm -rf` and a state directory symlinked into it would
otherwise go with it. On a retry of a host that is not connected whose lib directory is already gone, the registered
binary is not checked (R-P5MAK).

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::uninstall_refuses_hosts_whose_removal_farhelm_does_not_own,
review

### R-VJ59Q: A relative state directory is refused

The terminal-host stop command uninstall runs accepts only an absolute state directory.

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::uninstall_refuses_a_kept_state_path_that_is_not_absolute

### R-HMDVC: Uninstall stays on the inspected Tailscale peer

Beyond R-HG9BC (Setup, Update and Uninstall verify at confirmation that Tailscale identifies the same peer, and the run
keeps that peer's address, keys and policy): Uninstall keeps the peer that inspected the removal proposal to compare
against. Confirmation prepares access once and checks it against that proposal, even when continuing after the
supervisor has stopped. The matching confirmation access then supplies the interactive sign-in, the supervisor probe,
the inspection and every removal command.

enforced_by:
test:/crates/farhelm-helm/src/provisioning.rs::tailscale_uninstall_pins_the_confirmed_peer_or_refuses_peer_drift

### R-8T5AV: Clearing Uninstall from the live session list

The connection carries the peer and policy from its own dial, which lets this check work even for a supervisor with no
identity.

enforced_by: review

### R-2JS9V: Linux mount checks

Linux keeps its `/proc/self/mountinfo` check and its refusal when that cannot be read.

enforced_by: review

### R-KKKEH: Mac mount checks

If the native `mount` command fails during planning, the recheck at confirmation (R-3ZEX9) or final removal, uninstall
stops. Partial output could omit a volume whose files uninstall would delete. A successful empty listing reports no
mounts. Uninstall refuses a mount unambiguously on or inside the lib directory and silently skips ambiguous, malformed
or non-absolute lines. A nested mount with an ambiguous name can therefore go undetected.

Removing the folder can then delete files on the mounted volume. The maintainer accepted this risk because a volume
mounted inside Farhelm's own folder with a second `" on "` or `" ("` in its mount line is extremely unlikely. Refusing
every ambiguous line had let unrelated volumes block uninstall.

enforced_by: test:crates/farhelm-helm/src/provisioning/macos.rs::mount_guard_preserves_spaces_and_skips_ambiguous_lines,
test:crates/farhelm-helm/src/provisioning/macos.rs::mount_guard_refuses_a_failed_read_before_parsing_partial_output,
test:crates/farhelm-helm/src/provisioning.rs::mac_uninstall_checks_mounts_at_inspection_and_removal

### R-XFTKT: The success notice comes from the client's plan

Beyond R-8E8F5 (the window that confirmed shows a one-line removal notice).

enforced_by: review

### R-JB59X: Uninstall is SSH-only

Beyond R-KA1G1 (the helm's own machine has no uninstall in the panel): the direct-local executor errors rather than
carry an implementation nothing can reach.

enforced_by: review

### R-7YS6V: Local `farhelm uninstall` is separate

enforced_by: review

### R-G5B1P: Preparation reuses Add's host-independent actions

enforced_by: review

### R-4ABD7: Prepared snapshots need boot-capable setup

Beyond R-E4J94 (a prepared snapshot has the supervisor's user unit enabled to start at boot): ordinary degraded
login-only setup is insufficient for a reusable snapshot.

enforced_by: test:snapshot_preparer.rs::installation_keeps_the_linger_established_by_sandbox_preparation, review

### R-VVXMD: No supervisor state in a prepared snapshot

Beyond R-11K9E (preparation stops the supervisor with its unit enabled, removes its state directory and verifies nothing
remains): the preparer does this after installation, verifies that no unit process can recreate state, removes the whole
planned state directory with the existing symlink and mount refusals, and verifies absence, `supervisor.db` and dangling
links included. Emptying `/etc/machine-id` before the checkpoint is R-1QQ4J.

enforced_by: test:tensorlake_backend.rs::snapshot_cleanup_preserves_boot_install_and_removes_whole_state,
test:tensorlake_backend.rs::snapshot_cleanup_refuses_unverified_state_or_boot,
test:tensorlake_backend.rs::snapshot_cleanup_refuses_dangling_state_link

### R-1QQ4J: An empty machine-id before the checkpoint

Beyond R-11K9E (preparation empties `/etc/machine-id`): the facts go to the snapshot engine; a failure in this or any
earlier preparation step prevents checkpointing.

enforced_by: test:snapshot_preparer.rs::failed_verification_returns_no_install_facts, review

### R-J8T4P: Every clone mints its own identity

Beyond R-FBT5C (each host started from a prepared snapshot creates its own supervisor identity; copied state is never
reset or accepted): the clone does so through normal startup.

enforced_by: review

### R-GWV9V: Inherited credentials stay

Beyond R-DADGY and R-RCF9H: the base author is responsible for that authentication, and snapshot preparation neither
inspects nor strips it.

enforced_by: review

### R-XK3WH: Payloads come from the helm's own release

The payloads are the linux-musl `farhelm` binaries for both architectures and the Apple-silicon Darwin `farhelm`, the
only program a host is sent. Beyond R-40358 (downloads go directly to get.farhelm.io): a release-shaped build is one
built with `FARHELM_RELEASE_BUILD` set. It downloads from `https://get.farhelm.io/v<version>/`, whose archive links
redirect to where the archives are hosted and are followed over https only, verifies the payloads, and caches them under
helm state before pushing them over SSH.

enforced_by:
test:/crates/farhelm-helm/src/provisioning.rs::a_release_url_provisions_a_host_with_verified_downloaded_payloads,
test:release_payloads.rs::downloads_verifies_and_extracts_every_supported_payload_target,
test:release_payloads.rs::the_redirect_policy_allows_object_stores_and_refuses_downgrades

### R-T4J80: The download names the helm's own version

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::production_wiring_binds_the_cache_to_the_crate_version

### R-GJFFP: An unreleased build has nothing to download

The development sentinel version has no release to download from. The refusing source is `UnreleasedPayloads`.

enforced_by:
test:/crates/farhelm-helm/src/provisioning.rs::production_payloads_selects_by_payload_selection_and_release_build,
review

### R-J5HCF: The unreleased-build refusal's wording

Why: a 404 for a release that will never exist would tell the user to retry.

enforced_by: review

### R-0RBHE: Developer builds have no payloads by default

The source is `NoPayloads`.

enforced_by:
test:/crates/farhelm-helm/src/provisioning.rs::production_payloads_selects_by_payload_selection_and_release_build,
test:/crates/farhelm-helm/src/provisioning.rs::no_payloads_message_is_exactly_the_settled_recovery_text

### R-TNAMC: The operator-staged payload directory

Beyond R-E14TW (automatic updates skip every host while a staged directory is in use, and updates the user starts still
use it): the desktop app reads `FARHELM_HELM_PAYLOAD_DIR` into `HelmArgs::payload_dir` for its embedded helm. Files in
an explicitly selected local directory are treated as operator-trusted and are not verified, on any build, developer or
release: nothing there is downloaded, so nothing there is checked. That is what lets a desktop build from a working copy
update hosts with target payloads built from that working copy (`scripts/devbuild-mac.sh`).

enforced_by: test:/crates/farhelm-helm/src/provisioning.rs::staged_payloads_require_manual_updates,
test:/crates/farhelm-helm/src/provisioning.rs::a_read_only_payload_dir_is_only_read,
test:/crates/farhelm-helm/src/lib.rs::payload_selection_is_the_directory_when_given_else_the_default, review

### R-6JSN8: One entry point for release verification

The helm checks its own version's release under R-5EK31 (a release-ring signature, the exact trusted comment, and each
payload's SHA-256) before provisioning a host; `farhelm_helm::verify_signed_sums` is the one entry point for those rules
outside the helm's own downloads.

enforced_by: test:release_payloads.rs::downloads_verifies_and_extracts_every_supported_payload_target, review
