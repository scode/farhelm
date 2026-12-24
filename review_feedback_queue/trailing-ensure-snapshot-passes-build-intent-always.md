# ensure_snapshot passes BuildIntent::Always and can trigger a second billed build after a concurrent build finishes

Reviewed commit: d2cbcf281e87b92785e9df1ad282fbcc392faf19

## TLDR

When adding a Tensorlake host while a snapshot build or rebuild for that recipe is finishing, Farhelm can miss the join
window and start an unintended second billed snapshot build instead of reusing the snapshot that just finished.

## Details

Bucket: `other` (requires a narrow timing window where a concurrent build or rebuild finishes between
`ensure_snapshot`'s initial status read and `start_definition` acquiring the registry lock; causes an unintended
redundant billed snapshot build rather than bypassing creation consent or losing user work).

From the trailing review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..f7c380967876199507cee652fc7ab56e9749c3ba` (run
`5ab26c2e-9d4a-43fe-8c54-90e3c1af472c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `RecipeBuilds::ensure_snapshot` uses `BuildIntent::Always` across a TOCTOU window

Reviewer record `launcher-recipe-build/f2` (finding, log line 2); location:
`crates/farhelm-helm/src/tensorlake/build.rs:559-574` (commit `d2cbcf281e87b92785e9df1ad282fbcc392faf19`, also present
at tip `f7c380967876199507cee652fc7ab56e9749c3ba`).

- Reviewed commit: `d2cbcf281e87b92785e9df1ad282fbcc392faf19` (also present at
  `f7c380967876199507cee652fc7ab56e9749c3ba`)
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `R-AM4NQ`, `R-8YH0K`, `R-327ED` (none accepts a redundant rebuild from `ensure_snapshot`; `R-AM4NQ`
  requires reusing a ready snapshot unless an explicit Rebuild was requested).
- Caveats: Source and contract analysis only; not executed in tests.

In `crates/farhelm-helm/src/tensorlake/build.rs:559-574`, `RecipeBuilds::ensure_snapshot` reads `tensorlake_recipe_row`,
checks `!self.is_building(name) && let Some(snapshot) = state.snapshot`, and otherwise calls
`self.start_definition(name, events, Some(frozen.clone()), BuildIntent::Always)` (updated in commit `d2cbcf28` to pass
`BuildIntent::Always`). By `R-AM4NQ` and `ensure_snapshot`'s own docstring (`build.rs:535-542`), `ensure_snapshot` must
only build a missing snapshot or join an already-running build, never replace an existing snapshot.

Because `BuildIntent::Always` is passed instead of `BuildIntent::OnlyMissing`, two TOCTOU races between lines 564-565
and line 574 start an unintended second billed build:

1. `Add host` observes `is_building(name) == true` (for example, a Settings Rebuild is running) and skips the early
   return to join it, but that Rebuild finishes and removes itself from `registry.active` before `start_definition`
   acquires the registry lock; `start_definition` then starts a brand-new build replacing the snapshot that just
   finished.
2. `Add host` observes `state.snapshot.is_none()`, and a concurrent first build starts and finishes before
   `start_definition` runs, again starting a redundant second build.

How to verify: Trace `ensure_snapshot` (`build.rs:559-618`) and its callers (`tensorlake_add.rs:1405,1534`,
`build.rs:1570`) with a concurrent build completing between `is_building(name)` and `start_definition`.

Fix: Pass `BuildIntent::OnlyMissing` in `ensure_snapshot` (`build.rs:574`). `BuildIntent::OnlyMissing` already joins any
active build before checking `state.snapshot.is_some()` and rechecks atomically in `run()` before any provider call; on
`BuildStart::AlreadyBuilt`, `ensure_snapshot` falls through to lines 590-615, sees no active build, reads the freshly
recorded `state.snapshot` (still checking `state.last_failure` and `disk_gb`), and returns it without billing a second
build.

### Additional consequence from `ee83080a` review (`launcher-recipe-build/l2`)

Because `ensure_snapshot` passes `Some(frozen.clone())` (the recipe definition frozen when Add host planned its
confirmation) into `start_definition(..., BuildIntent::Always)` across the multi-await window (`tensorlake_recipe_row`,
`api_key`, `ssh_access`, `registry_namespace`), Race 1 does not merely bill a redundant build: if an explicit Settings
Rebuild for an edited recipe just finished in that window, `ensure_snapshot` can overwrite and retire the newly rebuilt
snapshot in favor of the older `frozen` Add-host definition. Reviewer `launcher-recipe-build/l2` noted borderline
`other`/`high` severity for the unexpected billing and snapshot replacement; kept in `other` matching the existing queue
placement.

### Provenance

Trailing code review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..f7c380967876199507cee652fc7ab56e9749c3ba` (run
`5ab26c2e-9d4a-43fe-8c54-90e3c1af472c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `launcher-recipe-build/f2` (finding), group `launcher-recipe-build`, findings log line 2

Extended by trailing code review of `47a0a6f85288a3a81cad91b8d58f3862e950823b..ee83080ac531a020e31579c8274936a4ec8ba21a`
(run `029acdd0-64be-4a03-9003-266b486426ca`), Antigravity CLI `agy -p` (`gemini-4-neon` at xhigh effort) under
`persistent-review`.

- `launcher-recipe-build/l2` (finding, closed from lead), group `launcher-recipe-build`, findings log line 4

Extended from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `helm-tensorlake-4/f1`.

### Additional route and evidence from the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631`

Still present at that commit: `ensure_snapshot` reads the row just before
`crates/farhelm-helm/src/tensorlake/build.rs:573`, tests `is_building` and the snapshot at `:573-574`, and calls
`start_definition(..., Some(frozen), BuildIntent::Always)` at `:582`. The already-built exits (`:474`, `:661`) apply
only to `BuildIntent::OnlyMissing`. Callers are `crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1432` and
`:1561`.

- `ensure_prepared_snapshot_inner` calls `ensure_snapshot` again on every pass of its loop, which gives one Add host
  more chances to hit the window.
- The setup confirmation offers only to "build a missing snapshot" (`setup_disclosure` in
  `crates/farhelm-helm/src/environment/mod.rs`), so a second build that replaces a finished one goes beyond what the
  user confirmed.
- The comments on `build_missing` (`build.rs:416-422`) and `run` (`:653-657`) describe this same race for the Build
  button, where a request for a missing snapshot "must not buy a rebuild (R-327ED)". The Add path was not given that
  intent. R-327ED's known gap covers only a missing-only request, which stops at its first state write.
- To verify, hold `ensure_snapshot` between its row read and the `is_building` check while a build completes, and count
  builder creates. This was read from source, not run.
