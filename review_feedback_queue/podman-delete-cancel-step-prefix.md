# Podman image build cancellation during recipe deletion gets prefixed with the last build step

Reviewed commit: 3b71c1eece6f8fe0c9764832d0005e19a534861f

## TLDR

If a container image build or preparation is cancelled by deleting its recipe while it is saving an image, the failure
message blames the last build step (for example, "Saving the software image: the recipe is being deleted") instead of
reporting cancellation without a step prefix.

## Details

`R-6ECXQ` (`CONTRACT/environments-containers.md:462-463`) requires that "Refusals before work starts and cancellation
keep their own words without a step", and `BuildRefusal` (`crates/farhelm-helm/src/environment/podman/build.rs:21-26`)
exists specifically so a step prefix does not make cancellation look like a failure of the last command.

In `prepare_images` (`crates/farhelm-helm/src/environment/podman/build.rs:441-456`), only `BuildRefusal` (returned by
`check(cancel)`), `SessionLimitRefusal`, `PlaceStartupFailure`, and `is_place_unverified` are exempted from the
`"{step}: "` prefix. However, recipe deletion inserts the recipe into `registry.deleting` in
`RecipeBuilds::begin_delete` (`crates/farhelm-helm/src/environment/build.rs:527`) before `cancel_podman` sets
`job.cancel`, and `software()` (`podman/build.rs:368`) and `prepare_images_owned()` (`podman/build.rs:518`, `:594`) call
`self.0.builds.lock_podman_use(name, place)` without calling `check(cancel)?` first. When `deleting` is set,
`lock_podman_use` (`crates/farhelm-helm/src/environment/build.rs:576-579`) returns an untyped `anyhow::ensure!` error
(`"the recipe is being deleted"`), which is not a `BuildRefusal`. Because `progress.borrow().line` is already
`"Saving the software image"` (lines `344`, `518`) or `"Saving the prepared image"` (line `594`), `prepare_images` wraps
it as `"Saving the software image: the recipe is being deleted"` or
`"Saving the prepared image: the recipe is being deleted"`. That prefixed string reaches any concurrent launch waiting
on the job and is written to `state.last_failure` (remaining visible in Settings if recipe Delete later fails).

To verify: call `begin_delete` (or insert the recipe into `registry.deleting`) before `lock_podman_use` runs at
`crates/farhelm-helm/src/environment/podman/build.rs:368`, `:518`, or `:594` and inspect `prepare_images`'s returned
error and `state.last_failure`.

Fix: return a typed error from `lock_podman_use` when the recipe is being deleted (or check `cancel` / map that typed
error to `BuildRefusal::Cancelled`) and exempt it in `prepare_images`'s `map_err`.

- **Suggested bucket**: `other` (diagnostic wording inconsistency on cancellation during recipe deletion; no data loss,
  security impact, or functional failure).
- **Confidence**: confirmed (source inspection at `714c95a7238ddf6eb66c5f2e0f8ae7cdb13da44b`).
- **Possible cover**: borderline against `review_feedback_queue/FILTER.md`, "Rare, self-correcting glitches and
  imprecise diagnostics" (retained because `podman commit` is a multi-second window where any recipe delete hits
  `lock_podman_use` first, and `state.last_failure` persists durably if Delete later fails; unclear filter matches
  default to recording).
- **Provenance**: trailing code review (`9fd21953..714c95a7`, `containers-and-recipes/f1`).
