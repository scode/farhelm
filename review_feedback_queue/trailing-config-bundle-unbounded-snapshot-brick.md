# Unbounded decoded collections (notably launch_templates omitting TEMPLATE_FIELDS_CAP) can exceed the 64 MiB UI channel frame cap and permanently brick the desktop UI, plus decode_templates skips manifest/field invariants

Reviewed commit: 29c9589e00b40d204151d2506bcbb6a967d2b2d6

## TLDR

Importing a crafted configuration file with an oversized launch template (or oversized host/wrapper-prefix data up to
the 128 MiB database cap) succeeds and then permanently prevents the desktop app from connecting to its embedded helm,
even after restarting the app, because the helm's initial UI snapshot exceeds the desktop client's 64 MiB WebSocket
message limit.

## Details

Bucket: `highest`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Unbounded decoded collections (notably launch_templates omitting TEMPLATE_FIELDS_CAP) can exceed the 64 MiB UI channel frame cap and permanently brick the desktop UI, plus decode_templates skips manifest/field invariants

Reviewer record `config-bundle-store-export-load/l4` (finding, log line 9); location:
`crates/farhelm-helm/src/store/config_bundle.rs:2174`.

Reviewed commit: 29c9589e00b40d204151d2506bcbb6a967d2b2d6 (also verified at eb65f30ac97ace103892d916d4adaabb1ef9858b)
Suggested bucket: highest (note uncertainty vs high: sessions on supervisors keep running and helm.db is not
SQLite-corrupted, so the user does not lose running sessions, but importing a crafted bundle permanently bricks the
desktop app's UI channel across reconnects and app restarts until manual sqlite3 intervention on helm.db, locking the
user out of all hosts/sessions/settings and violating CONTRACT/durability-and-upgrades.md R-5CAC5 and
CONTRACT/security.md R-GTD84) Confidence: confirmed proposed_drop: none possible_cover: none TLDR: Importing a crafted
configuration file with an oversized launch template (or oversized host/wrapper-prefix data up to the 128 MiB database
cap) succeeds and then permanently prevents the desktop app from connecting to its embedded helm, even after restarting
the app, because the helm's initial UI snapshot exceeds the desktop client's 64 MiB WebSocket message limit. Details:
Two linked validation gaps in crates/farhelm-helm/src/store/config_bundle.rs (line numbers at
eb65f30ac97ace103892d916d4adaabb1ef9858b; +10 lines in 29c9589e):

1. **Permanent UI channel bricking via oversized imported rows / collections**: `MAX_DATABASE_BYTES` is 128 MiB (line
   114), while the desktop app's `/api/ui` WebSocket client caps both `max_frame_size` and `max_message_size` at
   `UI_CHANNEL_MAX_MESSAGE = 64 * 1024 * 1024` (64 MiB, `crates/farhelm-helm-client/src/ws.rs:89-91,117,137`), and the
   helm packs ALL pushed collections (including `Collection::Templates`, `Collection::Hosts`,
   `Collection::CustomAgents`, `Collection::Preferences`, `Collection::Recipes`) into one
   `ServerMessage::Snapshot { collections }` JSON frame on every `/api/ui` open
   (`crates/farhelm-helm/src/ui_channel.rs:284-289,812-821`). However, `decode_templates()` (lines 2174-2221) does not
   enforce `TEMPLATE_FIELDS_CAP` (64 KiB, `crates/farhelm-proto/src/launcher.rs:533,720`, R-MDN9D) — nor do
   `decode_hosts()` (lines 1805-1990) on `destination`/`remote_farhelm`/`remote_state_dir` or `check_wrapper_prefix()`
   (`crates/farhelm-proto/src/launch.rs:1185-1200`) bound string sizes, nor does `load_bundle()` bound the total
   serialized size of pushed collections below `UI_CHANNEL_MAX_MESSAGE`. A small gzipped bundle (<100 KiB compressed,
   well under 64 MiB) carrying a single 70 MiB `launch_templates.fields_json` (or 70 MiB across pushed tables, well
   under 128 MiB `MAX_DATABASE_BYTES`) passes `inspect_config_bundle()` and `apply_config_bundle()`, commits to live
   `helm.db`, and makes every subsequent `ServerMessage::Snapshot` exceed 64 MiB. The desktop client disconnects with
   `MessageTooLong` on every reconnect and every restart.
2. **Skipped live template invariants and `manifest.local_host_templates` conflict**: `decode_templates()` (lines
   2195-2221) skips `check_template_shape()` to allow grandfathered Cursor/old Grok choices (R-WQSFF, R-SN1KA) and
   legacy control chars in `name`/`command`/`resume_command` (R-GAE06), and only checks `name_kind` without `name`
   (R-E1FN4). As a result, it also skips non-grandfathered invariants that no live writer ever stores:
   `TEMPLATE_FIELDS_CAP` (64 KiB), `check_initial_prompt` (64 KiB + no ESC/CR/NUL), `check_permission_flags` (R-2NW45),
   `check_wrapper_prefix`, `custom_agent` ID shape (R-7K330), and placement mutual exclusivity (`host` vs
   `target`/`recipe`, `launcher.rs:620-626`). In addition, `decode_templates()` does not verify that a template named in
   `manifest.local_host_templates` has `fields.host.is_none() && fields.target.is_none() && fields.recipe.is_none()`; a
   crafted manifest naming an environment-targeted template causes `imported_template()` (lines 2914-2929) to set
   `fields.host = Some(local_identity)` while preserving `fields.target`, storing an impossible dual-placement template.
   Validation basis: confirmed by source inspection of `config_bundle.rs:114,1805-1990,2174-2221,2914-2929`,
   `crates/farhelm-proto/src/launcher.rs:533-733`, `crates/farhelm-proto/src/launch.rs:1185-1200`,
   `crates/farhelm-helm/src/ui_channel.rs:284-289,812-821`, and `crates/farhelm-helm-client/src/ws.rs:89-91,117,137`
   (not executed). How to verify: inspect `decode_templates()` and `UI_CHANNEL_MAX_MESSAGE`, or import a bundle with a
   70 MiB `launch_templates.fields_json` and connect the UI channel client. Fix: (1) Enforce a stored-template validator
   in `decode_templates()` that checks `TEMPLATE_FIELDS_CAP` (64 KiB), placement exclusivity (`host` vs
   `target`/`recipe`), `manifest.local_host_templates` requiring
   `host.is_none() && target.is_none() && recipe.is_none()`, `check_initial_prompt`, `check_permission_flags`,
   `check_wrapper_prefix`, and `custom_agent` shape (while still keeping grandfathered retired agents and legacy
   `name`/`command`/`resume_command` chars per R-WQSFF/R-SN1KA/R-GAE06). (2) Enforce reasonable caps on
   `destination`/`remote_farhelm`/`remote_state_dir`/wrapper prefixes and bound total decoded pushed-collection bytes
   (or lower `MAX_DATABASE_BYTES` / add an aggregate pushed-state cap well below `UI_CHANNEL_MAX_MESSAGE = 64 MiB`) so
   no imported bundle can produce a `ServerMessage::Snapshot` exceeding the UI channel limit.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `config-bundle-store-export-load/l4` (finding), group `config-bundle-store-export-load`, findings log line 9
