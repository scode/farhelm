# Container recipe errors, agent versions, and leftovers

## Project identity and checkout check

This plan targets the GitHub repository `scode/farhelm`. Run it from the nearest Git worktree or Jujutsu workspace
containing your working directory (a `.git` file counts as well as a `.git` directory; never fall back to an enclosing
checkout). Before doing anything else — and before creating or opening any log — confirm that at least one remote of
that nearest checkout points to `scode/farhelm` (comparing host, owner, and repository name across SSH or HTTPS URLs,
with or without `.git`). If it does not, stop immediately, write nothing, and report that this goal must be started from
a checkout of `scode/farhelm`.

Every repository path in this goal is relative to the root of the checkout the executing session runs in.

## Resume protocol

Immediately after confirming the checkout identity, load and follow the `agent-resumeable` skill using the plan's
working log: `log.md` in the directory printed by `cargo xtask records path plan/container-recipe-diagnostics` (never
create a log file beside the checkout, per `plans/.agents/outside-files.md`, "Files outside the repository").

If that `log.md` already exists, read it in full and cross-check it against reality (VCS state, open
`plan/container-recipe-diagnostics/*` PRs on GitHub, and any `## Decisions` section added to this plan) before resuming
where the previous session left off. If it does not exist, treat this as a fresh start.

## Execution mode

No-workhorse mode:

- Do not send any unit of your own decomposition to a weaker model or lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. If `scode-galaxy-brain` is
  already active when this session starts, treat this explicit no-workhorse selection as the instruction to stop it.
- Same-model sub-agents at your own effort are allowed when they help finish sooner without losing quality (using
  separate worktrees or Jujutsu workspaces if concurrent writers would otherwise collide, while you remain the sole
  owner of the `jjstack` stack and every PR).
- The required sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (resume check, cold reads,
  whole-stack spec-compliance review, and holistic user-facing text review) are exempt from any delegation ban, as is
  the per-PR review gate demanded below.
- Whenever a demanded model is unavailable as a native sub-agent type, launch it via `$scode-harness-shellout`.

## Goal and acceptance criteria

Improve diagnostics and visibility across experimental rootless Podman container recipes and leftover containers so
users can understand build failures, see how old a container image's agents are, and identify leftover containers before
deleting them.

This plan resolves four findings from the `user-experience-tweaks` effort:

1. **Missing custom container login user gives an actionable error and editor guidance**
   (`efforts/user-experience-tweaks/mistyped-container-user-gives-no-reason.md`):
   - Factor a private `script_output` helper out of `Podman::script_with_proxy`
     (`crates/farhelm-helm/src/environment/podman.rs`) that returns `anyhow::Result<CommandResult>` while preserving all
     typed SSH errors (`SessionLimitRefusal`, `PlaceStartupFailure`, `is_place_unverified`) and proxy-credential masking
     (`R-Q0BDK`). Have `script_with_proxy` call `script_output`.
   - In `Podman::login` (`crates/farhelm-helm/src/environment/podman/build.rs`), run `getent passwd -- <user>` through
     `script_output`. Treat the lookup as "no such user" **only** when
     `output.code == Some(2) && output.signal.is_none() && output.stdout.is_empty() && output.stderr.is_empty()`. Record
     a comment right at that translation explaining why no other layer (`sh`, `PRIVATE_SCRIPT`, `podman exec`, place
     check, SSH) produces that exact combination (`R-R73TB`).
   - On that exact missing-user condition, return one clear message usable across bases (without passing `RecipeBase`
     into `login`, since `BOOTSTRAP` creates/verifies `ubuntu` before `login` runs for Managed Ubuntu):
     `The image has no user named '<user>'. Container login user must be an account that already exists in the image.`
     (matching the field label **Container login user** in `crates/gui/farhelm-gui/src/settings/recipes/editor.rs`).
     Every other non-zero exit (including exit status `2` with non-empty stderr), signal, or invalid `getent` output
     keeps the ordinary step error. Ensure rendered text in the GUI remains escaped (`R-07RYQ`).
   - In `crates/farhelm-helm/src/environment/build.rs` (`place_view`), trim a trailing period from `reason` when
     formatting `"Rebuild failed: {reason}. New sessions use the previous image."` so a failure ending in a period (such
     as the missing-user message) never renders `".. New sessions"`.
   - In `crates/gui/farhelm-gui/src/settings/recipes/editor.rs`:
     - Select the `recipe-base-requirements` note (`Role::Note`) inside the existing exhaustive `match self.base`
       (instead of adding a `self.base == Base::ContainerImage` comparison, keeping `R-48XTJ` so any new base must
       choose its wording): for `Base::ContainerImage`, include the requirement that the **Container login user** must
       already exist in the image before the build runs; keep `REQUIREMENTS` unchanged for Tensorlake bases
       (`Base::Image` and `Base::Snapshot`), which have no **Container login user** field and must not mention one; and
       keep no requirements note for `Base::TensorlakeUbuntu`.
     - The **Container login user** field's hover tooltip may repeat that the account must already exist in the image.
     - Update the doc comment on `REQUIREMENTS` to cite `R-XSY62` rather than quoting the old requirement list.

