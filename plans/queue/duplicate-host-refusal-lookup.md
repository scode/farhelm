# Plan: Check current Farhelm ID holder on Uninstall, session/checkout-cache refusals, and container checks

## Goal

Update all remaining helm duplicate-Farhelm-ID refusal surfaces under `efforts/user-experience-tweaks.md` —
**Uninstall**, **failed session operations and clearing a managed checkout cache**, and **container readiness checks**
(shown in **Settings → Containers**, **Settings → Recipes**, and the **New container** launcher) — so they check who
_currently_ holds the colliding Farhelm ID in the host store instead of reading a stale historical twin, display the
visibly-escaped Farhelm ID inline with identical `<U+XXXX>` spelling across the desktop UI, Hosts panel, and agent CLI
(`R-ZTSHZ`, `R-9KBGZ`, `R-1QASV`, `R-6DFVM`, with zero `<U+003C>U+` double-escaping), explain the matching Farhelm ID
without claiming the machines are the same or implying only two entries can collide, drop internal numeric host IDs,
never advise uninstalling or deleting another entry or using another host for new containers, and direct users to the
**Hosts panel in the main window** (with Uninstall keeping its existing **Remove from Hosts** offer).

### Acceptance criteria

- **Shared visible-space identity escaping (`R-ZTSHZ`, `R-9KBGZ`):** Promote `identity_spelling` from
  `crates/gui/farhelm-gui/src/host_text.rs` into `farhelm-proto` (`farhelm_proto::text::escaped_identity`), reused by
  `farhelm-gui::host_text`, `crates/farhelm-desktop/src/local_host.rs::display_identity`, and plain-text helm refusal
  formatting (`uninstall_refusal.rs`, `sessions.rs`, `podman_probe.rs`), so non-GUI HTTP, pre-window startup alerts, and
  agent CLI callers render the exact same `<U+XXXX>` visible-space spelling as the desktop UI.
- **Structured helm→GUI duplicate-refusal fields (`R-5MTN3`, `R-ZTSHZ`, `R-KBW56`, `R-07RYQ`, `R-N9C6S`, `R-V21EK`):**
  - Define one shared `DuplicateIdentityRefusal` type in `crates/farhelm-proto/src/ui_channel.rs` carrying the raw
    colliding `identity: String`, optional confirmed raw `holder_name: Option<String>` (already mapped to
    `"Local (this machine)"` for the unaliased local label, unescaped so the GUI escapes it once), and the refusal
    surface context (`Uninstall`, `HostAction { host_name: String }`, or `ContainerCheck`).
  - Carry
    `#[serde(default, skip_serializing_if = "Option::is_none")] pub duplicate_identity: Option<DuplicateIdentityRefusal>`
    on `ContainerCheckView`, `RecipePlaceView`, `CreationProposal`, and `ui_channel::Reply` (populated in
    `crates/farhelm-helm/src/ui_channel.rs` from an in-process axum `Response` extension set only by helm handlers,
    matching `question_expiries` and `HelmMarker` so untrusted peer output or HTTP headers can never forge structured
    refusal fields, dropped to `None` on oversized-body 500 relay failures, and omitted from `Reply::Debug`). Plain HTTP
    and agent CLI response bodies stay plain text.
  - Also forward `DuplicateIdentityRefusal` through `EnvironmentPlace` (from `PodmanPlaces::view_for`) into
    `RecipePlaceView`, `CreationProposal`, and `POST /api/environment-sessions` pre-admission
    `ProvisioningRequestError::Refused` (`tensorlake_add.rs`), and ensure `PodmanPlaces::ready()` background run
    failures (`ProvisioningView.message` / `RecipePlaceView.reason`) and plain-HTTP session transfer routes
    (`files/stat`, `files/download`, `attachments` via `sessions::route_session`, `R-PAHYP` / `R-5ZBG8` / `R-Y217D`)
    never pass `<U+XXXX>` into `HostText::from_host` (either carrying `duplicate_identity` structurally / via a
    helm-only transfer response header decoded by `farhelm-helm-client`, or keeping non-structured background failure
    prose free of `<U+XXXX>` escapes).
  - In `farhelm-gui`, **never** build a composite `HostText` concatenating prose and host values (`R-N9C6S`, `R-V21EK`,
    `R-BHA03`, `R-3K9DF`, `R-SAH7V`). Instead, carry `duplicate_identity: Option<DuplicateIdentityRefusal>` alongside
    `words: HostText` on `operations::Refusal`, `operations::SendFailure`, `operations::Failure`, and
    `hosts/refusal::Refusal` (and propagate to tab-close notices per `R-V5WP6`), and render exclusively through one
    `HostSentence` builder (`host_text::duplicate_identity_sentence(id, dup) -> HostSentence`) using `.text(...)`,
    `.host(&HostText::from_host(...))` for host/holder names, and `.host(&HostText::identity(&dup.identity))` for the
    Farhelm ID across every surface: Uninstall refusal dialog (`hosts/refusal.rs`, with `reason.accessible_name()`
    feeding Copy), Hosts row refusals (`hosts.rs`), session refusal lines (`session_list/outcome.rs`,
    `launcher/view.rs`), Settings → Checkouts (`settings/checkouts.rs`), **Settings → Containers**
    (`settings/containers.rs`), **Settings → Recipes** (`settings/recipes/places.rs`, both `image_line` and
    `rebuild_help` hover help), and the **New container** launcher (`launcher/request.rs`, `launcher/view/placement.rs`,
    `launcher/view/sandbox_question.rs`).
  - Verify end-to-end in `farhelm-gui` tests that raw Farhelm ID `"prod 1"` renders as `prod<U+0020>1` (never
    `prod<U+003C>U+0020>1`), stays visually distinct from literal `"prod<U+0020>1"` (`prod<U+003C>U+0020>1`), isolates
    RTL host/holder names and escapes embedded `\n` on one line without splitting, matches the Hosts panel, and matches
    the agent CLI wording for ordinary names (`R-1QASV`, `R-6DFVM`).
