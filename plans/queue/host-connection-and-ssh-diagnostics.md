# Clarify host refusals, version-mismatch advice, local-supervisor state, and SSH diagnostics

**Executor effort:** Medium — 10 focused diagnostic and wording fixes across three bite-sized PRs touching helm host
refusals, version-skew/duplicate/local-supervisor display, and SSH/Tailscale/dropped-connection diagnostics, with
targeted unit and GUI tests, one manifest fix, and six routine feature-level spec updates.

**Dependencies:** Wait for `host-ssh-error-clarity.md`, `hosts-panel-provisioning.md`, and `session-errors-and-retry.md`
to land on `main` first (`(after host-ssh-error-clarity.md, hosts-panel-provisioning.md, session-errors-and-retry.md)`):

- `host-ssh-error-clarity.md` introduces unquoted display escaping on `last_error`, rewrites `sessions::refusal_text`,
  defines the dial-time update-eligibility check on `HostRow`, and adds the `Farhelm not running` (`Tone::Attention`,
  `Indicator::Missing`) stopped-host treatment in Hosts, the attention list, and the unavailable session card that this
  plan aligns the local no-supervisor state and version-skew refusals with.
- `hosts-panel-provisioning.md` edits `crates/farhelm-helm/src/provisioning/service.rs` and already replaces the
  `"ADD used it as-is"` wording in `finish_use_as_is` and `resolve_failed_add_discovery`; this plan resolves the
  remaining internal-word refusals in provisioning and avoids rebase churn on `service.rs`.
- `session-errors-and-retry.md` rewords `crates/gui/farhelm-gui/src/session_list/status.rs::cause` for the local
  no-supervisor state to `"Local supervisor not running"`, edits `session_pane/unavailable.rs` and `R-08DR0` (adding
  **Try now** and excluding local no-supervisor hosts from it), and updates `ActorStatus` / `HostActor::run` in
  `crates/farhelm-helm/src/manager.rs`. This plan keeps that `status::cause` wording and builds its `R-08DR0` edit on
  top of both `host-ssh-error-clarity.md` and `session-errors-and-retry.md`.

## Project identity and checkout check

This plan targets GitHub repository `scode/farhelm`. Run it inside the nearest Git worktree or Jujutsu workspace
containing your working directory (a `.git` file counts as well as a `.git` or `.jj` directory; never fall back to an
enclosing checkout if the nearest one fails). Before running the resume protocol or writing anything — the working log
included — verify that at least one remote of that nearest checkout points at `scode/farhelm` (comparing host, owner,
and repository name across SSH and HTTPS forms, with or without `.git`). If it does not, stop immediately, write
nothing, and report that this goal must start from a checkout of `scode/farhelm`.

Every repository path in this file is relative to the root of the checkout the executing session runs in.

## Resume protocol

Right after confirming the checkout, resolve this plan's working log by running
`cargo xtask records path plan/host-connection-and-ssh-diagnostics` from the checkout root
(`plans/.agents/outside-files.md`, "Files outside the repository"): `log.md` in the directory that command prints is the
working log, and `notes/` beside it holds artifacts for later claimers.

Invoke the `agent-resumeable` skill anchored at that resolved `log.md` path. If `log.md` already exists or open
`plan/host-connection-and-ssh-diagnostics/*` PRs exist on GitHub, read the entire working log, the open PRs, and any
`## Decisions` entries on this plan file, cross-check against GitHub and VCS state (GitHub is authoritative for what was
pushed), and resume from where the previous session left off per `plans/.agents/executing.md`, "Executing one plan",
step 7. If neither `log.md` nor open plan PRs exist, this is a fresh start. Push records before every GitHub-mutating
step per `plans/.agents/outside-files.md`, "When records are pushed", and `plans/.agents/executing.md`, "Executing one
plan", step 9.

## Execution mode

Explicit **no-workhorse** mode.

- Do not send any unit of your own decomposition to a weaker model or lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when this run starts, this explicit no-workhorse choice is the instruction to stop it before
  continuing.
- Same-model, same-effort sub-agents are allowed and worth considering when independent work can finish sooner without
  costing quality, at your judgment. Concurrent writers that might conflict may run in separate Git worktrees or jj
  workspaces whose results you merge back; you still own the `jjstack` stack and every PR. Launch native sub-agents with
  explicit model and effort where supported, and use `$scode-harness-shellout` when a demanded model is not available as
  a native sub-agent type.
- The per-PR review gate keeps the exact model, effort, and charter demanded under `## Review gate` below
  (`gpt-6.3-astra` at `medium` reasoning effort, no skill), and any scope reassessment runs at your own model and
  effort.
