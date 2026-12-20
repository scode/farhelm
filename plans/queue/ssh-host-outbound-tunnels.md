# Goal: Outbound tunnels for ordinary SSH hosts (`ssh-host-outbound-tunnels`)

Extend Farhelm's supervisor-protocol outbound tunnels ("Tunnels to your side", currently offered only on Podman and
Tensorlake recipes) to ordinary SSH hosts: persist per-host outbound tunnels in `helm.db`, expose them through a new
Host settings → **Tunnels** section with an explicit remote-host-access warning, run them over the existing supervisor
connection with live status and failure alerts in Hosts, protect them across identity adoption and power loss, and
support opt-in configuration export with strict untrusted-bundle import validation.

## Source TODO entry (verbatim)

- **Outbound tunnels for ordinary SSH hosts.** Extend recipe outbound tunnels so ordinary SSH hosts can expose local
  services into remote sessions too. Asked for by the maintainer while planning `ssh-host-credentials` (which scopes
  ordinary SSH host settings to credentials only).

## Decisions already made

1. **Scope & host eligibility (settled 2026-12-19):** Inline per-host outbound tunnel list ("Tunnels to your side"
   supervisor-protocol raw-TCP relays, never SSH port forwarding) on **ordinary SSH hosts only** (`HostKind::Ssh`).
   Excluded: `HostKind::Local`, `HostKind::Tensorlake`, `HostKind::Podman`, and `HostKind::Unrecognized`. When an
   ordinary SSH host is also a Podman container host, its own outbound tunnels apply only to the SSH host while
   containers on it keep using their recipe's tunnels.
2. **Edit lifecycle on a connected ordinary SSH host (settled 2026-12-19, Option A):** Saving changed outbound tunnels
   (including clearing all tunnels to `[]`) on a **connected** ordinary SSH host retires the active `SupervisorClient`
   and immediately reconnects (reusing the shared SSH `ControlMaster`, so no repeat SSH sign-in/2FA in the common case,
   and running sessions stay alive), with **no protocol version bump**. A no-op save skips reconnect and feed bump.
   Non-connected, frozen, sign-in-waiting, identity-mismatch, duplicate, owned-elsewhere, or held hosts are **never**
   woken or dialed (`R-K0SBY`, `R-DG7E9`, `R-Y54PP`, `R-E8182`). Handle the race window where a save commits while
   `HostActor::connected_resources()` is still running before `serve()` publishes `ActorStatus.client` so stale tunnels
   never stay active. Host settings → Tunnels Save refuses while `launch_in_flight` is true on that host (`R-9XYC5`,
   matching Destination and Tailscale).
3. **Silent-helm listener-close watchdog (settled 2026-12-19):** Enable `--stdin-idle-limit-secs 120` and the 30-second
   client writer heartbeat on ordinary SSH host connections **when that host has outbound tunnels configured**
   (`tunnels_json` non-empty). Ordinary SSH hosts with no outbound tunnels configured keep no input-silence deadline
   (`R-6E396`). This preserves `R-RXATZ`'s ~2-minute silent-helm close guarantee for every host with active outbound
   tunnels without risking pre-hello CLI errors on un-updated pre-v0.37.1 remotes that have no tunnels.
4. **Configuration export & import (settled 2026-12-19 / 2026-12-20):** **Opt-in carry** on export via a new
   off-by-default checkbox in **Settings → Export & import** (beside **Include credentials (unencrypted)**), with a
   short, plain-spoken message explaining the implications (that imported SSH hosts will be able to connect to those
   local services on the new machine once connected). Default export (`include_ssh_host_tunnels: false`) scrubs
   `hosts.tunnels_json` to `NULL`. Import always runs automatic structural validation (`check_tunnels` on SSH rows,
   refusing non-NULL on non-SSH rows, with fixed secret-free refusal text echoing no bundle values per
   `R-GTD84`/`R-XQSR9`) and imports valid carried tunnels automatically. During bundle inspection
   (`inspect_config_bundle`), count carried ordinary SSH host outbound tunnels directly from the inspected bundle's
   `helm.db` (no `ConfigBundleManifest` / `FORMAT_VERSION` bump) and expose `ssh_host_tunnels` and
   `ssh_hosts_with_tunnels` on `ConfigBundleCounts`, so the **Import configuration** confirmation dialog
   (`ImportSummary`) explicitly tells the user either how many SSH host outbound tunnels are included (and that imported
   SSH hosts will be able to connect to those local services once connected) or that none are included and importing
   will clear any outbound tunnels configured on ordinary SSH hosts on this Farhelm (`R-D49ES`, `R-MSEN9`).
5. **Security warning in Host settings → Tunnels GUI (settled 2026-12-19):** In addition to the approved mockup layout
   (**Tunnels** sidebar section after **Credentials**, `"Remote port"` / `"Host"` / `"Port"` row fields, `+ Add tunnel`,
   pinned-footer `Discard`/`Save`, sidebar unsaved dot, and Host details status lines), the Tunnels configuration
   section MUST include a clear, explicit reminder **and warning callout** telling the user that anything running on the
   remote SSH host — including other local accounts on a shared machine — can connect to those `127.0.0.1` loopback
   ports while the host is connected.
6. **Spec rule updates confirmed with the maintainer (2026-12-19 / 2026-12-20):** Explicit approval recorded for
   updating `R-MX8V1`, `R-DP4DG`, `R-D2FPQ`, `R-RXATZ`, `R-GTD84` (`CONTRACT/security.md`), `R-D49ES`
   (`CONTRACT/destructive-consent.md`), `R-X654M` (`CONTRACT/global.md`), `R-V1HRE`, `R-NQMYN`, `R-MXNY1`, `R-G8CKR`,
   `R-FDMZZ` (`CONTRACT/hosts-connection.md`), `R-JPHQX` (`CONTRACT/hosts-ui.md`), `R-CC2S1`
   (`CONTRACT/durability-and-upgrades.md`), and `R-GFD8X` (`crates/farhelm-proto/CONTRACT.md`) + companion silent-helm
   rules (`R-6E396`, `R-4KHFN`, `R-V1376`, `R-D7275`) for the conditional SSH-tunnels watchdog. Record maintainer
   confirmations in `spec-lore/HISTORY.md` (and module `HISTORY.md` files per `R-SMCM7`/`R-4DGJ9`).
7. **Per-PR review gate:** Single fresh-context **Opus 5.5** agent at **high** effort with the general review charter
   below.
8. **Delegation mode:** Explicit no-workhorse mode.

## Implementation outline and requirement sources

### Requirement sources

- **User request & settled decisions:** Extend "Tunnels to your side" outbound TCP relays to ordinary SSH hosts with
  Host settings → Tunnels (including a clear multi-user loopback warning), Option A reconnect-on-save, 2-minute watchdog
  when tunnels are configured, opt-in export checkbox with user-understandable implication note, strict import
  validation, and removal of the covered `TODO.md` entry.
