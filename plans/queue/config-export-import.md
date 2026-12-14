# Goal: Export and import Farhelm configuration (`config-export-import`)

## The goal

**Source TODO entry (verbatim):**

> - **Back up and restore (or export and import) configuration.** Add the ability to back up and restore, or export and
>   import, the configuration. The use case is running Farhelm (such as the desktop app) on a given laptop, setting up a
>   new laptop, and wanting to avoid reconfiguring everything (a manual process to start with).

Build manual configuration export and import in the desktop app's Settings so a user moving Farhelm from one laptop to
another can save a portable configuration bundle from the old laptop and import it onto the new laptop without
reconfiguring everything by hand.

### Acceptance criteria

1. **Settings UI (`Export & import` under General):** Always visible on every desktop build (macOS and Linux, release
   and dev builds; scope **This helm**), indexed by Settings Search, using GPUI's native Save and Open panels
   (`prompt_for_new_path` / `prompt_for_paths`, testable via `App::set_path_prompt_hook`).
2. **Portable `.tar.gz` bundle without installation identity:** Exporting writes a mode-`0600` `.tar.gz` atomically
   containing exactly `manifest.json` (format marker `farhelm-config-bundle` v1, exporting `BUILD_VERSION`,
   `SCHEMA_VERSION`, `includes_credentials`, `local_host_templates`) and a standalone, scrubbed, `VACUUM`-compacted copy
   of `helm.db` (no `-wal`/`-shm` sidecars). Installation identity (`registry_namespace`, `helm_creation_build`, local
   supervisor `host_identity`, `entry_uuid`, `credentials.incarnation`), runtime/session state, active environment
   hosts, desktop app JSON files (`desktop-client.json`, `desktop-window.json`), and Farhelm's on-disk Tensorlake SSH
   keypair are never exported.
3. **Deterministic classification enforcement:** Every Rust config/credential/provider type (`Preferences`,
   `ntfy::Config`, `tensorlake::config::Config`, `StoredHostCredentials`, `HostKind`, `Place`, `RecipeState`) is
   classified via compile-time exhaustive destructuring or matching (no `..` or `_` wildcards), paired with a
   deterministic unit test inspecting `sqlite_master` and `pragma_table_info` on a fresh `SCHEMA_VERSION` database and a
   raw-byte sentinel test proving non-credential exports contain zero residual secret or identity bytes anywhere in the
   scrubbed `helm.db`.
4. **Opt-in unencrypted credentials with explicit warning:** Export leaves **Include credentials (unencrypted)** off by
   default. When checked, the UI shows a prominent danger-tinted warning that the file is **not encrypted**, lists the
   exact credentials included (named GitHub and API endpoint tokens, Tensorlake API key, ntfy access token and ntfy
   topic), and reminds the user to delete the file after moving. When unchecked, all secrets (including ntfy topic,
   setting `ntfy_alerts.enabled = false`) are scrubbed and named token references on recipes and ordinary SSH hosts are
   cleared to `None` while preserving API endpoint base URLs.
5. **Version compatibility and blunt mismatch warning:** Export prominently states that importing is currently
   guaranteed only on the exact same Farhelm version (and will improve in the future). Import inspects the bundle first
   on a private `0700` temporary copy:
   - Newer or zero schema versions (`user_version == 0` or `> SCHEMA_VERSION`) are refused cleanly before confirmation
     without touching live `helm.db`.
   - When `exported_version != BUILD_VERSION` (with `user_version <= SCHEMA_VERSION`), the confirmation modal warns
     bluntly that the version is unsupported and **undefined behavior may result even if importing appears to succeed**,
     and lets the user click **Try to import it anyway** (running `helm.db`'s existing `apply_schema` forward migration
     ladder on the temporary copy only).
6. **Digest-bound destructive confirmation and clean replacement:** Import always asks via a centered
   `prompt::ask_fallible` danger-tier confirmation modal with initial focus on **Cancel** (never skipped by **Skip
   session confirmations**), binding confirmation to the exact inspected bundle's SHA-256 digest (`expected_sha256`). It
   clearly warns that importing **completely replaces** active configuration (and names any unsaved Settings drafts that
   will also be discarded), refuses while destination holds active environment hosts, recorded recipe artifacts
   (`RecipeState::needs_cleanup()`), active recipe builds/deletions, busy host provisioning, or in-flight
   launches/host-registry changes (never blocking on unused Podman probe claims), and atomically replaces portable
   configuration at `FULL`/`EXTRA` sync while preserving destination identity, `Local` host identity/sessions,
   app-wide/`Local` notices, `announcements`, and destination per-install `preferences` (including
   `last_whats_new_release`).
7. **Live laptop-move workflow:** After import commits, removed ordinary SSH hosts are cleanly torn down (actors stopped
   by committed ID under `host_write_lock` before teardown), localhost tunnels are closed and `tunnel_consent` is reset
   so the new machine asks its one-time warning, imported ordinary SSH hosts start connecting and show **Take over**
   when still owned by the old laptop, pushed collections refresh live via `FleetEvents::bump()`, and `SettingsDialog`
   resets its lazy section entities so subsequent visits read the imported state fresh.
8. **Docs and TODO cleanup:** Docs pages and `website/CONTRACT.md` are updated, all planned spec and manifest updates
   land in the PRs that introduce each change, and the source TODO entry is removed in the last code PR.

## Decisions already made

All of the following were settled directly with the maintainer and must not be silently reversed:

1. **Primary use case:** Moving a Farhelm desktop app from one laptop to another (not backup/rollback). Importing on the
   new laptop connects to imported remote SSH hosts, which prompt **Take over** so the user transfers ownership
   intentionally.
2. **Bundle format:** A `.tar.gz` archive containing `manifest.json` (format marker + exporting Farhelm version + helm
   schema version) and a scrubbed `VACUUM`-compacted `helm.db` (relying on `helm.db`'s existing SQLite format and
   migration ladder rather than a parallel human-readable settings schema).
3. **Desktop/installation identity excluded:** Never export or overwrite `registry_namespace`, `helm_creation_build`, or
   destination `Local` `host_identity`/`entry_uuid`.
4. **Opt-in unencrypted credentials:** Credentials are excluded by default and included only via an explicit opt-in
   checkbox, unencrypted ("no fancy-pants encryption"), with a clear warning explaining that the file is not encrypted
   and listing what it includes.
5. **Out of scope:** App-level JSON files (`desktop-client.json`, `desktop-window.json`, e.g. automatic updates and
   window layout), Farhelm's on-disk Tensorlake SSH keypair (`<state_dir>/tensorlake/ssh-key/`), and CLI
   `export-config`/`import-config` subcommands (GUI-only in v1).
6. **Compile-time and deterministic classification enforcement:** Rust config/credential/provider types use compile-time
   exhaustive destructuring/matching (no `..` or `_`), paired with deterministic SQLite schema-introspection and
   raw-byte sentinel tests.
7. **Settings placement:** Dedicated **Export & import** section under **General** (always visible; scope **This helm**;
   keeps **App** Mac-updater-only).
8. **ntfy topic under credentials:** When **Include credentials (unencrypted)** is off, strip `ntfy_alerts.config.topic`
   alongside `token` and set `enabled = false` (`R-7YYNM`) and `token_set = false`.
9. **Localhost tunnel consent:** Reset `preferences.tunnel_consent` on import (scrub to `NULL` on export, reset to
   `NULL` on import, and close any existing tunnels under `state.tunnels.mutation`) so the new machine shows the
   one-time `127.0.0.1` tunnel warning (`R-NM54E`, `R-Z0J91` unchanged).
10. **Non-credential export with named token references:** Clear named GitHub and API-endpoint token references on
    recipes and ordinary SSH hosts to `None` while keeping API endpoint base URLs intact.
11. **Destination active environments or recipe artifacts:** Refuse import and name active Tensorlake/Podman environment
    hosts or recipes with `RecipeState::needs_cleanup()` to delete first. Unused `podman_place_claims` rows written by
    routine background Podman probes do **not** block import (`Local`'s claim is preserved; deleted SSH rows cascade
    unused claims).
12. **Recent GitHub repository history (`github_repository_history`):** Include in export and replace destination's
    `github_repository_history` on import.
13. **Version-mismatch policy and warning copy (Option A):** Keep exact-same-version as the only supported/guaranteed
    import; still run `apply_schema` on the temporary copy when the user clicks **Try to import it anyway**, behind a
    blunt warning that the version is unsupported and **undefined behavior may result even if importing appears to
    succeed**. Newer schemas (`user_version > SCHEMA_VERSION` or `0`) are refused up front.