- **Shared crate-internal holder lookup and formatting (`farhelm-helm`):**
  - Keep the shared helpers inside `crates/farhelm-helm/src/manager.rs` (avoiding mixed-directory `[[owns]]` churn; if a
    new file is created under `crates/farhelm-helm/src/`, claim it in a module manifest's `[[owns]]` table):
    `pub(crate) fn listed_display_name(name: &str, kind: HostKind) -> String` (mapping
    `(HostKind::Local, "this machine")` → `"Local (this machine)"`, raw unescaped for structured wire fields) and
    `pub(crate) fn listed_name(name: &str, kind: HostKind) -> String` (wrapping it with `peer_text` for plain-text
    diagnostics).
  - Share one crate-internal duplicate-holder lookup helper (pure slice lookup
    `duplicate_holder_in_rows(rows: &[HostRow], refused: HostId, identity: &str) -> Option<(HostKind, String)>`
    returning raw `listed_display_name`, plus a thin async `store.list_hosts().await` wrapper with warning-log fallback
    to `None` on read error) across `provisioning/service.rs::duplicate_claim`, `sessions.rs`, and
    `environment/podman_probe.rs`.
  - Store raw `listed_display_name` in `ListedTwice::Confirmed.name` (with `shared_identity` and plain-text refusal
    formatters applying `peer_text` at formatting time so structured `DuplicateIdentityRefusal.holder_name` is never
    pre-quoted or double-escaped).
  - Because `hosts.host_identity` has a partial `UNIQUE` index in `helm.db` (`R-PHTF0`), at most one entry holds a given
    Farhelm ID at a time while multiple other entries may be refused against it; phrase refusals to name the entry
    currently holding that Farhelm ID (e.g. explaining that this host reported Farhelm ID `<id>`, which is currently
    held by `<holder>`, or matched `"another entry"` when unconfirmed) without implying only two entries can collide.
- **Uninstall refusals (`crates/farhelm-helm/src/provisioning/service.rs`, `uninstall_refusal.rs`, `http.rs`):**
  - `plan_uninstall` uses `self.listed_twice(host, &status.state).await?` (preserving `404 HostNotFound` when `host`
    itself vanished) and deletes `self.twin_row` and the 5-way `HostKind` match in `uninstall_refusal.rs`.
  - `unusable_host(&current.state, None)` (called after sign-in at `service.rs`) treats `None` as unconfirmed
    (`"another entry"`) and still returns `Some(...)` for `HostState::Duplicate` (`R-P5MAK`).
  - Refusal names only a confirmed current holder, quotes the visibly-escaped Farhelm ID, never says
    `"the same machine"`, never prints internal `(host <id>)`, never claims a missing twin was removed, never advises
    uninstalling or deleting another entry, points simply to the **Hosts panel in the main window** to resolve the
    conflict before choosing Uninstall again, preserves `ProvisioningRequestError::RemoveInstead` (keeping **Remove from
    Hosts** and `R-RZVT2` broken-state precedence), and attaches `DuplicateIdentityRefusal` as an axum `Response`
    extension for the UI channel.
- **Failed session operations & clearing a managed checkout cache (`crates/farhelm-helm/src/sessions.rs`,
  `checkout_config.rs`, `lib.rs`):**
  - Keep `sessions.rs::refusal_text(name, kind, state, duplicate_holder: Option<&str>) -> String` pure and synchronous;
    format both the refused host (`HostAction { host_name }`) and confirmed holder via `listed_display_name` (aligning
    quoting between plain-text templates and GUI `HostSentence` so ordinary names match identically across GUI and agent
    CLI per `R-1QASV` / `R-6DFVM`).
  - Perform the async `state.store.list_hosts().await` lookup inside `connected_session` only when
    `status.client.is_none()` and `HostState::Duplicate { identity, .. }`, logging a warning and falling back to `None`
    (`"another entry"`) on store read errors (never returning 500 per `R-85V5V` / `R-A8EQ9`), and attach
    `DuplicateIdentityRefusal` onto the error / `http_error` axum `Response` extension.
  - Update all async callers of `sessions::host_client` (`sessions.rs`, `agent_requests.rs`, `checkout_config.rs`,
    `notices.rs`, `tunnels.rs`, tests). Keep `clear_checkout_caches` sharing `sessions::host_client` (`R-85V5V`).
- **Container duplicate-ID checks (`crates/farhelm-helm/src/environment/podman_probe.rs`, `podman.rs`, `build.rs`,
  `hosts.rs`):**
  - Keep `PodmanPlaces::view`, `view_for`, and `ready` synchronous by threading the already-fetched `&[HostRow]` slice
    from all four production call sites (`hosts.rs::host_views`, `hosts.rs::podman_probe`, `podman.rs::cached_places`,
    and `podman_probe.rs::confirm_cached_admission`) — zero extra database reads and no async plumbing.
  - Populate `duplicate_identity` alongside the reworded `reason` for `HostState::Duplicate` on `ContainerCheckView`,
    `EnvironmentPlace`, `RecipePlaceView`, and `CreationProposal`, dropping _"Use that host for new containers"_ and
    pointing to the **Hosts panel in the main window** before starting containers. Leave `twin_refusal` (OS
    `/etc/machine-id` + UID check) unchanged.
- **Specs, manifests, golden HTTP fixture, stale comments, and TODO:**
  - Apply all unconditional contract edits and manifest pins listed in `## Spec compliance` → `### Must change`
    (`R-JWFRY`, `spec-lore/HISTORY.md`, `R-RZVT2`, `R-ZTSHZ`, new `gui_api` rule, `R-K9Q1A`, `R-PD32Z`, `R-Y8CT1`, and
    the seven module manifests).
  - Update `ContainerCheckView`'s docstring (`crates/farhelm-proto/src/ui_channel.rs:1537`) and pin a populated
    `duplicate_identity: Some(...)` entry in `crates/farhelm-helm/http-contract/host-list.json` +
    `crates/farhelm-helm/src/http_contract_tests.rs`.
  - Update stale comments in `uninstall_refusal.rs`, `service.rs`, `sessions.rs` (including lines ~921–922 and
    ~1687–1690), `podman_probe.rs`, `crates/farhelm-desktop/src/local_host.rs` (lines ~39–42), and
    `crates/gui/farhelm-gui/src/hosts/uninstall/tests.rs` (lines ~439–442).
  - The last code PR removes the covered entry from `TODO.md` (`## Plan follow-ups`).
- **Effort handling (`efforts/user-experience-tweaks.md`):** This is an ordinary code plan — leave
  `efforts/user-experience-tweaks.md` (`Status:`, direction, existing decisions, `## Review of <plan-slug>`, and new
  TODOs) to plan review. Reassess the effort in the delivery report, explaining what you learned and recommending how
  much to take on next (or stopping).

## Requirement sources and settled decisions

### User request and later decisions

- Originated from the landed-plan review of `host-identity-and-retry-guidance` (2026-12-31): the maintainer selected
  _"Go with the council's opinion where they are confident"_, adopting Q1 and Q4
  (`product-council/decisions/2026-12-31-host-identity-and-retry-guidance-landed-review.md`, both `confident`), grouped
  under `efforts/user-experience-tweaks.md`.
- **Quote visibly-escaped Farhelm ID inline without double-escaping (settled 2026-12-31, Option 1):** Carry structured
  duplicate-identity refusal fields from helm to GUI in `farhelm-proto` so `farhelm-gui` renders the raw Farhelm ID once
  via `HostText::identity` inside a `HostSentence` (`<U+XXXX>` identical to Hosts and the agent CLI, never
  double-escaped by `HostText::from_host`).
- **Uninstall conflict guidance (settled 2026-12-31):** Point simply to the **Hosts panel in the main window** to
  resolve the conflict before choosing Uninstall again, and keep Uninstall's **Remove from Hosts** offer (no
  kind-specific SSH/Retry branching in Uninstall).
- **Container duplicate-ID check (settled 2026-12-31, updates `R-JWFRY`):** Name the confirmed current holder (using the
  already-fetched `&[HostRow]` slice with zero extra DB reads) and display the visibly-escaped Farhelm ID, falling back
  to `"another entry"` when unconfirmed, and point to the Hosts panel in the main window.