- **Binding repository constraints:** `R-48XTJ` (exhaustive `HostKind` dispatch), `R-S6GA7`/`R-CWTPV` (ownership layer
  on mutating HTTP routes), `R-7D4YH` (`synchronous=FULL` on trust-revoking `save_host_tunnels`), `R-9D0C6` (append-only
  `hosts` migration without table rebuild), `R-BN9KY`/`R-KT45S` (helm owns destination snapshot; supervisor never
  supplies destinations), `R-R70J7` (SSH port forwarding stays disabled), `R-W6A8Z`/`R-BWV30`/`R-8GDN4` (single atomic
  claim per connection, max 32 unique nonzero ports != 22, 64 concurrent relay cap), `R-KRECB`/`R-NQMYN`/`R-MXNY1`
  (required `expected_identity` on save; reset on identity adoption), `R-SJP4K` (never close shared `ControlMaster` when
  retiring `SupervisorClient`), `R-GTD84`/`R-XQSR9`/`R-DT3YT`/`R-D49ES`/`R-MSEN9` (untrusted bundle validation,
  frame-captured export checkbox state, import confirmation disclosing carried or cleared SSH host outbound tunnels and
  authorizing only that inspected digest), `R-VJ0D4`/`R-CYFE7`/`R-G9KB0`/`R-67WK1`/`R-97RYH` (Host settings split-dialog
  lifecycle, 15-combination close-discard guard, `ActionFrame`, untouched-draft pushes, stale-identity freeze),
  `R-JPHQX`/`R-EQYJ5`/`R-X5SGW` (attention list and amber dot never overriding blocking red phases), `website/AGENTS.md`
  (no edits to `website/src/content/docs/`).
- **Planner-proposed implementation choices:**
  - Reuse `farhelm_proto::recipes::Tunnel` (and `strict::Tunnel` inside `SaveHostTunnels` with
    `#[serde(deny_unknown_fields)]` and explicit required `expected_identity: Option<String>`), extracting shared
    host-neutral `check_tunnels(&[Tunnel])` (no `"sandbox port 22"` wording for ordinary SSH hosts).
  - Unify or cleanly share `Tunnels` (`crates/farhelm-helm/src/tensorlake/tunnels.rs`): extract a shared
    `start_definitions` core so `start_with_fake` and direct host tunnels share the exact `run_relays` / backoff /
    `TunnelLease` engine with zero duplication; either hold one shared `Arc<Tunnels>` across `Tensorlake`, `Podman`, and
    `ConnectionManager` (mirroring `CredentialDelivery`) or hold a host `Tunnels` on `ConnectionManager` with exhaustive
    `HostKind` dispatch.
  - Keep `ConfigBundleManifest` (`FORMAT_VERSION = 1`) unchanged: add
    `#[serde(default)] pub include_ssh_host_tunnels: bool` to `ExportConfigRequest` and
    `#[serde(default)] pub ssh_host_tunnels: u32` + `#[serde(default)] pub ssh_hosts_with_tunnels: u32` to
    `ConfigBundleCounts` (`crates/farhelm-proto/src/gui_api/config_bundle.rs`), scrub `hosts.tunnels_json` to `NULL` in
    `config_bundle.rs::scrub` unless `include_ssh_host_tunnels` is `true`, compute the tunnel counts in
    `LoadedBundle::counts()` from decoded ordinary SSH hosts in `helm.db`, and validate carried `hosts.tunnels_json`
    with `check_tunnels` on import (refusing invalid rows or non-NULL on non-SSH rows with a fixed secret-free
    sentence).
  - In `crates/farhelm-helm/src/store.rs`, provide both a bulk lenient read for `host_views()` (avoiding N+1 queries;
    unreadable JSON lists empty so Hosts stays readable) and a single-host fallible read for `connected_resources()`
    (failing closed with `TunnelState::Failed` and zero claimed ports if stored JSON is corrupt).
  - In `crates/gui/farhelm-gui/src/`, share only a small stateless tunnel-row/draft helper (`TunnelDraft`,
    parsing/`check_tunnels`, 3-field row renderer) between `settings/recipes/` and `hosts/settings/tunnels.rs`, placing
    it in an existing non-`mixed` module both already depend on (such as `crates/gui/farhelm-gui/src/components/` or
    `crates/gui/farhelm-gui/src/settings/recipes/`, since `crates/gui/farhelm-gui/src` is `mixed`) or claiming any new
    file explicitly with `[[owns]]` in the owning module's `CONTRACT.md`, while keeping `HostTunnelsSection` separate
    from `RecipeEditor` and `HostCredentialsSection` (different push/draft/reply contracts).

### Planned PR stack (3 PRs)

1. **PR 1 (`plan/ssh-host-outbound-tunnels/01-proto-store-and-bundle`):**
   - `crates/farhelm-proto`: extract host-neutral `check_tunnels` in `src/recipes.rs`, add `SaveHostTunnels` (strict
     `deny_unknown_fields`, required `expected_identity`, `strict::Tunnel`),
     `HostView.outbound_tunnels: Option<Vec<Tunnel>>`, `HostView.tunnels: Option<TunnelView>`, `ApiPath` route for
     `/api/hosts/{id}/tunnels` (`src/ui_channel/path.rs`), `#[serde(default)] pub include_ssh_host_tunnels: bool` on
     `ExportConfigRequest`, and `#[serde(default)] pub ssh_host_tunnels: u32` +
     `#[serde(default)] pub ssh_hosts_with_tunnels: u32` on `ConfigBundleCounts` (`src/gui_api/config_bundle.rs`).
   - `crates/farhelm-helm/src/store.rs`: append-only `helm.db` schema migration (next `SCHEMA_VERSION`, currently 111;
     renumber cleanly if `main` advances) adding
     `hosts.tunnels_json TEXT CHECK (tunnels_json IS NULL OR (kind = 'ssh' AND tensorlake_sandbox IS NULL AND environment_provider IS NULL AND json_valid(tunnels_json)))`
     without rebuilding `hosts`; exhaustive `HostKind::has_own_tunnels()`; bulk lenient read for `host_views` +
     single-host fallible read for `connected_resources`; `Store::save_host_tunnels` enforcing `expected_identity` and
     committing with `call_full_sync_if(true, ...)` (`R-7D4YH`); `Store::adopt_identity` clearing `tunnels_json = NULL`
     in the same immediate transaction (`R-NQMYN`); historical schema fixtures and unit tests (including `FULL`-sync
     test mirroring `trust_revocations_commit_with_full_sync`).
   - `crates/farhelm-helm/src/store/config_bundle.rs` & `config_routes.rs` &
     `crates/farhelm-helm-client/src/transfers.rs` (plus `fake/transfers.rs`): thread `include_ssh_host_tunnels`
     (default `false`); `scrub` clears `hosts.tunnels_json = NULL` unless opted in; import (`HOST_COLUMNS` /
     `decode_hosts`) strictly decodes and validates `tunnels_json` with `check_tunnels`, refuses non-NULL on non-SSH
     rows, returns fixed secret-free refusals echoing no bundle values (`R-GTD84`/`R-XQSR9`), and populates
     `ConfigBundleCounts.ssh_host_tunnels` and `ssh_hosts_with_tunnels` in `LoadedBundle::counts()` for both
     `inspect_config_bundle` and `apply_config_bundle`, with unit tests for malformed JSON, port 22, >32 tunnels,
     non-SSH rows, opt-out scrubbing, opt-in round-trip, and inspection counts.
   - Update PR 1 specs & manifests: `crates/farhelm-proto/CONTRACT.md` (`R-EAETN`, `R-MV2BV`, add
     `"crates/farhelm-proto/src/gui_api"` to `depends`), `crates/farhelm-proto/src/gui_api/CONTRACT.md` (new host
     outbound-tunnel wire rule parallel to `R-KRECB`, plus `ExportConfigRequest` and `ConfigBundleCounts`),
     `crates/farhelm-helm/src/store/CONTRACT.md` (`R-7D4YH`, `R-WK3VG`, `R-YDKKK`, `R-YQD2C`, new `hosts.tunnels_json`
     rule parallel to `R-KYHFQ`), `CONTRACT/durability-and-upgrades.md` (`R-CC2S1`), `CONTRACT/security.md` (`R-GTD84`).

