# Add host skips oversized built-snapshot check before confirmation and host registration

Reviewed commit: 73f95d5493754e46e50e5b40bb340789f10edbe7

## TLDR

If you shrink a Tensorlake recipe's disk size below the size of its already-built snapshot and then add a standalone
Tensorlake host from that recipe, Add host accepts the recipe, shows a normal confirmation (or skips straight through
when create-without-asking is enabled), and registers a new host row in Hosts before setup immediately fails because the
snapshot is too large for the disk, leaving a failed host row pinned to the unusable disk size that you have to delete
manually.

## Details

Bucket: `other` (no billed Tensorlake sandbox is created because `ensure_snapshot` rejects the oversized snapshot before
`create_sandbox`; the impact is a misleading confirmation and a broken registered host row).

From the trailing review of `877308969e816e5997d2d477b59a18ad4520edbd..2698b7e7f6220b0c295c14e140a5323af50df4fc` (run
`6399f1d0-c88e-45fb-b6fe-0f8a27bfd02a`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Standalone Add host paths omit `source_refusal` before confirmation and `register_tensorlake_host`

Reviewer record `env-create-consent/f1` (finding, log line 1); location:
`crates/farhelm-helm/src/provisioning/tensorlake_add.rs:860-935`.

- Reviewed commit: `73f95d5493754e46e50e5b40bb340789f10edbe7`
- Suggested bucket: `other`
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: Partial/possible cover in unlanded `plans/queue/recipe-maintenance.md`, which plans flagging the disk
  mismatch before creation in Add host UI under `R-QRKZW`/`R-1Q83D` and `R-Y8CT1`, but does not explicitly name
  `probe_tensorlake_owned` or `start_tensorlake_add` refusing before `register_tensorlake_host` (keeping the finding for
  triage so the helm-side pre-registration guard is not silently dropped).
- Caveats: No billed Tensorlake sandbox is created because `ensure_snapshot` fails before `create_sandbox`.

In `crates/farhelm-helm/src/environment/build.rs:419-466`, `RecipeBuilds::creation_view` projects `CreationProposal` for
both `CreationOwnership::Session` and `CreationOwnership::Standalone` and computes `unavailable_reason` via
`state.source_refusal(&scope, "No snapshot yet")` (`crates/farhelm-helm/src/environment/recipes.rs:323-341`), which
refuses whenever `snapshot.disk_gb > scope.size?.disk_gb`. Yet none of the standalone Add host paths consult
`source_refusal`:

1. `crates/gui/farhelm-gui/src/hosts/add/tensorlake.rs:482-495` (`TensorlakeForm::recipe_refusal`) checks only
   `TENSORLAKE.creation_refusal(recipe)`, not `snapshot.disk_gb > recipe.size.disk_gb` or the `Standalone` proposal's
   `unavailable_reason`.
2. `crates/farhelm-helm/src/provisioning/tensorlake_add.rs:860-935` (`ProvisioningService::probe_tensorlake_owned`)
   loads `(mut recipe, state)` and builds `scope`, but never calls `state.source_refusal(&scope, ...)` before issuing a
   `TensorlakeProvisionable` offer whose steps promise to use the recipe snapshot.
3. `crates/farhelm-helm/src/provisioning/tensorlake_add.rs:1028-1120` (`ProvisioningService::start_tensorlake_add`)
   registers the new host row (`register_tensorlake_host`, line 1076) with the unusable `resources` without checking the
   current `state.snapshot` disk size.

Only after registration does background setup hit `builds.ensure_snapshot`
(`crates/farhelm-helm/src/tensorlake/build.rs:495-498`) and fail, leaving a registered host pinned to the unusable
`binding.resources` across reruns (`probe_tensorlake_owned:887-890`). By contrast, session launch
(`tensorlake_add.rs:429-431`) and agent launch (`agent_requests.rs:4851-4853`) both check
`saved.require_launch_source(&expected)` before registration.

How to verify: Inspect `crates/farhelm-helm/src/environment/build.rs:419-466`,
`crates/farhelm-helm/src/provisioning/tensorlake_add.rs:860-935,1028-1120`, and
`crates/gui/farhelm-gui/src/hosts/add/tensorlake.rs:482-495`.

Fix: Call `state.source_refusal(&scope, ...)` in `probe_tensorlake_owned` when `host.is_none()` (or
`!recorded_sandbox && !saved_prepared` and `scope.allow_build`), recheck `saved.source_refusal(&plan.scope, ...)` in
`start_tensorlake_add` before `register_tensorlake_host` (when `plan.host.is_none()`), and surface the `Standalone`
proposal's `unavailable_reason` in `TensorlakeForm::recipe_refusal` (or let the probe refusal display in Add host).

### Provenance

Trailing code review of `877308969e816e5997d2d477b59a18ad4520edbd..2698b7e7f6220b0c295c14e140a5323af50df4fc` (run
`6399f1d0-c88e-45fb-b6fe-0f8a27bfd02a`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `env-create-consent/f1` (finding), group `env-create-consent`, findings log line 1