- **Multiple duplicates wording (settled 2026-12-31):** Maintainer noted that multiple entries can collide on the same
  Farhelm ID, not just a single pair. Because `hosts.host_identity` is `UNIQUE` in `helm.db` (`R-PHTF0`), name the entry
  currently holding that Farhelm ID without implying only two entries can collide.
- **Shared crate-internal lookup helper (settled 2026-12-31):** Share one crate-internal duplicate-holder lookup helper
  (plus `pub(crate) fn listed_name`) across Uninstall/Setup, session/checkout-cache refusals, and container checks.
- **Per-PR review gate (settled 2026-12-31):** Option 1 — single fresh-context reviewer on `opus` at `high` effort.
- **Execution mode (settled 2026-12-31):** Explicit no-workhorse mode (authorizes stopping `scode-galaxy-brain` if
  active).

### Binding repository constraints

- Module spec tree routed by `scripts/spec-for` on the planned paths in `crates/farhelm-proto/`, `crates/farhelm-helm/`,
  `crates/farhelm-desktop/src/local_host.rs`, `crates/gui/farhelm-gui/`, `CONTRACT/hosts-connection.md`,
  `CONTRACT/hosts-provisioning.md`, and `CONTRACT/security.md`, plus separate `--part` checks
  (`--part hosts-connection`, `--part hosts-provisioning`, `--part environments-containers`, `--part security`).
- Key rules:
  - `CONTRACT/hosts-connection.md` (`R-JWFRY`, `R-SD8RV`), `CONTRACT/security.md` (`R-ZTSHZ`, `R-07RYQ`),
    `CONTRACT/file-links.md` (`R-KBW56`), `CONTRACT/hosts-provisioning.md` (`R-RZVT2`, `R-X4H7J`, `R-C8FF5`),
    `CONTRACT/environments-containers.md` (`R-S6JK2`, `R-EC0HD`, `R-CWJ7Q`), `CONTRACT/environments-recipes.md`
    (`R-7Y32C`, `R-S3PE0`), `CONTRACT/checkouts.md` (`R-457RG`), `CONTRACT/host-operation-waits.md` (`R-NX4XQ`,
    `R-1QVQG`), `CONTRACT/terminal-tabs.md` (`R-W9PAV`).
  - `crates/farhelm-proto/CONTRACT.md` (`R-5MTN3`, `R-GC02T`, `R-94R08`, `R-F2WFM`),
    `crates/farhelm-proto/src/gui_api/CONTRACT.md` (`R-59V36`, `R-R013M`), `crates/farhelm-helm/CONTRACT.md`
    (`R-YFS7C`), `crates/farhelm-helm/src/ui_channel/CONTRACT.md` (`R-K9Q1A`, `R-HV1DK`, `R-9V3WW`, `R-G39MG`),
    `crates/farhelm-helm/src/manager/CONTRACT.md` (`R-SKZ9H`, `R-PBV73`), `crates/farhelm-helm/src/manager/INTERNALS.md`
    (`R-PHTF0`), `crates/farhelm-helm/src/provisioning/CONTRACT.md` (`R-P5MAK`),
    `crates/farhelm-helm/src/sessions/CONTRACT.md` (`R-85V5V`, `R-PAHYP`, `R-5ZBG8`, `R-Y217D`),
    `crates/farhelm-helm/src/launches/CONTRACT.md` (`R-A8EQ9`), `crates/farhelm-helm/src/environment/CONTRACT.md`
    (`R-PD32Z`, `R-Y8CT1`, `R-HGDWZ`, `R-0NTQR`), `crates/farhelm-helm/src/environment/INTERNALS.md` (`R-6ZS6K`,
    `R-Q0BDK`), `crates/farhelm-helm/src/client/CONTRACT.md` (`R-GZX6D`),
    `crates/farhelm-helm/src/agent_requests/CONTRACT.md` (`R-1QASV`), `crates/SHARED/agent-relay.md` (`R-6DFVM`),
    `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-9KBGZ`, `R-BHA03`, `R-7KPFS`, `R-N9C6S`, `R-V21EK`,
    `R-3K9DF`, `R-95RYK`, `R-5AS7H`), `crates/gui/farhelm-gui/src/components/INTERNALS.md` (`R-SAH7V`),
    `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (`R-V5WP6`), `crates/farhelm-desktop/CONTRACT.md` (`R-8A7GJ`).
- `efforts/user-experience-tweaks.md` constraints: keep scope focused on refusal accuracy, wording, and guidance; do not
  weaken any host-identity freeze, trust, escaping, or admission lock.
- `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Tests and validation", "Code rules"),
  `.agents/validation.md`, `.agents/test-authoring.md`, `.agents/test-evidence.md`, `.agents/spec-compliance-review.md`,
  and `.agents/user-facing-text-review.md`.

### Planner-proposed implementation choices

- Split into two clean reviewable PRs across the proto/helm vs. GUI boundary:
  - **PR 1 (`farhelm-proto` + `farhelm-helm` + `farhelm-desktop`):** Shared `escaped_identity`,
    `DuplicateIdentityRefusal` wire type on `ContainerCheckView`, `RecipePlaceView`, `CreationProposal`, and
    `ui_channel::Reply` (via in-process axum extension), shared crate-internal holder lookup in `manager.rs`, Uninstall
    / session / checkout-cache / Podman probe / `tensorlake_add` updates, `host-list.json` fixture update,
    `local_host.rs` delegation, wire/helm module contract updates (`gui_api`, `R-K9Q1A`, `R-PD32Z`, `R-Y8CT1`), and
    helm/proto tests.
  - **PR 2 (`farhelm-gui` + product specs + TODO):** GUI `HostSentence` rendering (`duplicate_identity_sentence`) across
    `operations.rs`, `hosts/refusal.rs`, `hosts.rs`, `session_list/outcome.rs`, `launcher/view.rs`,
    `settings/checkouts.rs`, `settings/containers.rs`, `settings/recipes/places.rs`, `launcher/request.rs`,
    `launcher/view/placement.rs`, `launcher/view/sandbox_question.rs`, and refused tab-close notices; end-to-end GUI
    non-double-escaping and RTL/`\n` isolation tests; GUI manifest pins; `R-JWFRY` / `R-RZVT2` / `R-ZTSHZ` spec updates;
    `spec-lore/HISTORY.md`; and TODO removal.
- Query `state.store` inside `sessions.rs` (via the shared helper in `manager.rs`) rather than adding store methods to
  `ConnectionManager`.

## Implementation outline

### PR 1: `plan/duplicate-host-refusal-lookup/01-helm-current-holder-and-wire`