- Every sub-agent required by `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads of Blocked
  questions and reports, the step 11 whole-stack spec-compliance review, and the step 11 holistic user-facing text
  review on `gemini-4-neon` at `high` effort via Antigravity) is exempt from any delegation restriction and is never
  routed through galaxy-brain.

## Resource watchdog

Start the `scode-build-goal` resource watchdog immediately after the resume protocol and before any delegation, and keep
it running for the rest of the run. Never write a custom watchdog.

- **Script and status file:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Put the status file at `farhelm-plan-host-connection-and-ssh-diagnostics-watchdog.json` in the parent
  directory of the executing checkout, derived per `scode-build-goal`, "Placing the files" (walk up from `$PWD` to the
  outermost `.git`/`.jj` checkout without resolving symlinks and ignoring a home-directory dotfiles checkout, then take
  its parent directory) — never inside the `plan/host-connection-and-ssh-diagnostics` record directory
  (`plans/.agents/outside-files.md`, "Files outside the repository").
- **Watched paths and thresholds:** Pass `--path` to `sample` for the executing checkout root, the user's home
  directory, the system temporary directory, the directory holding the watchdog status file, your session's scratch
  directory (`AGENTS.md`, "Agent scratch space"), and any worktree or build directory created on another filesystem
  (restart the sampler with it added; a removed path is measured at its nearest existing parent). Sample every 60
  seconds using the script's default alert levels (a filesystem under 5 GiB free, or under a quarter of its size for
  filesystems smaller than 20 GiB, or under 10% free while also under 20 GiB; memory, including any cgroup limit, under
  10% available while also under 4 GiB).
- **Verification:** Once per session before starting the real monitors, prove the delivery mechanism on throwaway status
  files in your scratch directory with `--interval 5`: confirm a `--synthetic-alert` sampler delivers `ALERT`, killing a
  sampler via the `pid` in its status file reports an exit, and a `--stall-after 2` sampler watched by an observer armed
  first delivers `STALE` within two sample intervals. Stop the throwaway runs afterwards.
- **Claude Code:** Run `watchdog observe --status <file>` under one Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
  Keep them in step: whenever either is re-armed or restarted, stop the other, arm observer first then sampler, and run
  `watchdog check --status <file>`. An expiry notice is routine; a monitor exit is a monitoring failure.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first and then
  `watchdog sample --status <file> --path <dir>...` as two separate `skillette-codex-wake-on-exit` runs (load
  `skillette` and follow that entry), then run `watchdog check --status <file>`. On exit 10, acknowledge and arm a fresh
  observer; after `STALE`, also stop the hung sampler with `wake-on-exit stop`, act on any alert in its `stdout.log`,
  arm a new sampler, and run `watchdog check --status <file>`. Stop your own runs only through their handles.
  (`codex exec` uses the fallback below.)
- **Acting on alerts and failures:** Treat `ALERT`, `WORSE`, or a failing `check` as an instruction to stop launching
  new sub-agents, remove run-owned worktrees and build caches, wait for or stop the sub-agent most likely responsible,
  and resume launches only once `check` passes again. On `STALE`, `ERROR`, a monitor exit, or an unreadable source,
  pause launches until monitoring is restored and `check` passes (stopping any hung sampler first so two never write the
  same status file). Log unrecoverable shortages or repeated monitor failures as blockers. Run
  `watchdog check --status <file>` before every new workload launch and at natural boundaries.
- **Fallback and lifecycle:** If the harness has neither mechanism or verification fails, record that in `log.md`, run
  `watchdog sample` as a plain background process, and rely on `watchdog check` before launches and at boundaries (never
  poll on a timer or lengthen the sampling interval). Without `deno`, there is no watchdog and launches stay paused
  until `deno` is available. Record monitor handles, watched paths, and delivery mechanism in `log.md` and handoff
  notes. If the status file's heartbeat is still fresh when a session starts, stop the earlier session's monitors before
  starting yours and run `check` before the first launch on resume. Stop owned monitors when the run closes
  (`plans/.agents/executing.md`, "Executing one plan", step 12).

## Goal and acceptance criteria

Replace internal host numbers, raw Rust `Debug` values, internal planning jargon, manual-update wording, noisy
local-supervisor socket dumps, and missing SSH/Tailscale/disconnect context with clear, actionable messages across the
helm and desktop GUI.

This plan resolves ten verified open findings from `efforts/user-experience-tweaks/`:

1. **Adding a known machine names the existing host (`add-known-machine-refused-by-number.md`):**
   - In `crates/farhelm-helm/src/store.rs`, add one small transaction helper (matching `new_entry_conflict` and
     `update_alias`) that queries an owner row's name columns (`kind`, `destination`, `alias`, `tensorlake_sandbox`,
     `environment_provider`) and resolves its display label via `crate::aggregate::host_display_name` (honoring
     `R-SD8RV` so an aliased host never leaks its raw SSH destination) together with its `HostKind` and whether it is an
     unaliased local host.
   - Format the rival owner label by host kind (never by comparing display text): when the owner is an unaliased
     `HostKind::Local`, render `the computer Farhelm runs on` (unquoted, avoiding `"this machine"` ambiguity); otherwise
     render `"{owner_name}"` (quoted display name).
   - Carry that resolved owner label and `HostKind` on `HostStoreError::IdentityClaimedBeforeRegistration` (keeping
     `owner: HostId` and `identity: String` fields intact for typed downcasts and tests), and format a plain refusal
     that does not claim the two entries are the same machine (since cloned disk images can also share a host ID) and
     respects `owner_kind`:
     - when `owner_kind.destination_is_editable()`:
       `The machine you are adding reports the same host ID as {owner}, which is already in your list. Use that host, or change its SSH destination in Host settings.`
     - otherwise (local machine, sandbox, or container):
       `The machine you are adding reports the same host ID as {owner}, which is already in your list. Use that host instead.`

2. **Host store and manager refusals never leak internal host numbers or `Option` debug text
   (`host-refusals-use-internal-numbers.md`, `host-refusals-number-hosts.md`):**
   - In `HostStoreError` (`crates/farhelm-helm/src/store.rs`), keep the typed fields for downcasting and tests while
     rewriting user-facing `Display` strings to say `"this host"` (or the rival entry's formatted owner label) with no
     `host <n>` and no `Some("...")` / `None` Debug formatting:
     - `HostNotFound`: `"This host is no longer in your list."`
     - `SshModeChanged`: `"This host's Tailscale setting changed. Try again."`
     - `TensorlakeSetupRequired`: `"This host needs initial Tensorlake setup. Run setup again from its row in Hosts."`
     - `SandboxNotDeleted`: `"This host belongs to a sandbox or container. Delete that first."`
     - `IdentityMismatch`:
       `"This host's ID doesn't match the one Farhelm has on record, so nothing was changed. Check this host in Hosts."`
       (truthful for every caller, including probes in `register_probed_ssh_host_with_mode` and local first contact in
       `provisioning/service.rs`, not only compare-and-swap adoption).
     - `IdentityClaimed`: resolve the rival owner label (same `host_display_name` + unaliased-local formatting by
       `HostKind` as item 1, honoring `R-SD8RV`) at all three construction sites:
       1. `store.rs::register_probed_ssh_host_with_mode` (via the transaction helper),
       2. `store.rs::adopt_identity` (via the transaction helper), and
       3. `provisioning/service.rs` (`ProbeRegistration::Local` arm on `FirstContactOutcome::Collision { owner }`,
          resolving from `list_hosts()` or carrying the owner label on `FirstContactOutcome::Collision`). Format one
          neutral sentence that claims no more than is known (honoring `R-JWFRY`, never advising removing or choosing
          between entries where neither can be removed, since a refused adoption turns the row into a `Duplicate` whose
          own remedy gives kind-correct advice per `R-K156Q`):
          `"This host reports the same host ID as {owner}, which is already in your list, so nothing was changed."`
     - `StaleAttempt`: `"This host's settings changed while this action was in progress. Try again."`
   - In `ManagerError` (`crates/farhelm-helm/src/manager.rs`), rewrite `Display` strings with no `host <n>` and no
     internal kebab-case `phase` tokens:
     - `NoSuchHost`: `"This host is no longer in your list."`
     - `NotAwaitingAdoption`: `"This host is no longer waiting for an identity decision; there is nothing to adopt."`
     - `AdoptionSuperseded`:
       `"This host now reports a different host ID than the one you approved, so nothing was adopted. Check Hosts and try again."`
       (leaving both raw IDs out of `Display` while keeping `reported` and `approved` fields for downcasts/tests, since
       Hosts already shows both using `HostText::identity` with visible spaces per `R-ZTSHZ`).
     - `TakeoverSuperseded`: `"This host is no longer waiting for Take over. Check its current state in Hosts."`
   - In `ConnectionManager::adopt` (`crates/farhelm-helm/src/manager.rs`), remove the
     `.with_context(|| format!("adopting host {host}'s new identity"))` wrapper (`return Err(error)`), because the store
     already adds its own context to non-refusal errors and `HostStoreError` refusals surface cleanly on their own.
   - Update affected tests and fixtures in `crates/farhelm-helm/src/store.rs`, `crates/farhelm-helm/src/manager.rs`,
     `crates/farhelm-helm/src/agent_requests.rs`, `crates/farhelm-helm/src/provisioning.rs`, and
     `crates/gui/farhelm-gui/src/hosts/{remedies,setup,update,uninstall}/tests.rs`.

3. **Setup and update refusals use product words instead of internal planning/probe jargon
   (`host-refusals-use-internal-words.md`):**
   - `hosts-panel-provisioning.md` already removes `"ADD used it as-is"` in `finish_use_as_is` and
     `resolve_failed_add_discovery`; verify no `"ADD"` jargon remains there and fix every remaining site:
     - `crates/farhelm-helm/src/provisioning/service.rs` (`update_identity_unverified`): replace
       `"UPDATE requires a verified identity. The supervisor {}"` with
       `"Farhelm can't update this host until its host ID is verified. The supervisor {}"`.
     - `crates/farhelm-helm/src/provisioning/service.rs` (both confirmation re-check arms): replace
       `"the host changed since UPDATE planning and this helm must not update it: {refusal}"` with
       `"This host changed before Update could run, so Farhelm didn't update it: {refusal}"`.
     - `crates/farhelm-helm/src/provisioning/service.rs` (Tailscale mode mismatch refusal): replace
       `"Change the Tailscale mode for this host in Host settings, then probe it again."` with
       `"Change the Tailscale setting for this host in Host settings, then try again."`.
     - `crates/farhelm-helm/src/provisioning/tensorlake_add.rs`: replace
       `"this Tensorlake host was removed or changed; probe again"` with
       `"This Tensorlake host was removed or changed. Try again from Hosts."`.
     - `crates/farhelm-helm/src/provisioning/http.rs` (`UnknownPlan`, `SshRouteChanged`) and
       `crates/farhelm-helm/src/provisioning/setup_sign_in.rs`: replace
       `"This plan is no longer valid or was already used. Start the check again."` with
       `"This request expired or was already used. Start the action again."` and
       `"The SSH connection settings changed. Start the check again."` with
       `"The SSH connection settings changed. Try again."`.
     - Update the `const USED` fixtures in `crates/gui/farhelm-gui/src/hosts/{setup,update,uninstall}/tests.rs` to match
       the new `UnknownPlan` wording.

4. **Version mismatch advice points to Update in Hosts or updating this computer
   (`version-mismatch-advice-in-hosts.md`):**
   - Rewrite `skew_remediation` (`crates/farhelm-helm/src/manager.rs`) using complete sentences, capitalized `Farhelm`,
     and clear direction on which side to update and where — reusing the dial-time update-eligibility check from
     `host-ssh-error-clarity.md` PR 4 (`row.kind.panel_updates()` via exhaustive dispatch per `R-48XTJ` plus
     `row.remote_farhelm` unset or an absolute path, matching `R-NH767`; extract the shared helper rather than writing a
     second copy):
     - Older remote host that Update accepts:
       `"Farhelm on {host} is older than this Farhelm. Choose Update for it in Hosts."`
     - Older remote host that Update does not accept (e.g., relative `remote_farhelm`):
       `"Farhelm on {host} is older than this Farhelm. Update Farhelm on {host}."`
     - Newer remote host: `"{host} runs a newer version of Farhelm. Update Farhelm on this computer."`
     - Older local host:
       `"This computer's background Farhelm process is older than this app. Quit and reopen Farhelm. If it can't open, follow the steps it shows."`
       (never advising `"or update Farhelm on this computer"`, since the app is already the newer side and reopening
       either replaces an app-spawned supervisor per `R-C6XH1` or displays startup recovery steps per `R-X4HJ6`).
     - Newer local host:
       `"This computer's background Farhelm process runs a newer version of Farhelm. Update Farhelm on this computer."`
     - When another Farhelm manages the host (`KnownManager::other`): append it as its own sentence —
       `" Another Farhelm ({tag}) manages this host."` — honoring `R-SRMYE`.
   - Update every caller that embeds `{remediation}` so complete sentences join cleanly with a period/space rather than
     a semicolon into a lowercase clause:
     - `crates/farhelm-helm/src/sessions.rs` (`refusal_text` `VersionSkew` arm, respecting `host-ssh-error-clarity.md`
       PR 2's rewritten sentence shape),
     - `crates/farhelm-helm/src/provisioning/service.rs` (`attach_refusal` `VersionSkew` arm),
     - verify Hosts (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs`) and the unavailable session card
       (`crates/gui/farhelm-gui/src/session_pane/unavailable.rs`) display the complete sentence cleanly.
   - Check `review_feedback_queue/outdated-host-card-advises-manual-update.md` per `review_feedback_queue/AGENTS.md`,
     "Lifecycle": narrow both that file and its `review_feedback_queue/INDEX.md` entry to the remaining "session card
     does not reflect an in-progress automatic update" observation (or remove if nothing remains).

5. **Local no-supervisor state leads with the reopen remedy and plain status
   (`local-supervisor-error-leads-with-internals.md`):**
   - Align `HostStateView::Unreachable { cause, .. } if cause == LOCAL_SUPERVISOR_NOT_RUNNING` with the stopped-host
     treatment `host-ssh-error-clarity.md` PR 4 introduces for `RemoteSupervisorStopped`, while keeping
     `session-errors-and-retry.md` PR 2's `session_list/status.rs::cause()` wording (`"Local supervisor not running"`
     and card heading `"Session unavailable — local supervisor not running"`) untouched:
     - In `crates/gui/farhelm-gui/src/hosts/identity/phase.rs`:
       - `words()` returns **`Farhelm not running`** and `tone()` returns `Tone::Attention` (replacing
         `"Unreachable, retrying"`, which wrongly promised retrying would start the local supervisor).
       - `evidence()` returns the plain sentence `"No supervisor is running on this machine."` instead of printing the
         raw triple-nested dial error string.
       - Do not repeat the local reopen remedy inside `detail_lines()` when `hosts.rs` renders it above the failure
         block (below).
     - In `crates/gui/farhelm-gui/src/hosts.rs`:
       - Draw the local no-supervisor remedy (`"Quit and reopen Farhelm to start the local supervisor."`) **ahead of**
         `failure` (**"Last connection error"**), in the same pre-failure slot pattern `missing`
         (`phase::missing_environment`) already uses, so even when **Details** is on or the row was opened from the
         attention list, the reopen instruction comes first, followed by **"Last connection error"** (containing the
         helm's raw dial failure and **Copy**) and the plain no-supervisor evidence line (honoring `R-8E43S`, `R-QG53M`,
         and `R-PJQMQ`). Keep the row opening by itself when **Details** is off.
       - Update stale code docs in `hosts.rs` (module docs quoting `"Unreachable, retrying"` and dial-failure ordering)
         and the comment on the local arm of `phase::evidence`.
     - In `crates/gui/farhelm-gui/src/session_list/attention.rs`: join `host-ssh-error-clarity.md` PR 4's stopped-host
       problem arm so `problem()` returns `"Farhelm not running — quit and reopen Farhelm"`, and `identity_line` wraps
       it as it wraps the stopped remote host's and the missing-machine advice (still a problem row with **Details** and
       no amber edge of its own per `R-XJVWX`).
     - In `crates/gui/farhelm-gui/src/session_pane/unavailable.rs`: join `host-ssh-error-clarity.md` PR 4's
       `Indicator::Missing` arm (no spinner or reconnect promise, keeping `session-errors-and-retry.md`'s exclusion of
       **Try now** for the local no-supervisor state), keep the app's reopen sentence as the sole explanation, and show
       the plain evidence line `"<host>: No supervisor is running on this machine."`.
   - In PR 2, add `"R-8E43S"` to `implements_rules` in `crates/gui/farhelm-gui/src/session_pane/CONTRACT.md` (so
     `session_pane` declares the local no-supervisor rule `unavailable.rs` enforces).
   - Update `R-PJQMQ` (`crates/gui/farhelm-gui/src/hosts/CONTRACT.md` +
     `spec-lore/crates/gui/farhelm-gui/src/hosts/HISTORY.md`), `R-JPHQX` (`CONTRACT/hosts-ui.md`), and `R-08DR0`
     (`CONTRACT/session-view.md`, plus one shared entry in `spec-lore/HISTORY.md` for `R-JPHQX` and `R-08DR0`) in the
     same PR, plus unit/GUI tests (including a test with `connection_failure` present and **Details** on asserting that
     the remedy appears before **"Last connection error"**, the plain evidence line stays present, and the raw dial
     failure stays under **"Last connection error"** and in **Copy**, plus updating any launcher host-picker or Settings
     → Checkouts tests that pin `"Unreachable, retrying"` for the local host) and any affected GUI test goldens.