2. **Failed container image builds and preparations name the failing step**
   (`efforts/user-experience-tweaks/container-build-failure-omits-step.md`):
   - Reuse `PodmanProgress::line` (`enter(progress, events, ...)` in
     `crates/farhelm-helm/src/environment/podman/build.rs`) so the failing step is named once in `prepare_images` rather
     than threading manual step strings through every call site:
     - Keep a clone of the `progress` sender in `prepare_images`. When `preparation_started` and `result` is `Err`, read
       the current step line from `progress`. If non-empty, wrap the primary error once as `"{step}: {error}"` using
       `anyhow::Error::context` (preserving typed `downcast_ref` lookups) **before** cleanup errors are appended.
     - Leave the error unwrapped for:
       - `is_place_unverified(error)` (prefix check),
       - `error.is::<crate::transport::SessionLimitRefusal>()`,
       - `error.is::<PlaceStartupFailure>()`,
       - recipe-deletion cancellation (give `check(cancel)` a small typed error or marker so `prepare_images` reliably
         leaves cancellation unwrapped),
       - the dedicated missing-user error from `Podman::login` (so it does not carry a redundant prefix or exceed
         concise copy),
       - refusals before `preparation_started` (when `progress.line` is still empty).
     - Add the missing `enter(...)` calls so every stage has an accurate, short step label (and update the comment on
       `failed_absence_check` in `crates/farhelm-helm/src/environment/podman_probe.rs`, since adding a step prefix
       before `failure_part` can slightly trim the middle of a command excerpt when cleanup also fails):
       - `enter(progress, events, "Checking the base image");` after `helper` returns in `software`, before `login`,
         `ready()`, and `prepare_user_manager`.
       - `enter(progress, events, "Saving the software image");` in `software` before `prepare()`, `scrub_boot_proxies`,
         `commit(..., "software")`, and `remove_container` (today the line still reads `"Installing Codex"` there, which
         would misattribute capture/scrub failures to Codex).
       - `enter(&progress, events, "Saving the prepared image");` in `prepare_images_owned` before `scrub_boot_proxies`,
         `commit(..., "prepared")`, and `remove_container`.
       - Existing `enter` calls cover `"Preparing the recipe's base image"` (including `managed_base` bootstrap,
         `managed-base` commit, and build-helper start), `"Installing recipe packages"`, `"Installing Claude Code"`,
         `"Installing Codex"`, and `"Preparing Farhelm's installation"` (including prepare-helper start,
         `prepare_user_manager`, `import_manager_proxies`, and `preparer.prepare`).
     - In `Podman::pull_base`, replace `self.require(..., ["pull", ...])` with `self.command(...)` plus
       `command_failure("downloading the base image failed", &output)` (matching `commit`'s `"image capture failed"`),
       only on the pull command itself — never apply that label to the refusal of a Farhelm-built base image.
   - In `crates/gui/farhelm-gui/src/settings/recipes/places.rs` (`image_line`), also omit the separate `refusal`
     (`unavailable_reason`) segment when `own` (a step-prefixed build failure) already ends with `refusal` (non-empty),
     so a host check failure during a named step does not repeat the same unavailability reason twice on the row while
     keeping the step name and leaving disabled **Rebuild** hover help bound to `unavailable_reason` (`R-S3PE0`). Update
     the comment above `refusal` in `image_line` to match.
   - Preserve all privacy and error contracts:
     - `proxy_directory` inside `scrub_boot_proxies` keeps `manager_read_failure`'s fixed wording. It may gain the short
       step prefix from `prepare_images` (`Saving the software image: ...` / `Saving the prepared image: ...`) but must
       never expose the command's status, stdout, or stderr (`R-Q0BDK`). Keep the `*-proxy-read` privacy assertions in
       `crates/farhelm-helm/src/environment/podman/failure_tests.rs`.
     - Session-container creation (`Podman::proxies`, `Podman::create`, `import_manager_proxies` when called for a
       session) keeps its current wording untouched.
     - `CreateRefused` remains typed for `helper`'s `downcast_ref` check, and proxy-credential masking (`R-Q0BDK`) stays
       untouched inside `script_output` / `script_with_proxy`.

3. **Container recipe rows show image build time, installed agent versions, and Rebuild's effect on agents**
   (`efforts/user-experience-tweaks/old-agent-versions-hidden-in-images.md`):
   - Extend `RecipePlaceDetails::Podman` in `crates/farhelm-proto/src/environment.rs` with optional
     `claude_version: Option<String>` and `codex_version: Option<String>` fields using
     `#[serde(default, skip_serializing_if = "Option::is_none")]` so existing wire payloads remain compatible.
   - Populate both fields in `RecipeBuilds::place_view` (`crates/farhelm-helm/src/environment/build.rs`) from
     `PodmanRecipeState::image` (`BuiltImage` already persists both fields in `state_json`).
   - Expose the image's agent versions to `crates/gui/farhelm-gui/src/settings/recipes/places.rs` through an exhaustive
     helper on `ProviderUi` in `crates/gui/farhelm-gui/src/environment_ui.rs` (keeping `R-48XTJ` / `AGENTS.md`, "Code
     rules").
   - In `places.rs` (`image_line`), follow the format `settings/recipes.rs` (`snapshot_status`) already uses for
     Tensorlake snapshots: show `Built <local stamp>` and each present saved version string (escaped via
     `HostText::from_host`, `R-07RYQ`, joined with `" · "` — the saved strings already name themselves, e.g.
     `"2.0.1 (Claude Code)"`, `"codex-cli 0.40.0"`, so no extra labels or parsing are needed; omit any version that is
     `None`), **even when `prepared_at` is also present**, keeping `Prepared <local stamp>` alongside them rather than
     replacing `Built` with `Prepared`. Do not abstract a shared renderer with `snapshot_status` (one builds `Words`,
     the other extends `HostSentence`). Update the comment in `image_line` that currently says the date before the
     changed-recipe warning is usually the preparation date.
   - Update Podman's `rebuild_help` in `crates/gui/farhelm-gui/src/environment_ui.rs` so hovering an enabled **Rebuild**
     explains that rebuilding updates Claude Code, Codex, and recipe packages on that host while existing containers
     keep their files. Keep the tooltip within short-help bounds (280 px wide, ≤8 lines, `R-AVV1M`), and keep disabled
     **Rebuild** hover help governed by `R-S3PE0`.

4. **Leftover containers show host, recipe, role, state, and creation time in both the list and Delete confirmation**
   (`efforts/user-experience-tweaks/leftover-container-delete-names-no-host.md`):
   - Extend `CONTAINER_INSPECTION` in `crates/farhelm-helm/src/environment/podman.rs` to request
     `"Created":{{json .Created}}`, parse the optional RFC 3339 timestamp with `chrono::DateTime::parse_from_rfc3339`
     into `created_at: Option<i64>` (Unix epoch seconds; treat missing or unparseable values as `None` so discovery
     never fails on a missing/unexpected format), and carry `recipe` (from non-empty `farhelm.recipe` label), `status`,
     and `created_at` through `OwnedEnvironment` (`crates/farhelm-helm/src/environment/mod.rs`) into
     `ContainerLeftoverView` (`crates/farhelm-proto/src/environment.rs`).
   - Add optional `recipe: Option<String>`, `status: Option<String>`, and `created_at: Option<i64>` (epoch seconds) to
     `ContainerLeftoverView`, all with `#[serde(default, skip_serializing_if = "Option::is_none")]`. Do **not** add
     `place_name` to the wire: every row already carries `place: Place`, and the GUI holds the pushed hosts collection
     (`R-H800G`).
   - Move `place_name(host: i64, ...)` from `crates/gui/farhelm-gui/src/settings/recipes/places.rs` into
     `crates/gui/farhelm-gui/src/hosts/identity.rs` taking `&App` (looking up the pushed `HostView`, formatting via
     `display_name` so the local host keeps its canonical spelling, and falling back to `"Removed host"`), and use it in
     both `places.rs` and `settings/containers.rs`.
   - Helper classification (`R-MSEN9`, `R-6CG5G`): treat a leftover row as a temporary image helper **only** when
     `row.host.is_none()` **and** its role and name match Farhelm's reserved helper name created by `Podman::helper`:
     `(row.role == "build" && row.name.starts_with("farhelm-build-")) || (row.role == "prepare" && row.name.starts_with("farhelm-prepare-"))`.
     Any other row — including a container with `row.host.is_some()`, an unrecognized role, or a `build`/`prepare`
     container with an ordinary name (such as a container the user started by hand from a Farhelm-built image, which
     inherits `farhelm.helm`, `farhelm.role`, and `farhelm.recipe`) — keeps the full session, process, file, and
     unpushed-change warning and the existing Delete tooltip, and its purpose reads `Session container` (for
     `role == "session"`) or `Container` (for non-helper `build`/`prepare` or unknown roles).
   - In `crates/gui/farhelm-gui/src/settings/containers.rs`:
     - Build the leftover's shared description (host name via `hosts::identity::place_name`, plain-word purpose
       `Session container` / `Image build helper` / `Image preparation helper` / `Container` with `for <recipe>` when
       `row.recipe` is present, mapped state: `running` → `Running`, `paused` → `Paused`, `exited` or `stopped` →
       `Stopped` per `R-0H0EZ`, `created` → `Created`, and escaped host text for any other value, and
       `Created <local stamp>` via `local_time::stamp` when `created_at` is present) through one helper so the row and
       Delete question cannot drift and escaping (`R-07RYQ`) is unified. Expose accessible text for the new detail line
       and question lines (`R-R6TZG`).
     - Render each leftover row as two lines (matching `settings/tensorlake_sandboxes.rs`): the container's escaped name
       on the first line, and the muted detail line underneath.
     - In the Delete confirmation (`Containers::ask`), repeat the container name, host name, plain-word purpose +
       recipe, last known state (explicitly calling it last known, since Refresh stays usable while the question is open
       and the container can change since listing), and creation time when available. Keep `.starts_on_cancel()`
       (`R-4PAGG`, `R-DNXMR`), update the inline comment in `Containers::ask` to:
       `// Deleting a container cannot be undone, so focus starts on Cancel (R-DNXMR, R-4PAGG).`, and update the module
       docs of `settings/containers.rs` to mention the added Delete details.
     - For confirmed temporary image helpers (under the strict reserved-name predicate above), replace the
       session/unpushed-changes warning with accurate temporary-helper wording (stating that this temporary container
       was used to build or prepare a recipe image, holds no user sessions or checkouts, and removing it cannot be
       undone) and adjust the row's Delete tooltip accordingly. Every other container keeps the full session, process,
       file, and unpushed-change warning and existing Delete tooltip.
     - Add `"R-MSEN9"` to `implements_rules` in `crates/gui/farhelm-gui/src/settings/containers/CONTRACT.md`.

5. **Bookkeeping, specs, and effort cleanup**:
   - In each PR that resolves a finding, delete that finding's file under `efforts/user-experience-tweaks/`, remove its
     bullet from `efforts/user-experience-tweaks/INDEX.md`, and update the area count in `INDEX.md`:
     - `efforts/user-experience-tweaks/mistyped-container-user-gives-no-reason.md`
     - `efforts/user-experience-tweaks/container-build-failure-omits-step.md`
     - `efforts/user-experience-tweaks/old-agent-versions-hidden-in-images.md`
     - `efforts/user-experience-tweaks/leftover-container-delete-names-no-host.md`
   - In the final code PR, remove the `TODO.md` entry assigned to `plans/queue/container-recipe-diagnostics.md`.
   - Leave `efforts/user-experience-tweaks.md` untouched (ordinary code plan: do not edit `Status:`, direction,
     decisions, `## Review of ...`, or add new TODOs; reassess the effort in the delivery report per
     `plans/.agents/planning.md`).
   - Do not edit user-facing docs pages under `website/src/content/docs/` or `scripts/docs-shots/` (`website/AGENTS.md`,
     "Regular changes do not edit docs pages"). Add a brief factual pointer note in `website/docs-notes.d/` in PR 2
     noting that `containerized-sessions.md` should mention that installed Claude Code and Codex versions wait for
     Rebuild alongside recipe edits (and that custom container images must already contain the configured login user),
     and that `settings.md` should reflect the host, recipe, purpose, state, and creation time shown for leftovers.

## Decisions already made

- **Scope:** Address exactly the four verified findings above. Drop out-of-scope polish (do not rename the "Containers
  not on this helm" heading, which is tracked separately, do not change how leftover deletion or refresh progress is
  drawn, and do not change Podman build caching or renewal semantics).
- **Execution mode:** No-workhorse mode.
- **Per-PR review gate:** Option 1 — a single fresh-context reviewer on `opus` at `high` effort with the general review
  charter below, before finishing each PR.
- **Product Council principles:** Keep changes focused, unambiguous, and grounded in existing UI and wire patterns.
- **Backward-compatible helm–GUI wire additions:** All new fields on `RecipePlaceDetails::Podman` and
  `ContainerLeftoverView` use `#[serde(default, skip_serializing_if = "Option::is_none")]`, and `ContainerLeftoverView`
  keeps `created_at` in Unix epoch seconds matching `RecipePlaceView` in the same file.
- **Host naming without wire duplication:** Reuse `hosts::identity::place_name` from pushed `HostView`s instead of
  adding `place_name` to `ContainerLeftoverView`.
- **Single-point step naming:** Reuse `PodmanProgress::line` via `enter(...)` in `prepare_images` plus `pull_base`'s
  pull-command error rather than threading manual step names through every script call.
- **Safe helper classification:** Require `row.host.is_none()` plus `farhelm-build-` / `farhelm-prepare-` reserved name
  prefixes before treating a leftover as a temporary helper, so hand-started containers inheriting image labels keep the
  full destructive warning (`R-MSEN9`, `R-6CG5G`).

## Implementation outline and requirement sources

### Requirement sources

- **User request and triage decisions:** The four findings from `efforts/user-experience-tweaks/` listed above, grouped
  into one focused plan, keeping scope strictly to those four issues.
- **Binding repository constraints:**
  - `AGENTS.md`, "Code rules" and `INTERNALS.md` `R-48XTJ`: all per-provider wording and detail extraction live in
    exhaustive homes (`crates/gui/farhelm-gui/src/environment_ui.rs` and `crates/farhelm-helm/src/environment/`); never
    compare individual providers or add wildcard arms in shared code.
  - `INTERNALS.md` `R-R73TB`: translate `getent`'s exit status only by case-by-case reasoning recorded at the
    translation site.
  - `CONTRACT/security.md` `R-07RYQ` (and `R-7KPFS`, `R-BHA03`, `R-N9C6S`, `R-95RYK`, `R-TRNS6`): every host-, recipe-,
    or Podman-supplied string shown in the GUI is rendered via `HostText::from_host` inside `HostSentence`, accessible
    names and hover help included.
  - `CONTRACT/destructive-consent.md` `R-MSEN9`, `R-T55JR` and `CONTRACT/keyboard-focus.md` `R-4PAGG`, `R-YNKQ8`,
    `R-R6TZG`: leftover Delete authorizes only what its prompt showed, never misclassifies a container that could hold
    user work as a temporary helper, starts on Cancel, and exposes new text to assistive technology.
  - `crates/farhelm-helm/src/environment/INTERNALS.md` `R-Q0BDK`, `R-6CG5G`, `R-VK9Z3`, `R-QXJ36`: failed Podman
    commands keep bounded, control-escaped stderr and status with proxy credentials masked, verified-place/typed SSH
    errors untouched, manager-environment reads showing neither stream, helper names keeping their `farhelm-build-` /
    `farhelm-prepare-` prefixes, and capture order/boot proxy scrubbing preserved.
  - `CONTRACT/environments-containers.md` `R-DNXMR`, `R-DBW0W`, `R-TV9YX`, `R-6ECXQ`, `R-0YRVA`, `R-0H0EZ`;
    `CONTRACT/environments-recipes.md` `R-XSY62`, `R-7Y32C`, `R-1Q83D`, `R-S3PE0`, `R-S9FHB`;
    `crates/farhelm-helm/src/environment/CONTRACT.md` `R-Y8CT1`; `crates/farhelm-helm/src/environment/INTERNALS.md`
    `R-QZZZ4`.
  - `.agents/spec-compliance-review.md`, "Short UI operations": preserve existing modal/busy guards; introduce no new
    unapproved overlap.
  - `AGENTS.md`, "Conventional Commits", "Changelog fragments", and "Tests and validation" (`.agents/test-evidence.md`
    and `.agents/validation.md`).
- **Planner-proposed implementation choices:**
  - Wrap build/preparation failures once in `prepare_images` from `PodmanProgress::line`, adding the three missing
    `enter(...)` calls and `pull_base`'s pull-command error, and factor `script_output` only so `Podman::login` can
    inspect `CommandResult` directly for `R-R73TB`.
  - Reuse `BuiltImage`'s already-persisted `claude_version` and `codex_version` fields rather than adding new storage or
    migrations.
  - Reuse `hosts::identity::place_name` across `places.rs` and `containers.rs`, reuse `settings/tensorlake_sandboxes.rs`
    as the two-line row and Delete-prompt layout model, share one description builder between leftover row and Delete
    question, and use `chrono::DateTime::parse_from_rfc3339` (already a `farhelm-helm` dependency) for Podman's
    `{{json .Created}}`.

### Planned PR stack (3 PRs)

1. **PR 1 (`plan/container-recipe-diagnostics/01-build-step-and-login-errors`):**
   - Factor private `script_output` out of `Podman::script_with_proxy` in
     `crates/farhelm-helm/src/environment/podman.rs` (preserving typed SSH errors and proxy masking).
   - In `crates/farhelm-helm/src/environment/podman/build.rs`:
     - Update `Podman::login` to inspect `script_output` for
       `output.code == Some(2) && output.signal.is_none() && output.stdout.is_empty() && output.stderr.is_empty()`,
       document the cross-layer reasoning (`R-R73TB`), and return the unified missing-user error naming **Container
       login user**. Keep every other exit/signal/stderr on the ordinary step error path.
     - Add `enter(progress, events, "Checking the base image")`, `enter(progress, events, "Saving the software image")`,
       and `enter(&progress, events, "Saving the prepared image")` at the missing stage boundaries; update `pull_base`'s
       pull command to use `command` + `command_failure("downloading the base image failed", &output)` (leaving the
       Farhelm-built base refusal untouched).
     - Wrap build/preparation failures once in `prepare_images` from `progress.borrow().line` before cleanup errors are
       joined, skipping `is_place_unverified`, `SessionLimitRefusal`, `PlaceStartupFailure`, cancellation, and the
       missing-user error. Keep `proxy_directory`'s `manager_read_failure` free of status/stdout/stderr (`R-Q0BDK`).
   - Update the comment on `failed_absence_check` in `crates/farhelm-helm/src/environment/podman_probe.rs` so it
     reflects that a step prefix added before `failure_part` can trim a few characters from the middle when cleanup also
     fails.
   - In `crates/farhelm-helm/src/environment/build.rs` (`place_view`), trim a trailing `.` from `reason` in
     `"Rebuild failed: {reason}. New sessions use the previous image."` so failures ending in a period do not double the
     period.
   - In `crates/gui/farhelm-gui/src/settings/recipes/places.rs` (`image_line`), also omit the separate `refusal`
     (`unavailable_reason`) segment when `own` already ends with a non-empty `refusal`, update the comment above
     `refusal` to match, and extend `an_unavailable_place_explains_its_disabled_rebuild` in
     `crates/gui/farhelm-gui/src/settings/recipe_place_tests.rs` with
     `"reason": "Installing Codex: Podman is not installed"` and `"unavailable_reason": "Podman is not installed"`
     asserting the reason appears once with the step name preserved.
   - In `crates/gui/farhelm-gui/src/settings/recipes/editor.rs`, select the `recipe-base-requirements` note inside the
     existing exhaustive `match self.base` (`R-48XTJ`) so `Base::ContainerImage` includes the existing-login-user
     requirement while `Base::Image` and `Base::Snapshot` keep `REQUIREMENTS` unchanged, optionally repeat it in
     **Container login user**'s tooltip, and update `REQUIREMENTS`'s doc comment to cite `R-XSY62` rather than quoting
     the old list.
   - Update `CONTRACT/environments-recipes.md` (`R-XSY62` + `enforced_by`), `CONTRACT/environments-containers.md`
     (`R-6ECXQ` + `enforced_by`), and `crates/farhelm-helm/src/environment/INTERNALS.md` (`R-QZZZ4`, `R-Q0BDK`) using
     the exact texts in `## Spec compliance`, `### Must change`.
   - Update `crates/farhelm-helm/src/environment/podman/failure_tests.rs` (including asserting step names on ordinary
     phases, keeping `*-proxy-read` privacy assertions and verifying they start with their `"Saving ..."` step with no
     injected status or stream text, adding an SSH drop case during a named step, and updating
     `rebuild_keeps_the_status_and_escaped_log_tail`), add unit tests for `login` with exit 2 + empty stderr vs exit 2 +
     non-empty stderr, step-named failures across every stage (including helper start, `pull_base`,
     `import_manager_proxies`, and image capture), and test both base variants of the requirements note in
     `each_base_card_shows_its_fields_and_keeps_every_bases_text`
     (`crates/gui/farhelm-gui/src/settings/recipe_editor_tests.rs`). Check if any recipe-editor golden scene changes and
     update it if needed.
   - Remove `efforts/user-experience-tweaks/mistyped-container-user-gives-no-reason.md`,
     `efforts/user-experience-tweaks/container-build-failure-omits-step.md`, and their `INDEX.md` entries (updating the
     area count); add a changelog fragment under `releasing/changelog.d/`.

2. **PR 2 (`plan/container-recipe-diagnostics/02-container-image-agent-versions`):**
   - Add optional `claude_version` and `codex_version` to `RecipePlaceDetails::Podman` in
     `crates/farhelm-proto/src/environment.rs`, project them in `RecipeBuilds::place_view`
     (`crates/farhelm-helm/src/environment/build.rs`), and update `example_place` in
     `crates/farhelm-helm/src/environment/recipes.rs` plus affected literal constructors in tests/goldens.
   - Expose agent versions via an exhaustive `ProviderUi` helper in `crates/gui/farhelm-gui/src/environment_ui.rs` and
     update Podman's `rebuild_help` to explain that rebuilding updates Claude Code, Codex, and recipe packages on that
     host while existing containers keep their files (within `R-AVV1M` bounds).
   - Update `image_line` in `crates/gui/farhelm-gui/src/settings/recipes/places.rs` to show `Built <stamp>` and each
     recorded agent version (escaped via `HostText::from_host`, joined with `" · "` like `snapshot_status`) alongside
     `Prepared <stamp>` when both exist, and update the stale comment above `recipe_change`.
   - Update `CONTRACT/environments-recipes.md` (`R-7Y32C` + `enforced_by`) and
     `crates/farhelm-helm/src/environment/CONTRACT.md` (`R-Y8CT1` + `enforced_by`) using the exact texts in
     `## Spec compliance`, `### Must change`.
   - Add helm projection tests (`podman/tests.rs` / `ui_channel_tests.rs`) and GUI tests (`recipe_place_tests.rs`,
     covering simultaneous `built_at` + `prepared_at`, a single recorded version, no recorded versions, and `R-07RYQ`
     escaping).
   - Update the `settings-recipes-places` golden fixture in `crates/gui/farhelm-gui/src/goldens/settings.rs` to include
     `built_at`, `prepared_at`, and agent versions on a container row, and refresh `tests/goldens.txt` via
     `scripts/check-gui-goldens.py --update` and `scripts/gui-goldens.py publish`.
   - Remove `efforts/user-experience-tweaks/old-agent-versions-hidden-in-images.md` and its `INDEX.md` entry (updating
     the area count); add a changelog fragment under `releasing/changelog.d/` and a brief factual pointer note in
     `website/docs-notes.d/` noting that installed agents also wait for Rebuild (and noting the custom-base login-user
     requirement and added Settings → Containers leftover details for the next docs refresh).

3. **PR 3 (`plan/container-recipe-diagnostics/03-leftover-container-details`):**
   - Add optional `recipe`, `status`, and `created_at` (epoch seconds) to `ContainerLeftoverView` in
     `crates/farhelm-proto/src/environment.rs`, extend `OwnedEnvironment` (`crates/farhelm-helm/src/environment/mod.rs`
     and `crates/farhelm-helm/src/tensorlake/hosts.rs`), and extend `CONTAINER_INSPECTION`, `Podman::inspect`,
     `Podman::list_owned`, and `Podman::leftovers` in `crates/farhelm-helm/src/environment/podman.rs`.
   - Move `place_name` from `crates/gui/farhelm-gui/src/settings/recipes/places.rs` to
     `crates/gui/farhelm-gui/src/hosts/identity.rs` taking `&App`, and call it from both `places.rs` and
     `settings/containers.rs`.
   - Update `crates/gui/farhelm-gui/src/settings/containers.rs` (`leftover_row`, `ask`, and module docs, backed by one
     shared description helper) to render host name, plain-word purpose + recipe, mapped state (`running` → `Running`,
     `paused` → `Paused`, `exited` / `stopped` → `Stopped`, `created` → `Created`, else escaped host text), and creation
     time on both the row and the Delete confirmation (calling the state last known in the prompt), escape all
     host/Podman values (`R-07RYQ`), expose accessible names (`R-R6TZG`), keep `.starts_on_cancel()` with the updated
     comment, and apply temporary-helper wording strictly when `row.host.is_none()` and the role/name match
     `farhelm-build-` or `farhelm-prepare-` (`R-MSEN9`, `R-6CG5G`).
   - Update `CONTRACT/environments-containers.md` (`R-DNXMR` + `enforced_by`) and
     `crates/farhelm-helm/src/environment/INTERNALS.md` (`R-6CG5G`) using the exact texts in `## Spec compliance`,
     `### Must change`, and add `"R-MSEN9"` to `implements_rules` in
     `crates/gui/farhelm-gui/src/settings/containers/CONTRACT.md`.
   - Add helm tests (`podman/tests.rs`) and GUI tests (`containers_tests.rs`, covering session containers, `exited`
     state → `Stopped`, `farhelm-build-` / `farhelm-prepare-` helpers with `host: None`, a `build` helper with
     `host: Some(...)` keeping the full warning, a `role: "build"` container with an ordinary name keeping the full
     warning and `Container` purpose, removed-host fallback, escaping, and Delete prompt text).
   - Update the `settings-containers-question` golden in `crates/gui/farhelm-gui/src/goldens/settings.rs` and
     `crates/gui/farhelm-gui/tests/goldens.txt` via `scripts/check-gui-goldens.py --update` and
     `scripts/gui-goldens.py publish`.
   - Remove `efforts/user-experience-tweaks/leftover-container-delete-names-no-host.md`, its `INDEX.md` entry (updating
     the area count), and the `TODO.md` entry for this plan; add a changelog fragment under `releasing/changelog.d/`.

### Validation approach

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, and `.agents/validation.md` (`## Finishing work`
and only the applicable check entries) — choose targeted checks that add real evidence rather than mechanically running
the full suite, and run slow builds/tests on boats or the SSH test worker when the maintainer's settings assign them:

- Targeted unit/GUI tests in `farhelm-proto`, `farhelm-helm` (`environment::podman` and `ui_channel`), and `farhelm-gui`
  (`settings::recipe_editor_tests`, `settings::recipe_place_tests`, `settings::containers_tests`) through
  `python3 scripts/record-test-run.py`.
- `python3 -B scripts/spec-for check`, `python3 -B scripts/todo-picker.py check`,
  `python3 releasing/check-changelog.py format`, `dprint check`, `python -B scripts/check-test-sleeps.py` (when Rust
  tests change), and `scripts/check-gui-goldens.py` for the affected Settings golden scenes (`settings-recipes-places`,
  `settings-containers-question`, and any affected editor scene).

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, adding a new database migration,
changing Podman build caching or renewal semantics, introducing a new background probe, or generalizing a mechanism the
outline did not plan), run a fresh-context review at your own model and effort with this exact charter:

