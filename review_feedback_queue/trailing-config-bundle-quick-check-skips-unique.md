# open_untrusted() uses PRAGMA quick_check, allowing corrupted UNIQUE indexes to pass inspect and fail apply as HTTP 500 Storage

Reviewed commit: 29c9589e00b40d204151d2506bcbb6a967d2b2d6

## TLDR

A damaged or crafted configuration bundle whose internal SQLite indexes disagree with its table rows can pass inspection
without error and then fail during import with a server storage error (which tells the user their configuration may have
been replaced), rather than being refused as a damaged file.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### open_untrusted() uses PRAGMA quick_check, allowing corrupted UNIQUE indexes to pass inspect and fail apply as HTTP 500 Storage

Reviewer record `config-bundle-store-export-load/l3` (finding, log line 8); location:
`crates/farhelm-helm/src/store/config_bundle.rs:1621`.

Reviewed commit: 29c9589e00b40d204151d2506bcbb6a967d2b2d6 (also verified at eb65f30ac97ace103892d916d4adaabb1ef9858b)
Suggested bucket: other Confidence: confirmed proposed_drop: none possible_cover: none TLDR: A damaged or crafted
configuration bundle whose internal SQLite indexes disagree with its table rows can pass inspection without error and
then fail during import with a server storage error (which tells the user their configuration may have been replaced),
rather than being refused as a damaged file. Details: At crates/farhelm-helm/src/store/config_bundle.rs:1604-1635
(eb65f30ac97ace103892d916d4adaabb1ef9858b; lines 1614-1645 in 29c9589e), open_untrusted() checks the untrusted SQLite
copy using `PRAGMA quick_check` (line 1621). In SQLite, `PRAGMA quick_check` deliberately skips verifying index
consistency and `UNIQUE` constraints (unlike `PRAGMA integrity_check`). However, `check_schema()` (line 1644-1650)
explicitly documents that the typed decode relies on schema constraints (`UNIQUE` / `PRIMARY KEY`) so crafted files
cannot reach `apply_contents()` and fail there as a storage error. Several decode functions scan the table's rowid
B-tree without checking uniqueness in Rust: `decode_custom_agents` (line 2224, `ORDER BY registration_seq` where
`id TEXT NOT NULL UNIQUE` is only a secondary unique index), `decode_repositories` (line 2473,
`ORDER BY use_order DESC LIMIT ?1` where `github_repo TEXT NOT NULL UNIQUE` is only a secondary unique index), as well
as `decode_templates` (line 2174), `decode_credentials` (line 2277), and `decode_recipes` (line 2320) whose
`TEXT PRIMARY KEY` is a secondary unique autoindex. If an untrusted SQLite file has a valid schema (`check_schema`
passes) but duplicate `id` / `github_repo` / `name` rows in its table B-tree with an out-of-sync index,
`PRAGMA quick_check` returns `ok`, `inspect_config_bundle()` succeeds (HTTP 200), and after user confirmation
`apply_contents()` hits a `UNIQUE constraint failed` error on `CUSTOM_AGENT_INSERT` / `REPOSITORY_INSERT` /
`TEMPLATE_INSERT` / `CREDENTIAL_INSERT` / `RECIPE_INSERT`. Because `rusqlite::Error` converts into `ApplyError::Storage`
-> `ConfigBundleError::Storage` (HTTP 500), the import transaction rolls back cleanly (so no data is corrupted or
leaked), but the route reports HTTP 500 instead of 422 Malformed, causing the GUI to close the confirmation dialog and
warn that the configuration may have been replaced (R-5YFKT, R-D49ES). (Additionally, a mismatched `credentials` index
can cause `decode_credentials` and `check_references` to disagree during load.) Validation basis: confirmed by source
inspection of `config_bundle.rs:1604-1650,2174-2497`, `custom_agents.rs:38-45`, `store/repository_history.rs:16-19`, and
`store.rs:477-485,681-707` (not executed). How to verify: inspect `open_untrusted()` and
`decode_custom_agents()`/`decode_repositories()`/`apply_contents()`, or craft a SQLite DB with two `custom_agents` rows
sharing an `id` (with `sqlite_autoindex_custom_agents_1` only indexing one) and verify `PRAGMA quick_check` returns `ok`
while `apply_config_bundle` returns `ConfigBundleError::Storage`. Fix: Run `PRAGMA integrity_check` (e.g.
`PRAGMA integrity_check(1)`) in `open_untrusted()` instead of `PRAGMA quick_check` (and update `R-XQSR9` to match),
and/or enforce key uniqueness in Rust in `decode_custom_agents`, `decode_repositories`, `decode_templates`,
`decode_credentials`, and `decode_recipes`.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `config-bundle-store-export-load/l3` (finding), group `config-bundle-store-export-load`, findings log line 8