14. **Approved UI copy & layout (from settled mockups):**
    - **Settings → Export & import** page (group **General**, blue tile, scope **This helm**, description: _"Move this
      Farhelm's configuration to another machine"_):
      - **Export configuration** card: explains what is saved (preferences, remote SSH hosts, launch templates, checkout
        settings, custom agents, recipes, alert settings, recent GitHub repositories) and excluded (this machine's
        identity, running sessions, per-app settings such as automatic updates and window layout). Warning banner:
        _"Same-version guarantee only (for now): Currently, importing this file is only guaranteed to work on another
        Farhelm running the exact same version (`<BUILD_VERSION>`). Cross-version compatibility will improve in future
        releases."_ Checkbox: **Include credentials (unencrypted)** (off by default). Danger banner (prominently
        displayed when checked or beside the checkbox): _"Not encrypted. Anyone with this file can read the saved
        secrets inside it. When checked, the export includes: Named credentials in Settings → Credentials (GitHub tokens
        and API endpoint tokens); Your Tensorlake API key; Your ntfy access token and ntfy topic. Delete the exported
        file once you have finished moving it to your new machine."_ Primary button: **Export configuration…**.
      - **Import configuration** card: explains that importing **completely replaces** this Farhelm's active
        configuration while keeping this machine's identity and any local sessions running here, and that remote SSH
        hosts still owned by the old laptop will show **Take over** in Hosts. Button: **Import configuration…**.
    - **Import confirmation dialog — same version** (title: _"Replace this Farhelm's configuration?"_): shows filename,
      exported version matching current version, non-secret item counts (remote SSH hosts, templates, recipes, custom
      agents, credentials included/excluded), danger banner (*"This completely replaces your current active
      configuration. Your existing preferences, remote SSH hosts, launch templates, checkout settings, custom agents,
      recipes, alert settings, and saved credentials on this Farhelm will be overwritten. This cannot be undone."*),
      note on keeping this machine's identity and local sessions + remote SSH hosts showing **Take over** (and naming
      any unsaved Settings edits in other sections that will be discarded), **Cancel** (initial focus) and danger-tier
      **Replace configuration**.
    - **Import confirmation dialog — version mismatch** (title: _"Replace configuration from a different version?"_):
      shows filename, `Exported from: <exported_version> · This Farhelm: <BUILD_VERSION>`, danger banner (*"Unsupported
      version — undefined behavior may result. This file was exported by Farhelm `<exported_version>`, not
      `<BUILD_VERSION>`. Currently only exact-version imports are supported and guaranteed. Even if importing appears to
      succeed, settings may be misread, silently dropped, or cause unexpected behavior. For reliable results, update
      both machines to the same Farhelm version and export again."*), item counts (noting existing credentials will be
      cleared if credentials are not included), the same full-replacement danger banner, **Cancel** (initial focus) and
      danger-tier **Try to import it anyway**.
15. **Category 1 spec rule updates approved verbatim:** Opt-in secret export exception (`R-4G1V6`, `R-52Y2H`, `R-ZB1PF`,
    `R-FN3SH`, `R-RAVMJ`, `R-XYM7C`), new security-boundary rule (`CONTRACT/security.md`), and new destructive-consent
    rule + `R-HXPNJ`/`R-MSEN9` alignment (`CONTRACT/destructive-consent.md`), recorded verbatim in `## Spec compliance`
    below.
16. **Per-PR review gate:** Single fresh-context agent on **Opus 5.5 high**.

## Implementation outline and requirement sources

### Requirement sources

- **Maintainer request & decisions:** Listed in `## The goal` and `## Decisions already made` above.
- **Binding repository constraints:** Module spec tree (`CONTRACT/` and module `CONTRACT.md`/`INTERNALS.md`, itemized in
  `## Spec compliance`), `AGENTS.md` ("Code rules", "Conventional Commits", "Changelog fragments", "Tests and
  validation"), `plans/.agents/executing.md` ("Executing one plan"), and `.agents/spec-compliance-review.md`.
- **Planner-proposed implementation choices (with rationale):**
  - Keep binary bundle export/inspect/import on `farhelm-helm-client::Transfers` (plain HTTP, reusing `FileBody`,
    `read_answer`, `check_status`, `read_capped`, `send_failed`, `finish`, and generalizing `post_file_request` /
    `post_json` to `&impl Serialize`) to keep bulk/secret payloads off the UI channel (`R-NBRS5`, `R-TD045`) and off the
    GPUI thread.
  - Keep a ~25-line local atomic-`0o600` writer inside `crates/farhelm-helm-client/src/transfers.rs` (`create_new(true)`
    - `mode(0o600)` + `fchmod(0o600)` + `sync_all()` + `rename()` + temp cleanup on error) instead of adding
      `farhelm-common` (and thus `rusqlite`) as a dependency of `farhelm-helm-client` and `farhelm-gui`.
  - Keep untrusted `.tar.gz` unpacking in `crates/farhelm-helm/src/store/config_bundle.rs` separate from
    `provisioning/payloads.rs::extract_single_member` (opposite trust boundaries), and share one `load_bundle(bytes)`
    function between `inspect` and `import` so validation and counts never drift.
  - Reset `SettingsDialog`'s existing lazy `Option<Entity<...>>` / `BTreeMap` / unread `Configured` fields (~15 lines in
    `settings.rs`, plus clearing `refused`, `key_conflict`, and non-in-flight drafts) on import success instead of
    adding `.reload()` APIs across ~10 Settings sub-modules.
  - Do not block import on `tensorlake::orphans::Cleanups` (it retains failed entries for the helm process's lifetime
    and already guards retries with `AdmittedCleanup::require_key`).

### Architecture and existing mechanisms reused

