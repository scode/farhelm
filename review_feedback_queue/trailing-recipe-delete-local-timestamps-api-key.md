# Recipe delete demands Tensorlake API key when only local interrupted timestamps remain

Reviewed commit: 6c5a9fda6427c52be0afa939af812b15d75fe3a5

## TLDR

If Farhelm stops right after starting a Tensorlake recipe build or preparation—before any Tensorlake sandbox create
request is sent—and you later clear your Tensorlake API key (for example after switching the recipe to a Podman
container base), deleting the recipe fails claiming it has Tensorlake resources and demands a Tensorlake API key even
though nothing exists in Tensorlake and no API call is needed.

## Details

Bucket: `other` (narrow crash-before-create window combined with a cleared Tensorlake API key; saving a key unblocks
deletion and there is no security or data-loss impact).

From the trailing review of `877308969e816e5997d2d477b59a18ad4520edbd..2698b7e7f6220b0c295c14e140a5323af50df4fc` (run
`6399f1d0-c88e-45fb-b6fe-0f8a27bfd02a`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `clean_tensorlake` gates `self.api_key()` on `tensorlake_needs_cleanup()` including local start timestamps

Reviewer record `recipe-build-move/f1` (finding, log line 9, reconciled with withdrawn candidate
`recipe-deletion-cleanup/c5`, log line 7); location: `crates/farhelm-helm/src/tensorlake/build.rs:1317-1324`.

- Reviewed commit: `6c5a9fda6427c52be0afa939af812b15d75fe3a5` (verified present at
  `2698b7e7f6220b0c295c14e140a5323af50df4fc`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `none` (`R-25N6W` governs the store check until Delete clears `build_started_at`, `R-ST7V9` allows
  keyless delete when no Tensorlake remote cleanup is required, and `R-YTTP7`/`R-BXWM2` forbid querying Tensorlake from
  `build_started_at`/`prepare_started_at` alone)
- Caveats: Pre-existing in `clean_tensorlake` before `6c5a9fda`, surfaced here because `#5878` refactors recipe cleanup
  admission, provider attribution (`R-GR406`), and moves `tensorlake_needs_cleanup` into shared
  `environment/recipes.rs`.

In `crates/farhelm-helm/src/environment/recipes.rs:362-372` (`313-323` at `6c5a9fda`),
`RecipeState::tensorlake_needs_cleanup()` returns `true` when `build_started_at` or `prepare_started_at` is `Some`, even
when `snapshot`, `prepared`, `builder_sandbox_id`, `pending_create_at`, `preparer_sandbox_id`,
`prepare_pending_create_at`, and `retired_snapshots` are all empty or `None`. This state is reachable whenever the helm
stops during step 1 (`Cleaning` / name-availability polling) after `run()` writes `build_started_at`
(`tensorlake/build.rs:593`) or `run_preparation()` writes `prepare_started_at` (`tensorlake/build.rs:1642`) and before
`pending_create_at` / `prepare_pending_create_at` is written.

In `crates/farhelm-helm/src/tensorlake/build.rs:1315-1324`, `RecipeBuilds::clean_tensorlake()` checks
`if !state.tensorlake_needs_cleanup() { return Ok(()); }` and immediately requires
`self.api_key().await?.ok_or(CleanupRefusal::NoApiKey)?`. `crates/farhelm-helm/src/tensorlake/hosts.rs:185` turns
`CleanupRefusal::NoApiKey` into `ErrorKind::InvalidRequest` ("this recipe has Tensorlake resources; save a Tensorlake
API key to clean them up"), which `Providers::clean_recipe` wraps as `"Recipe cleanup failed on Tensorlake: ..."`. Yet
with only `build_started_at` or `prepare_started_at` set, `reconcile_builder` (`build.rs:950-957`), `reconcile_preparer`
(`build.rs:1959-1962`), and `delete_retired` (`build.rs:1240`) make zero Tensorlake API calls; `clean_tensorlake` only
clears `build_started_at` and `prepare_started_at` locally in SQLite (`build.rs:1359-1365`). Requiring an API key
conflicts with `R-ST7V9` and `R-GR406`.

How to verify: Plant a recipe with `state.build_started_at = Some(now_secs())` (all snapshot, sandbox, pending-create,
and retired fields empty) and no saved Tensorlake API key, then call `DELETE /api/tensorlake/recipes/{name}`. It returns
HTTP 400 demanding a Tensorlake API key.

Fix: Separate remote Tensorlake ownership (`snapshot`, `prepared`, `builder_sandbox_id`, `pending_create_at`,
`preparer_sandbox_id`, `prepare_pending_create_at`, `retired_snapshots`) from local interrupted-start markers
(`build_started_at`, `prepare_started_at`) in `clean_tensorlake`. When no remote Tensorlake ownership exists, clear
`build_started_at` and `prepare_started_at` locally in SQLite and return `Ok(())` without requiring an API key, keeping
`delete_tensorlake_recipe` enforcing `R-25N6W`.

### Provenance

Trailing code review of `877308969e816e5997d2d477b59a18ad4520edbd..2698b7e7f6220b0c295c14e140a5323af50df4fc` (run
`6399f1d0-c88e-45fb-b6fe-0f8a27bfd02a`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `recipe-build-move/f1` (finding), group `recipe-build-move`, findings log lines 1 and 9
- `recipe-deletion-cleanup/c5` (candidate withdrawn in agreement with `recipe-build-move/f1`), group
  `recipe-deletion-cleanup`, findings log line 7
