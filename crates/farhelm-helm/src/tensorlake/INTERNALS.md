# The Tensorlake provider: internals

Rules for changing the Tensorlake provider. Most of them protect one invariant from different sides: everything Farhelm
creates on Tensorlake bills until deleted, so every billed resource is recorded before it can exist, and no path forgets
a record while the resource may still be there. Builders, preparers and host sandboxes each follow that pattern with
their own records.

## Summary

**The REST client**

- R-RDVMT: Every Tensorlake call takes the key explicitly, and `ApiKey` has no `Debug` or `Display`.
- R-1T7K3: Tensorlake requests follow no redirects and are never retried; a call is bounded at 30 seconds and a create
  at ten minutes.
- R-7JSGJ: A timed-out create may still start later, so callers never read a timeout as "not created" and reconcile by
  the sandbox name they chose.
- R-YH3BF: Every create request states `auto_resume`, because Tensorlake's default lets proxied traffic (gateway ssh
  included) wake a suspended sandbox.
- R-4FSXC: Tensorlake path arguments are single percent-encoded segments.
- R-KGFF1: Tensorlake replies decode leniently and an unknown status decodes as `Unknown`, so pollers bound their wait
  (known gap in detail).
- R-BXTG1: Tensorlake failures are classified as auth, not found, conflict, refused, other status, transport and
  undecodable reply (codes in detail).
- R-CMWQX: Show Tensorlake server messages and transport causes (request URL stripped) bounded to 1024 characters,
  whitespace-collapsed and stripped of unsafe characters. Mask the key before truncation, including at the error body
  byte limit.
- R-6ZDNE: The helm tag is four base-36 digits from the first eight bytes of a domain-prefixed SHA-256 of the registry
  namespace; a unit test pins it.

**SSH to builders and hosts**

- R-SD2SR: Builders and Tensorlake hosts share one ssh option set: Farhelm's key first with no agent, certificate or
  token keys, a Farhelm-owned known_hosts under one alias, and 30 s keepalives (list in detail).
- R-2MYDM: Tensorlake builds and hosts offer Farhelm's generated key first: no agent keys, no certificates, no token
  keys ahead of it; other file keys may follow.
- R-VBQB6: The key-type option uses the older spelling `PubkeyAcceptedKeyTypes`, which every supported OpenSSH client
  (R-8VFFN) accepts.
- R-NZTNQ: Proxy and jump configuration still applies to Tensorlake connections; a ProxyJump hop's own ssh child keeps
  its own agent and identity policy.
- R-5K63X: Sandbox host connections use the ordinary ssh argv and shared connections plus the Tensorlake ssh options
  before the option terminator.
- R-R2288: Sandbox connections still read the user's ssh config (a network may need its ProxyCommand); command-line
  options win where they overlap.
- R-80YAP: Provisioning uses the common SSH route with Tensorlake access options; the serialized SSH plan spelling and
  omitted ordinary-access field stay compatible.
- R-6Q91W: Build scripts run over one-shot ssh with connection sharing off, because builder names are reused and a
  shared master could reach a terminated sandbox.
- R-DCCVX: For Tensorlake, only the builder adds `LogLevel=ERROR`; connections to sandbox hosts leave it out so ssh's
  stderr tail keeps the server's disconnect reason.

**Host rows**

- R-J5KTT: A Tensorlake host is a `hosts` row with `kind = 'ssh'`, a non-null `tensorlake_sandbox` and a NULL or
  Tensorlake provider discriminator. Suspension time and cause use the shared environment columns.
- R-9D0C6: The `hosts.kind` CHECK is not widened for sandboxes; only the sandbox column carries a CHECK
  (`kind = 'ssh' OR tensorlake_sandbox IS NULL`).
- R-GHBEP: Host rows reserve their sandbox names until removed; newly generated names carry the prefix, helm tag, a slug
  capped to stay within 63 bytes, and 12 random hex characters (existing 4-hex names remain valid).

**Creating a host's sandbox**

- R-QTTKZ: A registry handoff failure rolls the new row back as never created; no create has been sent at that point.
- R-8YH0K: All recipes use the snapshot builder's single-flight `ensure_snapshot`, which reports watch progress and
  joins a running build.
- R-AM4NQ: A ready snapshot is reused (base and package edits need an explicit Rebuild); a build the add starts uses the
  confirmed definition.
- R-V9QJ4: A snapshot whose recorded disk is larger than the confirmed host disk is refused.
- R-GD1VE: Setup builds only on a settled absence with no recorded sandbox ID; a visible sandbox, a recorded ID or a
  pending create inside the settle window skips the build.
- R-06KMW: Host creation adopts a same-name sandbox only when this row records an outstanding create; a saved sandbox ID
  is looked up directly.
- R-10Y8Q: Creation records the sandbox id before preparation and never replaces a recorded, deleted sandbox with a new
  one.
- R-5327A: Host creates set `timeout_secs: 0`, `auto_resume: false` and `max_pending_secs: 900`.
- R-ATE0W: Before sending a create, the run durably records the outstanding request in
  `hosts.tensorlake_pending_create_at` (schema 73).
- R-D7QJJ: An observed sandbox id settles the outstanding create in the same write that saves the id; a definite API
  refusal clears it.
- R-689P5: After an ambiguous failure or restart, setup and deletion reconcile by name; a 404 settles absence only after
  the 15-minute settle window and under the key that sent the create, and otherwise both refuse.
- R-9FJHP: Deletion saves an observed sandbox id before terminating, so snapshot cleanup stays retryable after the name
  stops resolving.
- R-7X291: With neither a saved sandbox ID nor an outstanding create, removal needs no API key, makes no Tensorlake
  call, deletes no sandbox or snapshot and offers no Forget. Either record still requires a key for deletion.

**Removing a sandbox host**

- R-01QBK: Only after the hold does removal close the host's shared masters and terminate a recorded sandbox.
- R-QPNYR: Without a saved sandbox id only an outstanding create allows recovery by name (the id saved before
  terminating); with neither, removal forgets the entry with no API calls.
- R-PEHDG: Removing a recorded sandbox waits up to 30 seconds for termination, deletes its snapshots that no recipe on
  this helm uses as its base when their turn comes, claiming each against recipe saves first, then forgets the row. Each
  call is bounded at 20 seconds and every step is idempotent.
- R-YER9T: The `SandboxDeleted` proof does not show that the account has no legacy or power-loss leftover sandbox.
- R-1R701: Bounded sandbox termination and snapshot cleanup finish before the actor and host-owned rows are forgotten,
  unless the user chooses to forget the sandbox (R-ZSN74). A failure keeps the host record and reason.

**Sandbox sessions**

- R-4GSEC: A sandbox launch composes the prepared-snapshot, Tensorlake add-run and session-create facilities under the
  existing progress and interactive run limits (separate from background automatic updates), with no new launch
  machinery.
- R-41SEQ: Session sandboxes are created with `timeout_secs: 1800` and `auto_resume: false`; credentials and tunnels
  keep the ordinary Add warning semantics.

**Prepared hosts and admission**

- R-37YQ5: A new host ensures the built then the prepared snapshot, reselects it under source-use exclusion before
  creating, and skips inspection and installation on the clone.
- R-1V499: The selected home, binary path, state directory and version go into `hosts.tensorlake_prepared_install_json`
  (schema 79) atomically with the pending-create timestamp, before create.
- R-HMYCS: Saved prepared facts are not admitted coordinates, so nothing dials an unfinished clone; admission records
  both coordinates and clears them, and a definite refusal clears them.