1. **`crates/farhelm-proto/src/text.rs`, `crates/farhelm-proto/src/ui_channel.rs`, and
   `crates/farhelm-desktop/src/local_host.rs`:**
   - Add `pub fn escaped_identity(raw: &str) -> String` in `farhelm_proto::text` (matching
     `host_text.rs::identity_spelling`: empty → `"(empty)"`; visible graphic ASCII other than `<`, `(`, `)` literal,
     everything else including ASCII space escaped via `notation(ch)`).
   - Delegate `crates/farhelm-desktop/src/local_host.rs::display_identity` to `farhelm_proto::text::escaped_identity`
     (updating its lines ~39–42 comment).
   - Add `DuplicateIdentityRefusal` (with `identity: String`, `holder_name: Option<String>`, and surface variant
     `Uninstall` / `HostAction { host_name: String }` / `ContainerCheck`) in `farhelm_proto::ui_channel` (`R-5MTN3`),
     and attach
     `#[serde(default, skip_serializing_if = "Option::is_none")] pub duplicate_identity: Option<DuplicateIdentityRefusal>`
     to `Reply`, `ContainerCheckView`, `RecipePlaceView`, and `CreationProposal`.
   - Keep `Reply`'s custom `Debug` impl omitting `duplicate_identity` alongside `body`, update `ContainerCheckView`'s
     docstring (`ui_channel.rs:1537`), and add serde omission/defaulting/Debug unit tests in `ui_channel.rs`.
   - Add the new wire/trust rule in `crates/farhelm-proto/src/gui_api/CONTRACT.md` and pin `"R-ZTSHZ"` in its
     `implements_rules`.
2. **Shared crate-internal duplicate-holder lookup & display helpers (`crates/farhelm-helm/src/manager.rs`):**
   - Keep the helpers inside `crates/farhelm-helm/src/manager.rs` (note: `crates/farhelm-helm/src/` is a `mixed`
     directory, so if split into a new file, claim it in a module manifest's `[[owns]]` table):
     `pub(crate) fn listed_display_name(name: &str, kind: HostKind) -> String` (mapping
     `(HostKind::Local, "this machine")` → `"Local (this machine)"`, raw unescaped) and
     `pub(crate) fn listed_name(name: &str, kind: HostKind) -> String` (wrapping it with `peer_text` for plain-text
     diagnostics).
   - Provide a pure slice lookup
     `duplicate_holder_in_rows(rows: &[HostRow], refused: HostId, identity: &str) -> Option<(HostKind, String)>`
     returning raw `listed_display_name` (matching
     `row.id != refused && row.host_identity.as_deref() == Some(identity)`), plus a thin async wrapper querying
     `store.list_hosts().await` that logs a warning and returns `None` on read error.
   - Reuse `duplicate_holder_in_rows` inside `provisioning/service.rs::duplicate_claim`, storing raw
     `listed_display_name` in `ListedTwice::Confirmed.name` (and applying `peer_text` in `shared_identity` and
     plain-text refusal formatters).
3. **Uninstall refusals (`crates/farhelm-helm/src/provisioning/service.rs`, `uninstall_refusal.rs`, `http.rs`):**
   - Replace `self.twin_row(*twin).await?` in `plan_uninstall` with `self.listed_twice(host, &status.state).await?` and
     delete `self.twin_row`.
   - Update `unusable_host`'s `HostState::Duplicate { identity, .. }` arm to accept `Option<&str>` (raw confirmed holder
     display name or `None` when unconfirmed, ensuring `unusable_host(&current.state, None)` after sign-in still returns
     `Some(...)` per `R-P5MAK`), format plain text with `escaped_identity(identity)` and consistent host-name quoting,
     explain the matching Farhelm ID without claiming the machines are the same or implying only two entries can
     collide, remove `(host {owner})` and the 5-way `HostKind` match, point to the **Hosts panel in the main window**,
     preserve `RemoveInstead` and `R-S6JK2` / `R-RZVT2` precedence, and carry `DuplicateIdentityRefusal` on
     `ProvisioningRequestError::RemoveInstead` / `Refused` so `provisioning_error` inserts it as an axum `Response`
     extension for `ui_channel.rs` (while keeping the HTTP body plain text).
4. **Failed session operations, checkout-cache clearing, and `ui_channel` (`crates/farhelm-helm/src/sessions.rs`,
   `checkout_config.rs`, `lib.rs`, `ui_channel.rs`, callers):**
   - Keep `refusal_text(name, kind, state, duplicate_holder: Option<&str>) -> String` pure and synchronous, formatting
     both the refused host (`HostAction { host_name }`) and confirmed holder via `listed_display_name` with quoting
     aligned to PR 2's GUI `HostSentence` (`R-1QASV`, `R-6DFVM`).
   - In `connected_session`, when `status.client.is_none()` and `HostState::Duplicate { identity, .. }`, look up the
     current holder via the async helper against `state.store` (falling back to `None` / `"another entry"` on error),
     format plain text with `escaped_identity(identity)`, and attach `DuplicateIdentityRefusal` to the error so
     `http_error` inserts it as an axum `Response` extension and `ui_channel::Routed::reply` forwards it on `Reply`
     (explicitly clearing `duplicate_identity: None` on the oversized-body 500 fallback in `ui_channel.rs`).
   - For plain-HTTP session transfer routes (`files/stat`, `files/download`, `attachments` via
     `sessions::route_session`, `R-PAHYP` / `R-5ZBG8` / `R-Y217D`), avoid `<U+003C>U+` double-escaping when those routes
     return plain HTTP 409 responses outside `ui_channel::Reply` (either decode a helm-only structured header in
     `farhelm-helm-client` or keep non-UI-channel transfer error bodies free of `<U+XXXX>`).
   - Update all async callers of `sessions::host_client` (`sessions.rs`, `agent_requests.rs`, `checkout_config.rs`,
     `notices.rs`, `tunnels.rs`, tests) and update stale docstrings (`sessions.rs:921–922`, `sessions.rs:1687–1690`).
   - Update `R-K9Q1A` and pin `"R-ZTSHZ"` in `crates/farhelm-helm/src/ui_channel/CONTRACT.md`.
5. **Container duplicate-ID checks (`crates/farhelm-helm/src/environment/podman_probe.rs`, `podman.rs`, `build.rs`,
   `provisioning/tensorlake_add.rs`, `hosts.rs`):**
   - Thread `&[HostRow]` from the four existing `store.list_hosts().await?` callers (`hosts.rs::host_views`,
     `hosts.rs::podman_probe`, `podman.rs::cached_places`, `podman_probe.rs::confirm_cached_admission`) into
     `PodmanPlaces::view`, `view_for`, and `ready` (keeping them synchronous with zero extra DB reads; internal boolean
     checks in `settle_claim` / refresh use `is_ordinary_identity_refusal(state)`).
   - For `HostState::Duplicate`, call `duplicate_holder_in_rows(rows, row.id, identity)` to populate BOTH plain-text
     `reason` (using `escaped_identity(identity)`) and structured `duplicate_identity` on `ContainerCheckView`,
     `EnvironmentPlace`, `RecipePlaceView`, and `CreationProposal`, and forward `duplicate_identity` on
     `POST /api/environment-sessions` pre-admission `ProvisioningRequestError::Refused` (`tensorlake_add.rs:519–528`).
     For `PodmanPlaces::ready()` background run failures (`ProvisioningView.message` / `RecipePlaceView.reason`), either
     attach `duplicate_identity` structurally or omit inline `<U+XXXX>` escapes in free-form background failure text so
     no container path ever double-escapes `<U+003C>U+`. Drop _"Use that host for new containers"_, point to the **Hosts
     panel in the main window**, and keep `twin_refusal` unchanged.
   - Update `R-PD32Z` and `R-Y8CT1` in `crates/farhelm-helm/src/environment/CONTRACT.md`.
   - Update `crates/farhelm-helm/http-contract/host-list.json` + `crates/farhelm-helm/src/http_contract_tests.rs`
     (pinning `duplicate_identity: Some(...)` on a duplicate host entry and omission when `None`), plus helm tests
     (`uninstall_refusal.rs`, `provisioning.rs`, `sessions_tests.rs`, `checkout_config.rs`, `podman_probe.rs`,
     `podman/tests.rs`, `ui_channel_tests.rs` including unforgeability under `R-YFS7C` and 500-fallback clearing under
     `R-K9Q1A`, `hosts.rs`, `forget_host/tests.rs`, `podman_probe/lingering_tests.rs`). Add a changelog fragment under
     `releasing/changelog.d/`.