6. **Removed duplicate entry names no internal number and advises Retry for SSH too
   (`removed-duplicate-named-by-number.md`):**
   - Keep Retry explicit (`R-Y54PP` stays intact; do NOT auto-retry on removal).
   - In `crates/gui/farhelm-gui/src/hosts/identity/phase.rs`:
     - In `evidence()` (`HostStateView::Duplicate` when `twin(*id)` is `None`): replace
       `"This address points to the same machine as host {id} (host ID ...), so Farhelm didn't connect it again."` with
       `"Another host had this host ID ("` + `install_id(identity)` + `"), but it has since been removed."` (matching
       `provisioning/service.rs::shared_identity` and naming no internal host number).
     - In `duplicate_remedy()`: check
       `let Some(other) = other else { return Some(line.text("Choose Retry from this host's menu to connect it.")); };`
       **before** `if kind.edits_destination()` so an ordinary SSH host whose rival entry was removed gets the same
       Retry-only advice as non-SSH hosts and setup/Update.
   - Verify Hosts (`detail_lines`), the unavailable session card (`session_pane/unavailable.rs`), and the progress hover
     card (`phase::connection_line`) all show the updated explanation and remedy without naming `host <n>`.
   - Align `R-JWFRY` (`CONTRACT/hosts-connection.md`) in the same PR.

7. **Missing `ssh` binary and broken SSH configuration give plain, actionable errors
   (`broken-ssh-setup-reported-as-internals.md`):**
   - When spawning `ssh` fails with `std::io::ErrorKind::NotFound` in `crates/farhelm-helm/src/ssh_sign_in.rs`
     (`launch_failure` covering `check_master`, `control_path`, and interactive sign-in), and via one shared helper in
     `crates/farhelm-helm/src/transport.rs` (`open`, covering unshared/over-long state paths and environment hosts that
     bypass `establish`), translate `NotFound` into `"The ssh program was not found. Install the OpenSSH client."` ONLY
     when the spawned program / lowered route is the SSH client (decided exhaustively from the lowered route or command
     — never translating `NotFound` for `ProcessRoute::LocalPodman` or local `farhelm`, which keep their own errors;
     record at the translation site why `NotFound` means a missing `ssh` binary there per `R-R73TB`), while preserving
     `CommandFailure` (`started: false`, executable and arguments) per `R-H3RQE`. Test a missing Podman binary beside a
     missing `ssh` binary.
   - When `ssh -G` exits non-zero in `crates/farhelm-helm/src/ssh_sign_in.rs` (`control_path`), replace
     `"could not read the shared SSH socket path"` with `"SSH could not read its configuration. Check ~/.ssh/config."`.
     Add **nothing** from `ssh -G`'s output to that public message, because `ssh_sign_in::attach` copies the error text
     into `last_error`, which reaches logs and agent refusals (`R-H3RQE` forbids command details in agent replies and
     logs). SSH's own stderr line stays in the private `CommandFailure` detail that `SignInOutput::failure` already
     builds for Hosts (**"Last connection error"**) and **Copy**, and never includes configuration from `ssh -G`'s
     stdout (keep `observe_outside_config` as it is). Update the comment on `control_path` to cite `R-H3RQE` instead of
     restating it. Test both: give `ssh -G` a stderr marker and assert it appears in the private `CommandFailure` detail
     and is absent from both the public `Display` message and agent refusals (and cite the test in `R-H3RQE`'s
     `enforced_by`).

8. **Offline Tailscale peer is named when a Tailscale SSH attempt fails or times out
   (`offline-tailscale-machine-not-named.md`):**
   - In `crates/farhelm-helm/src/ssh/tailscale.rs`, add `#[serde(default)] online: Option<bool>` to `Peer` (matching
     Tailscale's `tailscale status --json` `"Online"` field while staying backwards-compatible with fixtures or versions
     that omit it), and carry `peer_online: Option<bool>` on `TailscaleSshAccess` (excluded from `same_peer` and
     `socket_scope` so an online-status flip never invalidates pinned keys or shared sockets).
   - Never refuse to try dialing when `peer_online == Some(false)` (because Tailscale's online flag can lag).
   - In `crates/farhelm-helm/src/ssh_sign_in.rs`, carry the offline fact (e.g. `tailscale_offline: bool`, true when
     `peer_online == Some(false)`) on `BeforeQuestion` from `SignIn::establish` (which already holds the prepared
     `TailscaleSshAccess` for both session dials and setup/Update/uninstall sign-in preflight), and append
     `"Tailscale reports the host as offline."` **after** any specific SSH failure (so a host that answered
     `"Permission denied"` keeps that error first per `R-18MN3`, `R-7WGKD`): in `deadlined_attempt`
     (`crates/farhelm-helm/src/manager.rs`) after `append_process_detail`, and at the end of the composed text in
     `gui_reason` and `log_reason` (`crates/farhelm-helm/src/provisioning/setup_sign_in.rs`) after the sign-in card or
     stderr tail. Leave `classification` returning the bare summary, because both put SSH's evidence after it and
     `gui_reason` compares the timeout card's start against it.
   - Update `R-B9B3D` (`crates/farhelm-helm/src/client/CONTRACT.md`) in the same PR to record that an offline report
     never blocks an attempt and only explains a failed or timed-out attempt after any specific SSH failure.

9. **Dropped working connections carry their reason to Hosts and survive until a refresh succeeds
   (`dropped-connection-reason-only-logged.md`):**
   - In `crates/farhelm-helm/src/manager.rs`:
     - Distinguish an unexpected live-connection drop in `serve()` (a session-list refresh timeout in `refresh_once`, or
       `client.closed()`) from an intentional disconnect (reconfiguration, adoption, hold, or Retry nudge, or a
       stale-identity handoff). Because a retarget retires the client (signalling `client.closed()`) and then nudges,
       either `tokio::select!` arm can win: treat the exit as an unexpected drop ONLY if `taken_nudge(nudge)` found
       nothing, no hold is pending, and the published connection is still this `serve()`'s client (checked with
       `same_connection` against the published client; the `incarnation` that `serve()` receives predates its own
       `Connected` publish, which mints a new token, so `WhileIncarnation(incarnation)` cannot identify this
       connection). Otherwise leave no drop reason.
     - Format an accurate drop reason without claiming more than the helm knows (`R-0GZCQ`, `R-R73TB`):
       - refresh timeout: `"Connection dropped: the host did not list its sessions within <N>s"` (using the actual
         refresh timeout),
       - closed connection: `"Connection dropped: the connection to the host closed"` (never
         `"the host closed the connection"`, since local network loss, `R-G3NY6` master exit, or local write failure
         also closes the stream).
     - Build the `ConnectionFailure` directly with `ConnectionFailure { sign_in: None, detail }` — the same pattern
       `BeforeDial::CheckingStatus` / `status_refusal` uses — naming the step (`"Refreshing sessions"` or
       `"Maintaining the host connection"`) followed by the reason, with **no** `SSH started` field (never calling
       `failure_summary(..., false, ...)` or `CommandFailure::reason`, since a dropped remote connection was running
       over SSH; honors `R-FNM4N`).
     - Avoid adding a new `ActorStatus` flag or changing the shared publish clearing rules:
       - Have `serve()` return `Option<AttemptOutcome>`
         (`Some(AttemptOutcome::Failed { error: reason, diagnostic: Some(failure), .. })` on an unexpected drop, `None`
         otherwise), held in a local variable in `HostActor::run`.
       - Pass that local into the next `connect_phase` to seed `last` when the row's connection settings and hold are
         unchanged, so attempt 0's `Connecting` publish (guarded by `PublishGuard::WhileIncarnation(incarnation)`)
         carries both `last_error: Some(reason)` and `connection_failure: Some(failure)` instead of erasing them on
         entry.
       - Pass the retained diagnostic into the next `serve()` only when the published `connection_failure` still equals
         it (any newer failure, edit, adoption, or hold has already replaced or cleared it), pass it to
         `publish_refresh` on `Connected` while `last_refresh` is `Pending` or `Failed` (including a discarded refresh
         per `R-7TRZ7`), and clear it to `None` as soon as a non-discarded refresh succeeds (`RefreshHealth::Ok`).
         Ordinary dial failures still clear on `Connected` as today.
     - Update the comments at the end of `serve()`, in `publish_refresh`, and on `ActorStatus.connection_failure` to
       align with and cite `R-FNM4N` instead of restating it.
   - Update `R-FNM4N` (`CONTRACT/hosts-connection.md`) in the same PR.

