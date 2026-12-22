# Tensorlake recipe cleanup and rebuild silently drop storage error diagnostics

Reviewed commit: 6c5a9fda6427c52be0afa939af812b15d75fe3a5

## TLDR

When a local database read or write fails during recipe deletion cleanup or during a place-dispatched Tensorlake recipe
rebuild, Farhelm returns a generic internal error to the UI without logging the underlying database error anywhere in
the helm log, making storage failures hard to diagnose.

## Details

Bucket: `other` (diagnostic gap on storage failures; no security or data-loss consequence).

From the trailing review of `877308969e816e5997d2d477b59a18ad4520edbd..2698b7e7f6220b0c295c14e140a5323af50df4fc` (run
`6399f1d0-c88e-45fb-b6fe-0f8a27bfd02a`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `Tensorlake::clean_recipe` and `Tensorlake::rebuild_recipe` discard `Storage` errors without `tracing::warn!`

Reviewer record `recipe-build-move/f2` (finding, log line 2); location:
`crates/farhelm-helm/src/tensorlake/hosts.rs:167-189`.

- Reviewed commit: `6c5a9fda6427c52be0afa939af812b15d75fe3a5` (verified present at
  `2698b7e7f6220b0c295c14e140a5323af50df4fc`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: Pre-existing before `6c5a9fda` (`CleanupRefusal::Storage(_)` was edited to `CleanupRefusal::Storage(_error)`
  in this commit). Keeping raw database error text out of the HTTP response is intentional; only the missing local
  `tracing::warn!` is a gap.

In `crates/farhelm-helm/src/tensorlake/build.rs:1280-1367`, `clean_tensorlake()` propagates storage failures from
`deletion.check`, `tensorlake_recipe_row`, `api_key`, `registry_namespace`, `update_tensorlake_recipe_state`, and
`ReconcileFailure::Storage` as `CleanupRefusal::Storage(error)` without logging. In
`crates/farhelm-helm/src/tensorlake/hosts.rs:187`, `Tensorlake::clean_recipe()` maps `CleanupRefusal::Storage(_error)`
to `refusal(ErrorKind::Internal, "could not read or record recipe cleanup ownership".into())`, dropping `_error` without
calling `tracing::warn!`.

Likewise, `Tensorlake::rebuild_recipe()` (`crates/farhelm-helm/src/tensorlake/hosts.rs:167`) maps
`StartRefusal::Storage(_)` to a fixed internal refusal without logging, whereas the legacy
`/api/tensorlake/recipes/{name}/build` route (`crates/farhelm-helm/src/tensorlake/build.rs:2051`) calls
`storage_failure("start the snapshot build", error)`, which logs `tracing::warn!` while keeping DB diagnostics out of
the HTTP response.

How to verify: Inspect `crates/farhelm-helm/src/tensorlake/hosts.rs:167-190` and
`crates/farhelm-helm/src/tensorlake/build.rs:1285-1365`.

Fix: Log `tracing::warn!("Tensorlake recipes: could not ...: {error:#}")` in `Tensorlake::clean_recipe` and
`Tensorlake::rebuild_recipe` (without secrets) before returning the fixed `ErrorKind::Internal` refusal.

### Provenance

Trailing code review of `877308969e816e5997d2d477b59a18ad4520edbd..2698b7e7f6220b0c295c14e140a5323af50df4fc` (run
`6399f1d0-c88e-45fb-b6fe-0f8a27bfd02a`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `recipe-build-move/f2` (finding), group `recipe-build-move`, findings log line 2