1. **Store layer (`crates/farhelm-helm/src/store/config_bundle.rs`, claimed via `[[owns]]` in
   `crates/farhelm-helm/src/store/CONTRACT.md`; wire types in `crates/farhelm-proto/src/gui_api/config_bundle.rs`):**
   - **Export:** Create private `0o700` RAII temp dir (no startup sweep per `R-CH45P`/`R-7NVTN`). Verify UTF-8 path
     (`R-039HR`), run `VACUUM INTO` from live `helm.db` connection (`R-KH4NV`/`R-RW091`). Open temp DB with
     `PRAGMA secure_delete = ON`, run one scrubbing transaction:
     - Delete all rows from identity/runtime/session/history/notice/announcement tables (`registry_namespace`,
       `helm_creation_build`, `podman_place_claims`, `web_token`, `device_sessions`, `session_cache`, `session_seen`,
       `session_pins`, `session_mutes`, `session_blocked`, `session_groups`, `session_group_members`,
       `session_notification_marks`, `launch_history`, `create_history_sessions`, `create_history_cutoffs`,
       `folder_history`, `create_history_partitions`, `environment_launch_history`,
       `github_repository_replacement_admissions`, `announcements`, `notices`). Keep `github_repository_history`.
     - Decode every `hosts` row through `HostKind::from_columns` (`R-F45Q3`, `R-CFBYM`) and classify via exhaustive
       `HostKind::included_in_config_bundle()` (updating the provider map in
       `crates/farhelm-helm/src/environment/mod.rs` per `R-48XTJ`). Drop all environment host rows (`Tensorlake`,
       `Podman`, and any future provider). On kept rows: scrub `entry_uuid` to deterministic per-row placeholders,
       `cache_truncated = 0`, `sign_in_needed = 0`, `tensorlake_credential_delivery = NULL`,
       `environment_sealed_at = NULL`; on `Local`, scrub `host_identity = NULL` and collect names of `launch_templates`
       whose `fields_json.host` matched the old `Local` `host_identity` into `manifest.local_host_templates` (setting
       their `fields_json.host = null` in the temp DB); on ordinary `Ssh`, keep `host_identity` (so destination verifies
       remote machines and offers **Take over**).
     - Scrub `preferences` non-portable/retired columns on the temp DB: `last_selected = NULL`, `visit_history = '[]'`,
       `last_container_host = NULL`, `last_whats_new_release = NULL`, `welcome_seen = NULL`,
       `remembered_workspace_trust = NULL`, `tunnel_consent = NULL`.
     - Reset `checkout_config.revision = 0`; scrub `custom_agents.created_at = 0`, `updated_at = 0`; scrub
       `tensorlake_recipes.state_json = '{}'`.
     - When `include_credentials == false`: delete `credentials`; clear named token references to `None` in
       `tensorlake_recipes.spec_json` and `hosts.credentials_json` (keeping API endpoint base URLs intact); strip
       `ntfy_alerts.config.token = None`, `settings.token_set = false`, `settings.topic = ""`, first materialize
       `settings.ask_agents_when_blocked = Some(settings.asks_agents_when_blocked())` so legacy `None` rows preserve
       **Ask agents to report when blocked** (`R-8FHWR`, `R-8X42V`), then set `settings.enabled = false` (`R-7YYNM`);
       strip `tensorlake_account.config.api_key = None`.
     - When `include_credentials == true`: scrub `credentials.incarnation` to distinct per-row non-UUID placeholders
       (`UNIQUE` constraint, `R-7H2CQ`), scrub `created_at = 0`, `updated_at = 0`, reset `revision = 1`.
     - Run `VACUUM` on the temp DB to purge deleted secrets/UUIDs from freelist pages, pack `manifest.json` + `helm.db`
       (mode `0600`) with workspace `tar` + `flate2`.
   - **Shared `load_bundle(bytes)` (used by both `inspect` and `import`):**
     - Compute `bundle_sha256`. Unpack `.tar.gz` with strict caps (`manifest.json` ≤ 256 KiB, `helm.db` ≤ 128 MiB via
       `Read::take`), rejecting symlinks, hard links, device nodes, absolute/`..` paths, duplicate entries, and unknown
       members.
     - Parse and validate `manifest.json` (`format == "farhelm-config-bundle"`, `format_version == 1`, length-bounded
       printable-ASCII `farhelm_version` per `R-07RYQ`, and validate `local_host_templates` entries as valid template
       names present in `launch_templates`).
     - Unpack `helm.db` to private `0o700` RAII temp dir, verify SQLite header magic, open with
       `SQLITE_DBCONFIG_DEFENSIVE`, `PRAGMA trusted_schema = OFF`, `PRAGMA cell_size_check = ON`, verify
       `PRAGMA user_version`: refuse `0` or `> SCHEMA_VERSION` with an actionable error naming `farhelm_version`.
     - If `user_version < SCHEMA_VERSION`, run `apply_schema` on the temp copy only.
     - Decode and validate every imported record into typed Rust structs (compile-time exhaustive destructuring with no
       `..`, no `Debug` on secret-bearing structs, fixed table-level secret-free refusals per `R-TD045`, `R-8FS5D`,
       `R-BVBT7`, `R-W991D`, `R-B0G9T`):
       - `hosts`: require exact-one `Local` row (`R-FMHRZ`), refuse any environment `HostKind` row (`R-CFBYM`), validate
         ordinary `Ssh` destinations (`R-X2H20`), aliases (`R-YDGWJ`), duplicate destinations (`R-0JSSM`), display-name
         uniqueness across `Local` + imported `Ssh` (`R-S6C8B`, `R-SD8RV`), unique non-null `host_identity`, and valid
         `HostIcon`/`HostColor` (`R-2W26P`, `R-G6P48`).
       - `preferences`: run `put_preferences` domain validators (`OpenExtensions::parse` + normalization `R-E25N5`/
         `R-BTDV3`, `FEEDBACK_CONTACT_MAX_CHARS` with fixed refusal `R-B0G9T`, `store::parse_sort_key` `R-0D2WF`, etc.).
       - `ntfy_alerts`: run `ntfy::Config::saved`-equivalent validation (`R-7YYNM`, `R-DGH04`, `R-4HTJ2`,
         `normalize_blocked_criteria`, `settings.token_set == token.is_some()`).
       - `tensorlake_account`: validate `api_key` (if `Some`, non-empty trimmed visible ASCII ≤ 4096 bytes, `R-RKQ1M`).
       - `credentials`: validate names/kinds/secrets (`check_recipe_name`, `check_secret`), strictly refusing removed
         `claude_login`/`codex_login` kinds (`R-RCF9H`).
       - `tensorlake_recipes` & `hosts.credentials_json`: validate via `Recipe` / `check_recipe`,
         `StoredHostCredentials`, and `credentials::check_references` (`R-3W8WF`).
       - `custom_agents` & `launch_templates`: validate using stored-row/load compatibility
         (`CustomAgent::validate_saved`, preserving grandfathered `R-Y9CTY`, `R-2ZF2Q`, `R-WQSFF`, `R-128QJ`, `R-SN1KA`,
         `R-GAE06`, `R-TS670`).
   - **Pre-apply destination blockers (checked in `inspect` and re-checked under locks in `import`):**
     - Refuse naming blocking resources when destination has:
       1. Any active environment host (`HostKind::removal_deletes_machine()`);
       2. Any `tensorlake_recipes` row with `RecipeState::needs_cleanup() == true` (or any
          `referenced_place_reason(&tx, host)` hit for Podman places);
       3. Any active recipe build, preparation, Podman job, or recipe deletion (`RecipeBuilds` helper covering `active`,
          `preparing`, `podman_jobs`, **and `deleting`**, checked under an admission barrier across the transaction);
       4. Any active/busy host provisioning (non-blocking per-host provisioning locks) or in-flight session launch /
          host-registry operation.
   - **Atomic apply transaction (`HelmStore::conn().call_full_sync_if(true, ...)` for `R-7D4YH` FULL/EXTRA sync):**
     - Preserve destination `registry_namespace`, `helm_creation_build`, `web_token`, `device_sessions`,
       `announcements`, app-wide (`host_id IS NULL`) & `Local` `notices`, destination `Local` `id`/`entry_uuid`/
       `host_identity`/`cache_truncated`/`sign_in_needed`/`podman_place_claims`/`session_cache`/viewer-state, and
       destination per-install & retired `preferences` (`last_selected`, `visit_history`, `last_container_host`,
       `last_whats_new_release`, `welcome_seen`, `remembered_workspace_trust`).
     - Update destination `Local`'s portable fields (`alias`, `icon`, `color`, five permission flags) from the bundle's
       `Local` row; delete replaced ordinary `Ssh` rows (cascading their unused `podman_place_claims`, host-scoped
       `notices`, `session_cache`, `session_group_members`, viewer-state, and history), insert imported ordinary `Ssh`
       rows with fresh `entry_uuid`s (clearing `host_identity = NULL` if an imported `Ssh` row matches destination
       `Local`'s `host_identity` so `hosts_identity_claim` UNIQUE never crashes and `R-JWFRY`/`R-K156Q` reports
       Duplicate cleanly on first contact).
     - Replace portable `preferences` columns (always setting `tunnel_consent = NULL`), `checkout_config` (bumping
       `revision` past destination's current revision), `checkout_config_host` (remapped through
       `source_host_id -> dest_host_id` for both `Local` and ordinary `Ssh`), `custom_agents`, `credentials` (fresh
       `incarnation` UUIDs, `revision = 1`), `tensorlake_recipes` (`state_json = '{}'`), `launch_templates` (remapping
       `manifest.local_host_templates` to destination `Local`'s `host_identity` — or a fixed non-empty unmatchable
       non-secret sentinel such as `"unidentified-local-host"` if `Local.host_identity` is still `NULL`, so the template
       never silently loses its host binding and applies to other hosts per `R-N5PTQ`/`R-94924` — and remapping `Place`
       via exhaustive `Place::remap_host_id` in `crates/farhelm-proto/src/environment.rs`, mapping any unmapped
       `Place::PodmanHost(_)` to `Place::PodmanHost(0)` on both export and import so an unavailable container template
       stays unavailable rather than silently losing its target per `R-RHA5A`/`R-43XN2`/`R-82KPV`), `ntfy_alerts`,
       `tensorlake_account`, and `github_repository_history`.
     - Run `credentials::check_references` (`R-3W8WF`) and `session_groups::prune_empty(&tx)` (`R-C17C9`) inside the
       transaction, and update `HelmStore.ntfy_waiting` atomic cache on commit (`R-9HCZM`).
