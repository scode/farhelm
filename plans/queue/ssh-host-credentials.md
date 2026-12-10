# Goal: Credentials for ordinary SSH hosts (`ssh-host-credentials`)

**Depends on:** `remove-oauth-credential-shipping.md` (must be on `main` before this plan starts; see
`plans/queue/INDEX.md`).

## Source and intent

Original `TODO.md` entry (`## Near term`):

> **Credentials for ordinary SSH hosts.** The Credentials section of Settings serves environments through their recipes.
> Extend it so ordinary SSH hosts can use the same named credentials.

Additional instructions from the maintainer during planning:

> - Runs `(after remove-oauth-credential-shipping.md)`, so the credential catalog holds only
>   `CredentialKind::GithubToken` and `CredentialKind::EndpointToken`, per-agent choices are `None | API endpoint`, and
>   `CONTRACT/global.md` carries the TOS prohibition on storing or shipping vendor OAuth / consumer subscription
>   credentials.
> - Deliver the two private credential files over the already-open helm↔supervisor protocol (bumping
>   `PROTOCOL_VERSION`).
> - For GitHub tokens on ordinary SSH hosts, deliver `GH_TOKEN` only — never run `gh auth setup-git --force` on ordinary
>   SSH hosts.
> - On identity adoption (`POST /api/hosts/{id}/adopt`), reset ordinary SSH host credentials to `None` (matching
>   `R-NQMYN` for host permissions) and clear delivery stamps/warnings.
> - Scope to credentials only (GitHub token + Claude Code / Codex API endpoints) in Host settings for ordinary SSH hosts
>   (excluding local host and environment hosts); keep outbound tunnels out of this plan.

### Goal and acceptance criteria

Extend **Settings → Credentials** and **Host settings** so ordinary SSH hosts can select named credentials (a GitHub
token and per-agent Claude Code / Codex `None | API endpoint` choices) and receive them in Farhelm's private supervisor
state files (`<state_dir>/agent-credentials` and `<state_dir>/github-token`) over the helm↔supervisor protocol, without
touching user-owned vendor configuration files (`~/.claude/*`, `~/.codex/*`, `~/.claude.json`, `~/.gitconfig`).

Done when:

1. Ordinary SSH hosts (never the local host or recipe-backed environment hosts) show a **Credentials** section after
   **Permissions** in Host settings offering GitHub token (`None` or named GitHub token) and per-agent Claude Code /
   Codex (`None | API endpoint` with base URL and optional named endpoint token), saved via an explicit **Save
   credentials** button.
2. Saving on a connected ordinary SSH host pushes the updated files immediately over the helm↔supervisor protocol
   (`ControlMsg::SyncCredentialFile`) within `HOST_REPLY_BOUND` (20 s), including on SSH hosts that signed in
   interactively (password/2FA/passphrase/security key) and servers enforcing `MaxSessions 1`; disconnected hosts
   converge on next connect; rotating a referenced token in Settings → Credentials pushes live to active ordinary SSH
   host leases.
3. Delivery to ordinary SSH hosts writes/unlinks only `<state_dir>/agent-credentials` and `<state_dir>/github-token`
   atomically with mode `0600` (via `farhelm_common::files::write_durable_sync`), skips Claude's `~/.claude.json`
   onboarding seed, skips legacy vendor-file cleanup, and never runs `gh auth setup-git`.
4. **Settings → Credentials** lists both recipe and ordinary SSH host usage (`used_by` and `used_by_hosts`, rendered
   with `HostText`/`HostSentence` escaping) and disables/refuses credential deletion while referenced by any recipe or
   ordinary SSH host; delivery failures surface as nonfatal warnings in Host details, on the host rail avatar, and as
   **Credentials not delivered** rows in the attention list.
5. Adopting a new host identity (`POST /api/hosts/{id}/adopt`) transactionally resets `hosts.credentials_json` and
   `hosts.tensorlake_credential_delivery` to `NULL` and clears retained in-memory delivery warnings.
6. Every approved product, shared, module, and manifest spec edit in `## Spec compliance` lands in the PR whose code
   changes that behavior, `python3 -B scripts/spec-for check` passes with 0 errors, affected docs pages (`settings.md`,
   `manage-hosts.mdx`, `tensorlake-sandboxes.md`) and GUI goldens are updated, and the covered `TODO.md` entry is
   removed.

## Requirement sources and settled decisions

Keep these three sources distinct while executing:

1. **Maintainer request and settled decisions** (do not silently reverse):
   - **Prerequisite:** Runs `(after remove-oauth-credential-shipping.md)` — zero OAuth/subscription credential support
     (`CONTRACT/global.md` TOS / human-in-the-loop rule).
   - **Transport:** Deliver `<state_dir>/agent-credentials` and `<state_dir>/github-token` to ordinary SSH hosts over
     the already-open helm↔supervisor protocol (`PROTOCOL_VERSION` bump), so delivery works across interactive SSH
     sign-in (`R-V0EFW`), `MaxSessions 1` servers (`R-S63TE`), Linux, and macOS without needing `Hello.state_dir`.
   - **GitHub Git helper:** Deliver `GH_TOKEN` only (`<state_dir>/github-token`); never run `gh auth setup-git --force`
     on ordinary SSH hosts (scope `R-2DMB9` and `R-3241S` to environment recipe hosts).
   - **Identity adoption:** `POST /api/hosts/{id}/adopt` resets ordinary SSH host credentials to `None` and clears
     delivery stamps and warnings (amending maintainer-confirmed `R-NQMYN` and `R-MXNY1` per `R-F64VS`/`R-4DGJ9`).
   - **Scope:** Credentials only (GitHub token + Claude Code / Codex API endpoints) in Host settings for ordinary SSH
     hosts (not local host, not environment hosts, not Add host, not `--ensure-hosts`, no outbound tunnels).
   - **Product rule updates:** All approved wording in `## Spec compliance` (`CONTRACT/environments-credentials.md`,
     `CONTRACT/hosts-connection.md`, `CONTRACT/hosts-ui.md`, `CONTRACT/harness-codex.md`).
   - **Review gate:** Fresh-context **Opus 5.5** agent at **high** effort with the general review charter below.