2. **PR 2 (`plan/ssh-host-outbound-tunnels/02-helm-runtime-and-route`):**
   - `crates/farhelm-helm/src/tensorlake/tunnels.rs`: factor shared `start_definitions` core and expose direct
     host-tunnel start/stop/view for ordinary SSH hosts (reusing `run_relays`, retry backoff, and `TunnelLease`).
   - `crates/farhelm-helm/src/access.rs`, `transport.rs`, & `client.rs`: enable `--stdin-idle-limit-secs 120` and the
     30-second client writer heartbeat on ordinary SSH host supervisor connections when the host has non-empty
     configured outbound tunnels (`tunnels_json`), keeping no input-silence deadline for ordinary SSH hosts without
     outbound tunnels and keeping `RemoteRoute::Ssh`'s serialized confirmation-plan JSON unchanged
     (`R-52NYZ`/`R-80YAP`). Keep `RemoteRoute::stdin_idle_limit_secs()` environment-only so
     `provisioning::backend::probe_script` never passes `--stdin-idle-limit-secs` on ordinary SSH host discovery,
     Update, or Uninstall probes (`R-36WYV`, `R-DMXPN`), applying the conditional `--stdin-idle-limit-secs 120` only on
     the supervisor transport connection (`SystemTransport::connect` / supervisor `stdio_argv`). Read the dial-time
     watchdog boolean once per attempt (carrying `watchdog_enabled: bool` on `TransportConnection` from
     `SystemTransport::connect` into `SupervisorClient::start_for_host_with_heartbeat` and `AttemptOutcome::Connected`)
     so `--stdin-idle-limit-secs 120` and the 30-second heartbeat never disagree on one connection.
   - `crates/farhelm-helm/src/manager.rs`, `hosts.rs`, `lib.rs`:
     - Acquire `_tunnels` in `HostActor::connected_resources()` for `HostKind::Ssh` with non-empty `tunnels_json`
       (registering any ordinary SSH credential lease before awaiting tunnel storage reads and never returning early
       before tunnels when `credential_delivery` is `None`, per `R-XVWGW`; failing closed with `TunnelState::Failed` and
       zero listeners on corrupt stored JSON; racing read against actor nudge per `R-53E23`; stopping cleanly on
       disconnect, adoption, or removal). If `AttemptOutcome::Connected` reaches `connected_resources()` for an ordinary
       SSH host with non-empty `tunnels_json` and `!watchdog_enabled` (tunnels saved while `dial()` was in flight),
       retire that client and reconnect immediately with the watchdog enabled rather than claiming outbound tunnels on a
       watchdog-less connection (never waking non-connected, frozen, sign-in-waiting, or held hosts). Add unit tests
       pinning both this `Connecting`-to-`connected_resources()` reconnect race and that `probe_script` omits
       `--stdin-idle-limit-secs` for ordinary SSH hosts with configured outbound tunnels.
     - Add `PUT /api/hosts/{id}/tunnels` under the ownership layer (`R-97TAW`/`R-S6GA7`) with explicit
       `DefaultBodyLimit::max(16 * 1024)` (mirroring `CREDENTIALS_BODY_LIMIT`): validate `check_tunnels` before locking
       (400), serialize under `host_write_lock` (404 unknown host, 409 non-SSH host or `expected_identity` mismatch),
       commit `FULL`-sync store write, bump fleet feed on change (`R-3FF5Q`), skip reconnect/bump on no-op. On a
       connected host (including one mid-`connected_resources()`), retire the active `SupervisorClient` without closing
       its shared `ControlMaster` (`R-SJP4K`) and reconnect immediately; never wake or dial non-connected /
       `SignInNeeded` / `IdentityMismatch` / `Duplicate` / `OwnedElsewhere` / frozen / held hosts (`R-K0SBY`, `R-DG7E9`,
       `R-Y54PP`, `R-E8182`).
     - Populate `HostView.outbound_tunnels` (for every `HostKind::Ssh`) and `HostView.tunnels` (live `TunnelView` when
       connected with an active lease on `HostKind::Ssh`).
   - Add e2e tests in `crates/farhelm/tests/e2e/tcp_relays.rs` covering ordinary SSH host outbound tunnel relay,
     reconnect-on-save (including clearing to `[]` closing remote listeners and no-op skip), identity-adoption reset,
     `expected_identity` conflict refusal, and conditional 2-minute watchdog activation.
   - Update PR 2 specs & manifests: `CONTRACT/security.md` (`R-MX8V1`, `R-DP4DG`, `R-D2FPQ`, `R-RXATZ`, plus manifest
     `scope` and `**Outbound tunnels**` heading), `CONTRACT/global.md` (`R-X654M`), `CONTRACT/hosts-connection.md`
     (`R-V1HRE`, `R-NQMYN`, `R-MXNY1`), `CONTRACT/environments-sandbox-sessions.md` (`R-D7275`),
     `crates/farhelm-proto/CONTRACT.md` (`R-GFD8X`), `crates/farhelm-helm/src/client/CONTRACT.md` (`R-37Z8X`,
     `R-6E396`), `crates/farhelm/CONTRACT.md` (`R-4KHFN` + `implements_rules = ["R-RXATZ"]`),
     `crates/farhelm-helm/src/environment/CONTRACT.md` (`[[owns]]` reasons) & `INTERNALS.md` (`R-PNGPJ`, `R-53E23`,
     `R-J4A4R`, `R-6AJ10`, `R-V1376`), `crates/farhelm-helm/src/manager/CONTRACT.md` (add
     `implements_rules = ["R-MX8V1", "R-DP4DG", "R-D2FPQ", "R-RXATZ"]` + new `PUT /api/hosts/{id}/tunnels` rule parallel
     to `R-M6FBY`), and record maintainer confirmations in `spec-lore/HISTORY.md` and module `HISTORY.md` files
     (`R-SMCM7`/`R-4DGJ9`).