2. **Helm HTTP routes & live reconciliation (`crates/farhelm-helm/src/lib.rs`, `hosts.rs`, `provisioning/service.rs`):**
   - `POST /api/config/export` and `POST /api/config/import/inspect` (64 MiB cap) on `cancellable` authenticated
     loopback router; `POST /api/config/import` (64 MiB cap, `?expected_sha256=<hex>&allow_version_mismatch=true|false`)
     on `protected` owned router (`middleware::own_state_change`, `R-S6GA7`). Zero agent CLI / supervisor exposure
     (`R-KT45S`).
   - Verify `bundle_sha256 == expected_sha256` before locking (`R-MSEN9`).
   - Acquire locks in deterministic sorted host-ID order following `delete_registered_host`'s hierarchy: non-blocking
     per-host provisioning locks (refusing busy), `manager.host_write_lock(host)` for existing hosts,
     `podman_places.lock_claim_publication()`, `state.tunnels.mutation`,
     `state.provisioning.automatic_update_admission`, and Tailscale destination locks for removed Tailscale hosts, plus
     `RecipeBuilds` admission check.
   - Commit the apply transaction, then extract and reuse the exact post-delete teardown sequence from
     `ProvisioningService::delete_registered_host` / `hosts::forget_host_locked` for each removed ordinary SSH host ID
     known from the commit: `setup.cancel_host`, `forget_host_memory`, **`state.manager.stop_actor(host).await`
     (`R-74XK6`)**, then `delivery.forget` (`R-GNCXH`), `forget_cache_lock`, `forget_wake_outcome`, drop
     `host_write_lock(host)`, then `cleanup_tailscale_route`, `tunnels.close_host_locked`, `sealed_outcome(host, None)`,
     and `podman_places.invalidate_check(host)`.
   - Close all tunnels (`state.tunnels.close_all_locked().await`, since `tunnel_consent` resets to `NULL`); if imported
     `auto_update_remote_hosts == false`, call `state.provisioning.cancel_automatic_sign_ins()` while still holding
     `automatic_update_admission`; clear all `RecipeBuilds.podman_failures` (`R-88QNM`); call
     `state.manager.sync_registry().await` to spawn actors for newly imported ordinary SSH hosts; call
     `state.manager.refresh_all_now()` if `ntfy_waiting` is enabled (`R-VVY0N`); call `state.manager.events().bump()`.
3. **Helm client (`crates/farhelm-helm-client/src/transfers.rs`):**
   - Generalize `post_file_request` / `post_json` to `&impl Serialize`; reuse `FileBody` (generalizing its changed-size
     message), `read_answer`, `check_status`, `read_capped`, `send_failed`, `finish`.
   - Add `export_config`, `inspect_config_import`, `import_config`, and `FakeTransfers` test support, with local
     ~25-line atomic `0o600` writer and non-UTF-8 refusal (`R-039HR`).
4. **Desktop Settings GUI (`crates/gui/farhelm-gui/src/settings/transfer.rs`, `settings.rs`, `settings/frame.rs`,
   `settings/search.rs`, `operations.rs`):**
   - Add `Work::ImportConfig` (`creates_a_session() == false`, `changes_host_registry() == true`, append-only
     one-arm-per-line rule in `operations.rs`) and `OpKey::config_import()` held via `Operations::hold`/`release` during
     `Transfers::import_config` (`R-0762X`, `R-V608W`, `R-XTSRJ`, `R-RY5HT`).
   - Add `Section::Transfer` (**Export & import**, under `Group::General`, `Scope::Helm`) and index its controls in
     Settings Search (`R-JTDBW`, `R-2KR14`).
   - Refuse starting import while any other Settings form save/Test/Clear/Delete or launch/host-registry op is in
     flight. After native Open panel returns, take a fresh moved-on `Mark` (`R-P7CB7`) before starting `inspect`, and
     check it (`R-51X61`/`R-35JH4`) before opening the centered `prompt::ask_fallible` confirmation modal (danger tier
     `R-SWD0C`, initial focus on **Cancel** `R-4PAGG`, empty-click focus retention `R-K8WN2`, freezing `bundle_sha256`
     and naming any unsaved Settings drafts that will be discarded, escaping `exported_version`/paths/blocker names via
     `HostText` `R-07RYQ`).
   - Wire in-flight export/inspect into `SettingsDialog::close_busy` / `PendingClose` (`R-NR1D5`, `R-4EZSC`). On import
     success, reset `SettingsDialog`'s lazy section fields (~15 lines) so hidden sections re-read fresh imported state
     on next visit.

### Planned PR stack (with spec & manifest co-changes)

1. **PR 1 (`plan/config-export-import/01-store-and-bundle`):** Store-level bundle export/scrub/inspect/import in
   `crates/farhelm-helm/src/store/config_bundle.rs`, `Place::remap_host_id` in `crates/farhelm-proto/src/environment.rs`
   (wire/serde format unchanged), and non-secret wire types in `crates/farhelm-proto/src/gui_api/config_bundle.rs` (with
   `crates/farhelm-proto/src/gui_api/mod.rs` auto-owned inside non-mixed `gui_api/`, or claiming `gui_api.rs` via
   `[[owns]]` in `gui_api/CONTRACT.md` if placed in `mixed` `crates/farhelm-proto/src`). Includes compile-time
   exhaustive destructuring, `sqlite_master` + `pragma_table_info` schema-classification test, raw-byte sentinel scrub
   test (`secure_delete` + `VACUUM`), legacy `ask_agents_when_blocked` preservation test on non-credential export
   (`R-8FHWR`), forward-migration test, `Local`/`checkout_config_host`/`Place` remapping tests (including
   `Place::PodmanHost(0)` and `"unidentified-local-host"` sentinel cases), `Local` `host_identity` collision test,
   `last_whats_new_release` & retired-column preservation test, `RecipeState::needs_cleanup()` / active-environment /
   unused-Podman-claim tests, `session_groups::prune_empty` test, grandfathered template/ custom-agent round-trip test,
   secret-free refusal tests, and archive/SQLite hardening tests. Spec co-changes:
   `crates/farhelm-helm/src/store/CONTRACT.md` (`R-7D4YH`, new config-bundle rules, `[[owns]]` claim, existing
   `implements_rules` `["R-XYM7C", "R-2CQ24"]`, and `"crates/farhelm-helm/src/preferences"` in `depends` if importing
   from `crate::preferences`), `crates/farhelm-helm/src/store/INTERNALS.md`,
   `crates/farhelm-proto/src/gui_api/CONTRACT.md`, and `crates/farhelm-helm/src/environment/mod.rs` provider map.
2. **PR 2 (`plan/config-export-import/02-helm-routes-and-client`):** Helm HTTP routes (`/api/config/export`,
   `/api/config/import/inspect`, owned `/api/config/import`), extracted post-delete per-host teardown helper in
   `hosts.rs` / `provisioning/service.rs`, full lock serialization (`host_write_lock` + `stop_actor(host)` before
   teardown, `podman_places.lock_claim_publication()`, `tunnels.mutation`, `automatic_update_admission`, `RecipeBuilds`
   barrier covering `deleting` + clearing `podman_failures`), live reconciliation, and
   `farhelm-helm-client::Transfers` + `FakeTransfers` (local atomic `0o600` writer, non-UTF-8 path refusal). Spec
   co-changes: `crates/farhelm-helm/CONTRACT.md` (new `/api/config/*` rule +
   `implements_rules = ["R-RAVMJ", "R-Z0J91"]`), `crates/farhelm-helm/src/manager/CONTRACT.md` (`R-VW8VG`),
   `crates/farhelm-helm/src/environment/CONTRACT.md` (`R-88QNM` detail), `crates/farhelm-helm/src/notices/INTERNALS.md`
   (`R-9HCZM`), `crates/farhelm-helm-client/CONTRACT.md` (with `wire_depends` + `implements_rules`),
   `CONTRACT/durability-and-upgrades.md`, approved Category 1 updates in `CONTRACT/security.md`,
   `CONTRACT/environments-credentials.md`, `CONTRACT/notifications-alerts.md`, `CONTRACT/tensorlake-hosts.md`,
   `CONTRACT/destructive-consent.md`, `crates/farhelm-helm/src/credentials/CONTRACT.md`, adding the newly minted
   `CONTRACT/security.md` and `CONTRACT/durability-and-upgrades.md` rule IDs to `store/CONTRACT.md`,
   `gui_api/CONTRACT.md`, and `farhelm-helm-client/CONTRACT.md`, and `R-SMCM7` maintainer-confirmation entries in
   `spec-lore/HISTORY.md` and `spec-lore/crates/farhelm-helm/src/credentials/HISTORY.md`.
3. **PR 3 (`plan/config-export-import/03-settings-ui-and-docs`):** `crates/gui/farhelm-gui/src/settings/transfer.rs`,
   `Work::ImportConfig` + `OpKey::config_import()` in `operations.rs`, Settings section/search/close-wait/lazy-reset
   wiring, GPUI tests (`set_path_prompt_hook`, Cancel initial focus, digest-mismatch refusal, version-mismatch blunt
   warning + **Try to import it anyway**, launch/registry exclusion, non-UTF-8 path refusal, bundle metadata escaping,
   unsaved-draft warning, lazy section reset). Spec & docs co-changes: `CONTRACT/settings-and-preferences.md` (`R-AP3N5`
   including reconciling the **Custom agents** group, `R-NR1D5`, `R-EJJ1R`, new export/import rules),
   `CONTRACT/keyboard-focus.md` (`R-4PAGG`, `R-YNKQ8`), `spec-lore/HISTORY.md` (`R-SMCM7` entry for `R-AP3N5` and
   reconciliation for maintainer-confirmed `R-EJJ1R`, `R-4PAGG`, `R-YNKQ8`),
   `crates/gui/farhelm-gui/src/settings/CONTRACT.md` & `INTERNALS.md` (`R-4EZSC`, `wire_depends`, `implements_rules`),
   `crates/gui/farhelm-gui/src/store/CONTRACT.md` (`R-RY5HT`), adding the newly minted
   `CONTRACT/settings-and-preferences.md` rule ID to `crates/farhelm-helm/CONTRACT.md` and
   `crates/farhelm-helm-client/CONTRACT.md`, `website/CONTRACT.md` (`[[docs]]`, including `"durability-and-upgrades"` on
   `security-model.md` if version/identity boundaries are covered there),
   `website/src/content/docs/docs/using/settings.md` (new **Export & import** section + adding configuration import to
   **Skip session confirmations** exclusions under `## Sessions`),
   `website/src/content/docs/docs/how-it-works/security-model.md`,
   `website/src/content/docs/docs/using/tensorlake-sandboxes.md`, and removal of the source TODO entry in `TODO.md`.