2. **Binding repository constraints:**
   - `AGENTS.md` ("The live install is off-limits", "Code rules", "Conventional Commits", "Changelog fragments",
     "TODO.md and FLAKES.md", "Tests and validation"), `plans/AGENTS.md` ("Unattended means no questions", "Public-repo
     hygiene", "Editing rules"), `plans/.agents/executing.md` ("Executing one plan"),
     `.agents/spec-compliance-review.md`, `.agents/validation.md`, `.agents/test-evidence.md`,
     `.agents/test-authoring.md` (apply to all test/fixture changes and pass verbatim to the reviewer),
     `website/AGENTS.md` (incidental docs edits in an unattended run start no preview server and name the changed
     pages), `R-48XTJ` (exhaustive `HostKind` dispatch in `hosts/offers.rs`), `R-BN9KY` / `R-07RYQ` / `R-BHA03`
     (`HostText`/`HostSentence` for untrusted host names), `R-TD045` (secrets omitted from `Debug`/logs), `R-S6GA7` /
     `R-CWTPV`, `R-RVEBF`, `R-7NVTN`.
3. **Planner-proposed implementation choices** (changeable with logged `DECISION` if a simpler equivalent preserves all
   requirements and constraints):
   - **2-PR stack** (PR 1: proto + supervisor handler + helm store/credentials/delivery/manager + backend/product specs;
     PR 2: GUI Host Settings Credentials section + Settings → Credentials updates + warning surfacing + goldens +
     GUI/website specs + docs + TODO).
   - **Single-slot `ControlMsg::SyncCredentialFile { req_id, slot: CredentialFileSlot, content: Option<SecretText> }`**
     (rather than a 2-slot `SlotUpdate` with `Vec<u8>`), matching `CredentialDelivery`'s file-by-file stamping
     (`R-0FYHC`, `R-NKVFJ`) and avoiding 4× JSON integer-array overhead while keeping secrets redacted in `Debug`
     (`R-TD045`, matching `SessionAuth`).
   - **Private `DeliveryTransport::{Provisioning, Supervisor}` inside `CredentialDelivery`** keeping environment hosts
     on `ProvisioningBackend` (required by `DeliveryPhase::Setup` and existing tests) and ordinary SSH hosts on
     `SupervisorClient` through one shared `apply` / `apply_agent_environment` / `apply_github_token` pipeline.
   - **Separate `HostCredentialsSection` in `hosts/settings.rs`** (modeled on `CheckoutField`) sharing only the
     extracted catalog-load/retry helper, credential `Select` picker (`R-CNNSD`), and `EndpointDraft`/`AgentMode` logic
     with `settings/recipes/editor/credentials.rs`, rather than coupling `HostSettingsDialog` to `recipes::Editor`.
   - **Narrow `Credential.used_by_hosts: Vec<String>`** (display names only, matching `used_by: Vec<String>`) and
     minimal `SavedHostCredentials { host: HostView, delivery_failure: Option<String> }`.

## Implementation outline

Existing mechanisms reused:

- `crates/farhelm-common/src/{files.rs, recipe_credentials.rs, github_token.rs}`: `write_durable_sync` (umask-immune
  `0600` temp file + `fchmod` + fsync + atomic rename + cleanup) and the existing on-disk `agent-credentials` /
  `github-token` formats that the supervisor already reads unconditionally on every agent spawn, shell tab, Restart, and
  managed-checkout clone (zero supervisor launch-path code changes).
- `crates/farhelm-helm/src/credentials.rs`: `credentials` table, `has_kind`, `secret`, `users`, `IMMEDIATE`
  transactions.
- `crates/farhelm-helm/src/provisioning/credential_delivery.rs`: per-host serialization mutex (`R-MPQRS`), counted
  `ConnectionLease` + generation cancellation (`R-XVWGW`, `R-B4ZQZ`), `push()` 4-wide fan-out bounded by
  `HOST_REPLY_BOUND`, `Record` stamps in `hosts.tensorlake_credential_delivery`, and warning publication (`R-6X9Q3`,
  `R-B3HPR`).
- `crates/gui/farhelm-gui/src/hosts/{offers.rs, settings.rs, identity/phase.rs}` and
  `crates/gui/farhelm-gui/src/settings/recipes/editor/credentials.rs`: exhaustive `HostKind` gating, `CheckoutField`
  explicit-save pattern, shared credential catalog reader (`R-C5M7F`), and centralized `phase::credential_warning`.

### PR 1 — `plan/ssh-host-credentials/01-proto-supervisor-helm-delivery`

Protocol, supervisor file-sync handler, helm schema 107 → 108, reference tracking, delivery generalization, host route,
and backend/product specs:

- **`crates/farhelm-proto/`**:
  - Bump `PROTOCOL_VERSION` (95 → 96; note `R-BHMV9`, `R-5V0X2`, no cross-version shims).
  - Add `CredentialFileSlot { AgentCredentials, GithubToken }` and `SecretText(String)` (custom `Debug` redacting value
    per `R-TD045`, matching `SessionAuth`), plus
    `ControlMsg::SyncCredentialFile { req_id, slot, content: Option<SecretText> }` (and corresponding
    `ControlMsg::CredentialsSynced { req_id }` or `ControlMsg::Ok { req_id }` reply matching existing request/reply
    conventions; enforce explicit payload size bounds: `AgentCredentials` ≤ 1 MiB matching `R-Q5FB2`, `GithubToken` ≤
    4096 B matching `R-FPK9Y`).
  - Extract shared `check_credential_selections` validation helper in `farhelm-proto` (shared by recipes and ordinary
    SSH hosts: `claude: Option<EndpointSave>`, `codex: Option<EndpointSave>`,
    `github_token_credential: Option<String>`).
  - Add `used_by_hosts: Vec<String>` to `Credential` (`crates/farhelm-proto/src/credentials.rs`).
  - Add `HostCredentialsView`, `SaveHostCredentials`,
    `SavedHostCredentials { host: HostView, delivery_failure: Option<String> }`, and
    `credentials: Option<HostCredentialsView>` + top-level `credential_warning: Option<String>` on `HostView`
    (`crates/farhelm-proto/src/ui_channel.rs`).
- **`crates/farhelm-supervisor/src/service/`**:
  - Handle `ControlMsg::SyncCredentialFile` on standard full-authority control dispatch (`restricted_auth.is_none()`,
    matching `SetBrowserForwarding`/`StatFile`/`BeginDownload`/`BeginTcpRelay`/`DeleteSessionOrSeal`, **rejecting**
    `SessionAuth` / session-scoped connections with `ErrorKind::Unauthorized`).
  - Dispatch off the connection read loop onto a server-owned task with its `ExecutionClass` entry in
    `service/request_modes.rs` (so fsyncs never stall terminal I/O, honoring `R-S6GA7`/`R-CWTPV`/`R-N7GHQ`/`R-R9RPJ` and
    `handlers.rs::declared_nonblocking_requests_process_the_following_frame_under_contention`), serialized per
    supervisor across overlapping connections during helm reconnects.
  - Validate slot bounds, map slot to `recipe_credentials::host_file(&self.state_dir)` or
    `github_token::host_file(&self.state_dir)`, run `farhelm_common::files::write_durable_sync` (when `Some`) or
    `std::fs::remove_file` ignoring `NotFound` (when `None`) inside `tokio::task::spawn_blocking`, return secret-free
    error messages (`R-BN9KY`), and never touch vendor files (`~/.claude/*`, `~/.codex/*`, `~/.gitconfig`).
- **`crates/farhelm-helm/src/store.rs`**:
  - Add schema 107 → 108 migration appending nullable `hosts.credentials_json TEXT` without rebuilding `hosts`, guarded
    by a `CHECK` constraint matching `HostKind::from_columns`
    (`credentials_json IS NULL OR (kind = 'ssh' AND tensorlake_sandbox IS NULL AND environment_provider IS NULL)` —
    verify exact column names in `store.rs` after `remove-oauth-credential-shipping.md` lands).
  - In `HelmStore::adopt_identity()`, transactionally clear both `credentials_json = NULL` and
    `tensorlake_credential_delivery = NULL` alongside resetting the five permissions (`R-NQMYN`).
  - Add `PRAGMA user_version = 107` rewind migration test and adoption-reset unit tests.
- **`crates/farhelm-helm/src/credentials.rs`**:
  - Extract shared transactional `check_credential_refs` / `resolve_endpoint` helper used by both recipe saves and
    `PUT /api/hosts/{id}/credentials`.
  - Widen `users(conn, name)` inside the `IMMEDIATE` transaction to return both recipe names (`used_by`) and ordinary
    SSH host display names (`used_by_hosts`, using alias else destination), and refuse `DELETE /api/credentials/{name}`
    with `409 Refusal::InUse` while referenced by either recipes or SSH hosts.
- **`crates/farhelm-helm/src/provisioning/credential_delivery.rs`, `manager.rs`, `hosts.rs`, `lib.rs`**:
  - Generalize `CredentialDelivery` using a private 2-variant
    `DeliveryTransport::{Provisioning, Supervisor(Arc<SupervisorClient>)}` enum so one shared `apply` /
    `apply_agent_environment` / `apply_github_token` pipeline serves both environment hosts (unchanged
    `ProvisioningBackend` path) and ordinary SSH hosts (supervisor-protocol `SyncCredentialFile` path).
  - For ordinary SSH hosts:
    - Skip `seed_claude_onboarding()`, skip legacy settings cleanup (commit `Cleared` without remote reads/writes), and
      skip `gh auth setup-git --force`.
    - Keep `read_record` / `write_record` SQL guarded by exact `row.kind` (`AND tensorlake_sandbox IS NOT NULL` for
      environment rows; `AND kind = 'ssh' AND tensorlake_sandbox IS NULL AND environment_provider IS NULL` for ordinary
      SSH rows, keeping `entry_uuid` guards per `R-HR7TV`).
    - Fix `reported_host()` to fall back from `row.alias` → environment name → `row.destination` → `"host"`.
  - Pass `Option<Arc<CredentialDelivery>>` directly to `ConnectionManager` (no synthetic `Providers` entry).
  - In `ConnectionManager::connected_resources()`: for **every** connected ordinary SSH host, register a counted
    `ConnectionLease` carrying its `Arc<SupervisorClient>` (clearing `SupervisorClient` in `ConnectionLease::drop` when
    count reaches `0`). Only run `delivery.connect()` on connect when `hosts.credentials_json` is `Some` or a prior
    `hosts.tensorlake_credential_delivery` record exists (so initially unconfigured SSH hosts do zero extra work on
    connect, yet still hold an active lease for immediate save-time pushes and rotations).
  - Add protected `PUT /api/hosts/{id}/credentials` (under the router's ownership layer `R-97TAW`): acquire
    `host_write_lock` only for validation + SQLite `IMMEDIATE` commit + `events().bump()`, then **drop `host_write_lock`
    before pushing** (`HOST_REPLY_BOUND` 20 s). Have `delivery.push_host(host_id, reply_by, events)` re-read
    `hosts.credentials_json` under `entry.serial` (eliminating stale-overwrite races between concurrent saves and
    connects), push over the active lease's `SupervisorClient` if connected, and return `SavedHostCredentials`.
  - In `ConnectionManager::adopt()`, call `delivery.forget(host)` before `events.bump()` so stale warnings never survive
    adoption onto a new identity.
  - Populate `HostView.credentials` (for ordinary SSH hosts) and top-level `HostView.credential_warning` (for both
    ordinary SSH and environment hosts, keeping the nested environment fields intact).
- **PR 1 spec & manifest co-changes:**
  - `CONTRACT/environments-credentials.md` (`R-52Y2H`, `R-CZ971`, `R-JGYNP`, `R-GGTZ5` detail, `R-42X20`, `R-2DMB9`,
    `R-3241S`, `R-865TB` detail + frontmatter `scope` & intro; GUI-observable `R-8C32M`, `R-CQFT2`, and the Host
    settings rule move to PR 2).
  - `CONTRACT/hosts-connection.md` (`R-NQMYN`, `R-MXNY1` + `spec-lore/HISTORY.md` reconciliation per `R-4DGJ9`;
    GUI-observable `R-G8CKR`, `R-FDMZZ`, `R-MQYRV` move to PR 2).
  - `CONTRACT/harness-codex.md` (`R-V0VJX` + heading).
  - `crates/SHARED/agent-credentials.md` (`R-EAJ19`, `R-Q5FB2`, intro prose, and add
    `"crates/farhelm-supervisor/src/service"` to `participants`).
  - `crates/farhelm-proto/CONTRACT.md` (add `"environments-credentials"` to `implements`, widen `R-595EX`, add
    `SyncCredentialFile` rule + protocol bump in `spec-lore/crates/farhelm-proto/HISTORY.md`),
    `crates/farhelm-proto/src/gui_api/CONTRACT.md` (add `"hosts-ui"` to `implements`, add `used_by_hosts` / `HostView`
    rule).
  - `crates/farhelm-supervisor/INTERNALS.md` (`R-A9FF3` inventorying `<state_dir>/agent-credentials` and
    `<state_dir>/github-token`), `crates/farhelm-supervisor/src/service/CONTRACT.md` (add `"environments-credentials"`
    to `implements` and `"crates/farhelm-common"` to `depends`, add `SyncCredentialFile` auth/off-read-loop/
    serialization/atomicity/secret-free-error rule), and `crates/farhelm-supervisor/src/launch/CONTRACT.md` (`R-ZVWEX`
    wording fix).
  - `crates/farhelm-helm/src/client/CONTRACT.md` (add `"environments-credentials"` to `implements`, narrow `R-231M2` to
    environment credential delivery, and cover `SupervisorClient::sync_credential_file`).
  - `crates/farhelm-helm/src/credentials/{CONTRACT,INTERNALS}.md` (add `"crates/farhelm-proto"` to `depends` and
    `"crates/farhelm-supervisor/src/service"` to `wire_depends`; update `R-K187S`, `R-3W8WF`, `R-KZ4DG`, `R-VGMBW`,
    `R-HK5RP`, `R-2VEEA`, `R-Y6F9Q`, `R-XVWGW`, `R-GNCXH`, `R-VWMFB`, `R-FZTH7`, `R-GEKT5`, `R-FBY6W`, `R-HR7TV`,
    `R-210AQ`, `R-Q6YPE`, `R-MPQRS`, + new `PUT /api/hosts/{id}/credentials` rule).
  - `crates/farhelm-helm/src/manager/CONTRACT.md` (add `"environments-credentials"` to `implements`, update `R-MBSGY`).
  - `crates/farhelm-helm/src/store/CONTRACT.md` (add `"environments-credentials"` to `implements`, update `R-WK3VG` +
    new `hosts.credentials_json` / `hosts.tensorlake_credential_delivery` rule).
- Add the initial changelog fragment under `releasing/changelog.d/`.

### PR 2 — `plan/ssh-host-credentials/02-gui-docs-todo`

GPUI Host Settings Credentials section, Settings → Credentials usage/delete updates, warning surfacing, goldens, docs,
and `TODO.md` cleanup:

- **`crates/gui/farhelm-gui/src/hosts/offers.rs` & `settings.rs`**:
  - Add an exhaustive `HostKind` offer method in `offers.rs` (`R-48XTJ`) enabling **Credentials** only for ordinary SSH
    hosts (never local host, never environment hosts).
  - Extract only the shared catalog-load/retry helper, credential `Select` picker (`R-CNNSD`), and
    `EndpointDraft`/`AgentMode` logic from `settings/recipes/editor/credentials.rs` (keeping `recipes::Editor`'s
    recipe-specific copy intact).
  - Add a clean `HostCredentialsSection` (modeled on `CheckoutField`) in `HostSettingsDialog`, placed **after
    Permissions** (preserving `R-G6A1Q` / `R-MQYRV`: Checkouts stays between Appearance and Permissions):
    - GitHub token picker (`None` or named GitHub token; note `GH_TOKEN` only without touching `~/.gitconfig`) and
      Claude Code / Codex `None | API endpoint` controls (retaining endpoint drafts when toggling modes).
    - Explicit **Save credentials** action running as `Work::Save` under `OpKey::host(id)` (renders busy rather than
      disabled while in flight, holds Host Settings open on both Close button — ensure `HostSettingsDialog::close`
      honors the hold per `R-KB711` rather than bypassing `on_dismiss` — and Escape while saving per
      `R-DBKX9`/`R-0GZCQ`, preserves user-touched drafts across `HostView` pushes per `R-67WK1`/`R-RBT5F`, and surfaces
      `delivery_failure` / save errors cleanly).
    - Update the dialog footer note so ordinary SSH hosts say checkout folder and credentials save with Save (while
      local/environment hosts keep existing wording).
- **`crates/gui/farhelm-gui/src/hosts/identity/phase.rs`**:
  - Read top-level `host.credential_warning` (keeping nested environment/tensorlake fallback for compatibility) so
    ordinary SSH host delivery failures appear in Host details, rail avatar, and attention list (**Credentials not
    delivered**).
- **`crates/gui/farhelm-gui/src/settings/credentials.rs` & `credentials/editor.rs`**:
  - Update intro copy from "recipes" to "recipes and SSH hosts".
  - Display both `used_by` (recipes) and `used_by_hosts` (SSH hosts, rendered via `HostText`/`HostSentence` per
    `R-BHA03`/`R-V21EK`/`R-07RYQ`) in the overview rows and open credential editor.
  - Disable **Delete** while either `used_by` or `used_by_hosts` is non-empty, naming both recipes and hosts.
- **Goldens & tests:** Update affected GPUI goldens (`host-settings-dialog*`, `settings-credentials*`) and add unit
  tests covering Host Settings Credentials draft preservation, busy-save dismissal hold, `HostText` escaping of
  `used_by_hosts`, Delete disabling when used by an SSH host, and SSH host `"Credentials not delivered"` attention row.
- **PR 2 spec & manifest co-changes:**
  - `CONTRACT/environments-credentials.md` (`R-8C32M`, `R-CQFT2`, and the new Host-settings Credentials product rule).
  - `CONTRACT/hosts-connection.md` (`R-G8CKR`, `R-FDMZZ` detail, `R-MQYRV` detail).
  - `CONTRACT/hosts-ui.md` (`R-JPHQX` + `spec-lore/HISTORY.md` reconciliation).
  - `crates/gui/farhelm-gui/src/hosts/CONTRACT.md` (add `"environments-credentials"` to `implements`) &
    `crates/gui/farhelm-gui/src/hosts/INTERNALS.md` (new Host Settings Credentials section rule).
  - `crates/gui/farhelm-gui/src/settings/{CONTRACT,INTERNALS}.md` (`R-C5M7F`, `R-FJKDA`).
  - `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` (add `"environments-credentials"` to `implements`, update both
    summary and detail of `R-EQYJ5`, and reconcile `spec-lore/crates/gui/farhelm-gui/src/session_list/HISTORY.md`
    alongside `spec-lore/HISTORY.md`).
  - `website/CONTRACT.md` (add `"environments-credentials"` to `manage-hosts.mdx`'s `parts`).
- **Website docs (incidental — start no preview server, name changed pages in report):**
  - `website/src/content/docs/docs/using/settings.md`
  - `website/src/content/docs/docs/using/manage-hosts.mdx`
  - `website/src/content/docs/docs/using/tensorlake-sandboxes.md` (update delete-refusal sentence that currently names
    only recipes)
- Update PR 1's changelog fragment under `releasing/changelog.d/` if needed, and remove the covered `## Near term` entry
  (`Credentials for ordinary SSH hosts.`) from `TODO.md`.

## Scope reassessment

Before implementing a substantial departure from the outline above — such as adding a new parser, compatibility layer,
recovery protocol, a new mechanism that duplicates an existing one, or a generalization the outline did not plan, or
after repeated corrective reviews of the same component — run a fresh-context review at the executing session's own
model and effort with this exact charter:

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
necessary, and which simpler alternative was ruled out). Apply the unattended decision boundary below. Give any
same-model sub-agent bounded units within the outline; unapproved new mechanisms are outside its task and must be
reported back unimplemented rather than built to satisfy completion.

## Checkout, resume protocol, execution mode, and watchdog

### Checkout check (first action)

This goal runs inside the checkout the executing session runs in — the nearest Git worktree or jj workspace containing
the session's working directory. Confirm that one of its remotes points at GitHub repository `scode/farhelm` (comparing
host, owner, and name, SSH or HTTPS, with or without `.git`). If not, stop before the resume protocol, write nothing
(the log included), and report the error. All repository paths in this file are relative to that checkout's root.

### Resume protocol

Right after the checkout check, resolve the plan's record directory with
`cargo xtask records path plan/ssh-host-credentials` (`plans/.agents/outside-files.md`, "Files outside the repository").
Its `log.md` is the working log. Invoke the `agent-resumeable` skill with that resolved `log.md` path: if `log.md`
already exists, read all of it, cross-check against GitHub (`plan/ssh-host-credentials/*` PRs are authoritative for what
was pushed) and local jj state, and run the resume check (`plans/.agents/executing.md`, "Executing one plan", step 7);
if it does not exist, this is a fresh start.

### Execution mode

Explicit **no-workhorse mode** (if `scode-galaxy-brain` is active, this goal file is the express instruction to stop
it):

- Never send any unit of the executing agent's own decomposition to a weaker model or lower effort than its own, and
  never invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point.
- Same-model, same-effort sub-agents are allowed at the executing agent's judgment when likely to finish sooner without
  costing quality (concurrent writers may use separate worktrees or jj workspaces and merge back; the executing agent
  still owns the `jjstack` stack and every PR; launch via native sub-agent or `$scode-harness-shellout`).
- Exempt from any no-delegation rule: the per-PR review gate (demanded model/effort below), the scope reassessment
  review (executing session's own model and effort), and every fresh-context read-only native sub-agent required by
  `plans/AGENTS.md`, "Sub-agents this file requires" (the resume check, cold reads of Blocked questions and reports, and
  the mandatory spec-compliance reviews).

### Resource watchdog

Right after the resume protocol and before the first delegation, start the `scode-build-goal` resource watchdog (script
at `scripts/watchdog` inside the `scode-build-goal` skill directory, resolved with `realpath` at run time; requires
`deno` — without `deno`, launches pause as a dead monitor). Put its status file at
`farhelm-plan-ssh-host-credentials-watchdog.json` in the parent directory of the executing checkout (derived per
`scode-build-goal`, "Placing the files", never inside the `plan/ssh-host-credentials` record directory). Watch the
executing checkout root, the home directory, `/tmp`, the parent directory holding the status file, the executing
session's scratch directory, and any worktree or build directory on another filesystem, at a 60-second interval with
default alert levels (filesystem under 5 GiB free, or under a quarter when smaller than 20 GiB, or under 10% while under
20 GiB; memory including cgroup limit under 10% available while under 4 GiB).

- **Verification:** Before starting the real monitors in each session, prove the delivery mechanism on throwaway status
  files in the scratch directory with `--interval 5` (`--synthetic-alert` delivers `ALERT`, killing the sampler `pid`
  reports an exit, `--stall-after 2` with an observer armed first delivers `STALE`), then stop the throwaway runs.
- **Claude Code:** Run `watchdog observe --status <file>` and `watchdog sample --status <file> --path <dir>...` under
  two Monitors at 30-minute timeout, keeping them paired on re-arm (observer first, then `check`).
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first and then `watchdog sample ...` through
  `skillette-codex-wake-on-exit`, then run `check`.
- **Fallback:** If neither mechanism is available or verification fails, log it, run the sampler in the background, and
  run `watchdog check --status <file>` before every workload launch and at natural boundaries.
- **Acting & lifecycle:** On `ALERT`/`WORSE` or failed `check`, pause launches and reclaim run-owned build/worktree
  space until `check` passes (or record a blocker if nothing owned can free enough). On `STALE`/`ERROR`/dead sampler,
  pause launches until monitoring is restored and `check` passes. Reconcile any live earlier session's sampler on
  resume, log handles/paths/mechanism, and stop owned monitors when closing.

## PR discipline, validation, and review gate

- **Stack and bookmarks:** Base the stack on `main@origin` (or the plan's own open PRs on resume, per
  `plans/.agents/executing.md`, step 6), never on another plan's PRs. Use `jjstack` with bookmarks
  `plan/ssh-host-credentials/<nn>-<short-name>`. Keep all PRs as drafts; never mark ready and never merge. Restructure
  existing PR commits rather than stacking corrections on top. Never edit anything under `plans/`. Before every bookmark
  push, follow the `queue status` claim-id fence (`plans/.agents/executing.md`, step 9).
- **Conventions:** Follow `AGENTS.md` ("Conventional Commits", "Changelog fragments", "TODO.md and FLAKES.md", "Tests
  and validation"), `.agents/validation.md`, `.agents/test-evidence.md`, and `.agents/test-authoring.md` (supplying
  `.agents/test-authoring.md` verbatim to the reviewer for PRs changing tests or fixtures). Run
  `python3 -B scripts/spec-for check`, `python3 releasing/check-changelog.py format`, `dprint check`,
  `python -B scripts/check-test-sleeps.py` (when Rust tests change), and targeted cargo/GPUI golden tests through
  `python3 scripts/record-test-run.py`.
- **Review gate (explicit demand):** Before finishing each PR, launch a fresh-context **Opus 5.5** reviewer at **high**
  effort (natively or via `$scode-harness-shellout`; do not hardcode a launch command) with no other context besides the
  repo root, commit range/bookmark, private findings file in the executor's scratch directory,
  `.agents/test-authoring.md` verbatim when tests/fixtures change, and this charter:
  > Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against
  > the goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether
  > a simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most
  > severe first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS
  > state. Address what it finds before moving on.

## Decision logging, unattended fallback, and done criterion

- Log consequential implementation decisions in the working log with a scannable `DECISION` label and the alternatives
  considered.
- **Unattended means no questions (`plans/AGENTS.md`):** Never ask the maintainer anything in conversation — no direct
  questions, no harness question tool, no optional menus or offers. Decide routine implementation forks within agreed
  scope and log them as `DECISION`. Any material scope expansion, weakened guarantee, omitted required behavior, or
  unlisted rule change that needs the maintainer blocks per `plans/.agents/executing.md`, "Executing one plan", step 10.
  Things the maintainer should know and optional follow-ups go into the delivery report as statements.
- **Done criterion:** Every PR in the stack exists as a draft on `plan/ssh-host-credentials/*` and has passed its Opus
  5.5 high review gate, the execution-time spec-compliance reviews pass with no unresolved findings, and the latest
  `## Decisions` entry (if any) is satisfied. Delivering the report is the executor's closing step
  (`plans/.agents/executing.md`, step 11), not part of this goal.

## Spec compliance

Run the execution-time spec-compliance review (`.agents/spec-compliance-review.md`) per `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11: before the push that first carries any spec edit (both PR 1 and PR 2 edit specs),
and on the whole stack from its base on `main@origin` to its tip before delivery. Any rule change not listed below that
needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a block (step 10).

### Must honor

- `INTERNALS.md`: `R-STXSN`, `R-SMCM7`, `R-F64VS`, `R-4DGJ9`, `R-48XTJ`, `R-S6GA7`, `R-CWTPV`, `R-PKF9T`, `R-KT45S`,
  `R-RVEBF`, `R-7NVTN`.
- `CONTRACT/global.md`: TOS / human-in-the-loop OAuth prohibition (added by `remove-oauth-credential-shipping.md`),
  `R-0GZCQ`, `R-039HR`, `R-0T985`, `R-569FE`, `R-BN9KY`, `R-7RVP9`, `R-X654M`, `R-9TEP1`.
- `CONTRACT/environments-credentials.md`: `R-P2BMH`, `R-RW2E7`, `R-4G1V6`, `R-87W6Z`, `R-JTP60`, `R-Y6DQK`, `R-MQEMM`,
  `R-D20J7`, `R-YR3Z7`, `R-GNY02`, `R-JEW0T`, `R-76Y51`, `R-F1MV9`, `R-4Z3DG`, `R-8SJ0X`, `R-T0N58`, `R-JABXZ`.
- `CONTRACT/environments-recipes.md`: `R-M2496`, `R-CNNSD`, `R-NHFCJ`, `R-XT92Q`, `R-64NN4`, `R-JP9V3`, `R-GS2BM`,
  `R-T5PPV`.
- `CONTRACT/hosts-connection.md`: `R-QMF7T`, `R-V1HRE`, `R-SD8RV`, `R-NJ35R`, `R-NEN0F`, `R-T9NMW`, `R-S63TE`,
  `R-V0EFW`, `R-HHDYN`.
- `CONTRACT/hosts-ui.md`: `R-CF9KE`, `R-X5SGW`, `R-NBDPZ`, `R-9Z36J`, `R-XJVWX`, `R-A3JGM`, `R-15A3P`.
- `CONTRACT/hosts-supported-setup.md`: `R-AQTS5`, `R-8X4A5`, `R-JWNW2`.
- `CONTRACT/checkouts.md`: `R-TJCEE`, `R-7PAXE`.
- `CONTRACT/harness-claude.md`: `R-7GQP7`, `R-BEPWX` (skip onboarding seed on ordinary SSH hosts), `R-3TB7V`.
- `CONTRACT/harness-codex.md`: `R-QRTWV`, `R-0CBN3`, `R-XM628`, `R-0ZXXC`.
- `CONTRACT/sessions-restart.md`: `R-AHMF8` (no vendor-file mutations on ordinary SSH hosts).
- `CONTRACT/security.md`: `R-PHRDP`, `R-MX8V1`, `R-XJC7V`, `R-R70J7`, `R-07RYQ`, `R-2CQ24`.
- `CONTRACT/host-operation-waits.md`: `R-F39XV`, `R-N7GHQ`, `R-AHFM9`, `R-09A25`.
- `CONTRACT/durability-and-upgrades.md`: `R-0776A`, `R-7H7DZ`, `R-HECB1`, `R-JS9B1`, `R-5V0X2`, `R-FZ8NX`, `R-7J8AC`,
  `R-W79B6`, `R-5CAC5`, `R-Q1FGJ`, `R-52R0D`.
- `CONTRACT/settings-and-preferences.md`: `R-EJJ1R`, `R-ZAXXN`, `R-9VCZC`, `R-2743Q`, `R-NR1D5`, `R-NS0X3`, `R-MBG7X`,
  `R-V4FJX`, `R-32JTB`.
- `CONTRACT/agent-cli-launch.md` & `CONTRACT/agent-cli-approvals.md`: `R-RFQ34`, `R-M5KBT`.
- `CONTRACT/keyboard-focus.md`: `R-R6TZG`, `R-DK175`, `R-KR9GC`, `R-RBT5F`, `R-WNTDZ`, `R-FSJA7`.
- `crates/SHARED/agent-credentials.md`: `R-ZCNA5`, `R-WPGZ2`, `R-5XH5Y`, `R-EWAC4`, `R-7TQEK`, `R-X41BC`.
- `crates/farhelm-proto/CONTRACT.md` & `src/gui_api/CONTRACT.md`: `R-5MTN3`, `R-AF6SM`, `R-KMQPJ`, `R-GC02T`, `R-BHMV9`,
  `R-62WE3`, `R-W991D`, `R-D243J`.
- `crates/farhelm-helm/CONTRACT.md` & `INTERNALS.md`: `R-T9M0P`, `R-97TAW`, `R-448M9`, `R-MBRDM`, `R-JC44E`, `R-FECK4`,
  `R-3FF5Q`.
- `crates/farhelm-helm/src/client/CONTRACT.md`: `R-0NXFM`, `R-9RGY3`, `R-GZX6D`.
- `crates/farhelm-helm/src/credentials/CONTRACT.md` & `INTERNALS.md`: `R-7H2CQ`, `R-M952Y`, `R-2SZX8`, `R-TG092`,
  `R-ZB1PF`, `R-TD045`, `R-4TX2C`, `R-T15QW`, `R-B4ZQZ`, `R-NKVFJ`, `R-RACCN`, `R-6X9Q3`, `R-B3HPR`, `R-JS8RW`,
  `R-AE7P0`, `R-Q15H7`, `R-CN0ND`, `R-3BGMC`, `R-FNKHG`, `R-0FYHC`, `R-FXK33`, `R-MWEF5`.
- `crates/farhelm-helm/src/environment/CONTRACT.md`, `manager/CONTRACT.md` & `INTERNALS.md`, `provisioning/CONTRACT.md`
  & `INTERNALS.md`, `store/CONTRACT.md` & `INTERNALS.md`, `ui_channel/CONTRACT.md`: `R-8HBF7`, `R-YVY2M`, `R-QCJBG`,
  `R-0GR9Q`, `R-H9ZJQ`, `R-4NBG4`, `R-FMHRZ`, `R-NCM7A`, `R-NT66D`, `R-B3258`, `R-R1B7Z`, `R-VW8GB`, `R-D77PC`,
  `R-RQ8NG`, `R-JSRGA`, `R-GDKME`, `R-M57EV`, `R-3VAC4`, `R-BZWDM`, `R-BTC91`, `R-ZVRRD`, `R-R87KW`, `R-G39MG`,
  `R-SHJD9`, `R-ZE775`, `R-6XCCZ`.
- `crates/farhelm-supervisor/src/service/CONTRACT.md` & `launch/CONTRACT.md`: `R-3SF5E`, `R-TNCXY`, `R-J9RA4`,
  `R-SQYV8`, `R-FXQYA`.
- `crates/gui/farhelm-gui/src/{components,layers,store,hosts,settings}/CONTRACT.md` & `INTERNALS.md`: `R-7KPFS`,
  `R-BHA03`, `R-3K9DF`, `R-V21EK`, `R-N9C6S`, `R-95RYK`, `R-NJES0`, `R-ZXHK1`, `R-DBKX9`, `R-KB711`, `R-H800G`,
  `R-RY5HT`, `R-XTSRJ`, `R-V608W`, `R-67WK1`, `R-68T9A`, `R-XMES4`, `R-7P3DR`, `R-9XYC5`, `R-G6A1Q`, `R-G409B`,
  `R-4ZHP5`, `R-4EZSC`, `R-FCTN5`, `R-PEX44`, `R-0SXH8`.

### Must change

#### Product-part rules (all explicitly approved by the maintainer on the planning questions page)

1. **`R-52Y2H`** (`CONTRACT/environments-credentials.md` — PR 1):
   - Current (post-`remove-oauth-credential-shipping`):
     `The helm stores Settings credential-catalog entries unencrypted, never returns them, and sends selected values only to the environment recipe hosts that use them.`
   - Approved:
     `The helm stores Settings credential-catalog entries unencrypted, never returns them, and sends selected values only to the environment recipe hosts and ordinary SSH hosts that use them (into Farhelm's own state there).`
     (Also update `CONTRACT/environments-credentials.md` frontmatter `scope` and intro prose.)
2. **`R-8C32M`** (`CONTRACT/environments-credentials.md` — PR 2):
   - Current (post-`remove-oauth-credential-shipping`):
     `**Credentials** (lock icon) holds named GitHub tokens and API endpoint tokens in two lists showing name, recipe use and time.`
   - Approved:
     `**Credentials** (lock icon) holds named GitHub tokens and API endpoint tokens in two lists showing name, recipe and host use, and time.`
3. **`R-CQFT2`** (`CONTRACT/environments-credentials.md` — PR 2):
   - Current:
     `Credential Delete is unavailable while a recipe uses it, naming the recipes; reference changes refresh an open editor without losing its unsaved text.`
   - Approved:
     `Credential Delete is unavailable while a recipe or ordinary SSH host uses it, naming the recipes and hosts; reference changes refresh an open editor without losing its unsaved text.`
4. **`R-CZ971`**, **`R-JGYNP`**, **`R-GGTZ5`** detail, and **`R-42X20`** (`CONTRACT/environments-credentials.md` — PR
   1):
   - Current: scoped to recipes; removal reconciles on next connection.
   - Approved: widen `R-CZ971`, `R-JGYNP`, and `R-GGTZ5` detail to cover both recipes and ordinary SSH hosts (including
     host-save delivery in `R-CZ971`); update `R-42X20` so clearing a credential on a connected ordinary SSH host pushes
     removal immediately within 20 s, while recipe edits and disconnected hosts reconcile at their next connection.
5. **`R-2DMB9`**, **`R-3241S`**, and **`R-865TB`** detail (`CONTRACT/environments-credentials.md` — PR 1):
   - Current: unconditional first GitHub-token delivery configures `gh` global Git credential helper for `github.com`.
   - Approved: scope `R-2DMB9` and `R-3241S` to environment recipe hosts; ordinary SSH hosts receive only
     `<state_dir>/github-token` (`GH_TOKEN` injection) and Farhelm never runs `gh auth setup-git --force` on them
     (update `R-865TB` detail to note private HTTPS clones on ordinary SSH hosts use `GH_TOKEN` when Git is already
     configured for `gh`).
6. **New rule** (`CONTRACT/environments-credentials.md` — PR 2):
   - Current: no current rule.
   - Approved:
     `Ordinary SSH hosts (not the local host or recipe-backed environment hosts) offer a Credentials section in Host settings (GitHub token and Claude Code / Codex None or API endpoint) with an explicit Save credentials action, immediate 20 s push over the supervisor protocol when connected, private-state-only delivery (no ~/.claude.json onboarding seed or vendor-config edits), and nonfatal warning surfacing in Host details, rail, and attention list.`
7. **`R-G8CKR`**, **`R-FDMZZ`**, and **`R-MQYRV`** detail (`CONTRACT/hosts-connection.md` — PR 2):
   - Current: Host settings holds destination, alias, icon/color, checkout folder (explicit Save) and five permissions;
     other settings save as changed.
   - Approved: add Credentials (ordinary SSH hosts, placed after Permissions so Checkouts stays between Appearance and
     Permissions) to `R-G8CKR`, and update `R-FDMZZ` and `R-MQYRV` detail so both Checkouts and ordinary SSH hosts'
     Credentials save with Save while other settings save as changed.
8. **`R-NQMYN`** and **`R-MXNY1`** (`CONTRACT/hosts-connection.md`, maintainer-confirmed 2026-10-10 — PR 1):
   - Current: `Adopting a new identity for a host resets all five host permissions to asking.` / settings follow the
     entry.
   - Approved: amend `R-NQMYN` so adopting a new identity also resets ordinary SSH host credentials to `None` (clearing
     delivery stamps and warnings), add the corresponding exception to `R-MXNY1`, and record reconciliation in
     `spec-lore/HISTORY.md` (`R-4DGJ9`).
9. **`R-JPHQX`** (`CONTRACT/hosts-ui.md` — PR 2):
   - Current (detail): lists **Credentials not delivered** only under "an environment host's own trouble".
   - Approved: move **Credentials not delivered** out of environment-only trouble so it covers any host with managed
     credentials (ordinary SSH hosts and environment hosts); record reconciliation in `spec-lore/HISTORY.md`.
10. **`R-V0VJX`** & section heading (`CONTRACT/harness-codex.md` — PR 1):
    - Current: heading `**Credentials on recipe hosts**`; detail
      `This applies when a recipe selects Codex API endpoint.`
    - Approved: heading `**Credentials**`; detail
      `This applies when a recipe or ordinary SSH host selects Codex API endpoint.`

#### Shared, module, and manifest changes (`fix in this work`)

- **`crates/SHARED/agent-credentials.md`** (`R-EAJ19`, `R-Q5FB2`, intro prose, and add
  `"crates/farhelm-supervisor/src/service"` to `participants` — PR 1): cover both recipes and ordinary SSH hosts,
  including supervisor-protocol `SyncCredentialFile` delivery into `<state_dir>` for ordinary SSH hosts.
- **`crates/farhelm-proto/CONTRACT.md`** (PR 1): add `"environments-credentials"` to `implements`; widen `R-595EX` to
  cover both recipe and SSH host endpoint URLs; add `ControlMsg::SyncCredentialFile` rule (size bounds, `SecretText`
  redaction, `PROTOCOL_VERSION` bump in `spec-lore/crates/farhelm-proto/HISTORY.md`).
- **`crates/farhelm-proto/src/gui_api/CONTRACT.md`** (PR 1): add `"hosts-ui"` to `implements`; add rule for
  `Credential.used_by_hosts`, `HostView.{credentials, credential_warning}`, and
  `SaveHostCredentials`/`SavedHostCredentials`.
- **`crates/farhelm-supervisor/INTERNALS.md`** (`R-A9FF3` — PR 1): add `<state_dir>/agent-credentials` and
  `<state_dir>/github-token` (mode `0600`) to the supervisor state-directory inventory.
- **`crates/farhelm-supervisor/src/service/CONTRACT.md`** (PR 1): add `"environments-credentials"` to `implements` and
  `"crates/farhelm-common"` to `depends`; add `SyncCredentialFile` rule (standard full-authority dispatch
  `restricted_auth.is_none()`, rejecting `SessionAuth`; off-read-loop server-owned task with `request_modes.rs`
  `ExecutionClass`; per-supervisor serialization across overlapping connections; atomic `0600` write or unlink via
  `write_durable_sync` in `state_dir`; secret-free error replies).
- **`crates/farhelm-supervisor/src/launch/CONTRACT.md`** (`R-ZVWEX` — PR 1): update "Claude recipe credentials" to
  Farhelm-managed launch credentials (Claude and Codex endpoints from recipes or ordinary SSH hosts).
- **`crates/farhelm-helm/src/client/CONTRACT.md`** (PR 1): add `"environments-credentials"` to `implements`; narrow
  `R-231M2` to environment credential delivery (ordinary SSH uses `ControlMsg::SyncCredentialFile`); cover
  `SupervisorClient::sync_credential_file`.
- **`crates/farhelm-helm/src/credentials/CONTRACT.md` & `INTERNALS.md`** (PR 1): add `"crates/farhelm-proto"` to
  `depends` and `"crates/farhelm-supervisor/src/service"` to `wire_depends`; update `R-K187S`, `R-3W8WF`, `R-KZ4DG`,
  `R-VGMBW`, `R-HK5RP`, `R-2VEEA`, `R-Y6F9Q`, `R-XVWGW`, `R-GNCXH`, `R-VWMFB`, `R-FZTH7`, `R-GEKT5`, `R-FBY6W`,
  `R-HR7TV`, `R-210AQ`, `R-Q6YPE`, `R-MPQRS`, and add rule for `PUT /api/hosts/{id}/credentials` (releasing
  `host_write_lock` before 20 s push; re-reading `credentials_json` under `entry.serial`;
  `DeliveryTransport::{Provisioning, Supervisor}`).
- **`crates/farhelm-helm/src/manager/CONTRACT.md`** (PR 1): add `"environments-credentials"` to `implements`; add
  `PUT /api/hosts/{id}/credentials` to `R-MBSGY`.
- **`crates/farhelm-helm/src/store/CONTRACT.md`** (PR 1): add `"environments-credentials"` to `implements`; update
  `R-WK3VG` and add rule for `hosts.credentials_json` (`CHECK` constraint, appended without table rebuild) and reused
  `hosts.tensorlake_credential_delivery`.
- **`crates/gui/farhelm-gui/src/hosts/CONTRACT.md` & `INTERNALS.md`** (PR 2): add `"environments-credentials"` to
  `implements`; add rule for Host Settings Credentials section (exhaustive `HostKind` offer in `offers.rs`, placed after
  Permissions, `Work::Save`, busy-save dismissal hold on both Close and Escape per `R-KB711`, touched-draft
  preservation).
- **`crates/gui/farhelm-gui/src/settings/CONTRACT.md` & `INTERNALS.md`** (PR 2): update `R-C5M7F` (include Host settings
  pickers) and `R-FJKDA` (recipes and SSH hosts).
- **`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`** (`R-EQYJ5` — PR 2): add `"environments-credentials"` to
  `implements`; update both summary and detail of `R-EQYJ5` to cover `"Credentials not delivered"` for ordinary SSH
  hosts as well as sandboxes and containers; reconcile `spec-lore/crates/gui/farhelm-gui/src/session_list/HISTORY.md`
  alongside `spec-lore/HISTORY.md`.
- **`website/CONTRACT.md`** (PR 2): add `"environments-credentials"` to
  `website/src/content/docs/docs/using/manage-hosts.mdx`'s `parts`.

### Planning checklist of concerns

- **`R-3BX7G` (supervisor wire):** Yes — adds `ControlMsg::SyncCredentialFile` and bumps `PROTOCOL_VERSION` 95 → 96
  (opened `crates/farhelm-proto/CONTRACT.md`, `crates/SHARED/agent-credentials.md`,
  `CONTRACT/durability-and-upgrades.md`).
- **`R-6D400` (terminal host wire):** No.
- **`R-RDJKN` (release site / web):** No.
- **`R-ZM4W8` (persisted state):** Yes — helm DB schema 107 → 108 adding nullable `hosts.credentials_json` and reusing
  `hosts.tensorlake_credential_delivery` for ordinary SSH hosts (opened `crates/farhelm-helm/src/store/CONTRACT.md`,
  `CONTRACT/durability-and-upgrades.md`, `CONTRACT/settings-and-preferences.md`).
- **`R-QMPWJ` (running sessions / older starts):** No — running processes keep their launch environment (`R-GGTZ5`,
  `R-JEW0T`).
- **`R-C5698` (installer / updater layout):** No.
- **Path-independent concerns:**
  - Wire / persisted format: Yes (`ControlMsg::SyncCredentialFile`, helm schema 108, `HostView` / `Credential` GUI API).
  - Restart survival: Yes (selections and delivery stamps survive helm/supervisor restarts; running sessions
    unaffected).
  - Installer / updater / release site: No.
  - CLI surface / terminal: No (existing supervisor spawn/tab/clone injection reads
    `<state_dir>/{agent-credentials,github-token}` transparently).
  - Outbound connection / credential flow / trust / destructive action: Yes — extends credential delivery to ordinary
    SSH hosts over the supervisor protocol; preserves `R-AHMF8` (zero vendor-file edits), `R-NQMYN` / `R-BN9KY` (resets
    on identity adoption), and `R-07RYQ` (`HostText` escaping).
  - Per-harness / per-provider branches: No ad-hoc branches; uses exhaustive `HostKind` offer in `hosts/offers.rs`
    (`R-48XTJ`).

## Release note

**Ordinary SSH hosts can now use your named credentials.** In any SSH host's settings, you can assign a saved GitHub
token or Claude Code and Codex API endpoint from Settings → Credentials, and replacing a token pushes the update to
connected hosts automatically.

## Decisions

### 2026-12-10: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-10 (claim fecfa1).
>
> ### Can a removed credential come back after a reconnect and stay, with nothing reported?
>
> Before this plan, saved credentials from Settings → Credentials (GitHub tokens and API endpoint tokens) reached only
> environments, the sandboxes and containers built from recipes. On an ordinary SSH host the user had to set up a token
> or an endpoint by hand. This plan lets an ordinary SSH host use them too. Host settings gains a Credentials section
> with **Save credentials**. The helm sends the choices to the host's supervisor over the connection it already has, and
> the supervisor writes them into two private files on the host, which agents read when they start:
>
> - one file holds the Claude Code and Codex API endpoint choices;
> - the other holds the GitHub token.
>
> Both PRs are built and pushed: #5226 (delivery) and #5234 (Host settings and Settings → Credentials). The final spec
> review found one product question that only you can answer.
>
> ### The gap
>
> Suppose the helm sends a credential change, and the connection to the host stalls before the supervisor reads it. The
> helm decides the connection is dead and drops it, but the request it already sent can still be waiting, unread, on the
> supervisor's end of that old connection, where the supervisor can read it later. Meanwhile the helm reconnects, and
> the user saves a newer choice for the same file, typically removing a token they had just selected. In rare cases the
> supervisor applies the newer request first and reads the stale one afterwards. Then the stale one wins:
>
> - the earlier choice is back in the file, and new sessions on that host use it;
> - Host settings shows the newer choice as saved and delivered, with no warning;
> - later connects change nothing, because the helm's record says the file is current.
>
> It stays that way until that file next changes. A user who removed a token so that the host would stop holding it
> would not find out. Within a single connection the supervisor already applies requests in order; only this case,
> across an old and a new connection, is open.
>
> How narrow it is: the stale request must stay unread on the old connection for as long as it takes the helm to
> reconnect, for the user to save again, and for the newer request to be applied. I found no fixed time limit on that.
> It takes a stalled network path, or a stalled supervisor, holding the old request while the new connection is set up
> and served. A connection that fails cleanly cannot cause it.
>
> When the plan was made, you approved the product rule for credential removal (R-42X20, "Removal is best effort"). It
> says: "a push that fails is reported, and the host reconciles at its next connection". In this gap neither happens.
> During execution I recorded the gap as accepted in the supervisor's own spec (rule R-4FXJF). The spec review ruled
> that a rule in a module's own spec cannot accept a departure from a product rule, so this needs your decision.
>
> ### Options
>
> 1. **Accept the gap and say so in the product rule.** Add to R-42X20's detail: "Accepted gap: if a connection drops
>    while the supervisor still holds an unread delivery from it, and the host reconnects and is sent a newer change to
>    the same file, the older delivery can in rare cases be applied after the newer one; the older content then stays,
>    with nothing reported, until that file next changes (R-4FXJF)." A follow-up TODO entry would track closing it. The
>    plan lands after this edit and its review.
> 2. **Close it now with an order the helm assigns.** Each delivery request would carry a number the helm assigns per
>    host and file, increasing over time. The supervisor would refuse a request older than the last one it applied. A
>    refusal would tell the helm the supervisor's latest number, so that when a different helm takes the host over, its
>    count (which may start lower) can jump ahead of the previous helm's. This plan's own protocol version bump is not
>    released yet, so no extra bump is needed. It does change the helm–supervisor protocol and the delivery design on
>    both sides, and it means another full round of building and review before the plan can land.
> 3. **Heal it at the next connect.** The helm would send both files on every connect to an ordinary SSH host, instead
>    of skipping files its record says are current. That does not close the race, but a stale file would last only until
>    the next reconnect, which matches R-42X20's "reconciles at its next connection". It would still report nothing in
>    the meantime, and a host that stays connected for days keeps the stale file for days. Cost: two small file writes
>    on every SSH connect, made before the host counts as connected, and a change to a delivery design that has been
>    through many review rounds. It would still need an accepted-gap note in R-42X20 for the missing report, narrower
>    than option 1's.
>
> A fourth idea, having the supervisor discard unread requests from an old connection once a newer one arrives, needs
> the supervisor to know which connection is current. Around a reconnect the helm can briefly deliver over two
> connections at once, and a version of this I considered during execution put requests in the wrong order in one of
> those cases. Doing it safely is the same design work as option 2.
>
> ### Recommendation
>
> Option 1, with a follow-up to close the gap. It takes a stalled connection holding an unread credential request, a
> reconnect, and a newer save, in that order. The effect is real: a token the user removed, or a choice they replaced,
> stays on the host and is used by new sessions there while Host settings says it is gone, until that credential changes
> again. But it needs that whole sequence to line up, and I have seen nothing suggesting it happens in practice. Closing
> it properly (option 2) is protocol and design work the plan never planned or reviewed, and it fits better as a
> follow-up designed on its own than as a late addition to a stack that has been through many review rounds. Option 3
> costs every SSH connect something, for a partial fix.

The maintainer's answer:

### Close the gap now (option 2)

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". A later change of mind is a follow-up, not a reason to stop the plan.

Decision: take option 2. Make every credential file delivery to an ordinary SSH host carry an order that the helm
assigns per host and file, and have the supervisor refuse a delivery older than the last one it applied to that file. A
stale request read late from an old connection then cannot overwrite a newer choice, so a token the user removed stays
removed.

Why not option 1: it would change R-42X20, a product rule the maintainer approved at planning, so that a credential the
user removed can stay on a host and be used by new sessions while Host settings says it is gone, with nothing reported.
That weakens what removal promises, and accepting it on the maintainer's behalf is not the monitor's call. Option 2
keeps R-42X20 true as approved. Its cost is another round of building and review, which is time, not a product change.
Option 3 fixes only part of the problem and adds work to every SSH connect.

How to build it:

- Keep it as small as the guarantee allows. The order only has to make the supervisor apply deliveries to one file in
  the order the helm sent them, across an old and a new connection and across a takeover by another helm, as the Blocked
  question's option 2 describes. Keep the supervisor's memory of the last applied order in memory unless correctness
  needs it on disk (a stale request cannot outlive the supervisor process that holds its connection). Say which, and
  why, in the supervisor's spec.
- A refused delivery is not a failure the user sees when the newer content is already in place. Any other refusal is
  reported the way a failed push already is (R-42X20).
- Replace the accepted gap recorded in R-4FXJF with the rule the new design keeps. Change no product rule beyond what
  the plan already carries.
- This plan's protocol version bump has not shipped, so the change rides on it with no second bump, as the question
  says.
- Add tests in which a stale delivery from an old connection reaches the supervisor after a newer one from the new
  connection, and in which a helm whose order starts lower takes the host over.
- Run the plan's review gate and spec-compliance review again on the changed PRs. If building it turns up a product
  question, block again rather than accepting a gap.

### 2026-12-10: answer to a blocked question

The question, as the executor put it:

> Blocked while landing on 2026-12-10 (claim 05defd).
>
> ### Take over of the local host removes another Farhelm's credential files, and no product rule says so
>
> This plan lets ordinary SSH hosts use the credentials saved in Settings → Credentials (a GitHub token, and API
> endpoint tokens for Claude Code and Codex), chosen per host in a new Credentials section of Host settings. They reach
> a host as two private files in its supervisor's state directory.
>
> The landing monitor stopped this landing before merging anything: neither #5226 nor #5234 is merged, and main holds
> nothing of this plan. The stack rebased onto current main without conflicts (main had gained only plan bookkeeping
> since its base). Every other landing check and review came back clean or with notes that need no change. One finding
> of the landing's spec review needs a product rule decision, and the plan's Decisions say any product rule change
> beyond what the plan carries blocks.
>
> **What happens.** The local host is the machine the helm runs on, and this helm never chooses credentials for it: Host
> settings has no Credentials section there. But another Farhelm installation may have reached this same machine as one
> of its ordinary SSH hosts and chosen credentials for it, leaving those two files behind. When this helm takes the
> local host over from that installation (Take over), the stack now removes both files. Otherwise the tokens the other
> installation chose would keep reaching the sessions this helm starts on its own machine, with nothing in this helm
> showing them. The removal is best effort, like every credential removal. The changelog entry mentions it.
>
> **Which rules say what.** Only the credentials module's own spec (rule R-VFXDK) states it. No product rule does: Take
> over (R-T95MM, `CONTRACT/hosts-connection.md`), the Host settings Credentials section (R-WTKZZ) and credential removal
> (R-42X20, both in `CONTRACT/environments-credentials.md`) are silent about it, and so is the Take over section of the
> Manage hosts docs page. The executor's report offered leaving it as a module rule, but the spec review does not accept
> a behavior users can see (sessions on their own machine stop getting a token) stated only in a module rule, so that is
> not an option here. Adding a product rule needs your approval.
>
> **Options.**
>
> - (a) Add the rule. In `CONTRACT/environments-credentials.md`, next to R-42X20, as a new rule: "Taking over this
>   machine's local host, where Farhelm delivers no credentials, removes the GitHub token and API endpoint files another
>   Farhelm delivered there, so sessions started there afterwards no longer get them; the removal is best effort." Add a
>   pointer to it from R-T95MM's Take over text, and a sentence on the Manage hosts docs page's Take over section. No
>   code change.
> - (b) Drop the behavior: remove the local-host part of the Take over code and its tests, so Take over leaves those
>   files alone. Credentials another installation chose then keep reaching this helm's local sessions, with nothing in
>   this helm showing them.
>
> **Recommendation: (a).** The behavior is what keeps a token nobody chose here out of this helm's sessions, the code
> already does it, and option (a) only writes it down where a reader of the Take over and credential promises looks.
>
> ### A second, smaller wording to approve in the same answer
>
> The same review noted one more product rule edit that the plan does not list. The stack added this sentence to the
> detail of R-42X20 (credential removal is best effort): "An ordinary SSH host that Farhelm no longer reaches (removed,
> uninstalled, or the old machine after adopting a new identity) keeps the files Farhelm delivered in its supervisor
> state directory until a helm connects that supervisor again (R-NJ35R, R-D9RM5)." The reviewers judged it a restatement
> rather than a new promise: it follows from "best effort" and from the rules that removing a host leaves its supervisor
> untouched (R-NJ35R) and that uninstalling keeps the data directory (R-D9RM5).
>
> **Recommendation: approve it as written,** so that the next review does not stop on it.
>
> ### What happens after the answer
>
> The next executor applies the approved wording (the spec text, the spec's change log entry that cites your answer, and
> the docs sentence), runs the spec review again, and delivers. With (b), it also removes the local-host removal and its
> tests.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

Take option (a), and approve the R-42X20 detail sentence as written.

- Add the new rule to `CONTRACT/environments-credentials.md`, next to R-42X20, with the proposed text: "Taking over this
  machine's local host, where Farhelm delivers no credentials, removes the GitHub token and API endpoint files another
  Farhelm delivered there, so sessions started there afterwards no longer get them; the removal is best effort." Add a
  pointer to it from R-T95MM's Take over text, have R-VFXDK cite it, and add a sentence on the Manage hosts docs page's
  Take over section. Keep the code as built.
- The sentence the stack added to R-42X20's detail ("An ordinary SSH host that Farhelm no longer reaches (removed,
  uninstalled, or the old machine after adopting a new identity) keeps the files Farhelm delivered in its supervisor
  state directory until a helm connects that supervisor again (R-NJ35R, R-D9RM5).") is approved as written.
- This answer approves that wording and only that wording. Record it in the plan's `## Decisions`, cite this answer in
  the spec's change log entries, run the spec-compliance review on the stack again before delivery, and deliver. Any
  other change to a root product rule still blocks.

Why: the removal is what keeps a token nobody chose on this machine out of this helm's sessions, and the code already
does it; option (b) would let another installation's credentials reach these sessions unseen. Option (a) only writes the
behavior down where a reader of the Take over and credential promises looks. The R-42X20 sentence restates what the
best-effort rule and the host removal and uninstall rules already imply.

For the next executor, what the landing found apart from this (on the stack as delivered, rebased onto main without
conflicts; no PR merged):

- Checks run at landing, all passing: the whole Rust workspace on the arm64 test worker (recorder run 77e2ddb2, 9290
  passed, none skipped at run time); clippy over the workspace, the shipped binary and the desktop app (only a dead-code
  warning already on main); the GPUI goldens (run c3d672dc); dprint, the changelog format, `cargo fmt` and the
  test-sleep check. `spec-for check` reports errors only in plan and report files citing rules other plans add. A
  spec-only change does not invalidate these runs.
- The other spec reviewers and the cross-plan review found nothing else to fix. Two notes that need no change before
  delivery, for the report's follow-ups if you agree: the Codex help in Host settings says the endpoint is used when
  Codex launches, but the supervisor puts the whole managed credentials environment (Claude's token and the Codex
  endpoint token among it) into every new agent session and terminal tab on the host, as on environment hosts; and if a
  Take over's credential settlement fails (a database error or the 30 second wait for the host's delivery lock), the
  pending mark is cleared anyway, so an unchanged next pass sends nothing and older connections stay unfenced until the
  next change. Keeping the mark set on failure, as a cancelled settlement already does, would close that window.