### PR 2: `plan/duplicate-host-refusal-lookup/02-gui-identity-rendering-and-specs`

1. **`crates/gui/farhelm-gui/src/host_text.rs`:**
   - Delegate `identity_spelling` to `farhelm_proto::text::escaped_identity` so the GUI, desktop, and proto share one
     definition (`R-ZTSHZ`, `R-9KBGZ`, `R-BHA03`).
   - Add one `HostSentence` builder
     (`pub(crate) fn duplicate_identity_sentence(id: impl Into<ElementId>, dup: &DuplicateIdentityRefusal) -> HostSentence`)
     that builds the refusal exclusively with `.text(...)`, `.host(&HostText::from_host(...))` for host/holder names,
     and `.host(&HostText::identity(&dup.identity))` for the Farhelm ID — never concatenating host values with app words
     into a composite `HostText` (`R-N9C6S`, `R-V21EK`, `R-BHA03`, `R-3K9DF`, `R-SAH7V`). Align wording and
     ordinary-name quoting with PR 1's plain-text templates (`R-1QASV`, `R-6DFVM`, with native surface escaping for
     special characters in host names and identical `<U+XXXX>` for Farhelm IDs).
2. **`crates/gui/farhelm-gui/src/operations.rs` and all GUI refusal consumers:**
   - Carry `duplicate_identity: Option<DuplicateIdentityRefusal>` structurally alongside `words: HostText` on
     `operations::Refusal`, `operations::SendFailure`, `operations::Failure`, and `hosts/refusal::Refusal` (matching
     `Failure::recipe_users`, and propagating into refused tab-close notices under `R-V5WP6`).
   - Render via `host_text::duplicate_identity_sentence` whenever `duplicate_identity` is `Some(dup)` (falling back to
     existing `words` / `reason` only when `None`) in:
     - `hosts/refusal.rs` (Uninstall refusal dialog, with `reason.accessible_name()` continuing to feed Copy cleanly),
     - `hosts.rs`, `session_list/outcome.rs`, `launcher/view.rs`, and `settings/checkouts.rs`,
     - `settings/containers.rs` (`host_row` on `check.duplicate_identity`),
     - `settings/recipes/places.rs` (`image_line` and `rebuild_help` hover help on `place.duplicate_identity`),
     - `launcher/request.rs` (`container_reason`), `launcher/view/placement.rs`, and
       `launcher/view/sandbox_question.rs`.
3. **Specs, manifests, tests, stale comments, changelog, TODO:**
   - Update module manifests:
     - `crates/gui/farhelm-gui/src/settings/containers/CONTRACT.md`: pin `"R-ZTSHZ"` and `"R-JWFRY"` in
       `implements_rules`.
     - `crates/gui/farhelm-gui/src/settings/recipes/CONTRACT.md`: pin `"R-ZTSHZ"` and `"R-JWFRY"` in `implements_rules`.
     - `crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md` (owner of `launcher/request.rs`): pin `"R-ZTSHZ"` and
       `"R-JWFRY"` in `implements_rules`. (Do NOT pin `"R-ZTSHZ"` in `launcher/CONTRACT.md` or `hosts/CONTRACT.md`,
       which already have `"security"` in `implements`.)
     - `crates/gui/farhelm-gui/src/store/CONTRACT.md` (owner of `operations.rs`): pin `"R-ZTSHZ"` and `"R-JWFRY"` in
       `implements_rules`.
     - `crates/gui/farhelm-gui/src/components/CONTRACT.md` (owner of `host_text.rs`): add
       `"crates/farhelm-proto/src/gui_api"` to `depends` and pin `"R-JWFRY"` in `implements_rules`.
   - Update `CONTRACT/hosts-connection.md` (`R-JWFRY` heading, summary, detail, `enforced_by`), `spec-lore/HISTORY.md`
     (`R-SMCM7` 2026-12-31 confirmation), `CONTRACT/hosts-provisioning.md` (`R-RZVT2`), and `CONTRACT/security.md`
     (`R-ZTSHZ` `enforced_by`).
   - Update `crates/gui/farhelm-gui/src/hosts/uninstall/tests.rs` (comment lines ~439–442) and add end-to-end GUI tests
     across `host_text.rs`, `hosts/uninstall/tests.rs`, `settings/containers_tests.rs`,
     `settings/recipe_place_tests.rs`, `launcher/environment_view_tests.rs`, and `settings/checkouts.rs` verifying: raw
     `"prod 1"` renders as `prod<U+0020>1` (never `prod<U+003C>U+0020>1`), stays visually distinct from literal
     `"prod<U+0020>1"`, isolates RTL host/holder names (`U+2066`…`U+2069`) and keeps embedded `\n` on one line
     (`<U+000A>`), matches Hosts panel, and matches the agent CLI refusal (`R-1QASV`, `R-6DFVM`).
   - Update/add the PR's changelog fragment, remove the covered entry from `TODO.md`, and run the mandatory step-11
     user-facing text review (`.agents/user-facing-text-review.md`).

## Scope reassessment

