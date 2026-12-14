# Spec manifests: four manifests edited in #5366 still omit direct production depends edges

Reviewed commit: 29131c18fa3f459e87945b3f2b86339b620eaeaf

## TLDR

No runtime bug, but four module spec manifests updated in `#5366` (`service/core/host_launch`, `service/capture`,
`procs`, and `layers`) still omit direct production module dependencies.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Manifests edited in #5366 still omit direct production depends edges (service/capture, service/core/host_launch, procs, layers)

Reviewer record `spec-citations/f3` (finding, log line 7); location:
`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md:3`.

Reviewed commit: 29131c18fa3f459e87945b3f2b86339b620eaeaf (verified still present at
ed4d8a9e425a8ac22f1a643d9286606d8dddab8b) Suggested bucket: other (manifest routing gap affecting spec-compliance review
coverage and blast-radius tracking; no direct runtime bug) Confidence: confirmed proposed_drop: none possible_cover:
none Caveats: `scripts/spec-for` routes `depends` strictly one hop (no transitive expansion), so omitting a direct
dependency means neither edits to the consumer see the dependency's contract nor edits to the dependency list the
consumer in blast radius. `crates/farhelm-proto/CONTRACT.md` exports `crates/farhelm-proto/src/launch` and
`crates/farhelm-proto/src/gui_api`, so depending on `crates/farhelm-proto` alone does not replace a direct dependency on
those exported child modules when `spec-for` checks direct edges. TLDR: Four module manifests updated in #5366 to close
missed dependency edges still omit direct production contract dependencies, leaving spec-compliance routing blind to
those boundaries. Details: Commit 29131c18fa3f459e87945b3f2b86339b620eaeaf (#5366) audited and added missed `depends`
edges across module manifests, but four manifests it touched still omit direct production-code dependencies verified at
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b`:

1. `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md:3` omits `"crates/farhelm-proto"` and
   `"crates/farhelm-proto/src/launch"` even though `host_launch.rs` (lines 81, 321, 424, 449, 496, 1204),
   `host_restart.rs` (line 101), and `host_tabs.rs` (line 111) directly consume
   `farhelm_proto::{SessionLaunch, LaunchHarness, PersistentHookSetup, ErrorKind, SessionInfo, TabInfo, BUILD_VERSION}`.
2. `crates/farhelm-supervisor/src/service/capture/CONTRACT.md:3` omits `"crates/farhelm-proto"` even though
   `hook_report.rs` (lines 144, 624, 657), `capture.rs` (line 150), and `report_files.rs` (line 61) directly consume
   `farhelm_proto::{ReportVendor, RestartReadiness::due_by_first_prompt, ErrorKind, conversation::is_plausible_conversation_id, text::is_presentation_unsafe}`.
3. `crates/farhelm-supervisor/src/procs/CONTRACT.md:3` omits `"crates/farhelm-proto"` even though `procs.rs:705`
   consumes `farhelm_proto::AgentKind::ALL` and `procs/positional.rs:49` consumes
   `farhelm_proto::conversation::validate_named_conversation`.
4. `crates/gui/farhelm-gui/src/layers/CONTRACT.md:3` omits `"crates/farhelm-proto"`,
   `"crates/farhelm-proto/src/gui_api"`, and `"crates/gui/farhelm-gui/src/session_list"` even though `notices_bell.rs`
   (lines 50–52, 67), `rail_notices.rs` (lines 46–49, 65), and `sounds/owner.rs` (lines 37–38, 45, 144) — all owned by
   `layers` — directly consume `farhelm_proto::{SessionNotification, LIST_SESSIONS_CAP, notices, approvals, ui_channel}`
   and `crate::session_list::{SessionList, age, status::muted, host_rail::expansion::Expansion}`. How to verify: run
   `python3 -B scripts/spec-for crates/farhelm-supervisor/src/service/core/host_launch.rs`,
   `python3 -B scripts/spec-for crates/farhelm-supervisor/src/hook_report.rs`, and
   `python3 -B scripts/spec-for crates/gui/farhelm-gui/src/sounds/owner.rs` and confirm none routes
   `crates/farhelm-proto/CONTRACT.md` (nor `crates/gui/farhelm-gui/src/session_list/CONTRACT.md` for `sounds/owner.rs`).
   Fix: add the missing direct `depends` entries to those four manifests and run `python3 -B scripts/spec-for check`.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `spec-citations/f3` (finding), group `spec-citations`, findings log line 7