- R-1CHGN: A pending ordinary create that appears between lookups keeps ordinary inspection and install recovery instead
  of assuming the new prepared snapshot.
- R-12MHR: Later Rerun and Update keep ordinary installation, and the supervisor's hello stays the authority for version
  and identity.
- R-40V4W: Because Running can precede gateway readiness, setup waits for SSH with the bounded transport retry, without
  starting logind or modifying the clone, before admitting paths.
- R-EGNPH: Setup delivers credentials using the saved home before releasing the actor's hold; the connected delivery
  step reconciles the combined launch file after a compatible hello.
- R-14YW2: The run holds the host connection during preparation and while recording install coordinates.
- R-ZSA5V: Ordinary Tensorlake preparation waits for SSH, fails fast with the key-registration hint on key refusal,
  checks PID 1, starts logind with passwordless sudo, enables linger and waits for the user manager; prepared snapshots
  include the logind and linger step, and setup recovery on an existing sandbox still does it before inspection.
- R-W601X: Connection actors never dial a Tensorlake row until both install coordinates exist, whatever a status check
  answers, and setup records them only after the copied-state check, so the gate survives restart.
- R-HTK3H: Ordinary SSH discovery and Update refuse unfinished Tensorlake rows, and the store rechecks inside the SSH
  convergence transaction before writing coordinates or identity.
- R-VJ73V: The Tensorlake executor admits with one explicit write after its copied-state check, recording both
  coordinates together and importing no discovered identity.

**Connection status and the lifecycle**

- R-YZ5FS: Before each connection attempt a Tensorlake host's actor asks the API for sandbox status, within the
  attempt's 20 s budget and bounded at 10 s.
- R-7KD19: Running dials once setup has recorded the install locations (R-W601X). Suspending and confirmed suspension
  publish distinct states without dialing, release both shared SSH masters on first entry and recheck on the re-probe
  cadence. Other transient states retry, and gone states advise deletion. An existing ownership refusal takes precedence
  (Retry and teardown in detail).
- R-Z8CBT: When Tensorlake cannot settle the sandbox's status (R-MB905), the actor dials anyway once setup has recorded
  the install locations (R-W601X) and adds the reason to a failed dial's text.
- R-W1SVV: The status check runs per attempt and never while connected: a connected host costs no API traffic, a
  suspended one one call per 45 s re-probe.
- R-A45XP: Hosts reads observation time, completion time and cause from the actor. The saved pair survives restart.
- R-YYZ4M: After seeing Running or connecting after a failed status check, the actor excludes strictly older suspension
  times and their causes across retries, holds and replacements.
- R-2VHQK: After the connection phase the actor tries to clear an older stored suspension time and cause together. The
  snapshot excludes the pair even if the write fails.
- R-3R5N9: Suspend and Resume take the host's provisioning lock before reading its binding, excluding setup, update and
  removal.
- R-F94XZ: Only an outstanding create allows a Suspend or Resume lookup by name; a found ID is saved, clearing the
  create marker in one write, before any mutation.
- R-9SD4Y: The recovered-ID write runs under the provisioning lock with no provider timeout around it; if the deadline
  passes meanwhile, no mutation is sent.
- R-4ZTEA: An actual resume drops any pre-suspension connection and both masters before retrying; only a running sandbox
  with a connected actor skips this.
- R-DMR7M: Every Suspend or Resume failure releases the actor hold.
- R-64JQC: Suspend on an already paused sandbox preserves any valid saved time and cause. Without one, the cause stays
  unknown.
- R-GDY2D: Tunnel failures keep their connected-host eligibility; tunnels stopped during a lifecycle hold do not report
  a live tunnel failure.

**Snapshot builds**

- R-0KZF5: At most one build runs per recipe; builds are tasks owned by the per-helm in-memory registry, not by the
  request that started them.
- R-MRC22: `state_json` (`RecipeState`) records everything a build bills for, and `build_started_at` is written first.
- R-TR650: `pending_create_at` is written before the builder create is sent and cleared in the same write that records
  the builder's ID right after create returns.
- R-7VB51: The builder create and the write recording its ID are not cancellable, so a recipe delete waits for them.
- R-1XNN0: An ambiguous builder create answer leaves the outcome open: the builder is adopted by name if found, else the
  pending record stays and blocks row deletion until it settles or the user forgets it with the recipe (R-G6YCY).
- R-BXWM2: Reconciliation first sweeps a recorded builder by ID; only an outstanding pending create permits a name
  lookup, recording the sandbox found before terminating it. A build sets aside what the saved key cannot confirm, with
  its key's fingerprint, and goes on (detail).
- R-HEJ53: A saved builder ID authorizes only that sandbox; a build start never authorizes adopting another by name, and
  without a pending create a name occupant is left alone.
- R-2665F: Publishing a snapshot retires its predecessor in the same write. Recipe deletion protects current snapshots
  through preliminary cleanup and the consent check. On refusal or ordinary failure restore surviving current records
  and remove their retirement entries together, with a prepared record only alongside its matching surviving source.
  Recheck uncertain deletions and retain unresolved ownership. Drop ownership only on confirmed deletion, a 404 under a
  key known to reach the entry, or the user's consent to forget it with the recipe.
- R-B0VDK: A snapshot build runs fixed steps with fixed bounds: cleaning, creating, starting, connecting, packages,
  agents, snapshotting, finishing (list in detail). Build and preparation progress flag a possible delay while
  Tensorlake creates or starts the sandbox. For those sandboxes and host and session sandboxes, name known capacity
  codes in plain words, keep distinct termination details and include the latest successful poll's pending reason and
  any last poll error on timeout.
- R-D6B9J: Sweeping a builder terminates it, waits for the termination and deletes the snapshots sourced from it, except
  any a recipe on this helm records as current or uses as its base, claiming each against recipe saves first. A failure
  keeps the builder recorded.
- R-DKE2D: After a failed build step a recorded builder is swept (two-minute bound), an unrecorded one is left under its
  pending create, the failure is recorded and the old snapshot kept.
- R-3C4T1: Deleting a recipe marks it deleting, cancels and awaits its build, reconciles, deletes current and retired
  snapshots, and only then deletes the row; what no saved key can confirm needs the user's consent to forget (R-G6YCY).
- R-A4JWA: Build cancellation is cooperative: only waits on Tensorlake, the sandbox and poll sleeps are cancelled, never
  the create or a state write.
- R-K9DPW: Build script output is bounded: 64 KiB capture, logs kept on the sandbox, an 8 KiB tail returned on failure,
  and the last 12 lines, at most 2000 sanitized characters, kept by the helm.
- R-WAK93: Build ssh exit 255 with `Permission denied (publickey` fails at once with the key-registration hint; other
  255s retry for up to 60 s while connecting.
- R-6VAHC: The readiness check requires systemd as PID 1 running or degraded (2 s polls up to 180 s), `sudo -n`, apt,
  bash, curl and git, stopping at the first missing one by name.
- R-1VBDR: Agent installers are downloaded completely over HTTPS into a file before running, and each agent is linked
  into `/usr/local/bin` and its version recorded.
- R-4SB1Y: The build's final script runs `apt-get clean`, empties `/etc/machine-id` so each clone gets its own ID, and
  removes the build logs.
- R-WFW31: Logind, linger and Farhelm installation belong to the prepared snapshot layer, not the build; setup recovery
  on an existing host still does them directly.

**Prepared snapshots**

- R-PXP5W: Preparation is a separate per-recipe single-flight task in the build registry with its own progress,
  cancellation and durable ownership records.