3. **PR 3 (`plan/ssh-host-outbound-tunnels/03-gui-host-tunnels-and-export`):**
   - Factor a small stateless tunnel-row/draft helper shared with `crates/gui/farhelm-gui/src/settings/recipes/`,
     placing it in an existing non-`mixed` module both `hosts` and `settings/recipes` already depend on (`components/`
     or `settings/recipes/`) or explicitly claiming the new file via `[[owns]]` in the owning module's `CONTRACT.md` so
     `spec-for check` passes.
   - `crates/gui/farhelm-gui/src/hosts/offers.rs`: add exhaustive `HostKind::offers_tunnels()` (`HostKind::Ssh => true`,
     all others `false`).
   - `crates/gui/farhelm-gui/src/hosts/settings.rs` & new `crates/gui/farhelm-gui/src/hosts/settings/tunnels.rs`:
     - Add `Page::Tunnels` right after `Page::Credentials` on ordinary SSH hosts only, using `"Remote port"`, `"Host"`,
       `"Port"` labels, `+ Add tunnel`, pinned-footer `Discard` / `Save` (`ActionFrame`, `R-G9KB0`), sidebar unsaved
       dot, `Work::Save` under `OpKey::host` holding close while saving, all 15 non-empty close-confirmation
       combinations in sidebar order (`Connection`, `Checkouts`, `Credentials`, `Tunnels`, `R-CYFE7`) + Discard race
       guard, `expected_identity` freeze, untouched-draft push updates (`R-67WK1`), `launch_in_flight` refusal
       (`R-9XYC5`), updated `FOOTER_NOTE_WITH_CREDENTIALS`, and a clear, prominent warning callout (with accessible text
       per `R-R6TZG`) explaining that any process or local account on the remote SSH host can connect to those
       `127.0.0.1` ports while connected (and that these are separate from desktop localhost links).
   - `crates/gui/farhelm-gui/src/hosts/identity/phase.rs`, `hosts/menu.rs`, & `session_list/attention.rs`: update
     `phase::tunnels(host)` to check top-level `host.tunnels` first so ordinary SSH hosts automatically get Host details
     mapping lines, `Tunnels up` / `Tunnels failed`, amber dot (never overriding red `Attention` phases), and
     `Tunnels failed` attention rows; also update `phase::remedy` for `HostStateView::IdentityMismatch` and the Adopt
     menu item hover help (`hosts/menu.rs`) to state that adopting resets permissions to ask and clears saved
     credentials and configured outbound tunnels (`R-4J7VJ`, `R-NBDPZ`, `R-NQMYN`), updating matching assertions in
     `hosts/remedies/tests.rs` and `hosts/identity/phase/tests.rs`.
   - `crates/gui/farhelm-gui/src/settings/transfer.rs` & `settings/search.rs`:
     - Add off-by-default **"Include SSH host outbound tunnels"** checkbox in **Settings → Export & import** (beside
       **Include credentials (unencrypted)**), starting unchecked each time Settings opens (`R-5YFKT`), with a short,
       plain-spoken explanation of the implication (accessible text per `R-R6TZG`, explaining that imported SSH hosts
       will be able to connect to those local services on the new machine once connected), frame-captured on click
       (`R-DT3YT`), indexed in Settings search (`R-JTDBW`).
     - Update `ImportSummary` (beside `Credentials`) so the **Import configuration** confirmation dialog explicitly
       states whether the bundle includes ordinary SSH host outbound tunnels (`R-D49ES`, `R-MSEN9`): when
       `counted.ssh_host_tunnels > 0`, show e.g.
       `"SSH host outbound tunnels: included (N tunnel(s) across M host(s); imported SSH hosts will be able to connect to those local services once connected)."`
       ; when `0`, show e.g.
       `"SSH host outbound tunnels: not included. Importing will clear any outbound tunnels configured on ordinary SSH hosts on this Farhelm."`
       Add unit tests in `transfer_tests.rs` covering the reopen-unchecked export checkbox, frame-capture, Settings
       search indexing, and both included and not-included `ImportSummary` lines.
   - Add GUI unit tests (`hosts/settings/tests.rs`, `hosts/offers/tests.rs`, `hosts/identity/phase/tests.rs`,
     `hosts/remedies/tests.rs`, `session_list/attention/tests.rs`, `session_list/host_rail/tests.rs`,
     `settings/transfer_tests.rs`) and golden scenes (`goldens/hosts.rs`, `goldens/settings.rs`, `tests/goldens.txt`).
   - Update PR 3 specs: `CONTRACT/hosts-connection.md` (`R-G8CKR`, `R-FDMZZ`, `R-48RSY`, `R-MQYRV`, new Host settings
     Tunnels rule parallel to `R-WTKZZ`), `CONTRACT/hosts-ui.md` (`R-JPHQX`), `CONTRACT/settings-and-preferences.md`
     (`R-5YFKT`), `CONTRACT/destructive-consent.md` (`R-D49ES`, recording the 2026-12-20 maintainer confirmation in
     `spec-lore/HISTORY.md` per `R-SMCM7`), `crates/gui/farhelm-gui/src/hosts/CONTRACT.md` (`R-9XYC5`),
     `crates/gui/farhelm-gui/src/store/CONTRACT.md` (`R-XTSRJ`), `crates/gui/farhelm-gui/src/hosts/INTERNALS.md`
     (`R-VJ0D4`), `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` (`R-EQYJ5`), and `spec-lore/` reconciliations
     (`spec-lore/crates/gui/farhelm-gui/src/hosts/HISTORY.md` and `session_list/HISTORY.md` per `R-4DGJ9`).
   - Leave `website/src/content/docs/` untouched (`website/AGENTS.md`); optionally drop a short factual pointer note in
     `website/docs-notes.d/ssh-host-outbound-tunnels.md`.
   - Remove the covered `TODO.md` entry in `## Near term` and add a `releasing/changelog.d/` fragment per `AGENTS.md`
     ("Changelog fragments").
   - Run the step-11 holistic user-facing text review (`.agents/user-facing-text-review.md`, `gemini-4-neon` high via
     Antigravity) across all new GUI labels, warning copy, export checkbox copy, and error sentences.

### Scope reassessment

Before implementing a substantial departure from the outline above, run a fresh-context review at the executing
session's own model and effort with this exact charter:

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

Supply the request, decisions, outline, current diff, and proposed departure. Apply the unattended fallback boundary
below.

## The checkout

This goal runs inside the checkout the executing session runs in — the nearest Git worktree or jj workspace containing
the session's working directory. Confirm that a remote of that nearest checkout points at GitHub repository
`scode/farhelm` before starting the resume protocol; otherwise stop and write nothing. Every project path here is
relative to that checkout's root.

## Resume protocol