10. **Effort bookkeeping, review-queue cleanup, and TODO cleanup:**
    - Remove each resolved finding file under `efforts/user-experience-tweaks/`, its bullet in
      `efforts/user-experience-tweaks/INDEX.md`, and decrement the `[Host setup and connections]` count at the top of
      `efforts/user-experience-tweaks/INDEX.md` in the PR that resolves it:
      - PR 1: `add-known-machine-refused-by-number.md`, `host-refusals-use-internal-numbers.md`,
        `host-refusals-number-hosts.md`, `host-refusals-use-internal-words.md`
      - PR 2: `version-mismatch-advice-in-hosts.md`, `local-supervisor-error-leads-with-internals.md`,
        `removed-duplicate-named-by-number.md`
      - PR 3: `broken-ssh-setup-reported-as-internals.md`, `offline-tailscale-machine-not-named.md`,
        `dropped-connection-reason-only-logged.md`
    - Update affected `review_feedback_queue/` items in their owning PR per `review_feedback_queue/AGENTS.md`,
      "Lifecycle":
      - PR 1: narrow `review_feedback_queue/cloned-machine-called-same-machine.md` and its `INDEX.md` entry (the Add
        host refusal no longer claims the copy is the same machine; the Hosts duplicate wording and missing cloned-disk
        recovery steps remain).
      - PR 2: remove `review_feedback_queue/removed-duplicate-ssh-advice.md` and its `INDEX.md` entry (resolved by item
        6), and narrow (or remove if nothing remains)
        `review_feedback_queue/outdated-host-card-advises-manual-update.md` and its `INDEX.md` entry to the remaining
        "session card does not reflect an in-progress automatic update" observation.
    - Remove this plan's `TODO.md` entry in the last code PR (PR 3) and run `python3 -B scripts/todo-picker.py check`.
    - Add a changelog fragment under `releasing/changelog.d/` per `AGENTS.md`, "Changelog fragments".

## Decisions already made

- **Scope:** Keep changes strictly focused on the ten verified findings above. `long-account-name-message-misleads.md`
  is explicitly out of scope for this plan (it requires a maintainer decision on narrowing `R-Q7XMP` / `R-6HYTC`).
- **Keep `session-errors-and-retry.md`'s local session-row cause:** Do not edit `session_list/status.rs::cause()`; keep
  `"Local supervisor not running"` and its card heading `"Session unavailable — local supervisor not running"` from
  `session-errors-and-retry.md` PR 2.
- **Keep Retry explicit on removed duplicates:** Do not auto-retry a `Duplicate` entry when its rival row is removed
  (`R-Y54PP` stays intact); show clear Retry-only wording across Hosts, the session card, and the progress card for SSH
  and non-SSH hosts alike.
- **Never block Tailscale dials on `Online: false`:** Tailscale's online flag can lag, so Farhelm still attempts the
  connection and uses the flag only to explain a failed or timed-out attempt after any specific SSH failure (`R-B9B3D`).
- **Keep `ssh -G` stderr out of logs and agent replies:** Keep `control_path`'s public error to the fixed sentence
  `"SSH could not read its configuration. Check ~/.ssh/config."` and leave SSH's stderr line in the private
  `CommandFailure` detail (`R-H3RQE`).
- **Execution mode:** Explicit no-workhorse mode.
- **Per-PR review gate:** Option 4 — a single fresh-context agent with the general charter under `## Review gate` below
  on `gpt-6.3-astra` at `medium` reasoning effort (no skill).
- **Effort brief & docs boundaries:** This is an ordinary code plan. Leave `efforts/user-experience-tweaks.md` untouched
  (do not edit `Status:`, direction, existing decisions, `## Review of ...`, or add new TODOs); reassess the effort in
  the delivery report (`efforts/AGENTS.md`, "Reassessment"). Do not edit user-facing docs pages under
  `website/src/content/docs/` or screenshot specs under `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do
  not edit docs pages"). Add a brief factual pointer note in `website/docs-notes.d/` only if a non-obvious gotcha would
  otherwise be missed.

## Implementation outline and requirement sources

### Requirement sources

- **User request & settled triage decisions:** Resolve the ten verified findings in `efforts/user-experience-tweaks/`
  listed above, leaving `long-account-name-message-misleads.md` excluded for maintainer triage. Any `## Decisions`
  entries added later win over planner defaults.
- **Binding repository constraints:**
  - `CONTRACT/global.md`: `R-0GZCQ`, `R-AXJCJ`, `R-BN9KY`, `R-CZJE4`, `R-KJ5VF`, `R-9TEP1`, `R-X654M`
  - `CONTRACT/hosts-connection.md`: `R-8E43S`, `R-SD8RV`, `R-0JSSM`, `R-8NGCK`, `R-FQ3VN`, `R-HG9BC`, `R-NEN0F`,
    `R-JWFRY`, `R-HJNNB`, `R-FNM4N`, `R-H3RQE`, `R-XTWEW`, `R-9AFPY`, `R-K0SBY`, `R-QPEP8`
  - `CONTRACT/hosts-ui.md`: `R-X5SGW`, `R-NBDPZ`, `R-A3JGM`, `R-15A3P`, `R-CCWQD`, `R-B6TC1`, `R-X9NQB`, `R-TSR6T`,
    `R-JPHQX`, `R-9Z36J`, `R-2CZJV`, `R-QSNZS`, `R-XJVWX`, `R-FAQTN`, `R-H9CKS`
  - `CONTRACT/hosts-provisioning.md`: `R-5JEKM`, `R-V0PFN`, `R-R7GRE`, `R-KFY6N`, `R-ZCG2R`, `R-X4H7J`, `R-RZVT2`,
    `R-WXT75`, `R-67TBP`
  - `CONTRACT/hosts-supported-setup.md`: `R-X4HJ6`, `R-5SQ6A`, `R-CAMDZ`
  - `CONTRACT/durability-and-upgrades.md`: `R-7H7DZ`, `R-HECB1`, `R-QG9WJ`, `R-G8EEG`
  - `crates/farhelm-proto/CONTRACT.md`: `R-KMQPJ`
  - `CONTRACT/session-view.md`: `R-5Z5D9`, `R-08DR0`, `R-WHJ9X`
  - `CONTRACT/session-list.md`: `R-MYHGM`
  - `CONTRACT/session-status-row.md`: `R-AW509`, `R-2FVZK`
  - `CONTRACT/security.md`: `R-07RYQ`, `R-ZTSHZ`
  - `crates/farhelm-helm/CONTRACT.md` & `INTERNALS.md`: `R-YFS7C`, `R-CMWST`
  - `crates/farhelm-helm/src/store/CONTRACT.md` & `INTERNALS.md`: `R-SQ5AE`, `R-7D4YH`, `R-F3K7T`, `R-YQD2C`
  - `crates/farhelm-helm/src/manager/CONTRACT.md` & `INTERNALS.md`: `R-PBV73`, `R-FP9RZ`, `R-H7FQC`, `R-3XSY1`,
    `R-B3258`, `R-K156Q`, `R-SKZ9H`, `R-SRMYE`, `R-VDBMV`, `R-NH767`, `R-QG53M`, `R-Y54PP`, `R-DG7E9`, `R-F15QJ`,
    `R-6Y9YG`, `R-Z4DX3`, `R-PGBW2`, `R-7TRZ7`
  - `crates/farhelm-helm/src/client/CONTRACT.md` & `INTERNALS.md`: `R-4B4CD`, `R-B9B3D`, `R-GZX6D`, `R-SGMFC`,
    `R-V5KSH`, `R-18MN3`, `R-WAPH7`, `R-D97SY`, `R-A4PAR`, `R-CGPVE`, `R-MX1T3`, `R-9242Z`, `R-8MSQJ`
  - `crates/farhelm-helm/src/provisioning/CONTRACT.md`: `R-FPR86`, `R-945YG`, `R-7WGKD`, `R-NDRWS`, `R-KT1WH`,
    `R-9W7KC`, `R-DMXPN`, `R-0AYHN`, `R-89MR5`, `R-8T5AV`, `R-Z1TY7`
  - `crates/farhelm-helm/src/sessions/CONTRACT.md` & `crates/SHARED/agent-relay.md`: `R-85V5V`, `R-6DFVM`
  - `crates/gui/farhelm-gui/src/hosts/CONTRACT.md`: `R-PJQMQ`
  - `crates/gui/farhelm-gui/src/components/CONTRACT.md`: `R-N9C6S`, `R-V21EK`, `R-BHA03`
  - `INTERNALS.md`: `R-48XTJ`, `R-R73TB`, `R-RJVZX`, `R-F64VS`
  - `.agents/spec-compliance-review.md`, "Short UI operations"
  - `AGENTS.md`, "Code rules", "Conventional Commits", "Changelog fragments", "Tests and validation"
  - `.agents/test-evidence.md`, `.agents/validation.md`, `.agents/test-authoring.md`
  - `review_feedback_queue/AGENTS.md`, "Lifecycle"
- **Planner-proposed implementation choices:** Three-PR slicing; one small `store.rs` owner-label helper calling
  `host_display_name` (handling unaliased `HostKind::Local` by kind); keeping `HostKind` only on
  `IdentityClaimedBeforeRegistration` and using one neutral `IdentityClaimed` sentence; reusing
  `host-ssh-error-clarity.md` PR 4's update-eligibility helper and `RemoteSupervisorStopped` match arms; drawing the
  local no-supervisor remedy in `hosts.rs` ahead of `failure` (matching `missing`); carrying `tailscale_offline` on
  `BeforeQuestion` so `SignIn::establish` handles both session dials and setup preflight; and returning
  `Option<AttemptOutcome>` from `serve()` to seed `connect_phase` and carry the drop diagnostic through
  `RefreshHealth::Pending` without adding an `ActorStatus` field.

### Existing mechanisms reused

- **Owner display names in `HelmStore`:** Reuse `crate::aggregate::host_display_name` inside a small transaction helper
  (the same column-query pattern `new_entry_conflict` and `update_alias` already use) for
  `IdentityClaimedBeforeRegistration` and `store.rs`'s two `IdentityClaimed` sites, plus `list_hosts()` /
  `HostRow::display_name()` at `provisioning/service.rs`'s `ProbeRegistration::Local` site, so aliased hosts never leak
  destinations (`R-SD8RV`) and unaliased local entries render by `HostKind`.
