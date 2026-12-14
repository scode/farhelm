# Maintainer tooling: xtask records sync fails when a locally deleted or edited file becomes a directory on remote

Reviewed commit: ab881876b54698d971fb1d4ea5658dea02708c01

## TLDR

Maintainer tooling only: `cargo xtask records sync` fails if a file that was edited or deleted locally was replaced by a
directory on the remote records branch.

## Details

Bucket: `other`. From the trailing review of
`fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### xtask records sync fails when a locally deleted/edited file is replaced by a directory on the remote

Reviewer record `reply-files-and-records/f1` (finding, log line 1); location: `xtask/src/records/clone.rs:772`.

Reviewed commit: ab881876b54698d971fb1d4ea5658dea02708c01 Suggested bucket: other (maintainer tooling in xtask; fails
the slot sync rather than losing data) Confidence: confirmed proposed_drop: none possible_cover: none Caveats: Triggered
only when a file in `old` is replaced by a directory (`path/child`) in `new` while the same `path` also appears in
`local_edits()` (for example, locally deleted in the slot clone). TLDR: In the repository's `cargo xtask records` tool,
syncing a slot clone fails with a git error if a file that was locally deleted (or locally edited by this slot) is
replaced by a directory at the same path on the remote. Details: Commit ab881876b54698d971fb1d4ea5658dea02708c01
replaced `stage_working_tree` for `already_remote` paths in `xtask/src/records/clone.rs:318-320` with
`stage_remote_entry(&new, path)` (`xtask/src/records/clone.rs:772-792`), which was already used for `own` paths
(`xtask/src/records/clone.rs:326`). Two bugs interact when a file `P` in `old` is replaced by a directory containing
`P/child` in `new` while `P` is in `local_edits()` (e.g., locally deleted):

1. `stage_remote_entry` (`clone.rs:772-792`) parses `git ls-tree -z <new> -- P` without checking that `kind == "blob"`
   (unlike `matches` at `clone.rs:694`). When `P` is now a directory in `new`, `ls-tree` emits
   `040000 tree <tree-oid>\tP`, and `stage_remote_entry` passes `040000,<tree-oid>,P` to
   `git update-index --add --cacheinfo`, which git refuses because trees cannot be added to the index.
2. In `sync` (`clone.rs:281-291`), `colliding_pairs` emits both `(P, P)` and `(P/child, P)`. For `(P, P)`, when `P` is
   deleted locally, `matches(&new, P)` sees `remote = None` (since `kind == "tree"` is filtered out at line 694) and
   `local = None`, returning `Ok(true)` and putting `P` into `already_remote`. Meanwhile `(P/child, P)` has
   `remote_path != local_path`, so `P` is also put into `conflicts` -> `stale`. `set_aside` (`clone.rs:313,855-866`)
   then checks out `old`'s file `P` back into both the index and working tree, and immediately afterwards
   `already_remote` calls `stage_remote_entry(&new, P)` on the same `P`. Even if `stage_remote_entry` filtered
   `kind == "blob"` and ran `--force-remove` on `P`, `P` would remain as an untracked file in the working tree that
   blocks `git read-tree -m -u` from creating `P/child`. How to verify: In a test using `World` in
   `xtask/tests/records.rs`, commit file `farhelm/plans/a/foo` in `exec-1`, delete `foo` locally in `exec-1` without
   pushing, have `exec-2` replace `foo` with `foo/bar` and push, then run `path plan/b` from `exec-1`. Fix: (1) Filter
   `kind == "blob"` in `stage_remote_entry` (`clone.rs:782-784`) so a tree entry is treated as absent
   (`--force-remove`), matching `matches()`; and (2) in `sync`, exclude any `local_path` that collided with a
   `remote_path != local_path` (i.e., any file/directory type-change conflict handled via `conflicts`/`stale`) from
   `already_remote` and `own` so `set_aside` and `stage_remote_entry` never operate on the same path.

### Provenance

Trailing code review of `fca597bcf592c2bdb32b49cc7ac4c7c090312381..ed4d8a9e425a8ac22f1a643d9286606d8dddab8b` (run
`201be36a-7d6a-4d2b-a40b-2796a9d28d62`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `reply-files-and-records/f1` (finding), group `reply-files-and-records`, findings log line 1