> Identify where this plan does more than the user needs, and where it duplicates a mechanism the repository already
> has. For each substantial new mechanism, explain which requirement makes it necessary and whether an existing facility
> or narrower supported behavior would suffice. Where the plan builds something that does substantially the same job as
> an existing mechanism, say whether that mechanism could be reused as it stands or generalized to serve both uses, or
> whether keeping them separate is better because sharing would blur two different contracts, and what generalizing
> would cost; never propose generalizing beyond the uses the plan actually has. Weigh the two against each other: a plan
> is not simpler for copying a mechanism, and not better for generalizing one nobody else needs. Propose the smallest
> coherent design that avoids needless duplication. Challenge planner-authored requirements; identify any simplification
> that would change an explicit user requirement or repository constraint, and mark any reuse-versus-duplication choice
> that is a close judgment call rather than clear-cut. Report concrete findings and alternatives, or say no unnecessary
> complexity or duplication was found. Do not manufacture objections, add safeguards to justify an unnecessary
> subsystem, or add abstraction to justify a generalization. Write findings to the supplied private file; change no
> product files or VCS state.

Supply the original goal, settled decisions, outline, current diff, proposed departure, and the simpler alternative
ruled out. Repeated corrective reviews on the same component also trigger reassessment before another repair round. Any
same-model sub-agent you launch receives bounded units within this outline and reports discovered out-of-outline
dependencies at its return rather than inventing them.