- **Update-eligibility check:** Call the dial-time update-eligibility helper `host-ssh-error-clarity.md` PR 4 defines
  (`row.kind.panel_updates()` plus `row.remote_farhelm` unset or absolute; extract the shared part if landed inline or
  coupled to direct SSH) from `skew_remediation`.
- **Stopped-host GUI state and pre-failure remedy slot:** Join `host-ssh-error-clarity.md` PR 4's
  `RemoteSupervisorStopped` match arms (`Farhelm not running`, `Tone::Attention`, `Indicator::Missing`) in `phase.rs`,
  `attention.rs`, and `unavailable.rs`, and follow `hosts.rs`'s existing `missing` pre-failure slot pattern so the local
  no-supervisor remedy always renders above **"Last connection error"**.
- **Missing-`ssh` / `ssh -G` diagnostics:** Reuse `CommandFailure` and `ssh_sign_in::launch_failure` (with one shared
  SSH-only `NotFound` helper for `transport.rs::open`) so missing-`ssh` and config-error wording stays inside the
  existing `R-H3RQE` diagnostic structure without leaking `ssh -G` stderr or stdout to logs or agent refusals.
- **Tailscale status parsing & `BeforeQuestion`:** Extend the existing `Peer` serde struct and `TailscaleSshAccess` in
  `crates/farhelm-helm/src/ssh/tailscale.rs` rather than adding a second `tailscale status` call, and pass the offline
  flag on `BeforeQuestion` from `SignIn::establish` to `manager.rs::deadlined_attempt` and
  `setup_sign_in.rs::gui_reason` and `log_reason`.
- **Drop-reason handoff:** Reuse `publish_refresh`'s `diagnostic: Option<ConnectionFailure>` parameter,
  `connect_phase`'s `last: Option<AttemptOutcome>`, `same_connection` for the exit check and
  `PublishGuard::WhileIncarnation` for the next pass's attempt 0 publish, and `status_refusal`'s
  `ConnectionFailure { sign_in: None, detail }` construction (no `SSH started` field) instead of adding an `ActorStatus`
  flag.

### PR slicing (3 PRs)

1. **PR 1 (`plan/host-connection-and-ssh-diagnostics/01-plain-host-refusals`) — Plain host refusals without internal
   numbers or planning jargon**
   - `crates/farhelm-helm/src/store.rs`: add one transaction helper calling `crate::aggregate::host_display_name` to
     resolve rival owner display label (formatting unaliased `HostKind::Local` by kind as `the computer Farhelm runs on`
     and all other rows as `"{display_name}"`, `R-SD8RV`) and `HostKind` for `IdentityClaimedBeforeRegistration` and
     both `store.rs` `IdentityClaimed` sites (`register_probed_ssh_host_with_mode`, `adopt_identity`); rewrite all
     internal-number and raw-`Option` `HostStoreError` `Display` strings (`HostNotFound`, `SshModeChanged`,
     `TensorlakeSetupRequired`, `SandboxNotDeleted`, `IdentityMismatch`, `IdentityClaimed`,
     `IdentityClaimedBeforeRegistration`, `StaleAttempt`) with the truthful, `R-JWFRY`-safe wording in items 1–2.
   - `crates/farhelm-helm/src/provisioning/service.rs`: resolve the rival owner label at the third `IdentityClaimed`
     construction site (`ProbeRegistration::Local` arm on `FirstContactOutcome::Collision { owner }`), and replace
     `"UPDATE requires a verified identity"`, `"the host changed since UPDATE planning"`, and
     `"Change the Tailscale mode for this host in Host settings, then probe it again."` with plain product wording;
     verify no `"ADD"` jargon remains in `finish_use_as_is` / `resolve_failed_add_discovery`.
   - `crates/farhelm-helm/src/manager.rs`: rewrite `ManagerError` (`NoSuchHost`, `NotAwaitingAdoption`,
     `AdoptionSuperseded` omitting both raw IDs per `R-ZTSHZ`, `TakeoverSuperseded`) without `host <n>` or internal
     kebab-case phase labels; remove `.with_context(|| format!("adopting host {host}'s new identity"))` in
     `ConnectionManager::adopt`.
   - `crates/farhelm-helm/src/provisioning/http.rs`, `crates/farhelm-helm/src/provisioning/setup_sign_in.rs`,
     `crates/farhelm-helm/src/provisioning/tensorlake_add.rs`: replace `"probe again"` and `"Start the check again"`
     with plain product wording.
   - Update affected tests and fixtures in `crates/farhelm-helm/src/store.rs`, `crates/farhelm-helm/src/manager.rs`,
     `crates/farhelm-helm/src/agent_requests.rs`, `crates/farhelm-helm/src/provisioning.rs`, and
     `crates/gui/farhelm-gui/src/hosts/{remedies,setup,update,uninstall}/tests.rs`; add unit tests asserting that none
     of the updated refusals contain `host <n>`, `Some(`, `None`, `"UPDATE planning"`, `"probe again"`, or
     `"Start the check again"`, that `AdoptionSuperseded` contains neither raw ID (`R-ZTSHZ`), that `IdentityMismatch`
     from a probe does not claim a change during the action, that `IdentityClaimed` works across host-kind pairs
     including an unaliased local owner (`"the computer Farhelm runs on"`), and that aliased rival owners show their
     alias rather than their raw destination (`R-SD8RV`).
   - Narrow `review_feedback_queue/cloned-machine-called-same-machine.md` and its `INDEX.md` entry.
   - Remove
     `efforts/user-experience-tweaks/{add-known-machine-refused-by-number,host-refusals-use-internal-numbers,host-refusals-number-hosts,host-refusals-use-internal-words}.md`,
     their bullets in `efforts/user-experience-tweaks/INDEX.md`, and decrement the section count. Add changelog
     fragment.