Before implementing any substantial departure from the outline above (such as adding new store tables/columns, changing
the helm–supervisor wire protocol, or rewriting Setup/Update's inline advice), run a fresh-context review at the
executing session's own model and effort with this charter:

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

Supply the original request, decisions, outline, current diff, and proposed departure. Repeated corrective reviews of
the same component also require reassessing its necessity before another repair round.

## Checkout, resume, execution mode, and watchdog

- **Checkout:** This goal runs in the checkout the executing session runs in, identified by the GitHub repository
  `scode/farhelm` (the nearest Git worktree or jj workspace containing the session's working directory). Confirm that
  the nearest checkout belongs to `scode/farhelm` first; if not, stop before the resume protocol, write nothing, and
  report the mismatch. All project paths in this file are relative to that checkout root.
- **Resume protocol:** Immediately after confirming the checkout, invoke the `agent-resumeable` skill using `log.md` in
  the plan's record `plan/duplicate-host-refusal-lookup`, resolved via
  `cargo xtask records path plan/duplicate-host-refusal-lookup` (`plans/.agents/outside-files.md`, "Files outside the
  repository"). If `log.md` already exists, read all of it and cross-check against GitHub PRs and VCS state before
  continuing (`plans/.agents/executing.md`, step 7); otherwise start fresh.
- **Execution mode:** Explicit **no-workhorse mode**. Do not send any unit of decomposition to a weaker model or lower
  effort than the executing session's own. Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing`
  at any point (if `scode-galaxy-brain` is already active, this explicit no-workhorse choice instructs you to stop it).
  Same-model sub-agents at your own effort are allowed at your judgment. The sub-agents required by `plans/AGENTS.md`,
  "Sub-agents this file requires" (resume check, cold reads of Blocked questions and reports, whole-stack
  spec-compliance review, and step-11 user-facing text review hard-coded to `gemini-4-neon` at `high` effort via
  Antigravity) are exempt and never routed through galaxy-brain. Launch any sub-agent whose demanded model is
  unavailable natively through `scode-harness-shellout`.
- **Resource watchdog:** Start the `scripts/watchdog` script bundled next to the `scode-build-goal` skill's `SKILL.md`
  (resolved with symlinks expanded at run time) right after the resume protocol and before any delegation. Put its
  status file at `farhelm-plan-duplicate-host-refusal-lookup-watchdog.json` in the parent directory of the executing
  checkout (never inside the plan record directory). Watch the executing checkout root, `$HOME`, `/tmp`, the status
  file's directory, the session's scratch directory, and any worktree/build directory on another filesystem at a 60s
  interval, verifying the delivery mechanism on throwaway status files first and acting on `ALERT`/`WORSE`/`STALE` per
  `scode-build-goal`, "Resource watchdog" (stopping the watchdog when the plan closes).

## Stack, PR discipline, and review gate

- Set up the base on `main@origin` (or the plan's own open PRs on resume, never another plan's PRs) per
  `plans/.agents/executing.md`, step 6. Stay on that base for the rest of the run; do not rebase onto `main@origin`
  mid-stack or before delivery.
- Use `jjstack` with bookmarks `plan/duplicate-host-refusal-lookup/01-helm-current-holder-and-wire` and
  `plan/duplicate-host-refusal-lookup/02-gui-identity-rendering-and-specs`. Keep PRs as drafts; never mark a PR ready
  and never merge. Restructure a PR in place rather than stacking fixups. Never edit `plans/`,
  `website/src/content/docs/`, or `scripts/docs-shots/`.
- **Per-PR review gate (explicit demand):** Before finishing each PR, run a single fresh-context reviewer on **`opus`**
  at **`high`** effort (natively or via `scode-harness-shellout`, never pasting a launch command) with this charter:
  review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
  goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
  smaller or clearer shape would), and idiomatic Rust; write findings to the named private scratch file, most severe
  first, with file, quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state. Address all
  valid findings before moving on.
- **Validation & decision logging:** Follow `AGENTS.md`, "Tests and validation", `.agents/validation.md`,
  `.agents/test-authoring.md`, and `.agents/test-evidence.md` (including `scripts/check-test-sleeps.py`,
  `scripts/spec-for check`, `scripts/todo-picker.py check`, and focused `farhelm-proto`, `farhelm-helm`,
  `farhelm-desktop`, and `farhelm-gui` unit tests via `scripts/record-test-run.py`, plus GUI goldens if rendered scenes
  change). Log major choices with `DECISION` in the plan's working log.

## Unattended fallback and done criterion

- Follow `plans/AGENTS.md`, "Unattended means no questions": never ask the maintainer anything in conversation, not even
  an optional question or offer. Resolve routine implementation forks within the agreed scope and log them as
  `DECISION`. Any material scope expansion, weakened guarantee, omitted required behavior, or unlisted rule change that
  needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need the maintainer") is a block per
  `plans/.agents/executing.md`, step 10 (`queue block` after cold read). Put things to know, effort reassessment, and
  possible follow-ups in the delivery report.
- **Done criterion:** Both PRs exist as drafts on GitHub, pass validation and their `opus` `high` review gates, satisfy
  the latest `## Decisions` entry (if any), and complete step 11 of `plans/.agents/executing.md` (whole-stack
  spec-compliance review and user-facing text review). Delivering the report is the closing step.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Must honor

- `R-ZTSHZ`, `R-07RYQ` (`CONTRACT/security.md`), `R-KBW56` (`CONTRACT/file-links.md`), `R-9KBGZ`, `R-BHA03`, `R-7KPFS`,
  `R-N9C6S`, `R-V21EK`, `R-3K9DF`, `R-95RYK`, `R-5AS7H` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`), `R-SAH7V`
  (`crates/gui/farhelm-gui/src/components/INTERNALS.md`): Render `DuplicateIdentityRefusal` exclusively via
  `HostSentence` (never concatenating host values with app words into a composite `HostText`), isolating each
  host/holder name and Farhelm ID individually (`U+2066`…`U+2069`), spelling compared Farhelm IDs once via
  `HostText::identity` (`prod<U+0020>1`, zero `<U+003C>U+` double-escaping) across Uninstall, session/checkout-cache
  refusals, Settings → Containers, Settings → Recipes (row and Rebuild hover help), and the New container launcher,
  keeping `HostText::raw()` raw, keeping `\n` escaped on one line, and preserving `escaped_units`'s `<U+` spoofing
  guard.
- `R-5MTN3`, `R-GC02T`, `R-94R08`, `R-F2WFM` (`crates/farhelm-proto/CONTRACT.md`), `R-59V36`, `R-R013M`
  (`crates/farhelm-proto/src/gui_api/CONTRACT.md`): Single-source `DuplicateIdentityRefusal` in `farhelm-proto`; keep
  helm–supervisor hello caps, `ClearCheckoutCaches` bounds, browser-forwarding guards, and existing `HelmMarker`
  contracts untouched.
- `R-YFS7C` (`crates/farhelm-helm/CONTRACT.md`), `R-HV1DK`, `R-9V3WW`, `R-G39MG`
  (`crates/farhelm-helm/src/ui_channel/CONTRACT.md`): `Reply.duplicate_identity` is populated only from helm-authored
  in-process axum `Response` extensions (never forgeable by peer output or HTTP headers); pushed `hosts` collection
  reads stay synchronous over already-fetched `&[HostRow]` without starting Podman checks or waiting on remote hosts.
- `R-RZVT2`, `R-X4H7J`, `R-C8FF5` (`CONTRACT/hosts-provisioning.md`): Uninstall keeps offering `RemoveInstead` for
  broken host states (including `HostState::Duplicate`), preserves broken-state precedence over container/recipe-image
  refusals, and preserves disconnected/offline-retry guards.
- `R-P5MAK`, `R-SX9JE`, `R-3ZEX9` (`crates/farhelm-helm/src/provisioning/CONTRACT.md`):
  `unusable_host(&current.state, None)` still refuses `HostState::Duplicate` after sign-in, and Uninstall keeps
  plan/re-plan confirmation.
- `R-SKZ9H`, `R-PBV73`, `R-MBSGY` (`crates/farhelm-helm/src/manager/CONTRACT.md`), `R-PHTF0`, `R-Y54PP`
  (`crates/farhelm-helm/src/manager/INTERNALS.md`), `R-GZX6D` (`crates/farhelm-helm/src/client/CONTRACT.md`): Read state
  and client in one borrow; compare raw unescaped `host_identity` values against the unique current holder in `hosts`
  without reading stale `HostState::Duplicate.twin`; preserve user aliases (mapping only unaliased local
  `"this machine"` to `"Local (this machine)"`).
- `R-85V5V`, `R-PAHYP`, `R-5ZBG8`, `R-Y217D` (`crates/farhelm-helm/src/sessions/CONTRACT.md`), `R-A8EQ9`
  (`crates/farhelm-helm/src/launches/CONTRACT.md`): Uniform 409 non-connected refusals (SQLite lookup failure logs a
  warning and falls back to `"another entry"`, never 500); `clear_checkout_caches` continues sharing
  `sessions::host_client`; plain-HTTP transfer routes avoid `<U+003C>U+` double-escaping.
- `R-EKE6Y`, `R-25TBR`, `R-HGDWZ`, `R-0NTQR`, `R-74FT7` (`crates/farhelm-helm/src/environment/CONTRACT.md`), `R-6ZS6K`,
  `R-Q0BDK` (`crates/farhelm-helm/src/environment/INTERNALS.md`), `R-EC0HD`, `R-CWJ7Q`, `R-S6JK2`
  (`CONTRACT/environments-containers.md`), `R-7Y32C`, `R-S3PE0` (`CONTRACT/environments-recipes.md`): Container
  readiness checks stay truthful and synchronous over already-fetched `&[HostRow]`, never expose machine ID/UID, keep
  `twin_refusal` unchanged, and prevent double-escaping across all `EnvironmentPlace` / `RecipePlaceView` /
  `CreationProposal` / `POST /api/environment-sessions` / background failure paths.
- `R-1QASV` (`crates/farhelm-helm/src/agent_requests/CONTRACT.md`), `R-6DFVM` (`crates/SHARED/agent-relay.md`),
  `R-VZZNA` (`crates/farhelm-helm/INTERNALS.md`): Shared session/create refusals returned through the agent relay match
  the UI's rendered wording for ordinary host names and render identical `<U+XXXX>` Farhelm IDs.
- `R-NX4XQ`, `R-1QVQG` (`CONTRACT/host-operation-waits.md`), `R-457RG` (`CONTRACT/checkouts.md`), `R-08DR0`
  (`CONTRACT/session-view.md`), `R-V5WP6` (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`), `R-W9PAV`
  (`CONTRACT/terminal-tabs.md`), `R-8A7GJ` (`crates/farhelm-desktop/CONTRACT.md`): Bounded local SQLite lookups on the
  error path with no remote waits; Checkouts, unreachable-host card, refused tab-close notices, and desktop startup
  alerts keep their behavior.
- `R-SMCM7`, `R-4DGJ9`, `R-48XTJ`, `R-KT45S`, `R-R73TB` (`INTERNALS.md`), `R-0GZCQ`, `R-BN9KY`, `R-KJ5VF`
  (`CONTRACT/global.md`).

### Must change

- **`R-JWFRY` (`CONTRACT/hosts-connection.md`, plus `spec-lore/HISTORY.md` `R-SMCM7` confirmation) —
  maintainer-confirmed (2026-12-31):**
  - _Current heading:_ `### R-JWFRY: Two entries cannot connect under one Farhelm ID`
  - _Current summary:_ "Farhelm refuses a second connection for a Farhelm installation ID another entry holds and never
    resolves the conflict on its own. Hosts, the unavailable session card and setup and Update refusals explain the
    matching ID without claiming the machines are the same. Name only a confirmed current holder. Otherwise suggest only
    Retry for every host kind. For two SSH entries suggest correcting the address or removing whichever entry the user
    doesn’t want. Keep the local and disposable host limits in the detail."
  - _Planned new heading:_ `### R-JWFRY: Only one entry can connect per Farhelm ID`
  - _Planned new summary:_ "Farhelm refuses an additional connection for a Farhelm installation ID another entry holds
    and never resolves the conflict on its own. Hosts, the unavailable session card, setup, Update, Uninstall, failed
    session and checkout-cache operations, and container duplicate-ID checks explain the matching ID without claiming
    the machines are the same or implying only two entries can collide, and name only a confirmed current holder.
    Inline-remedy surfaces (Hosts, unavailable session card, setup, Update) give kind-safe remedies (Retry only when
    unconfirmed; when both the refused entry and the confirmed holder are ordinary SSH entries, correct the address or
    remove whichever entry the user doesn't want; local and disposable limits in detail). Hosts-deferring surfaces
    (Uninstall, session/checkout-cache refusals, container duplicate-ID checks) show the visibly-escaped ID (`R-ZTSHZ`),
    never advise uninstalling or deleting another entry or using another host for new containers, and point to the Hosts
    panel in the main window (Uninstall keeps its own Remove offer)."
  - _Planned new detail:_ Keep the existing two paragraphs for Hosts / unavailable session card / Setup / Update
    (replacing `"For two ordinary SSH entries"` with
    `"When both the refused entry and the confirmed holder are ordinary SSH entries"`), and add a paragraph covering the
    Hosts-deferring surfaces (Uninstall, failed session operations, clearing a managed checkout cache, and container
    duplicate-ID checks in Settings → Containers, Settings → Recipes, and the New container launcher): check who
    currently holds the reported ID in the host store (or already-fetched host list), name the confirmed current holder
    (or `"another entry"` when unconfirmed), render the visibly-escaped Farhelm ID (`<U+XXXX>` via structured helm→GUI
    fields in a `HostSentence` so GUI rendering matches Hosts and the agent CLI without double-escaping, `R-ZTSHZ`),
    never advise uninstalling or deleting another entry or using another host for new containers, and direct the user to
    the Hosts panel in the main window (with Uninstall keeping `RemoveInstead` and `R-S6JK2` / `R-RZVT2` precedence).
    Record the 2026-12-31 confirmation in `spec-lore/HISTORY.md` (`R-SMCM7`) and update `enforced_by`.
- **New rule (`crates/farhelm-proto/src/gui_api/CONTRACT.md`) — routine wire-contract addition (PR 1):**
  - _Current text:_ No current rule.
  - _Planned new summary & detail:_ `Reply`, `ContainerCheckView`, `RecipePlaceView`, and `CreationProposal` carry an
    optional `duplicate_identity: Option<DuplicateIdentityRefusal>`
    (`#[serde(default, skip_serializing_if = "Option::is_none")]`) holding the raw colliding Farhelm ID, optional raw
    confirmed current holder display name, and refusal surface context. Only helm code sets it (via an in-process axum
    `Response` extension on `Reply`, never from peer output or HTTP headers); absence establishes nothing. `Reply` drops
    it to `None` on oversized-body 500 relay failures alongside `markers`, and `Reply::Debug` omits it alongside `body`.
- **`R-K9Q1A` (`crates/farhelm-helm/src/ui_channel/CONTRACT.md`) — routine module-contract update (PR 1):**
  - _Current summary:_ "A reply relays status and body; only the closed set of helm-only headers set from the helm's
    typed refusals crosses, as markers, so no host can set one."
  - _Planned new summary & detail:_ "A reply relays status, body, the closed set of helm-only marker headers, and
    helm-only in-process response extensions (`DuplicateIdentityRefusal`) set by the helm's typed refusals, so no host
    can set them." (Detail notes the unforgeability of in-process axum `Response` extensions and that oversized-body 500
    fallback clears both markers and extensions.)
- **`R-PD32Z` and `R-Y8CT1` (`crates/farhelm-helm/src/environment/CONTRACT.md`) — routine module-contract updates (PR
  1):**
  - _Current:_ `R-PD32Z` enumerates `container_check` fields without `duplicate_identity`; `R-Y8CT1` describes
    `RecipePlaceView` / `CreationProposal` without `duplicate_identity`.
  - _Planned:_ Add the optional `duplicate_identity` structured refusal field (`DuplicateIdentityRefusal`, omitted when
    `None`, never carrying machine ID or UID) to `R-PD32Z` and `R-Y8CT1` detail.
- **`R-RZVT2` (`CONTRACT/hosts-provisioning.md`) — routine wording alignment (PR 2):**
  - _Current detail excerpt:_ "The broken states are those the host list already shows: incompatible versions, an
    unverified or changed identity, or two entries reaching the same machine; for those, uninstall's refusal also
    explains the remedy."
  - _Planned new detail excerpt:_ "The broken states are those the host list already shows: incompatible versions, an
    unverified or changed identity, or entries reporting the same Farhelm ID; for those, uninstall's refusal also
    explains the remedy." (Summary unchanged.)
- **`R-ZTSHZ` (`CONTRACT/security.md`) — routine `enforced_by` update (PR 2):**
  - Add the `farhelm-proto` visible-space identity escaping tests and end-to-end `farhelm-gui` non-double-escaping
    duplicate-refusal tests (including Settings → Recipes and RTL/`\n` `HostSentence` tests) to `enforced_by`.
- **Module manifests — routine manifest honesty updates (PR 1 / PR 2):**
  - `crates/farhelm-proto/src/gui_api/CONTRACT.md`: pin `"R-ZTSHZ"` in `implements_rules`.
  - `crates/farhelm-helm/src/ui_channel/CONTRACT.md`: pin `"R-ZTSHZ"` in `implements_rules`.
  - `crates/gui/farhelm-gui/src/settings/containers/CONTRACT.md`: pin `"R-ZTSHZ"` and `"R-JWFRY"` in `implements_rules`.
  - `crates/gui/farhelm-gui/src/settings/recipes/CONTRACT.md`: pin `"R-ZTSHZ"` and `"R-JWFRY"` in `implements_rules`.
  - `crates/gui/farhelm-gui/src/launcher/launch/CONTRACT.md`: pin `"R-ZTSHZ"` and `"R-JWFRY"` in `implements_rules`.
  - `crates/gui/farhelm-gui/src/store/CONTRACT.md`: pin `"R-ZTSHZ"` and `"R-JWFRY"` in `implements_rules`.
  - `crates/gui/farhelm-gui/src/components/CONTRACT.md`: add `"crates/farhelm-proto/src/gui_api"` to `depends` and pin
    `"R-JWFRY"` in `implements_rules`.

### Planning concern answers

- `R-3BX7G` (helm–supervisor wire / stored launches): No — helm–supervisor wire protocol and stored launches are
  unchanged.
- `R-6D400`, `R-RDJKN`, `R-ZM4W8`, `R-QMPWJ`, `R-C5698`: No. Database schema, persisted formats, restart survival, older
  session compatibility, and installer/updater/Mac bundle layout are unchanged.
- Older/newer component wire/format & snapshot fixtures: Yes — adds optional
  `#[serde(default, skip_serializing_if = "Option::is_none")] duplicate_identity` to helm–GUI `Reply`,
  `ContainerCheckView`, `RecipePlaceView`, and `CreationProposal` in `farhelm-proto::ui_channel`. Opened
  `crates/farhelm-proto/CONTRACT.md`, `crates/farhelm-proto/src/gui_api/CONTRACT.md`,
  `crates/farhelm-helm/src/ui_channel/CONTRACT.md`, and `crates/farhelm-helm/src/environment/CONTRACT.md`. Golden HTTP
  snapshot fixture `crates/farhelm-helm/http-contract/host-list.json` (checked by `http_contract_tests.rs` and decoded
  by `crates/farhelm-desktop/src/local_host.rs`) updates in PR 1 to pin `ContainerCheckView.duplicate_identity`.
- CLI surface / agent terminal: Yes (wording only) — opened `crates/farhelm-helm/src/agent_requests/CONTRACT.md`
  (`R-1QASV`) and `crates/SHARED/agent-relay.md` (`R-6DFVM`); agent CLI requests routed through `sessions::host_client`
  receive the updated duplicate-ID refusal text matching the desktop UI (`safe_cell` passes `<U+XXXX>` through
  untouched). No CLI flags, exit codes, or parsed JSON fields change.
- Outbound connection / credential / trust / destructive action: Yes — opened `CONTRACT/hosts-connection.md`,
  `CONTRACT/security.md`, `CONTRACT/file-links.md`, `CONTRACT/hosts-provisioning.md`,
  `CONTRACT/environments-containers.md`, `CONTRACT/environments-recipes.md`,
  `crates/gui/farhelm-gui/src/components/CONTRACT.md`, `crates/farhelm-proto/src/gui_api/CONTRACT.md`,
  `crates/farhelm-helm/CONTRACT.md`, `crates/farhelm-helm/src/ui_channel/CONTRACT.md`,
  `crates/farhelm-helm/src/sessions/CONTRACT.md`, and `crates/farhelm-helm/src/launches/CONTRACT.md`. Removes unsafe
  guidance and enforces helm-only structured provenance for `DuplicateIdentityRefusal` without weakening
  `escaped_units`.
- Per-harness / per-provider branches outside maps: No (removes the 5-way `HostKind` match in `uninstall_refusal.rs`).
- Short UI operations: No new async UI overlap; container checks reuse already-loaded `&[HostRow]` synchronously, and
  Uninstall / session / checkout-cache refusals run one fast local SQLite read only on the duplicate-ID error path.

At execution, run the whole-stack spec-compliance review once at step 11 (`plans/.agents/executing.md`, "Executing one
plan", step 11) and follow `.agents/spec-compliance-review.md`, "Repeating a review". Any unlisted rule change that
needs the maintainer is a block. Verified local text and spec corrections do not restart ordinary code review, scope
reassessment, or unaffected runtime checks.

## Release note

No release note needed.