## PR discipline

- Build a linear stack of draft PRs using the `jjstack` skill on top of the step-6 base (`main@origin`, or this plan's
  own open PRs when resuming; never rebase onto `main@origin` mid-stack or before delivery, per
  `plans/.agents/executing.md`, "Executing one plan", steps 6, 8, and 11).
- Use bookmarks `plan/container-recipe-diagnostics/01-<short-name>`,
  `plan/container-recipe-diagnostics/02-<short-name>`, and `plan/container-recipe-diagnostics/03-<short-name>`.
- Keep every PR a draft; never mark a PR ready and never merge.
- Restructure an earlier PR in this stack rather than stacking a fixup PR on top.
- Never edit `plans/`.
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments" for every PR.

## Review gate

- **Per-PR code review (explicit demand):** Before finishing each PR, launch a single fresh-context reviewer on `opus`
  at `high` effort (natively if available, otherwise via `$scode-harness-shellout`). Supply the checkout root (filled in
  at run time), the commit range or bookmark to review, the private findings file in your scratch directory,
  `.agents/test-authoring.md` verbatim when tests or fixtures changed, and this complete charter:
  - Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against
    this goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and
    whether a simpler shape would), and idiomatic Rust/GPUI code.
  - Report findings to the named file, most severe first, with file path, quoted code, what is wrong, and the smallest
    fix. Edit nothing and touch no VCS state.
  - Address every finding in the owning PR before moving on.