2. **PR 2 (`plan/host-connection-and-ssh-diagnostics/02-skew-local-and-duplicate-guidance`) — Version-mismatch advice,
   local-supervisor display, and removed-duplicate guidance**
   - `crates/farhelm-helm/src/manager.rs`, `crates/farhelm-helm/src/sessions.rs`,
     `crates/farhelm-helm/src/provisioning/service.rs`: rewrite `skew_remediation` with complete, capitalized sentences
     reusing `host-ssh-error-clarity.md` PR 4's update-eligibility helper (`R-48XTJ`, `R-NH767`), directing older
     updatable hosts to **Update** in **Hosts**, newer hosts to updating Farhelm on this computer, older local
     supervisors to `"Quit and reopen Farhelm. If it can't open, follow the steps it shows."` (`R-C6XH1`, `R-X4HJ6`),
     and other-manager warnings in their own sentence (`R-SRMYE`, `R-SD8RV`); update `sessions::refusal_text` and
     `provisioning/service.rs::attach_refusal` sentence joins and manager/sessions/provisioning/agent_requests tests
     (keeping the `R-SD8RV`-cited test name in `crates/farhelm-helm/src/agent_requests.rs`).
   - `crates/gui/farhelm-gui/src/hosts.rs`, `crates/gui/farhelm-gui/src/hosts/identity/phase.rs`,
     `crates/gui/farhelm-gui/src/session_list/attention.rs`, `crates/gui/farhelm-gui/src/session_pane/unavailable.rs`:
     - Align `LOCAL_SUPERVISOR_NOT_RUNNING` with `RemoteSupervisorStopped` (leaving `session_list/status.rs::cause()`
       untouched on `session-errors-and-retry.md`'s `"Local supervisor not running"`): Hosts status
       **`Farhelm not running`** (`Tone::Attention`), plain `"No supervisor is running on this machine."` evidence,
       remedy drawn in `hosts.rs` **ahead of** `failure` (**"Last connection error"**, matching `missing` and not
       repeated in `detail_lines`, keeping the row opening by itself with Details off and keeping the raw dial failure
       in **"Last connection error"** under Details/Copy per `R-8E43S`, `R-QG53M`, `R-PJQMQ`), attention row
       `"Farhelm not running — quit and reopen Farhelm"` (wrapped by `identity_line`, like the stopped remote host's
       advice), and `Indicator::Missing` on the unavailable session card (preserving `session-errors-and-retry.md`'s
       exclusion of **Try now**). Update stale code comments/docs in `hosts.rs` and `phase::evidence`.
     - In `phase::evidence` and `phase::duplicate_remedy`, stop naming `host <n>` when a duplicate's rival entry is gone
       and give SSH hosts the same Retry-only advice as non-SSH hosts and setup/Update (`R-JWFRY`, keeping Retry
       explicit per `R-Y54PP`).
   - Manifest fix in the same PR: add `"R-8E43S"` to `implements_rules` in
     `crates/gui/farhelm-gui/src/session_pane/CONTRACT.md`.
   - Spec and history updates in the same PR: `R-JWFRY` (`CONTRACT/hosts-connection.md`), `R-PJQMQ`
     (`crates/gui/farhelm-gui/src/hosts/CONTRACT.md` + `spec-lore/crates/gui/farhelm-gui/src/hosts/HISTORY.md`),
     `R-JPHQX` (`CONTRACT/hosts-ui.md`), and `R-08DR0` (`CONTRACT/session-view.md`, built on both
     `host-ssh-error-clarity.md` PR 4 and `session-errors-and-retry.md` PR 2, plus one shared `spec-lore/HISTORY.md`
     entry for `R-JPHQX` and `R-08DR0`).
   - Update unit and GUI tests (`hosts/tests.rs`, `hosts/identity/phase/tests.rs`, `session_list/attention/tests.rs`,
     `session_pane/unavailable_tests.rs`, plus any launcher host-picker or Settings → Checkouts test pinning
     `"Unreachable, retrying"` for the local host): update
     `the_local_remedy_is_the_apps_sentence_alone_and_the_helms_detail_stays_evidence`,
     `the_local_host_without_a_supervisor_opens_its_row_to_say_what_to_do`, and
     `the_cards_words_name_the_cause_the_remedy_and_the_evidence` (updating `enforced_by` citations in `R-PJQMQ`,
     `R-8E43S`, `R-08DR0` if any is renamed), add a Details-on test with `connection_failure` verifying remedy-first
     order, plain evidence, and raw dial failure in **"Last connection error"** and **Copy**, and add a local attention
     test (cited in `R-JPHQX`'s `enforced_by`). Refresh any affected GUI test goldens
     (`scripts/check-gui-goldens.py --update` and `scripts/gui-goldens.py publish` per `plans/AGENTS.md`, "Trivial fixes
     go in the work, not the report").
   - Remove `review_feedback_queue/removed-duplicate-ssh-advice.md` and its `INDEX.md` entry, and narrow (or remove if
     nothing remains) `review_feedback_queue/outdated-host-card-advises-manual-update.md` and its `INDEX.md` entry per
     `review_feedback_queue/AGENTS.md`, "Lifecycle".
   - Remove
     `efforts/user-experience-tweaks/{version-mismatch-advice-in-hosts,local-supervisor-error-leads-with-internals,removed-duplicate-named-by-number}.md`,
     their bullets in `efforts/user-experience-tweaks/INDEX.md`, and decrement the section count. Add changelog
     fragment.

3. **PR 3 (`plan/host-connection-and-ssh-diagnostics/03-ssh-tailscale-and-drop-diagnostics`) — Broken SSH setup errors,
   offline Tailscale hints, and dropped-connection reasons**
   - `crates/farhelm-helm/src/ssh_sign_in.rs`, `crates/farhelm-helm/src/transport.rs`: translate
     `std::io::ErrorKind::NotFound` into `"The ssh program was not found. Install the OpenSSH client."` (preserving
     `CommandFailure` with `started: false` per `R-H3RQE`) in `ssh_sign_in::launch_failure` and via one shared helper in
     `transport.rs::open` gated exhaustively on spawning the SSH client (leaving `ProcessRoute::LocalPodman` and local
     `farhelm` on their own errors, with the `R-R73TB` translation rationale recorded in place); in
     `ssh_sign_in::control_path`, replace `"could not read the shared SSH socket path"` with
     `"SSH could not read its configuration. Check ~/.ssh/config."` alone (adding no `ssh -G` stderr or stdout to the
     public message, keeping SSH's stderr line in the private `CommandFailure` detail for Hosts and **Copy**, and
     updating the comment on `control_path` to cite `R-H3RQE`).
   - `crates/farhelm-helm/src/ssh/tailscale.rs`, `crates/farhelm-helm/src/ssh_sign_in.rs`,
     `crates/farhelm-helm/src/manager.rs`, `crates/farhelm-helm/src/provisioning/setup_sign_in.rs`: parse optional
     `Online` on `Peer`, carry `peer_online: Option<bool>` on `TailscaleSshAccess` (excluded from `same_peer` and
     `socket_scope`), keep dialing even when `Some(false)`, carry `tailscale_offline` on `BeforeQuestion` from
     `SignIn::establish`, and append `"Tailscale reports the host as offline."` in `manager.rs::deadlined_attempt`
     (after `append_process_detail`) and at the end of the composed text in `setup_sign_in.rs::gui_reason` and
     `log_reason` (leaving `classification` returning the bare summary) after any specific SSH failure (`R-18MN3`,
     `R-7WGKD`).
   - `crates/farhelm-helm/src/manager.rs`: on an unexpected live-connection drop in `serve()` (refresh timeout or
     `client.closed()` when `taken_nudge` found nothing, no hold is pending, and the published connection is still this
     `serve()`'s client via `same_connection`), build a `ConnectionFailure { sign_in: None, detail }` without an
     `SSH started` field (like `status_refusal`, naming `"Refreshing sessions"` or `"Maintaining the host connection"`
     and the honest drop reason `"Connection dropped: the host did not list its sessions within <N>s"` or
     `"Connection dropped: the connection to the host closed"`), return it from `serve()` as `Option<AttemptOutcome>` to
     seed `connect_phase`'s `last` on attempt 0 (when settings and holds are unchanged), and pass that retained
     diagnostic into the next `serve()` (only if `status.connection_failure` still equals it) through `Connected`
     `Pending` and failed/discarded refreshes until a non-discarded `RefreshHealth::Ok` clears it (`R-7TRZ7`). Update
     the comments at the end of `serve()`, in `publish_refresh`, and on `ActorStatus.connection_failure` to align with
     and cite `R-FNM4N`.
   - Add unit tests covering:
     - missing `ssh` executable across sign-in and direct-SSH dial, alongside a missing `podman` test confirming Podman
       keeps its own error;
     - `ssh -G` config failure with a stderr marker asserting the marker is in the private `CommandFailure` detail and
       absent from both the public `Display` message and agent refusals (and without leaking stdout config lines; cite
       this test in `R-H3RQE`'s `enforced_by`);
     - Tailscale `Online: false` still dialing, satisfying `same_peer`, and appending
       `"Tailscale reports the host as offline."` on `BeforeQuestion` failure/timeout after any specific SSH error
       (including in `setup_sign_in.rs`'s `gui_reason` and `log_reason`, asserting `"Permission denied"` precedes the
       offline sentence and on a timeout `"SSH sign-in timed out"` appears once, and omitting it when `Online: true` or
       omitted);
     - dropped live connections (refresh timeout and peer close) carrying their reason into attempt 0 of `connect_phase`
       and through `Connected { last_refresh: Pending }` and a failed refresh until `RefreshHealth::Ok` clears it (cite
       in `R-FNM4N`'s `enforced_by`), plus retarget/edit, adoption, Retry, and Suspend where `client.closed()` wins the
       select race over the nudge confirming no drop reason is left behind.
   - Spec updates in the same PR: `R-FNM4N` and `R-H3RQE` (`enforced_by` citation) in `CONTRACT/hosts-connection.md`,
     and `R-B9B3D` in `crates/farhelm-helm/src/client/CONTRACT.md`.
   - Remove
     `efforts/user-experience-tweaks/{broken-ssh-setup-reported-as-internals,offline-tailscale-machine-not-named,dropped-connection-reason-only-logged}.md`,
     their bullets in `efforts/user-experience-tweaks/INDEX.md`, decrement the section count, remove this plan's
     `TODO.md` entry, and run `python3 -B scripts/todo-picker.py check`. Add changelog fragment.

## Scope reassessment

Before implementing a substantial departure from the outline above, run one fresh-context review at your own model and
effort using this exact charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Supply the original request, settled decisions, outline, current diff, and proposed departure (what changed, why it is
necessary, and which simpler alternative was ruled out). A close reuse-versus-duplication call within agreed scope is a
routine fork: decide it after reassessment and log it as `DECISION`. Repeated corrective reviews of the same component
also trigger reassessment before another repair round.

## PR discipline and validation

- Build a linear stack of draft PRs from `main@origin` (or this plan's own open PRs when resuming, never another plan's
  PRs) using the `jjstack` skill and bookmarks `plan/host-connection-and-ssh-diagnostics/<nn>-<short-name>`, per
  `plans/.agents/executing.md`, "Executing one plan". Never rebase onto `main@origin` mid-stack or before delivery.
  Never mark a PR ready, never merge, and never edit `plans/`.
- Restructure a PR in place rather than stacking a correction PR on top (including open PRs from an earlier run).
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments".
- Follow `AGENTS.md`, "Tests and validation", `.agents/test-authoring.md` (supplying its full text verbatim to the
  per-PR reviewer whenever tests or fixtures change), `.agents/test-evidence.md`, and `.agents/validation.md`
  ("Finishing work" and only applicable entries). Run `python3 -B scripts/spec-for check`,
  `python3 -B scripts/todo-picker.py check`, `python3 releasing/check-changelog.py format`, and
  `python -B scripts/check-test-sleeps.py` when applicable.

## Review gate

Before finishing each PR, run one fresh-context review on **`gpt-6.3-astra` at `medium` reasoning effort** with no skill
(Option 4 — an explicit demand for that model, effort, and no skill; launch natively if available or through
`$scode-harness-shellout`, never embedding a shell launch command here). Give the reviewer the repo root (filled in at
run time), the PR's git commit range, the private findings file path in your scratch directory,
`.agents/test-authoring.md` verbatim whenever tests or fixtures changed, and this full charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address every mandatory finding before moving to the next PR, folding trivial cleanups into the PR per
`plans/AGENTS.md`, "Trivial fixes go in the work, not the report". Do NOT run per-PR spec-compliance reviews; the
whole-stack spec-compliance review runs once at step 11 (`plans/.agents/executing.md`, "Executing one plan", step 11).

## Unattended fallback

Follow `plans/AGENTS.md`, "Unattended means no questions" and `plans/.agents/executing.md`, "Executing one plan"
(Blocking). Never ask the maintainer anything in conversation — no direct questions, no harness question tools, no
optional follow-up menus. A routine implementation fork within agreed scope and specs is decided, logged as `DECISION`,
and carried on. A genuine product fork, an unapproved rule change qualifying under `.agents/spec-compliance-review.md`,
"Rules that need the maintainer", or an unrecoverable blocker stops via `queue block` with a clear question written per
`plans/.agents/maintainer-writing.md`, "Writing for the maintainer". Anything else worth noting goes into the delivery
report.

## Done criterion

Every PR in the stack exists as a draft PR on GitHub, has passed its `gpt-6.3-astra` `medium` review gate, satisfies any
`## Decisions` entries on this plan, and has passed the step 11 whole-stack spec-compliance review and holistic
user-facing text review (`gemini-4-neon` at `high` effort via Antigravity). Leave `efforts/user-experience-tweaks.md`
untouched and reassess the effort in the delivery report. Delivering the report and returning to a clean `main@origin`
checkout are the executor's closing steps (`plans/.agents/executing.md`, "Executing one plan", steps 11–12).

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Routing commands

```
python3 -B scripts/spec-for \
  crates/farhelm-helm/src/store.rs \
  crates/farhelm-helm/src/manager.rs \
  crates/farhelm-helm/src/sessions.rs \
  crates/farhelm-helm/src/agent_requests.rs \
  crates/farhelm-helm/src/ssh_sign_in.rs \
  crates/farhelm-helm/src/ssh/tailscale.rs \
  crates/farhelm-helm/src/transport.rs \
  crates/farhelm-helm/src/provisioning.rs \
  crates/farhelm-helm/src/provisioning/service.rs \
  crates/farhelm-helm/src/provisioning/http.rs \
  crates/farhelm-helm/src/provisioning/setup_sign_in.rs \
  crates/farhelm-helm/src/provisioning/tensorlake_add.rs \
  crates/gui/farhelm-gui/src/hosts.rs \
  crates/gui/farhelm-gui/src/hosts/identity/phase.rs \
  crates/gui/farhelm-gui/src/hosts/identity/phase/tests.rs \
  crates/gui/farhelm-gui/src/hosts/tests.rs \
  crates/gui/farhelm-gui/src/hosts/remedies/tests.rs \
  crates/gui/farhelm-gui/src/hosts/setup/tests.rs \
  crates/gui/farhelm-gui/src/hosts/update/tests.rs \
  crates/gui/farhelm-gui/src/hosts/uninstall/tests.rs \
  crates/gui/farhelm-gui/src/session_list/attention.rs \
  crates/gui/farhelm-gui/src/session_pane/unavailable.rs \
  crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs

python3 -B scripts/spec-for --part hosts-connection
python3 -B scripts/spec-for --part hosts-ui
python3 -B scripts/spec-for --part hosts-provisioning
python3 -B scripts/spec-for --part durability-and-upgrades
python3 -B scripts/spec-for --part session-view
python3 -B scripts/spec-for --part agent-cli-core
```

### Must honor

- `CONTRACT/global.md` (`R-0GZCQ`, `R-AXJCJ`, `R-BN9KY`, `R-CZJE4`, `R-KJ5VF`, `R-X654M`): every rewritten refusal is
  concrete, actionable, and truthful for every caller that can raise it, uses in-app actions where they exist without
  requiring manual SSH commands, keeps host text untrusted and secrets redacted, isolates one host's failure from
  others, shares behavior/wording across surfaces, and adds no new outbound connection.
- `CONTRACT/security.md` (`R-07RYQ`, `R-ZTSHZ`) and `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-N9C6S`,
  `R-V21EK`, `R-BHA03`): host-supplied names, IDs, and errors stay bounded, escaped, and direction-isolated as
  `HostText` inside `HostSentence`; identity labels the user compares either use the identity spelling with visible
  spaces or are omitted (`AdoptionSuperseded` omits raw IDs).
- `CONTRACT/hosts-connection.md` (`R-SD8RV`, `R-0JSSM`, `R-NEN0F`, `R-8E43S`, `R-H3RQE`, `R-9AFPY`, `R-8NGCK`,
  `R-FQ3VN`, `R-HG9BC`, `R-HJNNB`, `R-K0SBY`, `R-QPEP8`, `R-XTWEW`): display names use a host's alias when set (never
  leaking an aliased destination); adding a listed destination refuses naming the entry; changed identities stay
  truthful and the user's choice; the local row's instruction is to reopen the app with no helm start command; command
  details (including `ssh -G` stderr) and sign-in output stay out of logs and agent replies; Tailscale peer resolution,
  key pinning, and `same_peer` comparisons stay unchanged; retries, probing, sign-in waits, Take over offers, and
  startup-text handling stay unchanged.
- `crates/farhelm-helm/src/store/CONTRACT.md` & `INTERNALS.md` (`R-SQ5AE`, `R-7D4YH`, `R-F3K7T`, `R-YQD2C`): store
  guards, sync levels, and transactions stay unchanged.
- `crates/farhelm-helm/src/manager/CONTRACT.md` & `INTERNALS.md` (`R-PBV73`, `R-FP9RZ`, `R-H7FQC`, `R-3XSY1`, `R-B3258`,
  `R-K156Q`, `R-SKZ9H`, `R-SRMYE`, `R-VDBMV`, `R-NH767`, `R-QG53M`, `R-Y54PP`, `R-DG7E9`, `R-F15QJ`, `R-6Y9YG`,
  `R-Z4DX3`, `R-PGBW2`, `R-7TRZ7`): display names and skew refusals keep both versions and any other managing Farhelm's
  tag; adoption keeps compare-and-swap and duplicate-turning nudges; duplicate entries wait for explicit Retry; stopped
  remote host rules stay intact; a discarded refresh publishes no success and never clears a retained drop reason; the
  30-second refresh bound and incarnation guards stay intact.
- `crates/farhelm-helm/src/client/CONTRACT.md` & `INTERNALS.md` (`R-4B4CD`, `R-GZX6D`, `R-SGMFC`, `R-V5KSH`, `R-18MN3`,
  `R-WAPH7`, `R-D97SY`, `R-A4PAR`, `R-CGPVE`, `R-MX1T3`, `R-9242Z`, `R-8MSQJ`): `Peer.online` is read from the existing
  `tailscale status --json` call and excluded from `same_peer` and `socket_scope`; peer text stays bounded and escaped;
  specific SSH failures stay ahead of generic or offline notes; missing-`ssh` translation applies only when spawning
  `ssh` and never mislabels Podman or local `farhelm`.
- `crates/farhelm-helm/src/provisioning/CONTRACT.md` (`R-FPR86`, `R-945YG`, `R-NDRWS`, `R-9W7KC`, `R-KT1WH`, `R-7WGKD`,
  `R-DMXPN`, `R-0AYHN`, `R-89MR5`, `R-8T5AV`, `R-Z1TY7`) and `CONTRACT/hosts-provisioning.md` (`R-5JEKM`, `R-V0PFN`,
  `R-R7GRE`, `R-KFY6N`, `R-WXT75`, `R-67TBP`, `R-X4H7J`, `R-RZVT2`): Add-host check order, running-supervisor reuse,
  one-click Update/setup plan semantics, Update downgrade/schema checks, and Uninstall Remove remedies stay unchanged.
- `CONTRACT/durability-and-upgrades.md` (`R-7H7DZ`, `R-HECB1`, `R-QG9WJ`, `R-G8EEG`), `crates/farhelm-proto/CONTRACT.md`
  (`R-KMQPJ`), and `CONTRACT/hosts-supported-setup.md` (`R-X4HJ6`, `R-5SQ6A`, `R-CAMDZ`): version mismatches refuse
  clearly; Update keeps refusing a host below the upgrade floor and a remote Mac with the desktop app, with its own
  directions; opening the app remains the way its local supervisor starts; startup's refusal of a mismatched local
  supervisor stays unchanged.
- `CONTRACT/hosts-ui.md` (`R-X5SGW`, `R-NBDPZ`, `R-QSNZS`, `R-A3JGM`, `R-15A3P`, `R-CCWQD`, `R-B6TC1`, `R-X9NQB`,
  `R-TSR6T`, `R-9Z36J`, `R-2CZJV`, `R-XJVWX`, `R-FAQTN`, `R-H9CKS`): `Farhelm not running` stays a problem row with
  `Tone::Attention`, dimmed avatar, **Details**, no Update badge, no amber edge or cue, confirmed absence keeps
  precedence, Connecting alone gets no attention row, and the last connection failure stays visible and copyable.
- `CONTRACT/session-view.md` (`R-5Z5D9`, `R-WHJ9X`), `CONTRACT/session-list.md` (`R-MYHGM`), and
  `CONTRACT/session-status-row.md` (`R-AW509`, `R-2FVZK`): nothing is queued for an unreachable host, open terminals
  stay inert under the card, stale rows keep a neutral cause mark, and unreachability stays separate from session
  status.
- `crates/farhelm-helm/src/sessions/CONTRACT.md` (`R-85V5V`), `crates/farhelm-helm/CONTRACT.md` & `INTERNALS.md`
  (`R-YFS7C`, `R-CMWST`), and `crates/SHARED/agent-relay.md` (`R-6DFVM`): refusals keep naming the host state and
  `"nothing was queued"`, and HTTP status mapping stays driven by typed errors.
- `INTERNALS.md` (`R-48XTJ`, `R-R73TB`, `R-RJVZX`, `R-F64VS`): host-kind and route decisions use exhaustive dispatch,
  error translations record their case-by-case rationale in place, and any conflict with a maintainer-confirmed decision
  is raised rather than settled locally.

### Must change

All six rule edits and the manifest update below are routine feature-level alignments that follow directly from settled
behavior and do not meet `.agents/spec-compliance-review.md`, "Rules that need the maintainer" (no security-critical
rule change, no fundamental cross-cutting principle change in `CONTRACT/global.md` or root `INTERNALS.md`, and no
unsettled product ambiguity):

1. **`R-JWFRY`** (`CONTRACT/hosts-connection.md`, detail, PR 2 — follows directly from settled behavior):
   - **Current (detail final sentence):** "Once the other entry has been removed, an entry without a destination to
     change asks only for Retry, and so does the refusal of a setup or Update, whatever the kind of host."
   - **Planned:** "Once the other entry has been removed, the entry says so and asks only for Retry, whatever the kind
     of host, and so does the refusal of a setup or Update."

2. **`R-PJQMQ`** (`crates/gui/farhelm-gui/src/hosts/CONTRACT.md`, summary, detail, `enforced_by`, and
   `spec-lore/crates/gui/farhelm-gui/src/hosts/HISTORY.md`, PR 2 — follows directly from settled behavior):
   - **Current (summary):** "For the local no-supervisor state, the Hosts panel and the unavailable-session card show
     only the app's sentence as the remedy; the helm's dial failure is evidence."
   - **Current (detail):** "Beyond R-8E43S (the local row says to quit Farhelm and open it again, and any detail the
     helm gives is evidence, never the instruction): both surfaces take the remedy from the app's own sentence alone,
     and keep the helm's dial failure only as evidence, as the Hosts panel row's evidence line and as the
     unavailable-session card's diagnostics. The helm's side, a dial failure that names no remedy, is R-QG53M."
   - **Planned (summary):** "For the local no-supervisor state, Hosts and the unavailable-session card give the app's
     sentence as the only remedy, ahead of the evidence, which is a plain no-supervisor sentence. Once the host reads
     Unreachable, the card no longer shows the helm's raw dial failure, which Hosts keeps as the last connection error
     below the remedy."
   - **Planned (detail):** "Beyond R-8E43S (the local row says to quit Farhelm and open it again, and any detail the
     helm gives is evidence, never the instruction): both surfaces take the remedy from the app's own sentence alone and
     show it before the evidence, \"No supervisor is running on this machine.\" Hosts keeps the helm's raw dial failure
     under **Last connection error**, below the remedy, when **Details** is on or the row was opened from the attention
     list. **Copy** there copies it. The helm's side, a dial failure that names no remedy, is R-QG53M."
   - **History (`spec-lore/crates/gui/farhelm-gui/src/hosts/HISTORY.md`):** Add entry noting that the raw socket error
     came before the instruction, so the evidence became a plain sentence and the raw dial failure moved to **Last
     connection error** below the remedy (source: plan `host-connection-and-ssh-diagnostics`).
   - **`enforced_by`:** Update the two existing tests and add the Details-on `connection_failure` test (if
     `the_local_remedy_is_the_apps_sentence_alone_and_the_helms_detail_stays_evidence` is renamed, update `R-8E43S`
     too).

3. **`R-JPHQX`** (`CONTRACT/hosts-ui.md`, summary, detail, `enforced_by`, and shared `spec-lore/HISTORY.md` entry, PR 2
   — building on `host-ssh-error-clarity.md` PR 4; follows directly from settled behavior):
   - **Current (after `host-ssh-error-clarity.md` PR 4):** Summary ends with remote stopped/missing
     `Farhelm not running` and confirmed-absence precedence; detail says
     `"Unreachable reads **Unreachable, retrying**, except in two cases, below and in the next paragraph."` with no
     local no-supervisor case.
   - **Planned (summary, appended after `host-ssh-error-clarity.md`'s sentences):** "An Unreachable local host with no
     supervisor running also reads **Farhelm not running** and points to quitting and reopening Farhelm."
   - **Planned (detail):** Replace `"except in two cases, below and in the next paragraph."` with
     `"except in the three cases below."` and add a paragraph after `host-ssh-error-clarity.md`'s remote stopped-host
     paragraph: "When no supervisor is running on the computer Farhelm runs on (R-8E43S), its Unreachable row reads
     **Farhelm not running** and says to quit and reopen Farhelm. It is a problem row with **Details** and has no amber
     edge of its own (R-XJVWX)."
   - **`enforced_by`:** Add the new local attention test.

4. **`R-08DR0`** (`CONTRACT/session-view.md`, summary, detail, `enforced_by`, and shared `spec-lore/HISTORY.md` entry
   with `R-JPHQX`, PR 2 — building on `host-ssh-error-clarity.md` PR 4 and `session-errors-and-retry.md` PR 2; follows
   directly from settled behavior):
   - **Current (after `host-ssh-error-clarity.md` PR 4 and `session-errors-and-retry.md` PR 2):** Covers confirmed
     absence, a stopped/missing remote host (`R-NH767`) without a spinner or reconnect promise, and **Try now** for
     ordinary unreachable hosts (excluding local no-supervisor hosts), without stating that the local no-supervisor card
     also drops the spinner and reconnect promise once the host reads Unreachable.
   - **Planned (summary, inserted after `host-ssh-error-clarity.md`'s remote-host sentence and before "Keep
     confirmation", preserving `session-errors-and-retry.md`'s **Try now** sentence):** "When no supervisor is running
     on the computer Farhelm runs on, the card says so and tells the user to quit and reopen Farhelm, also without a
     spinner or reconnect promise."
   - **Planned (detail, new paragraph after `host-ssh-error-clarity.md`'s remote stopped-host paragraph, preserving
     `session-errors-and-retry.md`'s **Try now** paragraph):** "When no supervisor is running on the computer Farhelm
     runs on (R-8E43S), say to quit and reopen Farhelm, with the plain evidence line from R-PJQMQ. Show no spinner and
     don't promise that waiting will bring it back. Probing goes on, so a supervisor started another way still connects
     by itself (R-HJNNB). This starts once the active attempts end and the host reads Unreachable. While Connecting,
     keep the ordinary wording."
   - **Shared history (`spec-lore/HISTORY.md` for `R-JPHQX` and `R-08DR0`):** Record that the computer Farhelm runs on,
     with no supervisor running, gets its own words because `"Unreachable, retrying"` and the reconnect promise told
     users to wait although nothing starts that supervisor until Farhelm is reopened (`R-QG9WJ`; source: plan
     `host-connection-and-ssh-diagnostics`).
   - **`enforced_by`:** Update `the_cards_words_name_the_cause_the_remedy_and_the_evidence` and add any new local card
     test.

5. **`R-FNM4N`** (`CONTRACT/hosts-connection.md`, summary, detail, and `enforced_by`, PR 3 — follows directly from
   settled behavior; also add the new `ssh -G` privacy test to `R-H3RQE`'s `enforced_by` in the same file):
   - **Current (summary):** "For a failed host connection, Hosts identifies the failed step and whether SSH started for
     that step. An environment status result or timeout without command evidence says nothing about SSH. Within the
     running helm the last failure stays available separately from current progress through backoff and automatic or
     manual retries. It ends when the connection succeeds, the host settles in another state (a new failure, a refusal,
     version skew, Suspended or Stopped), or the target or connection changes (an edit, an adoption, or a Suspend,
     Resume or removal hold)."
   - **Planned (summary, full replacement):** "For a failed host connection, Hosts identifies the failed step and
     whether SSH started for that step. An environment status result, a timeout without command evidence or the loss of
     a live connection says nothing about SSH. Within the running helm the last failure stays available separately from
     current progress through backoff and automatic or manual retries. It ends when the connection succeeds, except that
     the reason a live connection was lost stays until a session list refresh succeeds. It also ends when the host
     settles in another state (a new failure, a refusal, version skew, Suspended or Stopped), or the target or
     connection changes (an edit, an adoption, or a Suspend, Resume or removal hold)."
   - **Planned (detail, added after the second paragraph):** "A live connection is lost when the host stops answering
     its session list (R-F15QJ) or the connection closes while the entry's settings and holds are unchanged. Its reason
     also shows while Farhelm reconnects. A disconnect for an edit, an adoption, a hold or a Retry is not a loss and
     leaves no reason. A session list refresh that fails after reconnecting keeps the reason.\n\nWhy: a badly loaded
     host can reconnect within seconds and be lost again, so ending the reason on reconnecting would hide it every
     time."
   - **`enforced_by`:** Add the new drop-retention and closed-vs-nudge race tests beside `review`.

6. **`R-B9B3D`** (`crates/farhelm-helm/src/client/CONTRACT.md`, summary and detail, PR 3 — follows directly from settled
   behavior):
   - **Current (summary):** "A missing Tailscale peer or advertised key stops the connection or provisioning attempt
     before SSH runs."
   - **Planned (summary):** "A missing Tailscale peer or advertised key stops the connection or provisioning attempt
     before SSH runs. A peer Tailscale reports as offline is still tried."
   - **Planned (detail, appended):** "Tailscale's offline report can lag. It never stops an attempt. When SSH sign-in
     fails or times out, it adds a sentence after any specific SSH failure. It is not part of the peer comparison
     (R-HG9BC, R-8T5AV)."

7. **Manifest fix (`crates/gui/farhelm-gui/src/session_pane/CONTRACT.md`, PR 2 — follows directly from settled
   behavior):**
   - **Current:** `implements_rules` does not list `"R-8E43S"`.
   - **Planned:** Add `"R-8E43S"` to `implements_rules`, since `session_pane/unavailable.rs` displays the local
     no-supervisor instruction that `R-8E43S` governs.

### Concern checklist

- **`R-3BX7G` (supervisor wire):** No. No helm–supervisor protocol messages, framing, hello, streams, or
  `PROTOCOL_VERSION` change.
- **`R-6D400` (terminal and agent host wire):** No. Terminal-host and agent-host wire formats, adoption, and checkpoints
  are untouched.
- **`R-RDJKN` (release site and web):** No. No changes to `get.farhelm.io`, `farhelm.io`, or feedback endpoints.
- **`R-ZM4W8` (persisted state):** No. No database schema, migration, file format, or persisted default changes. The
  dropped-connection failure retention is in-memory only.
- **`R-QMPWJ` (running sessions):** No. No changes to running-session paths, hooks, or resume compatibility.
- **`R-C5698` (installer and updater layout):** No. No changes to installer, updater, Mac bundle, or release site.
- **Older/newer wire or persisted format:** No. All changes are error wording, in-memory diagnostic retention, and
  optional serde-defaulted JSON reading (`Peer.online`).
- **Restart survival / running sessions across update:** No. `HostState::Duplicate` and `SignInNeeded` persistence are
  unchanged; dropped-connection failure is in-memory only.
- **Installer/updater/Mac bundle/release site:** No.
- **Agent CLI surface / agent terminal:** Yes (wording alignment only). `sessions::refusal_text` includes
  `skew_remediation`'s updated sentence on `VersionSkew`, and host management refusals from `HostStoreError` /
  `ManagerError` replace `host <n>` with plain wording while keeping HTTP status codes, `ErrorKind`,
  `"nothing was queued"`, and `R-SD8RV` / `R-H3RQE` redaction intact (opened `CONTRACT/agent-cli-core.md`,
  `crates/SHARED/agent-relay.md`, `crates/farhelm-helm/src/sessions/CONTRACT.md`, and
  `crates/farhelm-helm/src/agent_requests/CONTRACT.md`).
- **Outbound connection / credential flow / trust decision / destructive action:** No. `Peer.online` is read from the
  existing local `tailscale status --json` call and never weakens host-key pinning or blocks dials; `control_path` keeps
  `ssh -G` stderr strictly inside the private `CommandFailure` detail and never exposes `ssh -G` stderr or stdout to
  logs or agent replies (`R-H3RQE`, `R-9AFPY`).
- **Per-harness or per-provider branch outside maps:** No. All host-kind and route checks use exhaustive `HostKind`,
  `ProviderUi`, and `ProcessRoute` dispatch (`R-48XTJ`, `R-R73TB`).
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):** Checked. No new buttons, async
  UI operations, or overlapping state transitions are introduced; Add host, Adopt, Retry, Update, and Hosts panel
  controls keep their existing modal/busy guards.

### Execution-time spec review

At step 11 (`plans/.agents/executing.md`, "Executing one plan", step 11), run the whole-stack spec-compliance review
once across `<stack-base>..<stack-tip>`, governed by `.agents/spec-compliance-review.md`, "Repeating a review". Any rule
change not listed in `### Must change` (or `## Decisions`) that qualifies under `.agents/spec-compliance-review.md`,
"Rules that need the maintainer" is a block (`plans/.agents/executing.md`, "Executing one plan", step 10). Verified
local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