### 2026-12-10: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-10 (claim ced247).
>
> ### Two product rule wordings need your approval before this plan can deliver
>
> This plan lets ordinary SSH hosts use the credentials saved in Settings → Credentials (a GitHub token, and API
> endpoint tokens for Claude Code and Codex), chosen per host in a new Credentials section of Host settings. They reach
> a host as two private files in its supervisor's state directory, which agents and terminal tabs read when they start.
> Both PRs are built: #5226 (delivery) and #5234 (Host settings and Settings → Credentials). Nothing has landed.
>
> The last answer (adding the Take over rule R-QXX9C) is applied, and the final spec review then found two product rule
> questions. Your earlier answers approve specific wordings only, and say any other change to a product rule blocks, so
> both come to you. Neither needs a code change if you take the recommendation.
>
> ### 1. How a managed checkout clone gets the GitHub token (R-TJCEE)
>
> When a session starts with a managed checkout (a GitHub repository Farhelm clones for it), the clone uses the host's
> Git credentials. The checkouts rule R-TJCEE said, before this plan: summary "The clone uses the constructed HTTPS
> GitHub URL with the target user's ordinary credentials", detail "Farhelm manages no credentials for it."
>
> That was already untrue before this plan: the GitHub token rule (R-865TB) says the token Farhelm delivers reaches
> agents as `GH_TOKEN` "so managed checkout clones see it too", and on environment hosts Farhelm sets up `gh` as Git's
> credential helper (R-2DMB9). This plan extends the delivered token to ordinary SSH hosts, where only `GH_TOKEN` is
> used and `gh` is never set up (approved at planning). The supervisor runs a managed checkout's clone with the
> delivered token in its environment as `GH_TOKEN`. Git itself does not read `GH_TOKEN`, so on an ordinary SSH host a
> private repository clone signs in with that token only if the host's own Git is already set up to use `gh` (as the
> R-865TB wording you approved at planning says); otherwise it still needs the host's own Git credentials. The stack
> rewrote R-TJCEE to match:
>
> - summary: "The clone uses the constructed HTTPS GitHub URL with the target user's ordinary Git credentials; a
>   Farhelm-managed GitHub token reaches it only as `GH_TOKEN` (R-865TB), on environment recipe hosts through the gh
>   helper R-2DMB9 configures."
> - detail: "The URL is built from the validated pair; Farhelm adds no credentials to the URL or Git's configuration,
>   and a Farhelm-managed GitHub token reaches the clone only as `GH_TOKEN` (R-865TB). On an environment recipe host
>   that token reaches Git through the gh credential helper R-2DMB9 configures, which holds no credential itself."
>
> The spec review rates this a change of meaning ("manages no credentials" becomes "adds none to the URL or Git's
> configuration", and "only as `GH_TOKEN`" is a new promise), which no approval names.
>
> Options:
>
> - (a) Approve the wording as written. It describes what the code does and what R-865TB and R-2DMB9 already promise. It
>   promises that the token is present for the clone as `GH_TOKEN`, not that every clone on an SSH host uses it. The
>   cost: "only as `GH_TOKEN`" becomes a promise later changes must keep.
> - (b) Revert R-TJCEE to its old text. The rule then stays untrue, as it was before this plan, and now also for SSH
>   hosts; the spec review would record it as a known defect.
>
> Recommendation: (a).
>
> ### 2. A failed removal at Take over of the local host is not shown (R-QXX9C)
>
> R-QXX9C, the rule your last answer added, says that taking over this machine's own local host removes the credential
> files another Farhelm delivered there, and that "the removal is best effort". When that removal fails (the local
> supervisor does not answer in time, or the file cannot be removed), the helm logs it and nothing else: no warning
> appears, and nothing retries it, because this helm never delivers credentials to its local host and so never touches
> the local host's credential files again. The other installation's token then keeps reaching sessions on this machine,
> which is what the rule exists to prevent. Nothing in this Farhelm clears it later: the file stays until someone
> deletes it by hand, and a user who is never warned has no reason to.
>
> Elsewhere, "best effort" for credential removal (R-42X20) means a failure is reported and the host catches up at its
> next connection. The product spec allows a silent best-effort exception only where a rule says so with its reason. The
> last answer approved the rule's wording ending "the removal is best effort" and said "Keep the code as built", but it
> did not say whether a failure may go unreported, and no rule states that it is silent. The spec reviews split on
> whether that needs you: one round said it does, the latest said R-QXX9C's "best effort" already covers it. I include
> it so that one answer settles it; writing the silence down is a product rule wording only you can approve.
>
> Options:
>
> - (a) Accept it as built and say so: add to R-QXX9C's detail "A removal that fails or does not finish is logged on the
>   helm and leaves the file in place; nothing shows it, since the local host has no credentials of its own for a
>   warning to describe." No code change. A follow-up can add a warning later.
> - (b) Show it: a failed removal raises the **Credentials not delivered** warning on the local host, in its details,
>   its rail avatar and the attention list. That changes the attention list rule (R-JPHQX, which covers only hosts
>   Farhelm delivers credentials to) and the code, and means another round of building and review.
>
> Recommendation: (a), with (b) as a follow-up. The failure needs this machine's own supervisor to fail a file removal
> during Take over, which I have no sign happens in practice, and (a) at least writes the gap down where readers of the
> rule look.
>
> ### What happens after the answer
>
> The next executor applies the approved wording (and, for 2(b), builds the warning), cites your answer in the spec's
> change log, runs the spec review again, and delivers.

The maintainer's answer:

### Answered by the landing monitor on the maintainer's behalf (2026-12-10)

The landing monitor answered this block on the maintainer's behalf under `plans/.agents/landing.md`, "Answering blocks"
(the maintainer's standing instruction of 2026-10-28: unless a question is huge, make the call and record it for them to
revisit). Neither question drops a feature, risks user data, weakens security or needs an authorization, so neither
waits for the maintainer. Both decisions are recorded in TODO.md's "Plan decisions to revisit"; a later change of mind
is a follow-up, not a reason to stop this plan.

### 1. How a managed checkout clone gets the GitHub token (R-TJCEE): option (a)

Approve the rewritten R-TJCEE summary and detail exactly as the Blocked question quotes them: the clone uses the
constructed HTTPS GitHub URL with the target user's ordinary Git credentials, Farhelm adds no credentials to the URL or
Git's configuration, and a Farhelm-managed GitHub token reaches the clone only as `GH_TOKEN` (R-865TB), on environment
recipe hosts through the gh credential helper R-2DMB9 configures. It describes what the code does and what R-865TB and
R-2DMB9 already promise, and the old text was untrue before this plan. No code change.

### 2. A failed removal at Take over of the local host (R-QXX9C): option (a)

Accept the behavior as built and write it down: add to R-QXX9C's detail exactly "A removal that fails or does not finish
is logged on the helm and leaves the file in place; nothing shows it, since the local host has no credentials of its own
for a warning to describe." No code change. Showing the failure as a **Credentials not delivered** warning on the local
host (option (b)) is left as a possible follow-up for the maintainer to decide; the report's follow-ups section should
name it.

### What the next executor does

Apply both wordings, with a spec history entry citing this answer for each, re-run the spec-compliance review on the
whole stack, and deliver. This answer approves only these two wordings; any other product rule change still blocks. The
landing evidence from the previous landing attempt (the workspace Rust run on the test worker, the GPUI goldens and
clippy) covers code that this answer does not change, so the landing can reuse it if only spec text changes.