- **Whole-stack spec-compliance review (step 11):** Never commission a spec-compliance review per PR at step 8. Once the
  whole stack meets the done criterion, run one whole-stack spec-compliance review over `<stack-base>..<stack-tip>` per
  `plans/.agents/executing.md`, "Executing one plan", step 11.
- **Holistic user-facing text review (step 11):** Because this stack adds and modifies user-visible in-app wording
  (build errors, recipe editor help, recipe place lines, Rebuild tooltip, and Settings → Containers rows and Delete
  prompt — including details like `Paused` vs `Suspended` on a leftover with a host row and `"Created · Created <time>"`
  phrasing), run one holistic user-facing text review over `<stack-base>..<stack-tip>` after the step-11 spec-compliance
  review per `.agents/user-facing-text-review.md` (hard-coded to `gemini-4-neon` at `high` effort via Antigravity; never
  per PR at step 8), fold accepted wording fixes into their owning PRs, and update any affected tests/goldens.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog to monitor
memory and disk for the rest of the run:

- **Paths and thresholds:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath` at
  run time. Put the status file at `farhelm-plan-container-recipe-diagnostics-watchdog.json` in the parent directory of
  the executing checkout (derived per `scode-build-goal`, "Placing the files"; never inside the
  `plan/container-recipe-diagnostics` record directory, per `plans/.agents/outside-files.md`). Pass `--path` for: the
  executing checkout root (added at run time), the user's home directory, `/tmp`, the directory holding the status file,
  the executing session's scratch directory (added at run time), and any worktree or build directory created on another
  filesystem (restart the sampler with it added). Sample every 60 seconds using the script's default alert thresholds.
- **Verification first:** Once per session, before starting the real monitors, prove the mechanism on throwaway status
  files in scratch with `--interval 5` (`--synthetic-alert` delivers `ALERT`; killing the sampler via its status-file
  `pid` reports an exit; `--stall-after 2` with an observer armed first delivers `STALE` within two intervals), then
  stop the throwaway runs.
- **Harness wiring:**
  - **Claude Code:** Run `watchdog observe --status <file>` under one `Monitor` tool and
    `watchdog sample --status <file> --path <dir>...` under a second `Monitor` (both at the 30-minute maximum timeout),
    observer first, keeping both in step whenever either is restarted or re-armed, then run
    `watchdog check --status <file>`.
  - **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first and then `watchdog sample ...` as two
    separate runs via `skillette-codex-wake-on-exit`, then run `watchdog check --status <file>`. On an observer exit 10,
    acknowledge it and arm a fresh observer; on `STALE`, also stop the hung sampler via `wake-on-exit stop`, inspect its
    `stdout.log`, and re-arm both.
  - **Fallback:** If the harness has neither mechanism or verification fails, log that fact, run the sampler as a plain
    background process, and run `watchdog check --status <file>` before every new workload launch and at natural
    boundaries (never poll on a timer or lengthen the interval). Missing `deno` is a dead monitor: pause launches until
    it is installed.
- **Acting and lifecycle:** An `ALERT`/`WORSE` or failing `check` pauses new launches until owned worktrees/caches or
  the responsible delegate are cleaned up and `check` passes again (or record a blocker if nothing owned can free
  enough). A `STALE`, `ERROR`, or monitor exit pauses new launches until monitoring is restored and `check` passes.
  Record handles, paths, and mechanism in `log.md`, reconcile any fresh existing heartbeat on resume before starting new
  monitors, and stop owned monitors when done.

## Decision logging and unattended fallback

Log every non-trivial implementation choice in `log.md` with a scannable `DECISION` label and the alternatives
considered.

Follow `plans/AGENTS.md`, "Unattended means no questions": never ask the maintainer anything in conversation — no
question tool prompts, no optional next-step menus, no waiting for confirmation. Settle routine implementation forks
within this plan's scope and log them as `DECISION`. If you encounter a genuine product decision, material scope change,
weakened guarantee, or an unlisted spec rule change that qualifies under `.agents/spec-compliance-review.md`, "Rules
that need the maintainer", block via `plans/.agents/executing.md`, "Executing one plan", step 10 (`queue block`). Record
things to know and possible follow-ups in the delivery report.

## Dependencies

None.

## Done criterion

The goal is complete when:

- Every PR in the linear draft stack exists on GitHub and has passed its `opus` `high` per-PR review gate.
- All four kept findings are removed from `efforts/user-experience-tweaks/` and
  `efforts/user-experience-tweaks/INDEX.md` (with updated area count), and the `TODO.md` entry for this plan is removed
  in the last code PR.
- Required targeted validations, `spec-for check`, `todo-picker.py check`, `check-changelog.py format`, GUI golden
  checks/updates, step-11 whole-stack spec-compliance review, and step-11 holistic user-facing text review are complete.
- Any `## Decisions` entries added to this plan are satisfied.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