- R-H5J19: Build and Rebuild never start a preparation, and there is no preparation endpoint, timer or startup
  reconciliation.
- R-QHE1M: Add may ensure a missing built layer. A session launch requires it already built. Both join an active
  preparation and recheck freshness afterward.
- R-511R5: A preparation records the built source it actually used; if Rebuild changed the source meanwhile, a later
  preparation replaces the stale result before use.
- R-YTD20: A prepared record holds ID, time, Farhelm version, source snapshot ID and disk size, and installation facts
  (list in detail).
- R-9GKG8: A prepared snapshot is stale exactly when older than 86,400 s, made by another Farhelm version, or from
  another built snapshot; shown in that precedence order (version, source, age).
- R-8G4EZ: Recipe definition, size, credentials and tunnels never make a prepared snapshot stale.
- R-G4ZPP: The preparer's create (R-B3VGA's sandbox) sets `timeout_secs: 900` and `auto_resume: false`.
- R-301NF: The preparer follows the builder's record-before-acting ownership contract (list in detail).
- R-TDXFR: The engine takes a filesystem checkpoint of the prepared sandbox and waits for Completed, never only
  LocalReady.
- R-NX86K: Current built and prepared snapshot IDs are protected from sweeps, and current and retired ones are refused
  as recipe bases.
- R-RKA57: The new prepared ID and the retirement of the old one land in one state write.
- R-CBBM5: Preparer cleanup terminates it, waits for the termination, deletes its other snapshots under R-D6B9J's
  exceptions and retries retired deletions. Failures keep ownership recorded.
- R-TBEXT: Recipe deletion cancels and awaits both build and preparation, without holding their source mutex, cleans
  both resource roles, then forgets the row; what no saved key can confirm needs the user's consent to forget (R-G6YCY).
- R-2AHN9: A per-recipe async mutex keeps source selection and create, up to first Running, apart from snapshot
  publication and deletion; installation runs outside it.
- R-7VEFW: Consumers reread freshness while holding the source mutex and release it before waiting for a build or
  preparation that must publish.
- R-F9S5B: The source mutex is live-process exclusion only; an interrupted or ambiguous create overlapping retirement
  gets ordinary vendor failure and retry (known gap).

## Rules

### R-RDVMT: The key is always explicit

Without `Debug` or `Display`, the key cannot be formatted into a log or error by accident.

enforced_by: review

### R-1T7K3: No redirects, no retries

The waits for a builder, a preparer or a host's sandbox to start, for a snapshot to complete, and for a Suspend or
Resume to take effect go on after a failed connection, a server error, a rate limit or an undecodable reply, until their
own deadline. A wait that ends there also reports the error of its last read, if that read failed. Any other error, such
as a rejected key, a missing resource or a refused request, ends them at once. The waits for a termination and for a
build or preparation name to come free end at the first failed read.

enforced_by: review,
test:crates/farhelm-helm/src/tensorlake/tests.rs::a_wait_outlives_only_failures_that_say_nothing_about_its_resource,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_status_read_that_fails_in_passing_does_not_end_a_build,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::status_reads_that_keep_failing_end_a_build_at_its_deadline,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_failed_last_read_keeps_the_reason_the_builder_is_pending,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_final_answer_ends_a_build_after_one_read,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::a_status_read_that_fails_in_passing_does_not_end_a_preparation,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::status_reads_that_keep_failing_end_a_preparation_at_its_deadline,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::a_final_answer_ends_a_preparation_after_one_read,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::a_start_outlives_a_failed_status_read,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::an_accepted_lifecycle_change_outlives_a_failed_status_read,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::a_lifecycle_change_that_cannot_be_checked_ends_at_its_limit

### R-7JSGJ: A create timeout is not "not created"

A create that times out may still be waiting for capacity on Tensorlake's side and start later.

enforced_by: review

### R-YH3BF: Creates always state auto_resume

Beyond R-EGQGR (Farhelm does not dial a suspended sandbox): with `auto_resume` off, proxied traffic to a suspended
sandbox gets a prompt 409 instead of waking it.

Why: resuming stays the user's decision.

enforced_by: test:crates/farhelm-helm/src/tensorlake/tests.rs::every_call_sends_the_documented_request

### R-4FSXC: Path arguments are single segments

enforced_by: test:crates/farhelm-helm/src/tensorlake/tests.rs::every_call_sends_the_documented_request

### R-KGFF1: Lenient replies, bounded polls

Unknown fields are ignored, most fields are optional, and an unknown status decodes as `Unknown`.

Known gap: an unknown snapshot status cannot tell "still working" from a new kind of failure; every poller bounds its
wait for that reason.

enforced_by: test:crates/farhelm-helm/src/tensorlake/tests.rs::replies_decode_leniently, review

### R-BXTG1: Failure classes

Auth is 401 and 403, not found 404, conflict 409, refused 400 and 422.

enforced_by: test:crates/farhelm-helm/src/tensorlake/tests.rs::failures_are_classified_with_the_servers_message,
test:crates/farhelm-helm/src/tensorlake/tests.rs::an_unreachable_server_is_a_transport_failure

### R-CMWQX: Server messages

Keep up to 1024 characters for display. Strip the request URL before formatting a transport cause and clean it like a
server message. Mask the key before truncation, including when the 4 KiB error body limit splits it.

enforced_by: test:crates/farhelm-helm/src/tensorlake/tests.rs::an_echoed_key_is_redacted,
test:crates/farhelm-helm/src/tensorlake/tests.rs::an_unreachable_server_is_a_transport_failure,
test:crates/farhelm-helm/src/tensorlake/http.rs::interrupted_bodies_report_the_read_failure,
test:crates/farhelm-helm/src/tensorlake/tests.rs::successful_sandbox_status_diagnostics_are_cleaned

### R-6ZDNE: The helm tag's derivation

