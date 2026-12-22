# Add host Continue auto-submits skipped Tensorlake creation without checking displayed size

Reviewed commit: 73f95d5493754e46e50e5b40bb340789f10edbe7

## TLDR

When "Create Tensorlake sandboxes without asking" is enabled, pressing Continue in Add host → Tensorlake sandbox
immediately submits the probed creation plan without asking, even if the recipe's CPU, memory, or disk size changed
after the form showed the recipe summary. Because neither Continue nor the probe-settlement handler checks the probed
size against what was displayed, a concurrent recipe edit can silently create a larger billed sandbox than Add host
showed (borderline `highest`/`high`).

## Details

Bucket: `highest` (borderline `highest`/`high`, recorded in the higher bucket under the unattended bucketing rule in
`review_feedback_queue/.agents/trailing-review.md`, "Unattended by default"). What keeps it in `highest`: when
`create_without_asking` turns Continue into a direct-send control, this is an `R-DT3YT`/`R-TS3VJ` live-state bypass on a
billed creation skip path that can create a much larger billed sandbox than the form displayed. What would move it down
to `high`: it requires "Create Tensorlake sandboxes without asking" to be enabled plus a concurrent recipe edit during
the dirty-redraw or probe window, and no user data or credentials are lost.

From the trailing review of `877308969e816e5997d2d477b59a18ad4520edbd..2698b7e7f6220b0c295c14e140a5323af50df4fc` (run
`6399f1d0-c88e-45fb-b6fe-0f8a27bfd02a`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### `TensorlakeForm::planned` submits `SetupConsent::Skipped` without comparing `plan.creation.resources`

Reviewer record `env-create-consent/f5` (finding, log line 5); location:
`crates/gui/farhelm-gui/src/hosts/add/tensorlake.rs:430-460`.

- Reviewed commit: `73f95d5493754e46e50e5b40bb340789f10edbe7`
- Suggested bucket: `highest` (borderline `highest`/`high`)
- Confidence: `confirmed`
- Proposed drop: `none`
- Possible cover: `R-2BNDN` and `R-F21VA` require rechecking `skip_authorized` on the helm and offer, but neither
  explicitly accepts auto-submitting a different machine size than the Add host form displayed
- Caveats: When `create_without_asking` is off, `planned` opens the confirmation dialog displaying
  `plan.creation.resources`, so the user sees the probed size before clicking Create sandbox.

In `crates/gui/farhelm-gui/src/hosts/add/tensorlake.rs:547-552,633-638`, `TensorlakeForm::fields` displays
`settings::recipe_summary(recipe)` beneath the Recipe select, showing the chosen recipe's CPU, memory, and disk size
(`R-QRKZW`). In `TensorlakeForm::proceed` (`tensorlake.rs:368-413`), pressing Continue sends `POST /api/hosts/probe`
with `{ kind: "tensorlake", name, recipe }` without recording the displayed `RecipeSize` from the pressed frame.

In `TensorlakeForm::planned` (`tensorlake.rs:430-460`), when
`let skips = account.create_without_asking && plan.skip_authorized;` is true, Add host closes and immediately calls
`setup::submit_plan(offer, Some(SetupConsent::Skipped), window, cx)` without comparing `plan.creation.resources` against
the size displayed in the form. If the recipe is edited to a larger size right before Continue runs (dirty-frame redraw,
`R-TS3VJ`) or while `POST /api/hosts/probe` is in flight, `probe_tensorlake_owned` probes the live larger recipe and
returns `skip_authorized = true`, and `TensorlakeForm::planned` auto-submits and bills the larger sandbox with no
confirmation dialog.

How to verify: Inspect `crates/gui/farhelm-gui/src/hosts/add/tensorlake.rs:368-462,547-552,633-638` and
`crates/farhelm-helm/src/provisioning/tensorlake_add.rs:774-960,1028-1055`.

Fix: Snapshot the displayed recipe's `RecipeSize` from the presented frame (via `ShownAction` on Continue) and, in
`TensorlakeForm::planned`, if `skips` is true but `plan.creation.resources` differs from the displayed size, open the
confirmation dialog instead of auto-submitting so the user sees and confirms the updated size.

### Provenance

Trailing code review of `877308969e816e5997d2d477b59a18ad4520edbd..2698b7e7f6220b0c295c14e140a5323af50df4fc` (run
`6399f1d0-c88e-45fb-b6fe-0f8a27bfd02a`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `env-create-consent/f5` (finding), group `env-create-consent`, findings log line 5