Routing commands used at planning:

- `python3 -B scripts/spec-for crates/farhelm-proto/src/environment.rs crates/farhelm-helm/src/environment/mod.rs crates/farhelm-helm/src/environment/podman.rs crates/farhelm-helm/src/environment/podman/build.rs crates/farhelm-helm/src/environment/build.rs crates/farhelm-helm/src/environment/recipes.rs crates/farhelm-helm/src/tensorlake/hosts.rs crates/gui/farhelm-gui/src/environment_ui.rs crates/gui/farhelm-gui/src/hosts/identity.rs crates/gui/farhelm-gui/src/settings/containers.rs crates/gui/farhelm-gui/src/settings/containers/CONTRACT.md crates/gui/farhelm-gui/src/settings/recipes/editor.rs crates/gui/farhelm-gui/src/settings/recipes/places.rs crates/gui/farhelm-gui/src/goldens/settings.rs CONTRACT/environments-containers.md CONTRACT/environments-recipes.md crates/farhelm-helm/src/environment/CONTRACT.md crates/farhelm-helm/src/environment/INTERNALS.md`
- `python3 -B scripts/spec-for --part environments-containers`
- `python3 -B scripts/spec-for --part environments-recipes`
- `python3 -B scripts/spec-for --part destructive-consent`

### Must honor

- `CONTRACT/global.md` `R-0GZCQ`, `R-BN9KY`: Every failed operation surfaces a concrete, actionable error; host and
  agent text stays untrusted and escaped, bounded error evidence is kept, and secret redaction holds.
- `INTERNALS.md` `R-48XTJ` and `crates/farhelm-helm/src/environment/CONTRACT.md` `R-0GR9Q`, `R-H9ZJQ`, `R-C2J4H`:
  Per-provider wording and detail extraction stay in exhaustive homes (`environment_ui.rs`, `environment/`); no provider
  comparisons or wildcard arms in shared code.
- `INTERNALS.md` `R-R73TB`: Translate `getent`'s exit status only by case-by-case reasoning recorded at the translation
  site in `Podman::login`.
- `crates/INTERNALS.md` `R-07KG1`, `R-8F135`: The GUI learns these facts only over the helm's existing typed interfaces.
- `crates/farhelm-proto/CONTRACT.md` `R-GHG95`, `R-5MTN3`, `R-NKEZ1`, `R-WVPRC`: New helm–GUI wire fields are optional
  and defaulted on tolerant types; pushed types stay defined once in `farhelm-proto`; `changed_since_built` keeps its
  meaning; place details travel in the one per-place projection.
- `CONTRACT/security.md` `R-07RYQ` and `components/CONTRACT.md` `R-7KPFS`, `R-BHA03`, `R-N9C6S`, `R-95RYK`, `R-TRNS6`:
  Every host-, recipe-, or Podman-supplied string rendered in the GUI (including installed agent versions, host names,
  container names, recipe names, unknown states/roles, and build error text) is typed, escaped via
  `HostText::from_host`, and joined through `HostSentence`, accessible names and hover help included.
- `CONTRACT/destructive-consent.md` `R-MSEN9`, `R-T55JR`: Leftover container Delete authorizes only what its on-screen
  prompt said and never drops the session/unpushed-work warning for any container that could hold user work.
- `CONTRACT/keyboard-focus.md` `R-4PAGG`, `R-YNKQ8`, `R-R6TZG`: Leftover Delete starts focus on Cancel, and new status,
  warning, and question text reaches assistive technology.