## Scope reassessment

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

Supply the original request, settled decisions, outline, current diff, and proposed departure (what changed, why it is
necessary, and which simpler alternative was ruled out). A close reuse-versus-duplication call that planning did not
foresee is a routine fork when every option stays within the agreed scope: decide it after the reassessment and log it
as `DECISION`. Repeated corrective reviews of the same component also require reassessing its necessity before another
repair round. Same-model sub-agents receive bounded units within the outline; unapproved new mechanisms stay outside
their task and are reported back at their completion report.

## The checkout

This goal runs inside the checkout the executing session runs in, identified by the GitHub repository `scode/farhelm`
(any remote pointing at `scode/farhelm`, compared as host, owner, and name). The checkout is the nearest Git worktree or
jj workspace containing the session's working directory (never an enclosing checkout). Confirm this first; if the
nearest checkout is not `scode/farhelm`, stop before the resume protocol, write nothing (no log), and report the
mismatch. Every repository path in this file is relative to the checkout root.

## Resume protocol

Right after confirming the checkout, resolve the plan's record directory with
`cargo xtask records path plan/config-export-import` (`plans/.agents/outside-files.md`, "Files outside the repository")
and invoke the `agent-resumeable` skill anchored at `<record-dir>/log.md`. If that `log.md` already exists, read all of
it and resume where the previous session left off — cross-checking against VCS state and open GitHub PRs, where GitHub
is authoritative for what was pushed — rather than starting over. If it does not exist, this is a fresh start.

## Execution mode