Beyond R-2TZG2 (four lowercase letters or digits, stable for the life of the helm's state): the unit test pins the value
for a fixed namespace.

Why: changing the derivation would rename every helm's sandboxes.

enforced_by: test:crates/farhelm-helm/src/tensorlake/tests.rs::the_helm_tag_is_short_stable_and_pinned

### R-SD2SR: The shared ssh options

Beyond R-2RE4K (the gateway's host key is recorded in a known_hosts file in the helm's state directory): the options
(`crates/farhelm-helm/src/tensorlake/ssh.rs`) are Farhelm's key with `IdentitiesOnly=yes`, `IdentityAgent=none`,
`PubkeyAcceptedKeyTypes=ssh-ed25519` and `PKCS11Provider=none`; `UserKnownHostsFile` in `<state>/tensorlake/known_hosts`
with `GlobalKnownHostsFile=/dev/null`, `HostKeyAlias=sandbox.tensorlake.ai`, `StrictHostKeyChecking=accept-new` and
`UpdateHostKeys=no`; and `ServerAliveInterval=30` with `ServerAliveCountMax=3`.

Why: every sandbox name presents the gateway's one host key, and keepalives must fit inside the gateway's measured 300
to 400 second silent-drop window.

enforced_by: test:crates/farhelm-helm/src/tensorlake/ssh.rs::options_name_farhelms_key_and_known_hosts_and_never_share

### R-2MYDM: Farhelm's key goes first

Beyond R-75P3H (Farhelm's registered ed25519 key is offered first): `IdentityAgent=none` prevents agent-key promotion,
`PubkeyAcceptedKeyTypes=ssh-ed25519` excludes certificates, and `PKCS11Provider=none` prevents a token key from
preceding the file key.

enforced_by: test:crates/farhelm-helm/src/tensorlake/ssh.rs::options_name_farhelms_key_and_known_hosts_and_never_share

### R-VBQB6: The key-type option's spelling

`PubkeyAcceptedKeyTypes` is an alias of `PubkeyAcceptedAlgorithms` on every supported client (R-8VFFN).

enforced_by: review

### R-NZTNQ: Proxy and jump configuration

Beyond R-75P3H (the user's proxy and jump configuration still applies): the Tensorlake options do not reach a ProxyJump
hop's separate ssh child.

enforced_by: review

### R-5K63X: Host connections

Builders and hosts therefore share Farhelm's key, one known-hosts file and one host key alias.

enforced_by: review

### R-R2288: The user's ssh config is read

`-F` is not passed.

Why: a network may need the config's `ProxyCommand`.

enforced_by: review

### R-80YAP: Provisioning's SSH route

The compatibility covers payload uploads too.

enforced_by: review

### R-6Q91W: One-shot ssh for builds

The build's scripts (`crates/farhelm-helm/src/tensorlake/build_script.rs`) run as the sandbox user under `sh -c`,
through the narrow `SandboxShell` trait. Its production implementation runs `ssh` with `ssh_oneshot_args` (the
connection overrides, `BatchMode=yes`, `ControlMaster=no`, `ControlPath=none`).

Why: a builder's name is reused, so a `ControlPersist` master to an earlier builder would carry commands to a terminated
sandbox, where a new channel hangs.

enforced_by: test:crates/farhelm-helm/src/tensorlake/shell.rs::the_script_is_one_quoted_word_after_the_destination,
test:crates/farhelm-helm/src/tensorlake/ssh.rs::options_name_farhelms_key_and_known_hosts_and_never_share

### R-DCCVX: LogLevel=ERROR only for Tensorlake's builder

`LogLevel=ERROR` drops the gateway's login banner from every builder command's stderr.

OpenSSH logs the server's disconnect reason below `ERROR`. Connections to sandbox hosts keep that evidence for
diagnosis. R-SGMFC limits what reaches the user.

enforced_by: review

### R-J5KTT: What makes a row a Tensorlake host

Beyond R-92SCR (provider and place-host are nullable columns; NULL provider means Tensorlake): the row's columns hold
the sandbox's id once a create answers, the recipe's name and the size as recipe-size JSON. The row keeps suspension
metadata separately from the binding (R-5KNES).

enforced_by: test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::a_tensorlake_host_decodes_with_its_binding

### R-9D0C6: The kind CHECK stays

Adds to R-VDPNA (the `tensorlake_sandbox` column keeps its name on disk).

Why: widening the kind CHECK needs a rebuild of `hosts`, which about ten tables cascade-delete from; relaxing a column
CHECK later costs a rebuild too (schema 58).

enforced_by: test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::only_an_ssh_row_can_name_a_sandbox

### R-GHBEP: Rows reserve names

The reserved name is the generated sandbox name: `<prefix><helm tag>-<slug>-<12 lowercase hex>` for newly generated host
(`farhelm-host-`) and session (`farhelm-sess-`, shared with Podman session containers) names, with the readable slug
capped at 32 bytes so the name always fits within Tensorlake's 63-byte limit. Existing host rows and sandboxes with
4-hex suffixes remain valid and recognized by prefix (R-B9R0S).

Why: 12 random hex characters (48 random bits) make a cross-project name collision with an earlier forgotten sandbox
practically impossible while preserving name-based recovery across same-project API key rotation (R-2GEDF).

enforced_by: test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::names_fit_tensorlake_grammar, review

### R-QTTKZ: A failed handoff rolls back

The rollback uses `SandboxDeleted::never_created`.

enforced_by: review

### R-8YH0K: One snapshot builder for every recipe

Adds to R-5NZCP (setup builds or joins the recipe snapshot).

enforced_by: test:crates/farhelm-helm/src/tensorlake/build_tests.rs::ensure_snapshot_joins_a_build_and_then_reuses_it

### R-AM4NQ: Reusing a ready snapshot

enforced_by: test:crates/farhelm-helm/src/tensorlake/build_tests.rs::ensure_snapshot_joins_a_build_and_then_reuses_it,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_snapshot_that_appears_before_setup_starts_its_build_is_used,
review

### R-V9QJ4: Snapshot disk versus host disk

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_joined_build_too_large_for_the_new_disk_is_refused,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::a_rerun_on_a_disk_too_small_for_the_snapshot_says_what_works,
review

### R-GD1VE: When setup builds

Beyond R-RHMWC (an unknown create outcome keeps the host listed until it settles): the rerun probe describes these steps
from local records only.

Why: this keeps reruns of hosts created from old reuse recipes from starting a newly required build.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::rerun_of_an_existing_sandbox_skips_building_even_without_a_recipe_snapshot,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::rerun_does_not_build_while_a_sandbox_is_unsettled_or_recorded_gone

### R-06KMW: Adopting by name needs an outstanding create

Beyond R-2GEDF (an outstanding create whose ID is unknown recovers its sandbox by exact recorded name): that includes
after a lost create response.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::an_unrequested_name_collision_refuses_setup_and_delete_leaves_it_alone,
review

### R-10Y8Q: The ID is recorded before preparation

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::rerun_does_not_build_while_a_sandbox_is_unsettled_or_recorded_gone,
review

### R-5327A: Host create parameters

Beyond R-5NZCP (created at recipe size with the plan's maximum idle timeout and automatic resume off): `timeout_secs: 0`
is the plan's maximum idle timeout.

enforced_by: review

### R-ATE0W: The outstanding create is recorded first

The column holds unix seconds. The same write records the fingerprint of the key that sends the create, in a nullable
`hosts` column, `tensorlake_key_fingerprint` (schema 117). The write that saves the sandbox ID sets it too. NULL means
that the key is unknown, so “not found” settles nothing.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::unresolved_create_blocks_delete_across_restart_until_sandbox_appears,
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::an_unknown_key_is_recorded_by_the_first_answer,
test:crates/farhelm-helm/src/store.rs::schema_117_leaves_the_key_of_existing_sandboxes_unknown

### R-D7QJJ: Settling the outstanding create

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::settled_absence_and_definite_refusal_allow_delete

### R-689P5: Reconciling an ambiguous create

Beyond R-RHMWC (absence settles after 15 minutes, only under the key that sent the create): the window is the snapshot
builder's shared create settle window, and until it passes under that key setup and deletion both refuse without
replacing the outstanding request or forgetting its ownership row.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::unresolved_create_blocks_delete_across_restart_until_sandbox_appears,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::settled_absence_and_definite_refusal_allow_delete,
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::only_the_key_that_sent_a_create_settles_it_as_absent,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::rerun_under_another_key_builds_nothing_and_asks_for_the_first_key

### R-9FJHP: Deletion saves the ID first

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::a_recovered_id_is_saved_before_terminating_so_a_retry_still_sweeps

### R-7X291: Removing a row with neither record

Even an old outstanding create counts until resolved. The missing records permit local removal only (R-SQ526). They
establish nothing about a same-name sandbox (R-YER9T).

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::delete_after_definite_refusal_removes_only_the_entry_with_or_without_a_key,
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::a_pending_create_of_any_age_blocks_keyless_deletion,
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::a_deletion_no_saved_key_can_confirm_keeps_the_host,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::removal_without_a_recorded_id_finds_the_sandbox_by_name, review

### R-01QBK: Masters and the sandbox after the hold

The held actor cannot reopen the closed masters.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::the_rest_removal_deletes_the_sandbox_before_forgetting_the_host,
review

### R-QPNYR: Removal without a saved sandbox id

Beyond R-SQ526 (a row with neither a saved sandbox ID nor an outstanding create is removed without touching any
same-name sandbox): saving the recovered id first means a retry still finds the snapshots after the name stops
resolving. A missing sandbox counts as terminated only once that outstanding create has settled.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::removal_without_a_recorded_id_finds_the_sandbox_by_name,
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::delete_recovers_a_pending_create_after_key_rotation,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::a_recovered_id_is_saved_before_terminating_so_a_retry_still_sweeps

### R-PEHDG: Removing a recorded sandbox

Beyond R-ZSN74 (removal terminates the sandbox and deletes every snapshot taken from it, except a recipe's base,
forgetting the entry only after both succeed): removal polls until Tensorlake reports the sandbox terminated, at most 30
seconds, so a snapshot a suspend was still writing exists before the sweep. It then lists the namespace's snapshots and
keeps those whose `sandbox_id` is the sandbox's. With none, it reads no recipes. Otherwise it claims and deletes them
one at a time (a missing one counts as deleted, since the key is known to reach the sandbox). Taking a claim reads only
the settings of every recipe in the same store call. A snapshot a recipe uses as its base is spared. What counts is its
use when the snapshot's turn comes, not when the user confirmed, so one that a recipe stopped using while the sandbox
shut down is deleted. Why: no recipe needs it any more, and keeping it would leave charges nobody tracks. Settings that
cannot be read stop the removal before that snapshot is claimed, leaving the entry listed although the sandbox is
already terminated. Neither the store's connection nor the claims' own lock is held across a Tensorlake call.

Under a key known to reach the sandbox, every step accepts that its work was already done, so removing again after a
failure finishes the job. Under any other key, a missing sandbox is not confirmed gone (R-ZSN74).

enforced_by: test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::removal_waits_for_termination_before_sweeping,
test:crates/farhelm-helm/src/tensorlake/snapshot_cleanup_tests.rs::each_snapshot_takes_its_turn_with_recipe_saves,
test:crates/farhelm-helm/src/tensorlake/snapshot_cleanup_tests.rs::cleanup_reads_only_the_recipe_columns_its_snapshots_need,
test:crates/farhelm-helm/src/tensorlake/snapshot_cleanup_tests.rs::unreadable_settings_after_the_first_delete_stop_the_rest,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::removal_terminates_then_sweeps_the_sandboxes_snapshots,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::removal_is_idempotent,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::termination_deadline_cuts_off_a_late_status_poll,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::removal_keeps_the_snapshot_a_recipe_uses_as_its_base,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::a_removal_that_cannot_read_the_recipes_deletes_no_snapshot,
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::a_deletion_no_saved_key_can_confirm_keeps_the_host

### R-YER9T: What the proof does not show

Beyond R-SQ526: the proof establishes cleanup of recorded resources, or that no create record exists.

enforced_by: review

### R-1R701: Cleanup before forgetting

Beyond R-XTYXT (sandbox and snapshot cleanup finish before the host and its session entries are forgotten, unless the
user chooses to forget the sandbox): the cleanup is the existing bounded termination and snapshot cleanup, and the actor
is forgotten with the rows.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::failed_session_sandbox_cleanup_stays_visible_for_explicit_retry,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::removal_terminates_then_sweeps_the_sandboxes_snapshots,
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::consent_forgets_only_what_is_still_unconfirmed

### R-4GSEC: No new launch machinery

enforced_by: review

### R-41SEQ: Session sandbox create settings

Beyond R-KGN2Y (a 30-minute idle timeout and automatic resume off): these are the API fields that set them.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::setup_retry_on_a_leftover_session_owned_row_keeps_the_idle_timeout,
review

### R-37YQ5: New hosts start from the prepared snapshot

Adds to R-5NZCP (setup ensures the prepared snapshot).

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::managed_add_uses_preparation_and_rerun_installs_on_the_same_sandbox

### R-1V499: Saved install facts

The column is nullable and read on demand rather than included in the ordinary host view.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::prepared_create_recovers_its_exact_install_facts_after_restart

### R-HMYCS: Saved facts are not coordinates

An actor therefore cannot dial a name collision or an unfinished clone after restart. Recording the sandbox ID keeps
these facts; admission, once the sandbox is Running and answers over SSH, records both coordinates and clears them. A
definite refusal clears them with the pending marker.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::prepared_create_recovers_its_exact_install_facts_after_restart

### R-1CHGN: A create that appears between lookups

enforced_by: review

### R-12MHR: Reruns and Update install as usual

Adds to R-Q9K79 (reruns on existing hosts and Update keep the ordinary install path).

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::managed_add_uses_preparation_and_rerun_installs_on_the_same_sandbox

### R-40V4W: Waiting for SSH on a clone

The wait comes before admitting paths or delivering credentials, and belongs to the admission portion of the debug spawn
timings.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::prepared_clone_waits_for_ssh_before_admission_and_delivery

### R-EGNPH: Credential delivery on a clone

The fresh-window attachment wait establishes the connection.

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::prepared_clone_waits_for_ssh_before_admission_and_delivery,
review

### R-14YW2: The connection is held during preparation

enforced_by: review

### R-ZSA5V: Ordinary preparation

Ordinary preparation starts logind with passwordless sudo and enables linger for the actual login user. Prepared
snapshots include this login-manager and lingering preparation, done before Farhelm's supervisor is installed in the
snapshot; ordinary setup recovery on an existing sandbox still performs it before inspection (R-E4J94).

enforced_by: review

### R-W601X: No dial before admission

Beyond R-DMMTA (Farhelm never connects to a supervisor whose copied state it refused): an initial failure keeps the
explicit hold too, unless setup failed because the sandbox was suspended or suspending. Then the hold is released so
that status checks can follow the sandbox. A Suspend or Resume by the user also ends it. A host without both coordinates
is checked only if it has a saved sandbox ID or an outstanding create, and is never dialed, whatever the answer (this
wins over R-7KD19 and R-Z8CBT). Suspending and suspended show as on any sandbox. A saved sandbox that is gone, asked
with a key known to reach it, keeps the advice to delete the host. “Not found” under any other key says to save the key
it was created with or delete the host. Every other answer, or none, says to run setup again.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::ordinary_ssh_convergence_requires_tensorlake_install_admission,
test:crates/farhelm-helm/src/manager.rs::an_unfinished_sandbox_shows_its_suspension_and_is_never_dialed,
test:crates/farhelm-helm/src/manager.rs::an_unfinished_sandbox_is_asked_about_only_with_a_record_of_it,
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::a_rerun_that_finds_the_sandbox_suspending_lets_hosts_follow_it,
test:crates/farhelm-helm/src/tensorlake/hosts_key_tests.rs::a_sandbox_out_of_sight_stays_uncertain, review

### R-HTK3H: Ordinary paths refuse unfinished rows

The recheck inside the store means a probe or plan started before the sandbox row existed cannot adopt copied state
later.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::ordinary_ssh_convergence_requires_tensorlake_install_admission

### R-VJ73V: The explicit admission write

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::ordinary_ssh_convergence_requires_tensorlake_install_admission

### R-YZ5FS: A status check before each attempt

Beyond R-5BZGG (a host asks Tensorlake whether its sandbox runs before each attempt): the check goes through a provider
implementation the manager owns.

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_running_sandbox_is_dialed_and_not_checked_while_connected,
review

### R-7KD19: What each status does

For R-EGQGR the actor publishes `suspended` on Suspended or resume-failed. On Suspending it publishes
`EnvironmentChanging` with the observation time and `requested_at: None` (R-43KJ4). Both cases skip the dial and recheck
on the re-probe cadence. On first entry the actor runs `ssh -O exit` on both of the host's shared masters (5 seconds
each, best effort).

A starting, snapshotting or unknown status fails the attempt so the ladder retries. A terminated sandbox, or one missing
under a key known to reach it, fails it with the advice to delete the host.

An existing ownership refusal survives these non-dialing outcomes (R-QPEP8). The actor waits for user action (R-Y54PP).
On an explicit Retry that finds Suspending, it keeps the first observation time on the refusal (R-43KJ4) and releases
both shared masters again. A later check with a different result clears that observation. Confirmed suspension still
leaves the refusal in place.

Why: a shared master survives the suspension and a new session on it hangs.

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_suspended_sandbox_is_never_dialed_and_resumes_by_itself,
test:crates/farhelm-helm/src/manager.rs::a_suspending_sandbox_waits_for_confirmation_or_running,
test:crates/farhelm-helm/src/manager.rs::a_deleted_sandbox_is_unreachable_with_the_remedy,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::tensorlake_status_translation_preserves_every_state

### R-Z8CBT: Dial anyway, and say why

Beyond R-MB905 (when Tensorlake cannot settle the status, Farhelm dials anyway): the reason is added to a failed dial's
text.

Why: the gateway refuses a new connection to a suspended sandbox promptly, while refusing to dial would cut off every
running sandbox whenever the key is cleared or the API is down.

enforced_by: test:crates/farhelm-helm/src/manager.rs::an_unanswered_status_check_dials_anyway

### R-W1SVV: No API traffic while connected

Beyond R-5BZGG (never while connected): a suspended host costs one call per 45-second re-probe.

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_running_sandbox_is_dialed_and_not_checked_while_connected,
test:crates/farhelm-helm/src/manager.rs::a_suspended_sandbox_is_never_dialed_and_resumes_by_itself

### R-A45XP: The suspension snapshot

A saved completion time may have an unknown cause. A suspension seen only by the actor has no saved pair (R-5KNES).

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_suspended_sandbox_is_never_dialed_and_resumes_by_itself

### R-YYZ4M: Running retires older attribution

enforced_by: test:crates/farhelm-helm/src/manager.rs::a_suspended_sandbox_is_never_dialed_and_resumes_by_itself

### R-2VHQK: Clearing the stored suspension time and cause

The snapshot can exclude both fields even when a write fails or a registry read is stale.

enforced_by: review

### R-3R5N9: Lifecycle actions take the provisioning lock

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_suspend_holds_routing_and_excludes_removal,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_refusal_releases_the_hold_and_busy_hosts_do_not_mutate

### R-F94XZ: Recovering an ID for a lifecycle action

Beyond R-8HXRD (an ID resolved by name is saved before either action is sent): the write happens even when the sandbox
is already in the requested state. Mutation and confirmation use the saved ID. A failed write leaves the sandbox
untouched.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_uses_the_recovered_sandbox_id_before_mutating_and_on_retry,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_records_recovered_id_even_if_the_sandbox_is_already_at_target,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_sends_no_mutation_if_recovered_id_cannot_be_saved

### R-9SD4Y: The ID write outlives the deadline

The same provider deadline covers the initial lookup, the mutation and the confirmation polls. If that deadline passes
during the write, the recovered ID stays saved.

Why: cancelling the await can leave SQLite writing after the lock is released.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_keeps_the_lock_through_identity_write_past_provider_deadline

### R-4ZTEA: A real resume starts the connection over

Beyond R-5A7X4 (repeating Resume on a running, connected sandbox keeps its connections): an actual resume does this even
if the actor has not yet detected an external suspension.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_resume_replaces_a_pre_suspension_connected_actor

### R-DMR7M: Failures release the hold

enforced_by:
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_refusal_releases_the_hold_and_busy_hosts_do_not_mutate,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_outcomes_before_and_after_the_reply_bound_in_each_direction

### R-64JQC: Which attribution is kept

A suspension already underway or confirmed after a conflict does not establish who requested it. A lifecycle check that
finds Running or Suspending rules out carrying over a previous pause. Otherwise the shared path checks the saved pair
against the actor's latest Running observation after parking it (R-5KNES).

enforced_by: test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_does_not_claim_a_concurrent_suspension,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_suspend_after_failed_resume_keeps_the_diagnosis_and_attribution,
test:crates/farhelm-helm/src/manager.rs::an_unattributed_suspend_keeps_its_observation_across_the_recheck,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::lifecycle_suspend_resume_preserves_the_host_and_is_idempotent,
review

### R-GDY2D: Tunnels during a lifecycle hold

enforced_by: review

### R-0KZF5: One build per recipe

Beyond R-045QW (one build per recipe; a second click joins it): `RecipeBuilds` is the registry.

enforced_by: test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_second_start_joins_the_running_build

### R-MRC22: The recipe state records everything billed

`build_started_at` is written before any billed work. For each recorded sandbox and snapshot it also records the
fingerprint of a key known to reach it, and for each pending create that of the key that sent it, for as long as the
entry is recorded. None means that the key is unknown. Machines and pending creates that were set aside are part of the
record, and count as awaiting cleanup.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::the_store_refuses_to_forget_a_recipe_with_billed_resources,
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::a_machine_of_unknown_key_is_settled_by_the_first_answer,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::every_preparation_ownership_record_requires_cleanup, review

### R-TR650: The builder's pending create

Why: a terminated sandbox stops answering to its name, and its snapshots are attributable only by its source ID.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_failed_builder_record_leaves_the_builder_for_reconciliation,
review

### R-7VB51: The create and its record are not cancellable

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_delete_during_a_create_waits_for_its_answer_and_cleans_up

### R-1XNN0: An ambiguous builder create

An answer that is not a refusal (a transport failure, a reply that does not decode, a server error) leaves the outcome
open. A pending record that stays counts as awaiting cleanup.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::an_unreadable_create_reply_adopts_the_builder_by_name,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::an_unresolved_create_is_resolved_by_name_at_delete,
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::a_create_set_aside_is_found_only_by_its_own_key

### R-BXWM2: Reconciliation order

Reconciliation is shared by the next build's cleaning step and the recipe's deletion. The recipe's deletion sets nothing
aside. Later builds and the deletion try the set-aside entries again.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::recovery_sweeps_a_recorded_builder_and_keeps_recorded_snapshots,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_leftover_found_only_by_name_is_swept_before_the_create,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_builder_found_by_name_is_recorded_before_it_is_terminated,
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::a_leftover_of_another_account_is_set_aside_and_deleted_later

### R-HEJ53: Only a saved ID or a pending create is ownership

Beyond R-EVWJS (an unrelated sandbox at the build name is left alone): neither an interrupted build start nor the
current build's own start authorizes adopting a different sandbox by name. The normal name-free wait refuses a new build
if the name stays occupied. A set-aside pending create is looked up by name only under the key that sent it. While an
entry for the same role is set aside, that holds for the recipe's own pending create too, because the fixed build name
can belong to either machine.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_new_build_leaves_an_unrequested_same_name_sandbox_untouched,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::deleting_an_interrupted_start_leaves_an_unrequested_builder_untouched,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::sweeping_a_saved_builder_does_not_adopt_a_different_name_occupant,
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::a_create_set_aside_is_found_only_by_its_own_key,
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::a_machine_of_the_same_name_does_not_settle_another_keys_create

### R-2665F: Snapshot records move together

The old snapshot moves to `retired_snapshots` in the write that records the new one.

Keep both current snapshots protected while cleaning machines and obsolete resources and checking whether consent is
needed. If deletion stops, restore the surviving current records with their original metadata and key evidence in the
same write that removes their IDs from retirement. A prepared snapshot whose matching built source is gone stays
retired. After a lost deletion reply, check Tensorlake before deciding whether the snapshot is gone or usable. An
inconclusive check must preserve enough evidence to settle the outcome later.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_rebuild_deletes_the_old_snapshot_only_after_recording_the_new_one,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_retired_snapshot_that_cannot_be_deleted_stays_listed_and_is_retried,
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::a_retired_snapshot_goes_only_with_a_key_that_reaches_it,
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::deleting_a_recipe_offers_everything_unconfirmed_at_once,
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::a_deleted_snapshot_does_not_come_back_with_the_question,
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::mixed_access_keeps_the_reachable_built_snapshot,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::a_refused_snapshot_delete_keeps_every_survivor_usable,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::a_lost_delete_reply_is_checked_before_a_failed_rebuild,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::an_inconclusive_delete_stays_protected_until_rechecked,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::a_failed_write_after_delete_cannot_revive_a_snapshot

### R-B0VDK: Build steps

Beyond R-ZK4YA (the builder is `farhelm-build-<helm tag>-<recipe>` from the recipe's base and size): the steps are

- **cleaning**: reconcile, which gives a recorded leftover builder at most 30 seconds to terminate (R-D6B9J), retry
  retired deletions, retry the machines set aside (R-BXWM2) with the same 30 seconds for each, wait up to two minutes
  for the builder name to be free;
- **creating**: the recipe's image or snapshot base, with Tensorlake Ubuntu resolved through the one
  `tensorlake/ubuntu-systemd` constant; the recipe's CPUs, memory and disk; a 900-second idle timeout; `auto_resume`
  off; progress says meanwhile that Tensorlake may take several minutes when busy;
- **starting**: poll every 2 s for up to 15 minutes, noting that the wait can take several minutes when busy and keeping
  any pending reason for the timeout message alongside any last poll error (R-1T7K3); terminated fails with Tensorlake's
  reason and any separate error details. Known capacity codes appear in plain words. Snapshot preparation uses the same
  wait wording; the creation of a host's or session's sandbox words the pending reason, termination reason and timeout
  the same way (R-XVXMX says what a launch shows meanwhile);
- **connecting and checking the base** (`Connecting`, step 4 of 9);
- **packages**: `dpkg --configure -a` non-interactively through `sudo -n` first, retrying frontend or database lock
  contention for up to 600 one-second waits and reporting other repair failures immediately; then `apt-get update` and
  `apt-get install ca-certificates curl gh <packages>` through
  `sudo -n env DEBIAN_FRONTEND=noninteractive NEEDRESTART_MODE=a`, with `DPkg::Lock::Timeout=600` and
  `confdef`/`confold`, each package shell-quoted;
- **Claude Code**, **Codex**;
- **snapshotting**: `filesystem`, polled until `completed`, not merely `local_ready`, for up to 30 minutes; `failed`
  fails the build;
- **finishing**.

Why: the 900-second idle timeout makes a builder a crashed helm left suspend and stop billing for compute.

enforced_by: test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::creation_progress_follows_the_wait_through_ssh,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::a_start_timeout_uses_the_last_answer_even_if_later_checks_fail,
test:crates/farhelm-helm/src/tensorlake/hosts_tests.rs::a_terminated_start_keeps_the_reason_and_details,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_build_waiter_sees_the_busy_note_but_no_superseded_reason,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_terminated_builder_keeps_the_reason_and_details,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_failed_last_read_keeps_the_reason_the_builder_is_pending,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::a_failed_last_read_keeps_the_reason_the_preparer_is_pending,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::a_terminated_preparer_keeps_the_reason_and_details,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::a_preparation_name_clash_names_the_blocking_sandbox,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_build_records_its_snapshot_and_leaves_nothing_else_billing,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_failed_snapshot_fails_the_build,
test:crates/farhelm-helm/src/tensorlake/build_script.rs::packages_are_quoted_after_the_base_packages,
test:crates/farhelm-helm/src/tensorlake/build_script.rs::package_children_inherit_exact_proxies_through_named_sudo_preservation,
review

### R-D6B9J: Sweeping a builder

Sweeping lists every snapshot and keeps those whose `sandbox_id` is the builder's. With none, it checks no recipe for
bases or recorded snapshots. Otherwise each is claimed as in R-PEHDG, except that the claim also reads every recipe's
build state and spares the snapshots recorded as current there. The sweep's own recipe is still read and rewritten to
settle its record.

The wait lasts at most 30 seconds, as for a host (R-PEHDG), so that a snapshot a suspend was still writing exists before
the sweep. A leftover machine in the recipe's own place that is still terminating then fails the build or preparation
that was cleaning it up; one set aside (R-BXWM2) stays recorded and does not. A recipe's deletion allows less: 15
seconds for the whole sweep of all its machines together, set-aside ones and snapshot deletions included, so that its
reason can arrive within the reply bound (R-KF51V).

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::builder_cleanup_keeps_a_base_on_success_and_failure,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_builder_sweep_continues_after_failure_and_deletes_retired_snapshots,
test:crates/farhelm-helm/src/tensorlake/snapshot_cleanup_tests.rs::each_snapshot_takes_its_turn_with_recipe_saves,
test:crates/farhelm-helm/src/tensorlake/snapshot_cleanup_tests.rs::cleanup_reads_only_the_recipe_columns_its_snapshots_need,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::recovery_sweeps_a_recorded_builder_and_keeps_recorded_snapshots,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::a_sweep_waits_for_a_snapshot_that_appears_at_termination,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::a_machine_that_never_terminates_stays_recorded,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::a_delete_says_why_a_machine_is_left_within_its_reply_bound

### R-DKE2D: After a failed step

R-ZT96Z (a failed build keeps the previous snapshot and deletes its builder and the builder's snapshots, except a
recipe's base) assumes a recorded builder ID. A builder whose ID could not be recorded is left running under the pending
create, for the next build or the delete to find by name and record before terminating it. The failure is recorded with
its step.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::builder_cleanup_keeps_a_base_on_success_and_failure,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_failed_step_cleans_up_and_keeps_the_previous_snapshot,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_failed_builder_record_leaves_the_builder_for_reconciliation,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::a_machine_that_never_terminates_stays_recorded

### R-3C4T1: Deleting a recipe

Marking it as being deleted means no build may start.

enforced_by: test:crates/farhelm-helm/src/tensorlake/build_tests.rs::deleting_during_a_build_cancels_it_and_cleans_up,
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::consent_covers_only_what_the_question_named

### R-A4JWA: Cooperative cancellation

Everything a cancelled build created is therefore recorded before the delete reads the state.

enforced_by: test:crates/farhelm-helm/src/tensorlake/build_tests.rs::deleting_during_a_build_cancels_it_and_cleans_up,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_delete_during_a_create_waits_for_its_answer_and_cleans_up,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::cancelling_a_build_does_not_wait_for_its_failing_reads

### R-K9DPW: Bounded script output

The ssh child runs in its own process group and is captured through provisioning's bounded `capture_child`, which fails
past 64 KiB of output. So every script logs to `/var/tmp/farhelm-build-<step>.log` on the sandbox and sends back only
the log's last 8 KiB on failure; the helm keeps the last 12 lines, at most 2000 characters, stripped of
presentation-unsafe characters.

enforced_by: test:crates/farhelm-helm/src/tensorlake/shell.rs::stdout_reports_its_last_line_and_stderr_keeps_its_tail,
test:crates/farhelm-helm/src/tensorlake/build_script.rs::every_script_parses_and_logs_to_its_own_file

### R-WAK93: Refused key versus unreachable

Why: sshd can lag the sandbox's running state.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_refused_key_fails_at_once_with_the_registration_hint,
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::the_first_connection_is_retried_while_sshd_comes_up,
test:crates/farhelm-helm/src/tensorlake/ssh.rs::ssh_failures_are_classified_by_status_and_message

### R-6VAHC: The readiness check

Beyond R-ZK4YA (a build stops at the first missing base requirement): the readiness script refuses a PID 1 other than
systemd, polls `systemctl is-system-running` every 2 seconds for up to 180 until it says `running` or `degraded`, and
requires passwordless `sudo -n`, apt, bash, curl and git before any installation. The message naming the first missing
requirement is reported through the existing build failure line.

Why: right after boot `systemctl is-system-running` answers nothing, even with `--wait`.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_script.rs::readiness_names_the_container_or_sandbox_that_failed,
test:crates/farhelm-helm/src/tensorlake/build_script.rs::readiness_requires_systemd_and_preparation_empties_the_machine_id,
test:crates/farhelm-helm/src/tensorlake/build_script.rs::readiness_refuses_the_first_missing_requirement

### R-1VBDR: Agent installers

Beyond R-ZK4YA (official installers, downloaded completely over HTTPS, linked onto every default PATH): each agent
script downloads its installer with `curl --proto '=https' --tlsv1.2 -fsSL` into a file and runs that file (`bash` for
https://claude.ai/install.sh, `CODEX_NON_INTERACTIVE=1 sh` for https://chatgpt.com/codex/install.sh), finds the command
with `~/.local/bin` first on `PATH`, symlinks it into `/usr/local/bin`, and prints the bare command's `--version`, which
the build records.

Why: `/usr/local/bin` is on the default `PATH` of non-login ssh commands and the systemd user manager alike, and a
symlink follows the agent's updater when it re-points its own entry.

enforced_by: test:crates/farhelm-helm/src/tensorlake/build_script.rs::agents_come_from_downloaded_official_installers

### R-4SB1Y: The final script

Beyond R-ZK4YA: `/etc/machine-id` is truncated to empty, not deleted, so each clone generates its own ID at boot.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_script.rs::readiness_requires_systemd_and_preparation_empties_the_machine_id

### R-WFW31: Installation belongs to preparation

enforced_by: review

### R-PXP5W: Preparation is its own task

The ownership records in `RecipeState` are the preparer ID, pending-create time, start and failure, together with the
key fingerprints and set-aside entries of R-MRC22.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::concurrent_consumers_join_and_fresh_reuse_creates_nothing,
review

### R-H5J19: Nothing starts a preparation but a consumer

Adds to R-N4FQN (there is no Prepare button or background renewal).

enforced_by: review

### R-QHE1M: When preparation may build its source

Losing the source during a session launch does not authorize a build (R-8N38Y).

enforced_by:
test:crates/farhelm-helm/src/provisioning/tensorlake_add_tests.rs::recipe_session_preflight_never_builds_a_missing_software_snapshot,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::concurrent_consumers_join_and_fresh_reuse_creates_nothing,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::rebuilding_during_installation_rechecks_the_prepared_source

### R-511R5: Preparation records its real lineage

enforced_by:
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::rebuilding_during_installation_rechecks_the_prepared_source

### R-YTD20: The prepared record

The record holds its ID, preparation time, Farhelm build version, source built-snapshot ID, source disk size and
installation facts (home, absolute binary and state paths, installed version).

enforced_by: review

### R-9GKG8: Staleness

Beyond R-R00XY (stale after strictly more than 86,400 seconds, another Farhelm version, or a rebuilt source): the
display precedence when several apply is version, source, age.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::freshness_has_exactly_three_reasons_and_a_strict_age_boundary

### R-8G4EZ: No other invalidation

enforced_by:
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::freshness_has_exactly_three_reasons_and_a_strict_age_boundary

### R-G4ZPP: The preparer sandbox

Beyond R-B3VGA: the disk is the built snapshot's recorded disk, the 15-minute idle timeout is `timeout_secs: 900`, and
the create sets `auto_resume: false`.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::preparation_uses_source_disk_and_replacement_retains_current_snapshots,
review

### R-301NF: The preparer's ownership records

Only its own pending-create marker permits name recovery, observed IDs are saved before further work, the create and
durable writes are not cancelled, and absence settles only after the shared 15-minute window and under the key that sent
the create.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::interrupted_preparation_requires_pending_create_for_name_recovery,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::delete_waits_for_preparer_create_and_durable_record,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::pending_preparation_absence_waits_for_the_settle_boundary,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::failed_preparer_record_leaves_pending_ownership_for_delete,
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::a_create_set_aside_is_found_only_by_its_own_key

### R-TDXFR: A prepared snapshot counts once Completed

Beyond R-E4J94 (preparation takes a second filesystem snapshot on top of the built one): the engine polls that snapshot
until Tensorlake reports it Completed; LocalReady alone does not count.

enforced_by: review

### R-NX86K: Protected snapshot IDs

enforced_by:
test:crates/farhelm-helm/src/tensorlake/build_tests.rs::a_builder_sweep_continues_after_failure_and_deletes_retired_snapshots,
test:crates/farhelm-helm/src/environment/recipes_tests.rs::a_claimed_retired_snapshot_still_names_its_owner,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::prepared_snapshot_is_protected_by_sweeps_and_owned_base_refusal

### R-RKA57: Publishing a prepared snapshot

Adds to R-TE2SD (preparation records the new snapshot before retiring and deleting its predecessor).

enforced_by:
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::preparation_uses_source_disk_and_replacement_retains_current_snapshots

### R-CBBM5: Preparer cleanup

Beyond R-TE2SD (preparation terminates its preparer and deletes its other snapshots, except a recipe's base), cleanup
also retries retired deletions.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::preparer_cleanup_keeps_a_base_on_success_and_failure,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::every_preparation_ownership_record_requires_cleanup,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::a_sweep_waits_for_a_snapshot_that_appears_at_termination,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::a_machine_that_never_terminates_stays_recorded, review

### R-TBEXT: Deleting a recipe with a preparation

Beyond R-YT976 (recipe deletion cancels and cleans both build and preparation): deletion marks the recipe deleting
first, and the store forgets the row last.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::recipe_deletion_cancels_preparation_and_cleans_both_roles,
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::cancelling_a_preparation_does_not_wait_for_its_failing_reads,
test:crates/farhelm-helm/src/tensorlake/build_key_tests.rs::deleting_a_recipe_offers_everything_unconfirmed_at_once

### R-2AHN9: Source exclusion

Installation and supervisor attachment run outside the exclusion.

enforced_by:
test:crates/farhelm-helm/src/tensorlake/prepared_tests.rs::source_use_excludes_build_publication_and_retirement

### R-7VEFW: Releasing the mutex before waiting

Why: waiting while holding it would deadlock on the mutex.

enforced_by: review

### R-F9S5B: The mutex is not durable

Known gap: it is not a durable dependency registry. Ownership recovery stays durable independently of the mutex.

enforced_by: review