Right after confirming the checkout, obtain the plan's record directory with
`cargo xtask records path plan/ssh-host-outbound-tunnels` (`plans/.agents/outside-files.md`, "Files outside the
repository") and invoke `agent-resumeable` with that record's `log.md`. Cross-check any existing `log.md` against open
`plan/ssh-host-outbound-tunnels/*` PRs on GitHub and any `## Decisions` in this file. Follow
`plans/.agents/executing.md`, "Executing one plan".

## Execution mode

Explicit **no-workhorse mode**: do not delegate work to weaker models or lower effort, and do not invoke, load, or
follow `scode-galaxy-brain` or `scode-model-routing` (stop `scode-galaxy-brain` if active). Same-model sub-agents at the
executing session's own model and effort are allowed at the executing agent's judgment. The sub-agents required by
`plans/AGENTS.md`, "Sub-agents this file requires" (including the step-11 `gemini-4-neon` high user-facing text review),
and the Opus 5.5 high review gate below are exempt. Launch non-native models via `scode-harness-shellout`.

## PR discipline

Build a linear stack of draft PRs on the step-6 base (`main@origin`, or this plan's own open PRs on resume, never
rebasing mid-stack or before delivery per `plans/.agents/executing.md`, steps 6, 8, and 11) using `jjstack`. Name
bookmarks `plan/ssh-host-outbound-tunnels/<nn>-<short-name>`. Never mark a PR ready, never merge, never edit `plans/`,
and never edit `website/src/content/docs/`. Restructure PRs in place rather than stacking fixups. Follow `AGENTS.md`
("Conventional Commits", "Changelog fragments", "TODO.md and FLAKES.md", "Tests and validation").

## Review gate

Before finishing any PR, run a single fresh-context **Opus 5.5** agent at **high** effort (explicit demand; native or
via `scode-harness-shellout`) with this complete charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named findings file, most
> severe first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS
> state.

Pass the executing checkout root, PR commit range or bookmark, this goal file with any `## Decisions`, and a scratch
findings path. Resolve findings before spec-compliance review.

## Resource watchdog

Right after the resume protocol and before the first delegation, start `scode-build-goal`'s Deno `scripts/watchdog`
(resolved with `realpath`). Place its status file at `farhelm-plan-ssh-host-outbound-tunnels-watchdog.json` in the
parent directory of the executing checkout (never in the record directory). Watch the executing checkout root, `$HOME`,
`/tmp`, the status file's parent directory, your `/tmp/farhelm-tmp/<id>/` scratch directory, and any worktree/build
directory on another filesystem at a 60-second interval with default alert thresholds. Verify on throwaway scratch files
first, run `watchdog check` before launches and at natural boundaries, act immediately on alerts/stale states, and stop
owned monitors at close.

## Decision logging and unattended fallback

Log major decisions in `log.md` with a `DECISION` label and alternatives considered. Per `plans/AGENTS.md`, "Unattended
means no questions", never ask the maintainer anything in conversation — not even an optional question or offer. Resolve
routine forks within agreed scope and log them; block via `queue block` (`plans/.agents/executing.md`, step 10) for any
material scope expansion, weakened guarantee, or unlisted maintainer-gated spec change. Put things to know and optional
follow-ups into the final report as statements.

## Done criterion

Every PR in the 3-PR stack exists as a draft, passes its Opus 5.5 high review gate, passes its step-8 spec-compliance
review and the step-11 whole-stack spec-compliance review, passes the step-11 holistic user-facing text review, passes
validation (unit, migration, config-bundle, e2e `tcp_relays`, GUI tests and goldens, `spec-for check`,
`check-test-sleeps.py`, `dprint check`, `check-changelog.py format`), removes the covered `TODO.md` entry, and satisfies
the latest `## Decisions` entry if any. Delivering the report is the executor's closing step.

## Spec compliance

Governs execution-time spec-compliance review (`plans/.agents/executing.md`, steps 8 and 11) and
`.agents/spec-compliance-review.md`, "Repeating a review". Any unlisted rule change needing the maintainer is a block
(`plans/.agents/executing.md`, step 10). Verified local text and spec corrections do not restart ordinary code review,
scope reassessment, or unaffected runtime checks.

### Must honor

- `R-48XTJ` (`INTERNALS.md`): Exhaustive `HostKind` dispatch (`has_own_tunnels`, `offers_tunnels`), no wildcards or
  `kind ==` in shared code.
- `R-S6GA7`, `R-CWTPV`, `R-97TAW` (`INTERNALS.md`, `crates/farhelm-helm/CONTRACT.md`): `PUT /api/hosts/{id}/tunnels`
  runs inside the helm's ownership middleware with an explicit body cap.
- `R-PKF9T`, `R-6DMQT`, `R-KT45S`, `R-BN9KY`, `R-CZJE4`, `R-S4PS3` (`INTERNALS.md`, `CONTRACT/global.md`): Policy lives
  solely in the owning helm; supervisor stays host-kind-agnostic and never supplies tunnel destinations or channel IDs;
  64-relay admission cap (`R-8GDN4`) holds on both sides.
- `R-RVEBF` (`INTERNALS.md`), `R-9D0C6` (`crates/farhelm-helm/src/tensorlake/INTERNALS.md`), `R-3F6RH`
  (`crates/farhelm-helm/src/store/INTERNALS.md`): Append-only `hosts` migration without table rebuild; identity adoption
  clears `tunnels_json` in the same immediate transaction as permissions and credentials; classify `hosts.tunnels_json`
  in `HOST_COLUMNS` and `SSH_HOST_INSERT`.
- `R-R70J7`, `R-ZRGPV`, `R-07RYQ`, `R-9TEP1`, `R-7RVP9` (`CONTRACT/security.md`, `CONTRACT/global.md`): SSH forwarding
  stays disabled; desktop inbound localhost tunnels stay separate (`tunnel_consent` independent); host-supplied
  strings/errors escape safely.
- `R-W6A8Z`, `R-BWV30` (`crates/farhelm-supervisor/src/service/CONTRACT.md`), `R-FFT4P`, `R-8GDN4`, `R-52NYZ`
  (`crates/farhelm-helm/src/client/CONTRACT.md`), `R-80YAP` (`crates/farhelm-helm/src/tensorlake/INTERNALS.md`),
  `R-36WYV`, `R-DMXPN` (`crates/farhelm-helm/src/provisioning/CONTRACT.md`): Single atomic claim per full-authority
  connection (max 32 unique nonzero ports != 22), 64-relay admission cap on both sides, `RemoteRoute::Ssh`
  confirmation-plan JSON unchanged, ordinary SSH provisioning probes (`probe_script`) never pass
  `--stdin-idle-limit-secs` so skewed pre-v0.37.1 remotes remain discoverable and updatable, and no protocol bump
  (`R-GHG95`/`R-BHMV9`/`R-62WE3`).
- `R-Y06B7` (`CONTRACT/global.md`), `R-FCWQN` (`crates/farhelm-helm-client/CONTRACT.md`), `R-SJP4K`
  (`crates/farhelm-helm/src/client/CONTRACT.md`), `R-T9NMW`, `R-K0SBY` (`CONTRACT/hosts-connection.md`), `R-DG7E9`,
  `R-Y54PP`, `R-E8182` (`crates/farhelm-helm/src/manager/INTERNALS.md`), `R-XVWGW`
  (`crates/farhelm-helm/src/credentials/CONTRACT.md`): Reconnect-on-save preserves running sessions and the shared
  `ControlMaster`, never wakes non-connected/sign-in-waiting/frozen/held hosts, destination edits without adoption keep
  saved tunnels, and `connected_resources()` registers credential leases before awaiting tunnel storage reads without
  returning early when `credential_delivery` is `None`.
- `R-X5SGW`, `R-2CZJV`, `R-X9NQB`, `R-NBDPZ` (`CONTRACT/hosts-ui.md`), `R-4J7VJ` (`CONTRACT/desktop-chrome-and-ui.md`),
  `R-R6TZG` (`CONTRACT/keyboard-focus.md`): Amber tunnel-failure dot never overrides blocking red phases or required
  protocol-skew updates; Adopt menu hover help and `IdentityMismatch` remedy accurately state clearing outbound tunnels;
  warning and implication callouts expose accessible text.
- `R-D243J`, `R-X423Y` (`crates/farhelm-proto/src/gui_api/CONTRACT.md`), `R-DT3YT`
  (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`), `R-XQSR9` (`crates/farhelm-helm/src/store/CONTRACT.md`), `R-MSEN9`,
  `R-HXPNJ` (`CONTRACT/destructive-consent.md`): Build `/api/hosts/{id}/tunnels` through `ApiPath`; keep
  `FORMAT_VERSION = 1`; frame-capture export checkbox state; refuse untrusted invalid bundles with fixed secret-free
  sentences; configuration import is never skipped by Skip session confirmations and authorizes only what the
  confirmation prompt showed (and that exact SHA-256 digest).

### Must change

**Maintainer-confirmed rule changes (confirmed 2026-12-19; record confirmations in `spec-lore/HISTORY.md` and module
`HISTORY.md` files per `R-SMCM7`/`R-4DGJ9`):**

1. **`R-MX8V1` (`CONTRACT/security.md`) — Confirmed with maintainer (2026-12-19):**
   - **Current:**
     `Supervisors listen on no network port, except IPv4 loopback listeners claimed for configured environment recipe tunnels, which the helm allows only on environment hosts.`
   - **Planned new (summary):**
     `Supervisors listen on no network port, except IPv4 loopback listeners claimed for configured outbound tunnels (environment recipe tunnels on environment hosts, and per-host outbound tunnels on ordinary SSH hosts); the helm never claims them on the local host or unrecognized host kinds.`
     (Detail discloses that on a shared ordinary SSH host, an IPv4 loopback listener is reachable by any local process
     or account on that host, not only Farhelm sessions.)
2. **`R-DP4DG` (`CONTRACT/security.md`) — Confirmed with maintainer (2026-12-19):**
   - **Current:**
     `Recipe tunnels relay raw TCP from environment loopback ports over the supervisor connection to destinations in the helm's recipe snapshot only.`
   - **Planned new (summary):**
     `Outbound tunnels relay raw TCP from configured remote IPv4 loopback ports on environment hosts and ordinary SSH hosts over the supervisor connection to destinations in the helm's own connection snapshot only.`
     (Detail covers both recipe snapshots and ordinary SSH host snapshots, and discloses multi-user SSH host loopback
     reachability.)
3. **`R-D2FPQ` (`CONTRACT/security.md`) — Confirmed with maintainer (2026-12-19):**
   - **Current:**
     `Recipe tunnels stop on disconnect, suspend or removal, retry with backoff while connected, show status per mapping, and turn the host's dot amber on failure.`
   - **Planned new (summary):**
     `Outbound tunnels stop on disconnect, suspend, identity adoption, removal, or saving changed SSH host tunnels (immediate reconnect on connected ordinary SSH hosts; recipe edits apply on next connection), retry with backoff while connected, show status per mapping, and turn a connected host's dot amber on failure (preserving blocking red phases, R-X5SGW).`
     (Detail keeps "Recipe edits take effect on the next connection" alongside Option A immediate retire-and-reconnect
     on connected ordinary SSH hosts while non-connected hosts keep the saved list for their next connection.)
4. **`R-RXATZ` (`CONTRACT/security.md`) — Confirmed with maintainer (2026-12-19):**
   - **Current:** Title `### R-RXATZ: Recipe tunnels die with the helm`; summary
     `Tunnel listeners close within seconds if the helm process dies and within about two minutes if its machine goes silent; disconnecting leaves no separate tunnel connection that could keep a sandbox awake.`
   - **Planned new:** Title `### R-RXATZ: Outbound tunnels die with the helm`; summary unchanged; detail notes that the
     ~2-minute stdin watchdog runs on environment hosts and on ordinary SSH hosts with configured outbound tunnels
     (`R-GFD8X`, `R-6E396`). (Also update `CONTRACT/security.md` front-matter `scope` to
     `SSH policy and outbound tunnels` and its summary heading from `**Environment recipe tunnels**` to
     `**Outbound tunnels**`.)
5. **`R-GTD84` (`CONTRACT/security.md`) & `R-CC2S1` (`CONTRACT/durability-and-upgrades.md`) — Confirmed with maintainer
   (2026-12-19):**
   - **Current (`R-GTD84` summary):**
     `Configuration export and import are loopback desktop-UI operations only (never exposed to supervisors or the agent CLI); export excludes installation identity and secrets by default, warns and writes mode 0600 when credentials are opted in unencrypted, and import validates and migrates untrusted bundles in a bounded, defensive private temp directory before touching live state.`
   - **Planned new (`R-GTD84` summary):**
     `Configuration export and import are loopback desktop-UI operations only (never exposed to supervisors or the agent CLI); export excludes installation identity, secrets, and ordinary SSH host outbound tunnels by default, warns and writes mode 0600 when credentials are opted in unencrypted (and explains the local-service reachability implication when SSH host outbound tunnels are opted in), and import validates and migrates untrusted bundles in a bounded, defensive private temp directory before touching live state.`
     (Detail & `R-CC2S1`: export excludes ordinary SSH host outbound tunnels by default and includes them only when
     opted in via **Settings → Export & import** with a clear implication note; import structurally validates carried
     SSH host tunnels with `check_tunnels` and refuses invalid rows or non-SSH tunnel data with fixed secret-free
     sentences per `R-XQSR9`.)
6. **`R-D49ES` (`CONTRACT/destructive-consent.md`) — Confirmed with maintainer (2026-12-20, record in
   `spec-lore/HISTORY.md` per `R-SMCM7`):**
   - **Current (summary):**
     `Configuration import always asks for confirmation (never skipped by Skip session confirmations), summarizes the inspected bundle and any version mismatch or discarded Settings drafts, warns that importing replaces active configuration, and authorizes only that exact inspected bundle SHA-256 digest.`
   - **Current (detail sentence):**
     `The question summarizes the bundle the helm inspected (what it holds, whether it includes credentials, and the Farhelm version it was exported from), says when that version differs from this one, says which unsaved Settings drafts the import would discard, and warns that the import replaces the active configuration.`
   - **Planned new (summary unchanged; detail sentence):**
     `The question summarizes the bundle the helm inspected (what it holds, whether it includes credentials, whether it includes ordinary SSH host outbound tunnels and the local-service access or clearing consequence, and the Farhelm version it was exported from), says when that version differs from this one, says which unsaved Settings drafts the import would discard, and warns that the import replaces the active configuration.`
     (Also add the new `transfer_tests.rs` test names covering included and excluded SSH host outbound tunnels in
     `ImportSummary` to `enforced_by:`.)
7. **`R-X654M` (`CONTRACT/global.md`) — Confirmed with maintainer (2026-12-19):**
   - **Current:** Outbound connection inventory omits user-configured outbound tunnels.
   - **Planned new (detail addition, summary unchanged):** Add bullet:
     `- User-configured outbound tunnels (environment recipe tunnels and ordinary SSH host outbound tunnels): the helm opens raw TCP connections only to destinations in its own saved snapshot for that connection, as governed by part security (R-DP4DG).`
8. **`R-V1HRE` (`CONTRACT/hosts-connection.md`) — Confirmed with maintainer (2026-12-19):**
   - **Current:** Title `No network listeners but recipe tunnels`; summary
     `Supervisors listen on no network port except IPv4 loopback ports a helm claims for an environment host's recipe tunnels, which belong to the claiming connection and close with it.`
   - **Planned new:** Update heading (`No network listeners but outbound tunnels`), summary
     (`for configured outbound tunnels (an environment host's recipe tunnels or an ordinary SSH host's outbound tunnels)`
     and never on the local host), and detail together (dropping the stale "limits claims to environment hosts" clause
     and widening `nor the recipe's destinations` to `nor the tunnel destinations`).
9. **`R-NQMYN` & `R-MXNY1` (`CONTRACT/hosts-connection.md`) — Confirmed with maintainer (2026-12-19):**
   - **Current:** `R-NQMYN` resets permissions and credential choices on identity adoption; `R-MXNY1` exceptions name
     only credential choices.
   - **Planned new:** `R-NQMYN` also clears an ordinary SSH host's configured outbound tunnels (stopping any active
     tunnel lease) on identity adoption; `R-MXNY1` exceptions add ordinary SSH host outbound tunnels (identity-checked
     on save and reset on adoption).
10. **`R-G8CKR` & `R-FDMZZ` (`CONTRACT/hosts-connection.md`) & `R-JPHQX` (`CONTRACT/hosts-ui.md`) — Confirmed with
    maintainer (2026-12-19):**
    - **Current:** `R-G8CKR` summary says `...and on an ordinary SSH host its credentials (list in detail).`; `R-JPHQX`
      lists `Tunnels failed` under environment-only trouble.
    - **Planned new:** Update `R-G8CKR` summary
      (`...and on an ordinary SSH host its credentials and outbound tunnels (list in detail).`) and detail, and
      `R-FDMZZ`, to add **Tunnels** after **Credentials** on ordinary SSH hosts (explicit Save/Discard in pinned footer,
      unsaved dot, footer note); update `R-JPHQX` (summary, detail, and `Why` paragraph) to move `**Tunnels failed**`
      alongside `**Credentials not delivered**` for any connected host with configured outbound tunnels.
11. **`R-GFD8X` (`crates/farhelm-proto/CONTRACT.md`), `R-6E396` (`crates/farhelm-helm/src/client/CONTRACT.md`),
    `R-4KHFN` + `implements_rules = ["R-RXATZ"]` (`crates/farhelm/CONTRACT.md`), `R-V1376`
    (`crates/farhelm-helm/src/environment/INTERNALS.md`), `R-D7275` (`CONTRACT/environments-sandbox-sessions.md`) —
    Confirmed with maintainer (2026-12-19):**
    - **Current:** Ordinary SSH hosts never pass `--stdin-idle-limit-secs 120` or send the 30-second heartbeat;
      `crates/farhelm/CONTRACT.md` does not pin `R-RXATZ`.
    - **Planned new:** Environment routes pass `--stdin-idle-limit-secs 120` + 30-second heartbeat unconditionally;
      ordinary SSH supervisor connections (not provisioning probes, per `R-36WYV`/`R-DMXPN`) pass them when the host has
      configured outbound tunnels (decided once per dial attempt, with immediate reconnect if tunnels are saved while
      dialing so tunnels are never claimed on a watchdog-less connection) and keep no input-silence deadline when it has
      none. `R-D7275` planned summary:
      `Ordinary SSH hosts without configured outbound tunnels, and connections from older helms, have no input-silence deadline (known gap).`
      Add `implements_rules = ["R-RXATZ"]` to `crates/farhelm/CONTRACT.md`.

**Routine / module-level spec updates (follow directly from settled behavior):**

12. **`R-7D4YH`, `R-WK3VG`, `R-YDKKK`, `R-YQD2C`, plus new `hosts.tunnels_json` rule
    (`crates/farhelm-helm/src/store/CONTRACT.md`):** Add `save_host_tunnels` to `R-7D4YH` summary
    (`every save of an ordinary SSH host's credential choices or outbound tunnels`) and detail; add ordinary SSH
    outbound tunnels to `R-WK3VG`; update `R-YDKKK` summary
    (`secrets and ordinary SSH host outbound tunnels only on opt-in (detail)`) and detail, and `R-YQD2C` for carried
    valid `tunnels_json`; add rule parallel to `R-KYHFQ` for `hosts.tunnels_json` (append-only, CHECK constraint,
    fail-closed unreadable rows, adoption reset).
13. **`R-37Z8X` (`crates/farhelm-helm/src/client/CONTRACT.md`):** Widen summary and detail from "from its own recipe
    snapshot" to "from its own outbound-tunnel connection snapshot (recipe or ordinary SSH host)".
14. **`R-PNGPJ`, `R-53E23`, `R-J4A4R`, `R-6AJ10` (`crates/farhelm-helm/src/environment/INTERNALS.md`) &
    `environment/CONTRACT.md` (`[[owns]]`):** Broaden `TunnelLease` snapshot, nudge-cancelled read, claim lifecycle
    (summaries and details), and the `**Recipe tunnels**` heading to cover ordinary SSH host tunnels + Option A
    reconnect-on-save; update `[[owns]]` reasons on `tensorlake/tunnels.rs`.
15. **New `PUT /api/hosts/{id}/tunnels` rule + manifest
    `implements_rules = ["R-MX8V1", "R-DP4DG", "R-D2FPQ", "R-RXATZ"]` (`crates/farhelm-helm/src/manager/CONTRACT.md`):**
    Parallel to `R-M6FBY` (16 KiB cap, shape check before locking, 400/404/409, host write lock, `FULL` sync, feed bump,
    no-op skip, Option A reconnect without waking non-connected hosts, handling `connected_resources` race, and
    retiring/reconnecting if `AttemptOutcome::Connected` arrives with `!watchdog_enabled` and non-empty `tunnels_json`).
16. **`R-EAETN`, `R-MV2BV`, manifest `depends` (`crates/farhelm-proto/CONTRACT.md`) & new host outbound-tunnel wire rule
    (`crates/farhelm-proto/src/gui_api/CONTRACT.md`):** Widen `R-EAETN`'s scope from "Recipe tunnel hosts" to "Outbound
    tunnel hosts (recipes and ordinary SSH hosts)" while keeping the DNS-name / IPv4-literal / bracketed-IPv6-literal
    grammar and existing NOTE intact; widen `R-MV2BV` to state that shared proto validation (`check_tunnels`) also
    covers ordinary SSH host outbound tunnels; add `"crates/farhelm-proto/src/gui_api"` to `depends`; add wire rule
    parallel to `R-KRECB` for `HostView.outbound_tunnels`, `HostView.tunnels`, `SaveHostTunnels`,
    `ExportConfigRequest.include_ssh_host_tunnels`, and `ConfigBundleCounts` (`ssh_host_tunnels`,
    `ssh_hosts_with_tunnels`).
17. **`R-48RSY`, `R-MQYRV`, plus new Host settings Tunnels product rule parallel to `R-WTKZZ`
    (`CONTRACT/hosts-connection.md`):** Add Tunnels to persistent explicit-Save sections and document its scope, Podman
    host separation, desktop localhost tunnel separation, and prominent multi-user remote-host warning.
18. **`R-5YFKT` (`CONTRACT/settings-and-preferences.md`):**
    - **Current summary:**
      `Settings → Export & import saves this helm's configuration to a file and replaces it from one, to move to another machine; credentials go in only behind an unencrypted opt-in, only same-version imports are guaranteed, and an import whose outcome is unknown is reported as one that may have replaced the configuration.`
    - **Planned new summary:**
      `Settings → Export & import saves this helm's configuration to a file and replaces it from one, to move to another machine; credentials go in only behind an unencrypted opt-in and ordinary SSH host outbound tunnels only behind a separate opt-in, only same-version imports are guaranteed, and an import whose outcome is unknown is reported as one that may have replaced the configuration.`
    - **Planned new detail:** Beside **Include credentials (unencrypted)**, document **Include SSH host outbound
      tunnels** — starts unchecked each time Settings opens, carries a short plain-spoken implication note explaining
      that imported SSH hosts will be able to connect to those local services on the new machine once connected, and is
      indexed in Settings search (`R-JTDBW`).
19. **`R-9XYC5` (`crates/gui/farhelm-gui/src/hosts/CONTRACT.md`), `R-XTSRJ`
    (`crates/gui/farhelm-gui/src/store/CONTRACT.md`), `R-VJ0D4` (`crates/gui/farhelm-gui/src/hosts/INTERNALS.md`),
    `R-EQYJ5` (`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`):**
    - `R-9XYC5` planned summary:
      `A host's reconnecting settings saves (destination, Tailscale, and outbound tunnels) refuse while a launch is in flight, but launches do not refuse during them, so they are not in the host-registry set.`
    - `R-XTSRJ` planned detail alignment:
      `A host's reconnecting settings saves (destination, Tailscale, and outbound tunnels) are one-sided and not in the host-registry set (R-9XYC5).`
    - `R-VJ0D4` (plus `spec-lore/crates/gui/farhelm-gui/src/hosts/HISTORY.md` reconciliation per `R-4DGJ9`): extend
      summary and detail to include the Tunnels section (`HostKind::offers_tunnels`, after Credentials) with the same
      whole-dialog lifetime, pinned-footer Discard/Save + `ActionFrame`, sidebar unsaved dot, `Work::Save` under
      `OpKey::host` holding close while saving, single close-discard question covering all 15 non-empty combinations of
      Connection/Checkouts/Credentials/Tunnels + Discard race guard, `expected_identity` freeze, untouched-draft pushes,
      and multi-user loopback warning callout.
    - `R-EQYJ5` (plus `spec-lore/crates/gui/farhelm-gui/src/session_list/HISTORY.md` reconciliation per `R-4DGJ9`):
      planned summary
      `For a sandbox and a container alike, a failed resume and a stopped or failed-to-delete environment are problem rows, and an environment being destroyed is a working "Deleting" row; failed tunnels (while connected) and undelivered credentials are problem rows on a sandbox, a container or an ordinary SSH host, except that a required protocol-skew Update takes precedence over undelivered credentials (R-2CZJV, R-JPHQX).`

### Planning checklist of concerns

- `R-3BX7G` (supervisor wire): No — reuses existing `ClaimTcpTunnelPorts` / `TcpTunnelAccepted` /
  `BeginAcceptedTcpRelay` / `RejectTcpTunnel` and existing channel-0 30s heartbeat with no protocol version bump (opened
  `crates/farhelm-proto/CONTRACT.md`, `crates/farhelm-supervisor/src/service/CONTRACT.md`).
- `R-6D400` (terminal/agent host wire): No.
- `R-RDJKN` (release site/web): No.
- `R-ZM4W8` (persisted state): Yes — adds `hosts.tunnels_json` in `helm.db` (append-only schema step) and opt-in
  export/import in `config_bundle.rs` (opened `crates/farhelm-helm/src/store/CONTRACT.md`,
  `CONTRACT/durability-and-upgrades.md`, `CONTRACT/settings-and-preferences.md`).
- `R-QMPWJ` (running sessions): No — supervisor reconnect under Option A keeps running sessions and terminal hosts alive
  (`R-Y06B7`, `crates/terminal-host/SPEC.md`).
- `R-C5698` (installer/updater): No.
- Outbound connection / credential flow / trust / destructive action: Yes — user-configured outbound raw-TCP connections
  dialed from helm machine on behalf of remote SSH host loopback listeners, identity adoption reset, `FULL`-sync trust
  revocation, and configuration-import confirmation disclosing carried or cleared SSH host outbound tunnels (opened
  `CONTRACT/security.md`, `CONTRACT/destructive-consent.md`, `CONTRACT/global.md`, `CONTRACT/hosts-connection.md`).
- Per-harness / per-provider branch: Exhaustive `HostKind` dispatch (`has_own_tunnels`, `offers_tunnels`), zero
  wildcards or `kind ==` in shared code.

## Release note

**You can now configure outbound tunnels for ordinary SSH hosts.** Under Host settings → Tunnels, map remote loopback
ports to local services on your machine—such as a local API proxy—just like container and sandbox recipes, with live
status and failure alerts in Hosts. Anything running on the remote host, including other local accounts on a shared
machine, can connect to those loopback ports while the host is connected.