Explicit **no-workhorse mode**. No unit of the executing agent's own decomposition goes to a weaker model or lower
effort than its own (the review gate keeps the demanded model and effort below, and scope reassessment runs at the
executing agent's own model and effort). Forbid invoking, loading, or following `scode-galaxy-brain` or
`scode-model-routing` at any point; if galaxy-brain is already active, stop it immediately.

Same-model sub-agents at the executing agent's own model and effort are allowed at the executing agent's judgment when
they finish independent work sooner without costing quality (using separate worktrees or jj workspaces if concurrent
writers could conflict; the executing agent owns the stack and every PR). The sub-agents required by `plans/AGENTS.md`,
"Sub-agents this file requires" (the resume check, cold reads of a Blocked question or report, and the mandatory
spec-compliance review), are exempt from any delegation restriction and run natively at the executing session's own
model. When a demanded reviewer model is not available natively, launch it through `$scode-harness-shellout`.

## PR discipline

Follow `plans/.agents/executing.md`, "Executing one plan", and the `jjstack` skill:

- Base the linear stack on `main@origin` (or the plan's own open `plan/config-export-import/*` PRs when resuming,
  rebased once at step 6; never rebase mid-stack or before delivery, and never base on another plan's PRs).
- Use bookmark names `plan/config-export-import/<nn>-<short-name>` (`01-store-and-bundle`, `02-helm-routes-and-client`,
  `03-settings-ui-and-docs`).
- Keep PRs as drafts; the executor never marks a PR ready and never merges.
- Restructure affected PRs cleanly instead of stacking corrective fixup PRs on top (including open PRs from an earlier
  run).
- Follow repository conventions directly from `AGENTS.md`: "Conventional Commits", "Changelog fragments" (including
  noting any departure from `## Release note` in fragment context paragraphs per `plans/.agents/executing.md`, step 8),
  and "Tests and validation" (plus `.agents/test-evidence.md`, `.agents/validation.md`, and
  `.agents/test-authoring.md`).
- Never edit anything under `plans/`; plan state moves only through `scripts/plans-queue.py`.
- Remove the source TODO entry from `TODO.md` in the last code PR.

## Review gate

Before finishing any PR, delegate an independent fresh-context code review of its changes as an explicit demand for a
**single fresh-context agent on Opus 5.5 high** (launched natively if available, otherwise through
`$scode-harness-shellout` — do not hardcode a launch command here). Supply the checkout root, commit range or bookmark
to review, the private findings file path in the session's scratch directory, and this complete charter:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to the named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Resolve findings and re-verify before running the PR's spec-compliance review (per `plans/.agents/executing.md`, step
8).

## Resource watchdog

Right after the resume protocol and before the first delegation, start the `scode-build-goal` skill's Deno watchdog
script (`scripts/watchdog` next to `scode-build-goal`'s `SKILL.md`, resolved with `realpath` at runtime):

- **Status file:** `farhelm-plan-config-export-import-watchdog.json` in the parent directory of the executing checkout
  (derived per `scode-build-goal`, "Placing the files", never inside the `plan/config-export-import` record directory).
- **Watched paths (`--path`):** the executing checkout root, `$HOME`, `/tmp`, the parent directory holding the status
  file, the session's scratch directory, and any worktree/build directory later created on another filesystem (restart
  the sampler with it added). Interval: 60 seconds, default alert levels.
- **Verification & operation:** Verify on throwaway status files in the scratch directory (`--interval 5`,
  `--synthetic-alert`, killed pid, `--stall-after 2`), then arm observer + sampler using the harness's monitor /
  wake-on-exit facility (or background sampler + boundary `watchdog check` fallback if unavailable; pause launches if
  `deno` is missing). Run `watchdog check --status <file>` before every new workload launch and at natural boundaries,
  act immediately on `ALERT`/`WORSE`/`STALE`/`ERROR`, record handles/pids in the working log for resume, and stop owned
  monitors at close.

## Decision logging and unattended fallback

Log every consequential implementation fork in `<record-dir>/log.md` with a scannable `DECISION` label and the
alternatives considered.

This plan executes unattended (`plans/AGENTS.md`, "Unattended means no questions"): never ask the maintainer anything in
conversation — no question tool, no approval prompt, no optional closing offer. Resolve routine implementation forks
within the agreed scope and log them as `DECISION`. If a genuine blocker arises that requires a maintainer decision (a
material scope expansion, weakened guarantee, omitted required behavior, or an unlisted spec rule change that qualifies
under `.agents/spec-compliance-review.md`, "Rules that need the maintainer"), push consistent work and block via
`plans/.agents/executing.md`, step 10 (`queue block` after cold read). Record noteworthy caveats and optional follow-up
ideas as statements in the closing report.

## Done criterion

The goal is achieved when every PR in the linear stack exists as a draft on GitHub, has passed its Opus 5.5 high code
review gate and execution-time spec-compliance review (`plans/.agents/executing.md`, steps 8 and 11), and satisfies the
acceptance criteria and latest `## Decisions` entry (if any). Delivering the report is the executor's closing step.

## Spec compliance

Execution-time spec-compliance reviews follow `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, and
`.agents/spec-compliance-review.md`, "Repeating a review". Any unlisted rule change discovered during execution that
qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer", is a block (step 10). Verified
local text and spec corrections do not restart ordinary code review, scope reassessment, or unaffected runtime checks.

### Must honor

- **Root (`INTERNALS.md`, `CONTRACT/global.md`):** `R-48XTJ` (exhaustive `HostKind`/`ProviderKind`/`Place`/
  `RecipeState` dispatch in provider map homes; no raw SQL provider predicates or wildcards), `R-S6GA7` & `R-CWTPV`
  (server-owned `POST /api/config/import` task), `R-PKF9T` (single owning helm per supervisor; **Take over** transfers
  ownership), `R-KT45S` (no supervisor or agent CLI access), `R-R73TB` (case-by-case error translation), `R-RVEBF`
  (single-transaction consistency), `R-QDBET` & `R-5HAG9` & `R-WT484` & `R-973H7` (Rust/tokio workspace, existing
  compliant deps), `R-CH45P` & `R-NVVVC` & `R-7NVTN` (private RAII temp dirs; no startup sweep or new inter-process
  lock), `R-D81RN`, `R-GQR9N`, `R-AXJCJ`, `R-0GZCQ`, `R-039HR` (refuse non-UTF-8 paths before I/O or `VACUUM INTO`),
  `R-EF0DR`, `R-0T985`, `R-569FE`, `R-BN9KY`, `R-RCF9H` (refuse removed `claude_login`/`codex_login`), `R-7RVP9`,
  `R-X654M`, `R-9TEP1`, `R-B9WN9`, `R-SMCM7`, `R-F64VS`, `R-4DGJ9`.
- **Security & destructive consent (`CONTRACT/security.md`, `CONTRACT/destructive-consent.md`,
  `CONTRACT/open-url-and-tunnels.md`, `CONTRACT/environments-credentials.md`):** `R-0RTR8`, `R-G4T33`, `R-PDQWA`,
  `R-1X954`, `R-XJC7V` (Tensorlake SSH key excluded), `R-2RE4K`, `R-07RYQ` (escape/validate untrusted bundle metadata
  and paths), `R-2CQ24`, `R-Y02XN`, `R-MSEN9`, `R-CR7XB`, `R-Z0J91` & `R-NM54E` (reset `tunnel_consent` on import and
  close existing tunnels), `R-C5RDQ`, `R-V3N05`, `R-70868`, `R-4GJDX`, `R-15CW7`, `R-CZ971`, `R-42X20`, `R-VRQS8`,
  `R-Y6DQK`, `R-4Z3DG`, `R-F1MV9`, `R-WTKZZ`, `R-QXX9C`, `R-8C32M`, `R-P2BMH`, `R-CQFT2`.
- **Durability, store, hosts & environments (`CONTRACT/durability-and-upgrades.md`, `CONTRACT/hosts-connection.md`,
  `CONTRACT/hosts-provisioning.md`, `CONTRACT/host-operation-waits.md`, `CONTRACT/tensorlake-hosts.md`,
  `CONTRACT/environments-recipes.md`, `CONTRACT/environments-containers.md`, `CONTRACT/session-identity.md`,
  `CONTRACT/session-list.md`, `crates/farhelm-helm/src/store/`, `manager/`, `environment/`, `tensorlake/`,
  `credentials/`, `provisioning/`, `client/`, `crates/farhelm-supervisor/src/store/`):** `R-5CAC5`, `R-14F9Q`,
  `R-3YWFV`, `R-FZ8NX`, `R-7J8AC`, `R-W79B6`, `R-Q1FGJ`, `R-JPMV3`, `R-H8QAW`, `R-RW091`, `R-WK3VG`, `R-ZVRRD`,
  `R-KH4NV`, `R-92SCR`, `R-VDPNA`, `R-KYHFQ`, `R-R87KW`, `R-D550Q`, `R-SQ5AE`, `R-0JSSM`, `R-NJ35R`, `R-5P8XB`,
  `R-JM5AR`, `R-NEN0F`, `R-JWFRY`, `R-JBJRM`, `R-D4WDY`, `R-FS03P`, `R-T95MM`, `R-QPEP8`, `R-SD8RV`, `R-2CT9W`,
  `R-2W26P`, `R-DF4WV`, `R-RKE1Q`, `R-J6JCW`, `R-G12EN`, `R-VCJH0`, `R-N7GHQ`, `R-NX4XQ`, `R-T7TZV`, `R-FMHRZ`,
  `R-NCM7A`, `R-YDGWJ`, `R-S6C8B`, `R-K156Q`, `R-G6P48`, `R-74XK6` (stop removed actors directly by committed ID under
  `host_write_lock` before teardown), `R-X2H20`, `R-DZNEH`, `R-4B4CD`, `R-RMEXQ`, `R-NA0CR`, `R-ZSN74`, `R-2TZG2`,
  `R-D3VYB`, `R-0S9GY`, `R-31RCP`, `R-RKQ1M`, `R-BVBT7`, `R-REK0H`, `R-EE48X`, `R-X5F51`, `R-MRC22`, `R-3C4T1`,
  `R-TBEXT`, `R-2665F`, `R-0KZF5`, `R-PXP5W`, `R-0JKHE`, `R-G6YCY`, `R-YT976`, `R-M2496`, `R-NHFCJ`, `R-XT92Q`,
  `R-64NN4`, `R-DNXCK`, `R-S6JK2`, `R-H69T6`, `R-96VWX` (do not block on unused Podman probe claims), `R-0GR9Q`,
  `R-H9ZJQ`, `R-F45Q3`, `R-CFBYM`, `R-MAV0X`, `R-25TBR`, `R-M46JE`, `R-EF34G`, `R-CGHWG`, `R-25N6W`, `R-7H2CQ`,
  `R-2SZX8`, `R-TD045`, `R-FPK9Y`, `R-K187S`, `R-3W8WF`, `R-M6FBY`, `R-HK5RP`, `R-VFXDK`, `R-FZTH7`, `R-XVWGW`,
  `R-VWMFB`, `R-B4ZQZ`, `R-GNCXH`, `R-S8F1D`, `R-C17C9`, `R-6A6WQ`, `R-KNJ10`, `R-P94FS`, `R-NV97H`, `R-46YC8`,
  `R-V4HG8`, `R-EHXBD`, `R-4DY22`, `R-HZ6W7`.
- **Notifications, preferences, checkouts, templates, custom agents & harnesses (`CONTRACT/notifications-alerts.md`,
  `CONTRACT/notifications-notices.md`, `CONTRACT/settings-and-preferences.md`, `CONTRACT/checkouts.md`,
  `CONTRACT/templates.md`, `CONTRACT/templates-quick-launch.md`, `CONTRACT/harness-custom.md`,
  `CONTRACT/harness-grok.md`, `CONTRACT/harness-cursor.md`, `CONTRACT/launch-agent-options.md`,
  `CONTRACT/app-updates.md`, `CONTRACT/file-links.md`, `CONTRACT/agent-integration.md`,
  `crates/farhelm-helm/src/notices/`, `preferences/`, `sessions/`, `launches/`, `approvals/`, `ui_channel/`):**
  `R-P1H0N`, `R-VVY0N`, `R-JGNN8`, `R-C4SMG`, `R-7YYNM`, `R-DGH04`, `R-4HTJ2`, `R-8FS5D`, `R-8FHWR`, `R-8X42V`,
  `R-JHPB3`, `R-GSDNM`, `R-MQ9HK`, `R-5NC2X`, `R-KBGC5`, `R-M8NNM`, `R-QSAZ4`, `R-6R5W6`, `R-FF3JB`, `R-A39SS`,
  `R-C4076`, `R-EV4ZQ`, `R-NS0X3`, `R-56SP9`, `R-JTDBW`, `R-2KR14`, `R-4YYYY`, `R-N04HD`, `R-V4FJX`, `R-32JTB`,
  `R-0SDB4`, `R-A7Q87`, `R-RSZHH`, `R-7TNHT`, `R-VC9S9`, `R-0HWDW`, `R-KPTXP`, `R-RFQ5K`, `R-3WWNF`, `R-5NQ1W`,
  `R-CNYS2`, `R-8AK1X`, `R-82KPV`, `R-N5PTQ`, `R-RHA5A`, `R-43XN2`, `R-94924`, `R-0CP42`, `R-GAE06`, `R-G1759`,
  `R-5YPHQ`, `R-Y9CTY`, `R-2ZF2Q`, `R-WQSFF`, `R-SN1KA`, `R-TS670`, `R-128QJ`, `R-X0YPF`, `R-8TTK1`, `R-E25N5`,
  `R-BTDV3`, `R-B0G9T`, `R-0D2WF`, `R-05VEM`, `R-6VNWV`, `R-YMWAA`, `R-KPPX6`, `R-0QJFB`, `R-B8NGY`, `R-ZVSZZ`,
  `R-BYAJ2`, `R-KVKSP`, `R-9GCE9`, `R-SHJD9`, `R-ZE775`, `R-6XCCZ`.
- **Helm edge, proto, client & GUI (`CONTRACT/helm-connection.md`, `CONTRACT/launcher-flow.md`,
  `CONTRACT/desktop-chrome-and-ui.md`, `CONTRACT/keyboard-focus.md`, `CONTRACT/attachments.md`, `crates/farhelm-helm/`,
  `crates/farhelm-proto/`, `crates/farhelm-helm-client/`, `crates/gui/`):** `R-97TAW`, `R-TPNGF`, `R-T9M0P`, `R-A4NRA`,
  `R-D7KA1`, `R-3FF5Q`, `R-5MTN3`, `R-X5BBH`, `R-T1DS6`, `R-595EX`, `R-W991D`, `R-5S7YT`, `R-59V36`, `R-P7EN8`,
  `R-KRECB`, `R-5XAQR`, `R-0HJQN`, `R-7K330`, `R-APDH7`, `R-VJ8GN`, `R-EKDXV`, `R-NBRS5`, `R-HTCR3`, `R-YDC47`,
  `R-EYM56`, `R-KD04V`, `R-0762X`, `R-VZAZZ`, `R-4J7VJ`, `R-SWD0C`, `R-K8WN2`, `R-P7CB7`, `R-FSJA7`, `R-1Q5TH`,
  `R-DK175`, `R-2805S`, `R-C3KTG`, `R-07KG1`, `R-4K6V3`, `R-8MRC4`, `R-S6WTM`, `R-G645K`, `R-7KPFS`, `R-BHA03`,
  `R-2JEE1`, `R-CYFE7`, `R-GYPW2`, `R-VMEW7`, `R-HJR7J`, `R-X70QV`, `R-PT006`, `R-3G09N`, `R-35JH4`, `R-PFA82`,
  `R-H800G`, `R-51X61`, `R-V608W`, `R-XTSRJ`, `R-C5M7F`.

### Must change

**Confirmed with the maintainer (planning questions page — record `R-SMCM7` confirmations in `spec-lore/`):**

1. **`R-4G1V6` (`CONTRACT/environments-credentials.md`, PR 2) — confirmed with maintainer:**
   - _Current:_ `An empty credential replacement keeps the saved value, and Settings never returns a saved secret.`
   - _Planned new text:_
     `An empty credential replacement keeps the saved value, and Settings never returns a saved secret except in an explicit opt-in configuration export with credentials included.`
     (Match in detail.)
2. **`R-52Y2H` (`CONTRACT/environments-credentials.md`, PR 2) — confirmed with maintainer:**
   - _Current:_
     `The helm stores Settings credential-catalog entries unencrypted, never returns them, and sends selected values only to the environment recipe hosts and ordinary SSH hosts that use them (into Farhelm's own state there).`
   - _Planned new text:_
     `The helm stores Settings credential-catalog entries unencrypted, never returns them except in an explicit opt-in configuration export, and sends selected values only to the environment recipe hosts and ordinary SSH hosts that use them (into Farhelm's own state there).`
     (Match in detail.)
3. **`R-ZB1PF` (`crates/farhelm-helm/src/credentials/CONTRACT.md`, PR 2) — confirmed with maintainer:**
   - _Current:_
     `Credential reads select metadata only, never the secret; a save's acknowledgement reads metadata inside the write's own immediate transaction.`
   - _Planned new text:_
     `Ordinary credential reads select metadata only, never the secret (only the explicit opt-in configuration export bundle carries stored secrets); a save's acknowledgement reads metadata inside the write's own immediate transaction.`
     (Match in detail.)
4. **`R-FN3SH` (`CONTRACT/notifications-alerts.md`, PR 2) — confirmed with maintainer:**
   - _Current:_
     `ntfy settings are explicitly saved shared helm configuration; the token is never returned, and a server change clears it unless replaced, as the form warns before saving.`
   - _Planned new text:_
     `ntfy settings are explicitly saved shared helm configuration; the token is never returned except in an explicit opt-in configuration export, and a server change clears it unless replaced, as the form warns before saving.`
     (Match in detail.)
5. **`R-RAVMJ` (`CONTRACT/tensorlake-hosts.md`, PR 2) — confirmed with maintainer:**
   - _Current:_
     `The Tensorlake API key is explicitly saved, shared helm configuration stored unencrypted (and said so); it is never returned, only whether one is saved.`
   - _Planned new text:_
     `The Tensorlake API key is explicitly saved, shared helm configuration stored unencrypted (and said so); it is never returned except in an explicit opt-in configuration export, and settings replies report only whether one is saved.`
     (Match in detail.)
6. **`R-XYM7C` (`CONTRACT/security.md`, PR 2) — confirmed with maintainer:**
   - _Current:_
     `Tensorlake API requests follow no redirects and are not retried, and the key appears in no reply, error message or log.`
   - _Planned new text:_
     `Tensorlake API requests follow no redirects and are not retried, and the key appears in no ordinary reply, error message or log (only an explicit opt-in configuration export with credentials included returns it).`
     (Match in detail.)
7. **New rule in `CONTRACT/security.md` (PR 2) — confirmed with maintainer:**
   - _Current:_ No current rule.
   - _Planned new text (summary):_
     `Configuration export and import are loopback desktop-UI operations only (never exposed to supervisors or the agent CLI); export excludes installation identity and secrets by default, warns and writes mode 0600 when credentials are opted in unencrypted, and import validates and migrates untrusted bundles in a bounded, defensive private temp directory before touching live state.`
     (Detail covers device-session/origin guards, excluded identity & Tensorlake SSH key, `secure_delete` + `VACUUM`
     scrub, 64 MiB/256 KiB/128 MiB caps, exact two regular-file members, no symlinks/links/traversal, defensive SQLite
     flags, secret-free errors, and `0700` RAII temp dirs.)
8. **New rule in `CONTRACT/destructive-consent.md` (PR 2) — confirmed with maintainer:**
   - _Current:_ No current rule.
   - _Planned new text (summary):_
     `Configuration import always asks for confirmation (never skipped by Skip session confirmations), summarizes the inspected bundle and any version mismatch or discarded Settings drafts, warns that importing replaces active configuration, and authorizes only that exact inspected bundle SHA-256 digest.`
     (Detail covers `expected_sha256`, `allow_version_mismatch` opt-in behind the blunt undefined-behavior warning, and
     keeping the modal open on refusal.)
9. **`R-HXPNJ` (`CONTRACT/destructive-consent.md`, PR 2) — confirmed with maintainer:**
   - _Current:_
     `Skip session confirmations never skips YOLO, host or trash questions, the Restart with / Replace with launcher, or the host-wide activity confirmation of environment Suspend and Stop and suspend.`
   - _Planned new text:_
     `Skip session confirmations never skips YOLO, host, trash or configuration-import questions, the Restart with / Replace with launcher, or the host-wide activity confirmation of environment Suspend and Stop and suspend.`
     (Match in detail.)
10. **`R-MSEN9` detail (`CONTRACT/destructive-consent.md`, PR 2) — confirmed with maintainer:**
    - _Current:_ Detail lists Stop, Delete, Restart, Restart with, Replace and Replace with, a terminal tab's Close, and
      permanent deletion in the archived-checkout trash.
    - _Planned new text:_ Append `, and configuration import (which authorizes only the exact inspected bundle digest)`
      to the detail list.
11. **`R-AP3N5` (`CONTRACT/settings-and-preferences.md`, PR 3) — confirmed with maintainer (placement fork settled as
    dedicated General section):**
    - _Current:_
      `The rail's gear opens Settings, whose sidebar has General, Where sessions run and Agents groups (list in detail); App shows only with an active updater.`
    - _Planned new text:_
      `The rail's gear opens Settings, whose sidebar has General, Where sessions run, Agents and Custom agents groups (list in detail); App shows only with an active updater.`
      Detail adds **Export & import** under **General** (always visible, scope **This helm**) and reconciles the shipped
      **Custom agents** group.

**Follows directly from settled behavior (routine edits — no separate maintainer gate):**

12. **New rule in `CONTRACT/durability-and-upgrades.md` (PR 2):**
    - _Current:_ No current rule.
    - _Planned new text (summary):_
      `Configuration export produces a self-contained bundle of helm configuration without installation identity or app-local files; only importing into the same Farhelm version is guaranteed, version mismatches warn bluntly that undefined behavior may result and allow trying anyway through forward schema migration on a temporary copy, newer schemas are refused untouched, and a confirmed import completely replaces active helm configuration.`
      (Detail states exact exclusions, temp-copy `apply_schema`, destination blockers, and remote SSH **Take over**.)
13. **New rule(s) in `CONTRACT/settings-and-preferences.md` (PR 3):**
    - _Current:_ No current rule.
    - _Planned new text:_ User-visible **Export & import** Settings flow (same-version warning, opt-in unencrypted
      credentials including ntfy topic + cleared token references when off, reset `tunnel_consent`, included
      `github_repository_history`, blunt mismatch warning with **Try to import it anyway**, destination blockers, full
      replacement preserving local identity/sessions, lazy Settings reset, **Take over** note, and out-of-scope
      exclusions).
14. **`R-NR1D5` (`CONTRACT/settings-and-preferences.md`, PR 3) & `R-4EZSC`
    (`crates/gui/farhelm-gui/src/settings/INTERNALS.md`, PR 3):**
    - _Current:_ List save, Test, Clear, and Delete as operations Settings close waits for.
    - _Planned new text:_ Include in-flight configuration export and import inspection alongside save, Test, Clear, and
      Delete.
15. **`R-EJJ1R` detail (`CONTRACT/settings-and-preferences.md`, PR 3):**
    - _Current:_ `Exceptions: GUI saves of launch templates and of number-key bindings are last-write-wins (R-TSDZ2).`
    - _Planned new text:_ Append
      `; and an explicit confirmed configuration import, which replaces all portable configuration`.
16. **`R-4PAGG` & `R-YNKQ8` (`CONTRACT/keyboard-focus.md`, PR 3):**
    - _Current:_ `R-4PAGG` names unexpected-risk prompts and irreversible disposable sandbox/container deletion starting
      on Cancel; `R-YNKQ8` cross-references that list.
    - _Planned new text:_ Include confirmations that irreversibly replace active configuration via import in `R-4PAGG`
      (summary & detail) and in `R-YNKQ8`'s trailing cross-reference.
17. **`R-7D4YH` (`crates/farhelm-helm/src/store/CONTRACT.md`, PR 1) & new store contract/internals rules
    (`store/CONTRACT.md`, `store/INTERNALS.md`, PR 1):**
    - _Current:_ `R-7D4YH` lists trust-revoking writes and environment seal at `FULL`/`EXTRA` sync; no config-bundle
      store rules exist.
    - _Planned new text:_ Add transactional configuration bundle import to `R-7D4YH` (summary & detail), add store rules
      covering the bundle format, compile-time + schema-introspection classification, `VACUUM INTO` + `secure_delete` +
      `VACUUM`, defensive temp-copy migration, atomic replacement/remapping, and secret-free refusals, plus `[[owns]]`
      for `crates/farhelm-helm/src/store/config_bundle.rs` and `implements_rules` updates.
18. **New rule in `crates/farhelm-proto/src/gui_api/CONTRACT.md` (PR 1):**
    - _Current:_ No current rule.
    - _Planned new text:_ `farhelm_proto::gui_api::config_bundle` is the single shared home for non-secret config-bundle
      HTTP JSON bodies (`ConfigBundleInspection`, `ConfigImportResult`; no per-host post-clone overrides in inspect per
      `R-8AK1X`), with `implements_rules` updated.
19. **New rule in `crates/farhelm-helm/CONTRACT.md` (PR 2), `R-VW8VG` (`crates/farhelm-helm/src/manager/CONTRACT.md`, PR
    2), `R-88QNM` detail (`crates/farhelm-helm/src/environment/CONTRACT.md`, PR 2), and `R-9HCZM`
    (`crates/farhelm-helm/src/notices/INTERNALS.md`, PR 2):**
    - _Current:_ No `/api/config/*` route rule; `R-VW8VG` detail lists `add, retarget, remove and adopt`; `R-88QNM`
      detail says the build registry keeps a failed place check
      `until the next job at that place or the recipe's Delete`; `R-9HCZM` names only `ntfy` saves updating the
      store-cached `ntfy_waiting` flag.
    - _Planned new text:_ Add `/api/config/*` route ownership, 64 MiB cap, digest/mismatch guards, lock/teardown
      reconciliation, and no-agent-CLI rule in `farhelm-helm/CONTRACT.md` (plus
      `implements_rules = ["R-RAVMJ", "R-Z0J91"]` in PR 2 and the new `settings-and-preferences` rule ID in PR 3); add
      `and configuration import` to `R-VW8VG` detail; update `R-88QNM` detail to
      `until the next job at that place, the recipe's Delete, or a configuration import`; and add
      `and configuration import` to `R-9HCZM` (summary & detail).
20. **New rule in `crates/farhelm-helm-client/CONTRACT.md` (PR 2):**
    - _Current:_ No current rule.
    - _Planned new text:_ Plain-HTTP config-bundle transfers (`export_config`, `inspect_config_import`,
      `import_config`), non-UTF-8 refusal, local atomic `0o600` export writer with error cleanup, and refusal to publish
      cut-short export bodies, plus `wire_depends` (`crates/farhelm-helm`) and `implements_rules` updates.
21. **New rules in `crates/gui/farhelm-gui/src/settings/CONTRACT.md` & `INTERNALS.md` (PR 3), `R-RY5HT`
    (`crates/gui/farhelm-gui/src/store/CONTRACT.md`, PR 3), and `website/CONTRACT.md` `[[docs]]` (PR 3):**
    - _Current:_ No Export & import GUI rules; `R-RY5HT` omits configuration import from its key-kinds list;
      `website/CONTRACT.md` lacks `durability-and-upgrades`/`security` on `settings.md` and
      `environments-credentials`/`destructive-consent` on `security-model.md`.
    - _Planned new text:_ Add `settings/transfer.rs` invariants, lazy section reset, `wire_depends`/`implements_rules`;
      append `, and configuration import` to `R-RY5HT` detail; update `website/CONTRACT.md` `[[docs]]` mappings.

### Planning checklist of concerns

- **`R-3BX7G` (supervisor wire):** No — no helm–supervisor wire message, framing, hello, grid, direct-agent, or
  launch-record format changes. (`Place::remap_host_id` in `crates/farhelm-proto/src/environment.rs` is an internal
  helper that leaves `Place`'s wire/serde format unchanged; note this explicitly in PR 1 when the path trigger fires.)
- **`R-6D400` (terminal and agent host wire):** No — no terminal-host, agent-host, snapshot, or checkpoint changes.
- **`R-RDJKN` (release site and web):** No — no changes to `get.farhelm.io`, `farhelm.io/whats-new.json`, or
  `/api/feedback` (website edits are docs pages and `website/CONTRACT.md` `[[docs]]` only).
- **`R-ZM4W8` (persisted state):** Yes — introduces `.tar.gz` config bundle format and replaces live `helm.db` config
  tables transactionally with temp-copy forward migration. Opened: `crates/farhelm-helm/src/store/CONTRACT.md`,
  `crates/farhelm-supervisor/src/store/CONTRACT.md`, `CONTRACT/durability-and-upgrades.md`,
  `CONTRACT/settings-and-preferences.md`.
- **`R-QMPWJ` (running sessions):** No — running local and remote sessions, paths, hooks, and destination `Local` host
  identity are preserved.
- **`R-C5698` (installer and updater layout):** No — no installer, updater, Mac bundle, or release-publishing changes.
- **Path-independent concerns:**
  - _Older/newer component format compatibility:_ Yes — `.tar.gz` config bundle format (`manifest.json` + scrubbed
    `helm.db`), loopback `/api/config/*` HTTP endpoints, and `farhelm-proto` JSON types. Opened:
    `CONTRACT/durability-and-upgrades.md`, `crates/farhelm-helm/src/store/CONTRACT.md`,
    `crates/farhelm-proto/src/gui_api/CONTRACT.md`, `crates/farhelm-helm-client/CONTRACT.md`,
    `crates/farhelm-helm/CONTRACT.md`.
  - _Restart survival:_ Yes (complies) — import commits at `FULL`/`EXTRA` sync (`R-7D4YH`) and export writes atomically
    at `0o600` (`R-2CQ24`). Opened: `crates/farhelm-helm/src/store/CONTRACT.md`, `CONTRACT/durability-and-upgrades.md`.
  - _Installer/updater/release site:_ No.
  - _Agent CLI surface / terminal visibility:_ No — GUI-only, no agent CLI verb.
  - _Outbound connection / credential flow / trust decision / destructive action:_ Yes — opt-in unencrypted credential
    export (Category 1 exception), importing host permissions/credentials, resetting `tunnel_consent`, and destructive
    whole-configuration replacement behind digest-bound confirmation. Opened: `CONTRACT/global.md`,
    `CONTRACT/security.md`, `CONTRACT/environments-credentials.md`, `CONTRACT/notifications-alerts.md`,
    `CONTRACT/tensorlake-hosts.md`, `CONTRACT/destructive-consent.md`, `CONTRACT/hosts-connection.md`,
    `CONTRACT/open-url-and-tunnels.md`, `crates/farhelm-helm/src/credentials/CONTRACT.md`,
    `crates/SHARED/agent-credentials.md`.
  - _Per-harness / per-provider dispatch outside code rules:_ No — exhaustive `HostKind`, `Place`, and `RecipeState`
    methods with no wildcard arms or raw SQL provider predicates.

## Release note

**You can now export and import your Farhelm configuration to move between laptops.** Open Settings → Export & import to
save a configuration file (with an opt-in, unencrypted option to include saved credentials) and import it on another
machine, replacing that installation's active configuration while keeping its own identity and local sessions.
Currently, importing is only guaranteed between the exact same Farhelm version (cross-version imports warn and let you
try anyway), and per-app desktop preferences like automatic updates and window layout are not included yet.