- `components/CONTRACT.md` `R-SAQ39`, `R-Z07QC`, `R-J6PT4`: All timestamps use the viewer's local time via
  `local_time::stamp`.
- `store/CONTRACT.md` `R-H800G`, `R-7P3DR` and `layers/CONTRACT.md` `R-AVV1M`, `R-4J7VJ`: No second copy of pushed host
  names; busy buttons keep focus; short hover help fits 280 px × 8 lines and every control keeps hover help.
- `CONTRACT/environments-containers.md` `R-DBW0W`, `R-TV9YX`, `R-0Z07M`, `R-0H0EZ`, `R-CNX5B`, `R-0YRVA`, `R-Y88XN`,
  `R-YQE0R`, `R-W0PQ8`, `R-APDPJ`, `R-778KG`, `R-G5AX6`, `R-8A4M7`: Ownership label checks, concurrent 20-second bounded
  listing, host-row deletion, calling a stopped container `Stopped` (never `Suspended`), 24-hour preparation renewal,
  Rebuild replacement semantics, joining, pulling, proxy scrubbing, image cleanup, fixed launch-progress wording, and
  container host checks remain intact.
- `CONTRACT/environments-recipes.md` `R-1927H`, `R-JGP9G`, `R-S3PE0`, `R-1Q83D`, `R-S9FHB`, `R-M1AFN`, `R-88WM4`,
  `R-H6N07`, `R-VZESP`, `R-F17SX`, `R-3PHWN`: Recipe place visibility, disabled Rebuild hover help, out-of-date recipe
  warnings, container-image-only login user field, install help, base support, recipe-name references, and editor
  layout/leave/focus behavior remain intact.
- `CONTRACT/notifications-notices.md` `R-W070H`: Failed agent launch notices still say why the launch failed.
- `crates/farhelm-helm/src/environment/CONTRACT.md` `R-88QNM`, `R-8N111`, `R-A7P8K`, `R-9W3V3`, `R-TXBF3`, `R-0NTQR`,
  `R-FXS85`, `R-R00XY`: Place failure storage, fleet feed bumps, host reply bounds, host-row leftover Delete routing, no
  startup leftover cleanup, failed-launch lead text, capture ownership, and freshness rules remain intact.
- `crates/farhelm-helm/src/environment/INTERNALS.md` `R-Q0BDK`, `R-6CG5G`, `R-VK9Z3`, `R-QXJ36`, `R-M94MJ`, `R-PZCF1`,
  `R-F96FM`, `R-XAA0M`, `R-JC4FD`, `R-JG8M4`, `R-ABRRK`, `R-96JHS`, `R-G7968` and
  `crates/farhelm-helm/src/client/CONTRACT.md` `R-3WMEJ`: Manager-environment reads show neither stream, proxy
  credentials stay masked, errors stay bounded, helper names carry their reserved prefixes and helm tag, capture order
  and boot proxy scrubbing stay intact, unverified-place / startup-output / session-limit / `CreateRefused` errors keep
  their meaning and wording, and leftover rechecks and Rebuild helper/image retirement remain intact.
- `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` `R-CYFE7`, `R-DT3YT`: The Delete question freezes the shown row's
  facts and acts on the pressed row.

### Must change

