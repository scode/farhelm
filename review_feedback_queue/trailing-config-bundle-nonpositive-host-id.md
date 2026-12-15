# decode_hosts() accepts non-positive hosts.id (including 0), colliding with Place::remap_host_id's unmapped sentinel 0

Reviewed commit: 29c9589e00b40d204151d2506bcbb6a967d2b2d6

## TLDR

A crafted configuration bundle that assigns host ID 0 to a host row causes templates whose container place was marked as
unmapped/unavailable (parked on ID 0) to be silently rebound to an active host on import.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### decode_hosts() accepts non-positive hosts.id (including 0), colliding with Place::remap_host_id's unmapped sentinel 0

Reviewer record `config-bundle-store-export-load/f2` (finding, log line 10); location:
`crates/farhelm-helm/src/store/config_bundle.rs:1825`.

Reviewed commit: 29c9589e00b40d204151d2506bcbb6a967d2b2d6 (also verified at eb65f30ac97ace103892d916d4adaabb1ef9858b)
Suggested bucket: other Confidence: confirmed proposed_drop: none possible_cover: none TLDR: A crafted configuration
bundle that assigns host ID 0 to a host row causes templates whose container place was marked as unmapped/unavailable
(parked on ID 0) to be silently rebound to an active host on import. Details: In
`crates/farhelm-proto/src/environment.rs:62-74`, `Place::remap_host_id` parks unmapped container places on
`Place::PodmanHost(0)` relying on the invariant that no registry row ever has host ID `0` (also documented in R-YQD2C:
'points at host 0, which no registry row ever has, so it stays inapplicable'). However, `hosts.id` in
`crates/farhelm-helm/src/store.rs:3338` is `INTEGER PRIMARY KEY AUTOINCREMENT` with no `CHECK (id > 0)` constraint, so
SQLite allows explicit insertion of `id = 0` or negative IDs in an untrusted bundle database. `decode_hosts()`
(`crates/farhelm-helm/src/store/config_bundle.rs:1805-1990` at eb65f30a; lines 1815-2000 in 29c9589e) reads
`row.get::<_, HostId>(0)?` without verifying `id > 0`. In `apply_contents()` (lines 2700, 2746, 2748), `host_map`
inserts `(*local_source, local_id)` and `(*source_id, new_id)`. If a crafted bundle gives its local row or an SSH row
`id = 0`, `host_map` maps `0 -> local_id` (or `new_id`), causing `imported_template()` -> `remap_target()` ->
`Place::remap_host_id` to rebind any unmapped `PodmanHost(0)` template onto that active destination host instead of
keeping it parked at `0`. Validation basis: confirmed by source inspection of `store.rs:3338`, `environment.rs:62-74`,
and `config_bundle.rs:1805-1990,2700-2748,2914-2929` (not executed). How to verify: inspect `decode_hosts()` and
`apply_contents()`'s `host_map`, or craft a bundle whose local host row has `id = 0` and a template with
`PodmanHost(0)`. Fix: In `decode_hosts()`, refuse any row with `id <= 0` with a fixed `ConfigBundleError::Invalid`
message.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `config-bundle-store-export-load/f2` (finding), group `config-bundle-store-export-load`, findings log line 10
