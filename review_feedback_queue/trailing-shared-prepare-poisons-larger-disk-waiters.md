# Per-caller disk-limit refusal in shared preparation task poisons concurrent larger-disk launches

Reviewed commit: 73f95d5493754e46e50e5b40bb340789f10edbe7

## TLDR

If an Add host confirmation with a smaller frozen disk size enters snapshot preparation right after the recipe was
enlarged and rebuilt, its offer-limit refusal is saved as the recipe's shared preparation failure. Any concurrent
session launch or Add host for the enlarged recipe that joined that preparation task fails with the smaller offer's
disk-limit error, and Settings → Recipes keeps displaying that stale error on the enlarged recipe.

## Details

Bucket: `other` (requires a race between an older smaller-disk offer and a concurrent larger-disk launch after a
rebuild; causes a durable stale failure in Settings and fails the valid concurrent launch, with no unintended billing or
data loss).

From the trailing review of `877308969e816e5997d2d477b59a18ad4520edbd..2698b7e7f6220b0c295c14e140a5323af50df4fc` (run
`6399f1d0-c88e-45fb-b6fe-0f8a27bfd02a`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `create_preparer` persists per-caller `source.disk_gb > ctx.size.disk_gb` into shared `state.last_prepare_failure`

Reviewer record `env-create-consent/f2` (finding, log line 2); location:
`crates/farhelm-helm/src/tensorlake/build.rs:1882-1892`.

- Reviewed commit: `73f95d5493754e46e50e5b40bb340789f10edbe7`
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none`
- Caveats: Requires an older smaller-disk frozen offer entering preparation concurrently with a larger-disk launch after
  a recipe enlarge + rebuild.

`crates/farhelm-helm/src/tensorlake/build.rs:1554-1600` (`RecipeBuilds::start_preparation`) deduplicates preparation per
recipe name (`registry.preparing.get(name)`), regardless of each caller's `frozen.sandbox_size()`. The first caller
populates `PrepareContext.size` with its own `frozen.sandbox_size()`.

In `crates/farhelm-helm/src/tensorlake/build.rs:1882-1892` (`RecipeBuilds::create_preparer`), the disk-limit check
`if source.disk_gb > ctx.size.disk_gb` returns `Err(prepare_failed(step, ...))` (`PrepareStop::Failed`).
`run_preparation` (`build.rs:1668-1695`) persists every `PrepareStop::Failed` into the recipe's shared durable
`state.last_prepare_failure`. Any concurrent waiter that joined `registry.preparing.get(name)` wakes up in
`ensure_prepared_snapshot_inner` (`build.rs:1525-1531`), reads `state.last_prepare_failure`, and immediately fails with
the smaller offer's disk-limit message even though its own `frozen.sandbox_size()?.disk_gb >= source.disk_gb`.

How to verify: Inspect `crates/farhelm-helm/src/tensorlake/build.rs:1487-1600,1668-1695,1882-1892`.

Fix: Treat a caller-specific disk-limit mismatch as an in-memory per-waiter failure rather than persisting it into
`state.last_prepare_failure`, and let joined waiters whose own `frozen.sandbox_size()` fits `source.disk_gb` retry the
loop in `ensure_prepared_snapshot_inner` (or check `source.disk_gb` against the caller's limit before starting/joining
without ever exceeding what an active caller authorized).

### Provenance

Trailing code review of `877308969e816e5997d2d477b59a18ad4520edbd..2698b7e7f6220b0c295c14e140a5323af50df4fc` (run
`6399f1d0-c88e-45fb-b6fe-0f8a27bfd02a`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `env-create-consent/f2` (finding), group `env-create-consent`, findings log line 2