All edits below are routine feature-level or module updates that follow directly from the kept findings (none weakens a
security, consent, or cross-cutting principle under `.agents/spec-compliance-review.md`, "Rules that need the
maintainer"):

1. **`R-XSY62`** (`CONTRACT/environments-recipes.md`, PR 1) — _follows directly from kept finding
   `mistyped-container-user-gives-no-reason`_:
   - Current summary:
     `A custom base must run systemd as init, allow passwordless sudo, be Ubuntu or Debian with apt and include bash, curl and git; the build checks these first.`
   - Proposed summary:
     `A custom base must run systemd as init, allow passwordless sudo, be Ubuntu or Debian with apt, include bash, curl and git, and (for a custom container image) already contain the configured login user; the build checks these first.`
   - Proposed detail (replacing the current paragraph):
     > Beyond R-3DFEJ (a snapshot build checks for systemd init first): the custom-base note in the editor lists the
     > full set of requirements (systemd as init, passwordless sudo, Ubuntu or Debian with apt, bash, curl and git). For
     > a container image it also says that the login user must already exist in the image. The build checks all of them
     > first and stops naming the missing requirement. For a missing login user it names the account and points to
     > **Container login user** in the recipe.
   - Add the new Podman missing-user test to `enforced_by`.

2. **`R-QZZZ4`** (`crates/farhelm-helm/src/environment/INTERNALS.md`, PR 1) — _follows directly from kept finding
   `mistyped-container-user-gives-no-reason`_:
   - Current summary:
     `A custom container image supplies its reference and login user and must meet the same readiness contract.`
   - Proposed summary:
     `A custom container image supplies its reference and a login user that already exists in it (R-XSY62), and must meet the same readiness contract.`

3. **`R-6ECXQ`** (`CONTRACT/environments-containers.md`, PR 1) — _follows directly from kept findings
   `container-build-failure-omits-step` and `mistyped-container-user-gives-no-reason`_:
   - Current summary:
     `Container software and prepared images are kept per recipe and container host; the first launch builds what is missing and ensures a fresh prepared image.`
   - Proposed summary:
     `Container software and prepared images are kept per recipe and container host; the first launch builds what is missing and ensures a fresh prepared image. When a build or preparation step fails, the failure names the step (exceptions in detail).`
   - Proposed detail addition:
     > The recorded failure names the step that failed (for example downloading the base image, checking its
     > requirements, installing packages, Claude Code or Codex, saving the image, or preparing Farhelm's installation)
     > beside the error detail. A missing login user is reported as in R-XSY62. Refusals before work starts and
     > cancellation keep their own words without a step. An error about reaching or verifying the container host
     > (including an SSH session limit or remote shell startup output) keeps its own explanation and may appear with or
     > without a step.
   - Add the new step-name failure test to `enforced_by`.

4. **`R-Q0BDK`** (`crates/farhelm-helm/src/environment/INTERNALS.md`, PR 1) — _follows directly from kept findings
   `container-build-failure-omits-step` and `mistyped-container-user-gives-no-reason`; leaves every privacy and masking
   boundary intact_:
   - Summary unchanged.
   - Proposed detail addition (at the end of detail):
     > An image build or preparation failure puts the failed step's name before the status and stderr, with the
     > exceptions in R-6ECXQ. Failures to verify the place, session limits, shell startup output and manager-environment
     > reads keep their own fixed explanation, with or without the step's name before it. A manager-environment read
     > still shows neither its status nor either stream. When the login lookup finds no such account (`getent` exits 2
     > with no error output), the message names the missing account instead of the status.

5. **`R-7Y32C`** (`CONTRACT/environments-recipes.md`, PR 2) — _follows directly from kept finding
   `old-agent-versions-hidden-in-images`_:
   - Current summary ends:
     `each with build status, readiness, any reason it is unavailable and the applicable build action (R-S3PE0, R-M56KF, R-VBYPY).`
   - Proposed summary addition (appended):
     `A container host's row also shows when its software image was built and the agent versions recorded for it, beside any preparation time.`
   - Proposed detail addition:
     > A container host's preparation is renewed without reinstalling the agents, so its row keeps the software image's
     > build time and its recorded Claude Code and Codex versions beside the preparation time. A version that was not
     > recorded is left out. When Rebuild is available, its help says that it also updates Claude Code, Codex and the
     > recipe's packages (R-S3PE0 covers a disabled Rebuild).
   - Add the new recipe-place row test (build time, preparation time, and agent versions) to `enforced_by`.

6. **`R-Y8CT1`** (`crates/farhelm-helm/src/environment/CONTRACT.md`, PR 2) — _follows directly from kept finding
   `old-agent-versions-hidden-in-images`_:
   - Summary unchanged.
   - Proposed detail addition (at the end of the first detail paragraph):
     > A container host's build time and agent versions describe its recorded software image, which the next preparation
     > starts from. After a failed or interrupted preparation, the prepared image can still come from an older one.
   - Add the new projection test to `enforced_by`.

7. **`R-DNXMR`** (`CONTRACT/environments-containers.md`, PR 3) — _follows directly from kept finding
   `leftover-container-delete-names-no-host` (which explicitly asks to leave the unpushed-work warning out for a build
   helper, while keeping confirmed Delete, Cancel focus, and the full warning for every container that could hold user
   work)_:
   - Current summary opening (up to `The list names the container hosts it did not ask.`):
     `Settings → Containers shows probe status per host and a refreshable **Containers not on this helm** list with confirmed Delete and retryable failure; an error reading the list names a container host that failed.`
   - Proposed summary opening (replacing that opening sentence while keeping
     `The list names the container hosts it did not ask.` onward unchanged):
     > Settings → Containers shows probe status per host and a refreshable **Containers not on this helm** list with
     > confirmed Delete and retryable failure. Each listed container shows its container host, recipe, purpose, last
     > known state and creation time where known. Its Delete question repeats them and starts on Cancel. For an image
     > build or preparation helper without a host row and with Farhelm's reserved helper name, the question describes a
     > temporary helper instead of warning about sessions and unpushed changes. An error reading the list names a
     > container host that failed.
   - Proposed detail (inserting as a new second paragraph):
     > Each listed container shows the name of its container host, its recipe when labelled, what it was for in plain
     > words (session container, image build helper, image preparation helper, or container), its last known state and
     > its creation time when available. The Delete question repeats what the row showed and calls the state last known,
     > since the container can have changed since the listing. It starts on Cancel. A build or preparation helper
     > without a host row and with Farhelm's reserved helper name holds no sessions or checkouts, so its question says
     > that instead of warning about sessions and unpushed changes. Every other container keeps the full warning.
   - Add the new row and question tests to `enforced_by`.

8. **`R-6CG5G`** (`crates/farhelm-helm/src/environment/INTERNALS.md`, PR 3) — _documents the existing helper container
   name prefix invariant now relied on by Settings → Containers (`R-DNXMR`)_:
   - Summary unchanged.
   - Current detail:
     `Beyond R-DBW0W (the reserved ownership labels are this helm's farhelm.helm=<tag> with a farhelm.role of session, build or prepare): session and helper container names and every owned image tag carry the helm tag.`
   - Proposed detail addition (at the end of detail):
     > Image helper container names start with `farhelm-build-` or `farhelm-prepare-`, matching their role. Settings →
     > Containers uses the name with the role to recognize a temporary helper (R-DNXMR), so changing the format changes
     > that check too.

9. **Manifest update** (`crates/gui/farhelm-gui/src/settings/containers/CONTRACT.md`, PR 3) — _manifest honesty_:
   - Add `"R-MSEN9"` to `implements_rules`:
     `implements_rules = ["R-QXVGM","R-07RYQ","R-AHFM9","R-G9KB0","R-MXNY1","R-MSEN9"]`.

### Concern checklist

- **`R-3BX7G` (supervisor wire):** No — only helm–GUI JSON payloads (`RecipePlaceDetails::Podman`,
  `ContainerLeftoverView`) gain optional `#[serde(default)]` fields; no helm–supervisor message or `PROTOCOL_VERSION`
  changes.
- **`R-6D400` (terminal and agent host wire):** No — neither `terminal-host` nor `agent-host` is touched.
- **`R-RDJKN` (release site and web):** No — nothing fetched from `get.farhelm.io` or `farhelm.io`, and no feedback
  endpoint change.
- **`R-ZM4W8` (persisted state):** No — no database schema, table, `state_json` layout, or stored default changes
  (`BuiltImage` already persists `built_at`, `claude_version`, and `codex_version`).
- **`R-QMPWJ` (running sessions):** No — running sessions and resumed conversations are unaffected.
- **`R-C5698` (installer and updater layout):** No — installer, updater, Mac bundle, and release site are untouched.
- **Older/newer component compatibility:** Yes — opened `crates/farhelm-proto/src/gui_api/CONTRACT.md` and
  `crates/farhelm-helm/src/environment/CONTRACT.md` (`R-Y8CT1`). Every added field on `RecipePlaceDetails::Podman` and
  `ContainerLeftoverView` is optional with `#[serde(default, skip_serializing_if = "Option::is_none")]`; no supervisor
  wire message or persisted schema changes. GUI goldens (`settings-recipes-places` in PR 2,
  `settings-containers-question` in PR 3, and any affected editor scene in PR 1) update alongside the UI.
- **Restart survival / running session after update:** No — `BuiltImage` already persists timestamps and versions;
  leftovers are queried live from Podman.
- **Installer/updater/Mac bundle/release site:** No.
- **Agent CLI surface / terminal visibility:** No — no command, flag, or parsed output changes (a failed container
  launch reason that reaches an agent gains only the step name).
- **Outbound connection, credential flow, trust decision, or destructive action:** Yes — opened
  `CONTRACT/destructive-consent.md` (`R-MSEN9`), `CONTRACT/keyboard-focus.md` (`R-4PAGG`),
  `CONTRACT/environments-containers.md` (`R-DNXMR`, `R-DBW0W`), `CONTRACT/security.md` (`R-07RYQ`), and
  `crates/farhelm-helm/src/environment/INTERNALS.md` (`R-Q0BDK`, `R-6CG5G`). Leftover Delete confirmation is
  strengthened with host, recipe, purpose, last known state, and creation time, stays Cancel-focused, scopes temporary
  helper copy strictly to `row.host.is_none()` with `farhelm-build-` / `farhelm-prepare-` reserved helper names so
  hand-started containers inheriting image labels keep the full warning, escapes all host/Podman values, keeps
  manager-environment reads free of stdout/stderr/status, and preserves proxy-credential masking in build errors.
- **Per-harness or per-provider branch outside `AGENTS.md`, "Code rules" homes:** No — all provider-specific UI wording
  and detail extraction stay inside exhaustive `ProviderUi` methods in `crates/gui/farhelm-gui/src/environment_ui.rs`
  and `crates/farhelm-helm/src/environment/`.
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):** No new UI action or overlap
  machinery is introduced. Container Rebuild is long-running (minutes, pushed asynchronously); Settings → Containers
  Refresh and Delete already stay busy and block overlapping Refresh/Delete during the bounded host round trip
  (`R-TV9YX`); recipe editor Save/Delete already lock the editor while in flight.

### Execution-time review

Run the single whole-stack spec-compliance review once after the stack meets the done criterion per
`plans/.agents/executing.md`, "Executing one plan", step 11 (never per PR at step 8), and apply
`.agents/spec-compliance-review.md`, "Repeating a review" to any follow-up edits. Any unlisted rule change discovered
during execution that qualifies under `.agents/spec-compliance-review.md`, "Rules that need the maintainer" is a block
(step 10). Verified local text and spec corrections do not restart ordinary code review, scope reassessment, or
unaffected runtime checks.

## Release note

No release note needed.
