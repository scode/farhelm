# Add progress feedback and plain-language diagnostics for container and sandbox settings

**Executor effort:** Medium — six focused usability fixes split across three small draft PRs spanning helm Podman recipe
cleanup, Settings Containers/Tensorlake/Recipes progress and failure times, and missing-recipe labels in the launcher
and template editor, with targeted unit/GUI tests, six routine spec updates, and golden checks.

## Dependencies

This plan runs
`(after container-recipe-diagnostics.md, sandbox-environment-errors.md, settings-and-ntfy-ux.md, launcher-recents-and-waits.md, shared-control-feedback.md, environment-provider-diagnostics.md, shared-menu-keyboard-nav.md)`.
Wait for all seven plans to land on `main` first:

- `container-recipe-diagnostics.md` modifies `crates/farhelm-helm/src/environment/podman/build.rs`,
  `crates/gui/farhelm-gui/src/settings/containers.rs`, and `CONTRACT/environments-containers.md` (`R-DNXMR`).
- `sandbox-environment-errors.md` modifies `crates/gui/farhelm-gui/src/settings/containers.rs`,
  `crates/gui/farhelm-gui/src/settings/recipes.rs`, and `crates/gui/farhelm-gui/src/settings/recipes/prepared.rs`.
- `settings-and-ntfy-ux.md` modifies `crates/gui/farhelm-gui/src/settings/recipes.rs`.
- `launcher-recents-and-waits.md` modifies `crates/gui/farhelm-gui/src/launcher/destination_rows.rs` to pass `Recipes`
  into `build_placement_controls`, which item 6 below relies on directly.
- `shared-control-feedback.md` modifies `crates/gui/farhelm-gui/src/components/select.rs`.
- `environment-provider-diagnostics.md` modifies `crates/farhelm-helm/src/environment/podman/build.rs`,
  `crates/gui/farhelm-gui/src/settings/recipes.rs`, `crates/gui/farhelm-gui/src/settings/recipes/prepared.rs`, and
  `CONTRACT/environments-recipes.md` (`R-1927H`, `R-P2A7C`).
- `shared-menu-keyboard-nav.md` modifies `crates/gui/farhelm-gui/src/components/select.rs` and
  `crates/gui/farhelm-gui/src/components/tests/select.rs`.

## Project identity and checkout check

This goal targets the GitHub repository `scode/farhelm`. Run it from the nearest Git worktree or Jujutsu workspace
containing your working directory (a `.git` file counts as well as a `.git` directory; never fall back to an enclosing
checkout). Before doing anything else — and before starting the resume protocol or writing any log — verify that at
least one remote of that nearest checkout points to `scode/farhelm` (comparing host, owner, and repository name across
SSH or HTTPS URLs, with or without `.git`). If it does not, stop immediately, write nothing, and report that this goal
must be started from a checkout of `scode/farhelm`.

Every repository path in this goal is relative to the root of the checkout the executing session runs in.

## Resume protocol

Right after verifying checkout identity and claiming the plan per `plans/.agents/executing.md`, "Executing one plan",
resolve the plan's record directory with `cargo xtask records path plan/container-and-sandbox-settings-ux`
(`plans/.agents/outside-files.md`, "Files outside the repository"; never create a working log beside the checkout).
Invoke the `agent-resumeable` skill on `log.md` inside that resolved record directory:

- If `log.md` already exists, read it in full and reconcile it against reality (VCS state, open
  `plan/container-and-sandbox-settings-ux/*` PRs on GitHub, and any `## Decisions` section added to this goal file) per
  `plans/.agents/executing.md`, "Executing one plan", step 7, before resuming where the previous session left off.
- If `log.md` does not exist, treat this as a fresh start.

## Execution mode

Run this goal in explicit **no-workhorse mode**:

- Do not send any unit of your own decomposition to a weaker model or lower effort than your own.
- Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at any point. Because no-workhorse mode
  is explicitly chosen here, if `scode-galaxy-brain` is already active when this session starts, treat this goal as the
  express instruction to stop it.
- Same-model sub-agents at your own effort are allowed when they help finish sooner without losing quality (run
  concurrent writers in separate worktrees or Jujutsu workspaces and merge results back; you remain the sole owner of
  the `jjstack` stack and every PR).
- The required planning-system sub-agents listed in `plans/AGENTS.md`, "Sub-agents this file requires" (the resume
  check, cold reads of Blocked questions and delivery reports, the whole-stack spec-compliance review, and the final
  holistic user-facing text review) plus the per-PR review gate and scope reassessment review below are exempt from any
  delegation ban and are never routed through `scode-galaxy-brain`.
- Launch sub-agents natively where available, or via `$scode-harness-shellout` when a demanded model is unavailable as a
  native sub-agent type.

## Goal and acceptance criteria

Improve progress feedback and plain-language diagnostics across container and sandbox recipe cleanup, Settings →
Containers, Settings → Tensorlake, Settings → Recipes, and the launcher/template editor across six verified findings
from the User experience tweaks effort (`efforts/user-experience-tweaks.md`):

1. **Refused recipe Delete names container hosts by display name and lists blocking containers
   (`recipe-delete-names-host-by-number.md`):**
   - In `crates/farhelm-helm/src/environment/podman/build.rs`:
     - Update `retire_images_unlocked` to query Podman with `--no-trunc` and `--format '{{.ID}} {{.Names}}'` (using a
       space separator rather than `\t`, matching `list_owned`'s `--no-trunc` usage) when checking `ancestor={id}`
       containers. Parse each line into `(id, name)`, check each ID with `canonical`, deduplicate by canonical container
       ID across retired images, and return the collected blocking containers (`retire_images` ignores the returned
       list).
     - In `clean_images`, resolve a container host's display name **lazily only when a place fails**, reading
       `self.0.store.list_hosts().await` at most once per `clean_images` call and formatting via
       `HostRow::display_name()` (which uses the host's alias when set, `"this machine"` for the local host, and never
       exposes an SSH destination behind an alias per `R-SD8RV` and `R-PBV73`). If the host row is no longer present,
       use `"a removed container host"`. If `list_hosts()` itself fails (for example due to an unrelated corrupt
       registry row), keep the original cleanup error and fall back to `"a container host"` — a display-name lookup must
       never stop or replace a cleanup (`R-KHSX4`, `R-5TAAM`). Apply this display-name lookup to **every** failure
       recorded in `clean_images`, never formatting `"container host {place}"` with a numeric host ID, and keep
       `"container host"` in the prefix (`"container host <display_name>: ..."`, `"a removed container host: ..."`, or
       `"a container host: ..."`) so every refusal still identifies the provider (`R-GR406`, `R-G6YCY`).
     - When `state.needs_cleanup()` still holds after `retire_images_unlocked`, list Podman's container names (falling
       back to the container ID if a name is empty), deduplicated and bounded cleanly (for example, up to 5 names plus
       `and N more`), in the refusal
       (`"owned images are still in use by <names>; delete their containers before deleting the recipe"`), keeping
       `shown_failure(...)` wrapping the per-host and combined messages (`R-Q0BDK`, `R-07RYQ`). Do **not** add a
       host-row/cached-session matching branch here: recipe Delete already refuses up front when any host row names the
       recipe (`R-S8BCN`, `R-M101V`, `R-5ZPB9`), and rechecks at the final check (`R-CXHEN`), so containers still using
       images during `clean_images` are normally leftovers, another helm's containers, or the user's own containers with
       no host entry on this helm.

2. **Leftover container Delete shows progress on the row (`leftover-delete-shows-no-progress.md`):**
   - In `crates/gui/farhelm-gui/src/settings/containers.rs`, replace `deleting: bool` with
     `deleting: Option<(Place, String)>` recording the `(place, id)` of the leftover container currently being deleted
     (keeping `self.deleting = None` when `send_unordered` does not send).
   - In `leftover_row`, when `self.deleting.as_ref() == Some(&(row.place, row.id.clone()))`, label that row's busy
     button `"Deleting…"` (keeping `.busy(self.deleting.is_some())` so focus stays on the confirmed button per
     `R-7P3DR`, and keeping its accessible name `"Deleting…"` and busy/unavailable state exposed to assistive technology
     per `R-R6TZG`). Keep other rows' Delete buttons and both Refresh buttons busy without adding a duplicate status
     line, a live-region announcement, or special busy tooltips on other rows (matching
     `settings/tensorlake_sandboxes.rs`'s single-button `"Cleaning up…"` pattern and preserving
     `container-recipe-diagnostics.md`'s two-line row height).

3. **Leftover container Refresh shows reading progress, last-checked time, and a local Refresh button
   (`leftover-refresh-gives-no-sign.md`):**
   - Follow `crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs` (`R-DNXMR`, `R-NQXPW`, `R-R0GSG`):
     - Track `checked_at: Option<i64>` in `Containers`, populated via `age::seconds(ticker::wall_now(cx))` when a
       listing succeeds (and cleared to `None` when a Delete clears `self.leftovers` to `None`).
     - Show `"Checking…"` (`Role::Status`, `aria_label`) in the **Containers not on this helm** card on **every** read
       while `self.checking` is true (using `"Checking…"` consistently on both first and subsequent reads, keeping
       previously listed rows or an earlier error visible underneath during subsequent refreshes, matching
       `tensorlake_sandboxes.rs`).
     - When `!self.checking`, `self.leftovers` is `Some(listed)` with `listed.containers.is_empty()`,
       `not_asked.is_empty()`, and `self.leftover_error.is_none()`, show `"None found · checked HH:MM"` in the viewer's
       local time using `local_time::clock(at, local_time::zone(cx))` when `self.checked_at` is `Some(at)` (falling back
       to `"None found"` when the wall clock is unavailable).
     - Add a compact **Refresh** button (`"containers-leftovers-refresh"`) beside the **Containers not on this helm**
       heading (`card::heading`), wired identically to `"containers-refresh"` (`self.refresh(cx)`,
       `.busy(self.deleting.is_some() || self.checking)`, same hover help per `R-KJ5VF`). Keep
       `self.refresh_focus.refresh` on `"containers-refresh"` beside **Container hosts** so all existing focus-recovery
       rules (`R-DNXMR`) continue to move focus to the **Refresh** beside **Container hosts**.

4. **Leftover sandbox Delete shows progress on the row (`leftover-sandbox-delete-shows-no-progress.md`):**
   - In `crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs`, replace `deleting: bool` with
     `deleting: Option<String>` recording the sandbox `id` currently being deleted (keeping `self.deleting = None` when
     `send_unordered` does not send).
   - In `Sandboxes::row`, when `row.cleanup == Some(OrphanCleanup::Running)`, keep `"Cleaning up…"`, keep
     `.disabled(true)`, and let focus move to Refresh (`R-JGA4K`, `R-F17SX`) even while `self.deleting` matches that row
     (a concurrent read such as `follow_fleet` can report `Running` while the Delete request is still in flight).
   - Otherwise, when `self.deleting.as_deref() == Some(row.id.as_str())`, label that row's busy button `"Deleting…"`
     (keeping `.busy(self.deleting.is_some())` per `R-7P3DR` so focus stays on the confirmed button, with accessible
     name `"Deleting…"` and busy/unavailable state exposed per `R-R6TZG`, while other rows' Delete/Retry cleanup buttons
     and Refresh stay busy, without adding a duplicate status line or live announcement).

5. **Failed preparation and snapshot build lines show when they failed (`old-preparation-failure-shows-no-time.md`):**
   - In `crates/gui/farhelm-gui/src/settings/recipes/prepared.rs`:
     - Lift the Ready arm's "`<age>` ago, else `local_time::minute`" formatting into one shared helper or closure in
       `prepared_status`, and use it with `PrepareView::Failed { step, message, at }` to format
       `"Preparation failed {when} while {} ({}): "` before the failure message (preserving
       `sandbox-environment-errors.md`'s multi-line failure rendering and `tries_again` suffix).
     - Update `prepared::shows_age` to return `true` for `PrepareView::Failed { .. }` so Settings → Recipes holds the
       30-second ticker clock while a failed preparation is shown and keeps its relative age fresh (`R-B47CD`,
       `R-P2A7C`).
   - In `crates/gui/farhelm-gui/src/settings/recipes.rs`:
     - In `snapshot_status`, use the existing `at` timestamp on `BuildView::Failed { step, message, at }` formatted with
       `local_time::minute(*at, zone)` (matching `"Snapshot built {}"` above it and working identically in Settings →
       Recipes and the launcher's New sandbox without adding a ticker clock to the launcher):
       `"Snapshot build failed {} while {} ({}): "`.

6. **Missing retained recipe names the missing recipe in the launcher and template editor without misreporting loading
   or unreadable catalogs (`missing-recipe-shown-without-name.md`):**
   - In `crates/gui/farhelm-gui/src/components/select.rs`, widen `Select::retained` to
     `pub fn retained(mut self, label: impl Into<Line>, help: HoverHelp) -> Self` (storing
     `retained: Option<(Line, HoverHelp)>` and building the retained `SelectOption` directly from `Line`), keeping
     untrusted recipe names escaped and direction-isolated (`R-07RYQ`, `R-7KPFS`, `R-BHA03`, `R-N9C6S`, `R-95RYK`)
     without duplicating a second `retained_sentence` builder. Existing callers passing `&'static str`, `String`, or
     `SharedString` continue to convert into `Line` unchanged.
   - In `crates/gui/farhelm-gui/src/launcher/destination_rows.rs` (`build_placement_controls`, which takes `Recipes`
     after `launcher-recents-and-waits.md`):
     - Only when the catalog is `Recipes::Listed(_)` and `chosen_help.is_none()` (and `!target.recipe().is_empty()`),
       build the retained label as `<recipe> (unavailable)` via `HostSentence` + `HostText::from_host(target.recipe())`
       (matching Add host's `<name> (unavailable)` convention) with hover help `HoverHelp::sentence` saying
       `"Recipe <recipe> is no longer in Settings. Choose another recipe or create it again in Settings → Recipes."`,
       pass both via `Select::retained`, and use that hover help on the closed `Select`.
     - When `recipes` is `Recipes::Loading` (and `!target.recipe().is_empty()`), pass the escaped recipe name alone (via
       `HostSentence` + `HostText::from_host(target.recipe())`) with loading help (`LOADING_RECIPES`) to
       `Select::retained` and the closed `Select` — never claim the recipe is unavailable or deleted while loading
       (`R-2D97P`, `R-RHA5A`).
     - When `recipes` is `Recipes::Unreadable(error)` (and `!target.recipe().is_empty()`), pass the escaped recipe name
       alone with `HoverHelp::sentence` saying `"Couldn't load recipes: "` + escaped `error` to `Select::retained` and
       the closed `Select` — never claim the recipe was deleted when the catalog could not be read (`R-2D97P`,
       `R-RHA5A`).
   - Update stale `"Unavailable recipe (retained)"` example comments in
     `crates/gui/farhelm-gui/src/components/select.rs`, `crates/gui/farhelm-gui/src/components/tests/select.rs`, and
     `crates/gui/farhelm-gui/src/launcher/entry_tests.rs`.
   - Update existing assertions and add loading/unreadable catalog tests in
     `crates/gui/farhelm-gui/src/launcher/entry_tests.rs` and `crates/gui/farhelm-gui/src/templates/editor_tests.rs`.

7. **Effort bookkeeping, TODO removal, and fences:**
   - Remove each resolved finding file under `efforts/user-experience-tweaks/` and its bullet from
     `efforts/user-experience-tweaks/INDEX.md` (updating the area count) in the PR that resolves it:
     - PR 1: `recipe-delete-names-host-by-number.md`
     - PR 2: `leftover-delete-shows-no-progress.md`, `leftover-refresh-gives-no-sign.md`,
       `leftover-sandbox-delete-shows-no-progress.md`, `old-preparation-failure-shows-no-time.md`
     - PR 3: `missing-recipe-shown-without-name.md`
   - Remove this plan's entry from `TODO.md` in the final code PR (PR 3).
   - Leave `efforts/user-experience-tweaks.md` untouched (ordinary code plan: leave `Status:`, direction, existing
     decisions, `## Review of container-and-sandbox-settings-ux`, and any new TODOs to plan review; reassess the effort
     in the delivery report per `plans/.agents/planning.md`, "Planning: "plan to implement <TODO items>"").
   - Do not edit user-facing docs pages under `website/src/content/docs/` or screenshot specs under
     `scripts/docs-shots/` (`website/AGENTS.md`, "Regular changes do not edit docs pages"). Add a brief factual pointer
     note under `website/docs-notes.d/` only if a non-obvious nuance would otherwise be missed from the diff and
     `CONTRACT/`.

## Decisions already made

- **Scope:** Resolve exactly the six verified findings above. Three other originally assigned findings
  (`recipe-delete-shows-no-progress`, `container-host-reason-cut-off`, `resume-help-says-already-starting`) are already
  fixed on `main` (commit `5a91396c1` / PR #7008). Two findings are excluded for maintainer decision:
  `tensorlake-setup-omits-tl-instructions` (external links and docs-page updates) and
  `container-host-advice-names-missing-refresh` (expanding the maintainer-confirmed closed list of messages that get
  Settings buttons in `R-9BKQW` / `R-F64VS`).
- **No wire or schema changes:** Every required datum already exists (`HostRow::display_name`, `PrepareView::Failed.at`,
  `BuildView::Failed.at`, `LaunchTarget::recipe`). Do not bump protocols or add wire fields.
- **Keep `"container host"` in `clean_images` errors and look up host names lazily:** Prefixing with
  `"container host <display_name>: ..."`, `"a removed container host: ..."`, or `"a container host: ..."` replaces the
  opaque numeric ID while keeping provider identification intact (`R-GR406`, `R-G6YCY`), and lazy lookup ensures an
  unreadable host row never blocks cleanup (`R-KHSX4`, `R-5TAAM`). List Podman's container names (bounded) rather than
  adding an unreachable host-row/session-title branch (`R-S8BCN`, `R-5ZPB9`).
- **Single `"Deleting…"` label on the confirmed row's busy button:** Show `"Deleting…"` on the confirmed row's busy
  button alone (keeping `R-7P3DR` focus and `R-R6TZG` accessible name/busy state), matching
  `settings/tensorlake_sandboxes.rs`'s `"Cleaning up…"` pattern without adding a duplicate row line, a live
  announcement, an attempt counter, or extra tooltips on other buttons. In `settings/tensorlake_sandboxes.rs`,
  `OrphanCleanup::Running` keeps `"Cleaning up…"`, stays disabled, and moves focus to Refresh (`R-JGA4K`, `R-F17SX`).
- **Two Refresh buttons in Settings → Containers share state (`R-KJ5VF`):** Adding a compact **Refresh** button beside
  **Containers not on this helm** (`"containers-leftovers-refresh"`) lets users looking at leftovers find Refresh
  immediately, calls the same `self.refresh(cx)`, shares `self.deleting.is_some() || self.checking` and hover help,
  while `self.refresh_focus.refresh` remains on `"containers-refresh"` beside **Container hosts** so all existing
  focus-recovery rules (`R-DNXMR`) hold cleanly. Use `"Checking…"` consistently on every read.
- **Failure timestamp format matches each surface's existing convention:** `prepared_status`
  (`settings/recipes/prepared.rs`) already uses relative age (`"<age> ago"`, falling back to `local_time::minute`) with
  a 30-second ticker (`shows_age`), so `PrepareView::Failed` shares that helper and sets `shows_age` true.
  `snapshot_status` (`settings/recipes.rs`) already uses `local_time::minute` for `"Snapshot built <minute>"` and is
  shared with the launcher's New sandbox (which holds no 30-second clock), so `BuildView::Failed` uses
  `local_time::minute` too.
- **Widen `Select::retained` to `impl Into<Line>` and check `Recipes` state:** Widening `Select::retained` avoids a
  second builder while keeping untrusted recipe names escaped and direction-isolated (`R-07RYQ`, `R-BHA03`), and
  checking `Recipes::Listed` vs `Recipes::Loading` / `Recipes::Unreadable` prevents falsely calling a recipe deleted
  while the catalog is loading or unreadable (`R-2D97P`, `R-RHA5A`).
- **Execution mode and review gate:** Explicit no-workhorse mode; Option 4 per-PR review gate — single fresh-context
  reviewer on `gpt-6.3-astra` at `medium` reasoning effort with the general review charter (no skill), launched natively
  if available or via `$scode-harness-shellout`; scope reassessment and the step-11 whole-stack spec-compliance review
  run at the executing session's own model and effort; one holistic user-facing text review (`gemini-4-neon` at `high`
  effort via Antigravity) at step 11.

## Implementation outline and requirement sources

### Requirement sources

- **User request and effort findings:** The six kept findings under `efforts/user-experience-tweaks/` listed in Goal and
  acceptance criteria, within the scope boundaries of `efforts/user-experience-tweaks.md`.
- **Binding repository constraints:**
  - `CONTRACT/global.md` (`R-0GZCQ`, `R-BN9KY`, `R-KJ5VF`) and `INTERNALS.md` (`R-48XTJ`).
  - `CONTRACT/security.md` (`R-07RYQ`) and `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-7KPFS`, `R-BHA03`,
    `R-V21EK`, `R-N9C6S`, `R-95RYK`, `R-SAQ39`, `R-ZXHK1`).
  - `CONTRACT/environments-containers.md` (`R-DNXMR`, `R-TV9YX`, `R-8A4M7`),
    `crates/farhelm-helm/src/environment/CONTRACT.md` (`R-GR406`, `R-0GR9Q`, `R-H9ZJQ`, `R-S8BCN`, `R-5ZPB9`), and
    `crates/farhelm-helm/src/environment/INTERNALS.md` (`R-Q0BDK`, `R-KHSX4`, `R-5TAAM`, `R-14XRN`, `R-CXHEN`).
  - `CONTRACT/environments-recipes.md` (`R-G6YCY`, `R-1927H`, `R-P2A7C`, `R-VSMGA`, `R-B47CD`, `R-BVTTT`, `R-NQXPW`,
    `R-R0GSG`, `R-JGA4K`, `R-F17SX`, `R-M101V`) and `crates/gui/farhelm-gui/src/settings/tensorlake/CONTRACT.md`
    (`R-VB603`, `R-J1A8Q`).
  - `CONTRACT/launcher-flow.md` (`R-2D97P`, `R-RHA5A`, `R-JWW47`, `R-B0KFE`), `CONTRACT/settings-and-preferences.md`
    (`R-NR1D5`, `R-56SP9`, `R-818J3`), `CONTRACT/keyboard-focus.md` (`R-R6TZG`, `R-DK175`, `R-8E0C9`),
    `crates/gui/farhelm-gui/src/store/CONTRACT.md` (`R-7P3DR`), `CONTRACT/hosts-connection.md` (`R-SD8RV`), and
    `crates/farhelm-helm/src/manager/CONTRACT.md` (`R-PBV73`, `R-FP9RZ`).
  - `.agents/spec-compliance-review.md`, "Short UI operations"; `website/AGENTS.md`, "Regular changes do not edit docs
    pages"; `AGENTS.md`, "Conventional Commits", "Changelog fragments", "Tests and validation", and "TODO.md and
    FLAKES.md".
- **Planner-proposed implementation choices (existing mechanisms reused):**
  - Reuse `HostRow::display_name()`, `canonical`, `--no-trunc`, and `shown_failure` in
    `crates/farhelm-helm/src/environment/podman/build.rs`.
  - Reuse `settings/tensorlake_sandboxes.rs`'s `age::seconds(ticker::wall_now(cx))`, `local_time::clock(at, zone)`,
    `"Checking…"`, and `"None found · checked HH:MM"` pattern in `settings/containers.rs`.
  - Reuse `.busy(...)` (`R-7P3DR`) and the single row-button label pattern for `"Deleting…"` in both
    `settings/containers.rs` and `settings/tensorlake_sandboxes.rs`.
  - Reuse `prepared::age` and `local_time::minute` for failed preparation and snapshot build timestamps.
  - Widen `Select::retained` to `impl Into<Line>` so `Select::entries` handles both static strings and `HostSentence`
    directly.

### Planned PR stack (3 PRs)

1. **PR 1 (`plan/container-and-sandbox-settings-ux/01-recipe-delete-host-and-containers`):**
   - `crates/farhelm-helm/src/environment/podman/build.rs`:
     - Update `retire_images_unlocked` to query
       `podman ps --all --no-trunc --filter ancestor={id} --format '{{.ID}} {{.Names}}'`, validate each ID with
       `canonical`, deduplicate by canonical ID across retired images, and return the collected blocking containers.
     - In `clean_images`, look up host display names lazily (at most once per `clean_images` call via
       `self.0.store.list_hosts().await`) only when a place fails, formatting with `HostRow::display_name()`,
       `"a removed container host"` when missing, or `"a container host"` if `list_hosts` fails (never letting the
       lookup abort or replace cleanup), and apply that prefix to every failure in `clean_images`.
     - When `state.needs_cleanup()` still holds after `retire_images_unlocked`, include Podman's container names
       (falling back to container ID if empty), deduplicated and bounded (for example up to 5 names plus `and N more`),
       in the still-in-use error passed through `shown_failure`.
   - Update `crates/farhelm-helm/src/environment/CONTRACT.md` (`R-GR406`) per `## Spec compliance`, `### Must change`.
   - Update and add tests in `crates/farhelm-helm/src/environment/podman/tests.rs` (asserting `--no-trunc` in the fake's
     ancestor `ps` arm) and `crates/farhelm-helm/src/environment/podman/failure_tests.rs` (verifying alias display name
     without leaking SSH destination or host number, removed-host fallback, unreadable-host-row resilience both when
     cleanup succeeds and when cleanup fails, Podman container name listing with deduplication/capping, non-in-use
     failure host naming, and `recipe_delete_names_each_failed_provider`).
   - Remove `efforts/user-experience-tweaks/recipe-delete-names-host-by-number.md` and its `INDEX.md` entry (updating
     area count); add a changelog fragment under `releasing/changelog.d/`.

2. **PR 2 (`plan/container-and-sandbox-settings-ux/02-leftover-progress-and-failure-times`):**
   - `crates/gui/farhelm-gui/src/settings/containers.rs`:
     - Track `deleting: Option<(Place, String)>` and `checked_at: Option<i64>`.
     - Show `"Deleting…"` on the confirmed row's busy button while `deleting` matches that row; keep other Delete
       buttons and both Refresh buttons busy (no duplicate status line, live announcement, or extra tooltips).
     - Show `"Checking…"` (`Role::Status`) consistently during every leftover read, `"None found · checked HH:MM"` in
       local time when empty after a complete check (falling back to `"None found"` when `checked_at` is `None`), and
       add compact **Refresh** (`"containers-leftovers-refresh"`) beside **Containers not on this helm** sharing
       `self.refresh(cx)`, hover help, and busy state with `"containers-refresh"` while keeping
       `self.refresh_focus.refresh` on `"containers-refresh"`.
   - `crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs`:
     - Track `deleting: Option<String>`; show `"Deleting…"` on the confirmed row's busy button while its Delete is out,
       except when `row.cleanup == Some(OrphanCleanup::Running)` (which keeps `"Cleaning up…"`, stays disabled, and
       moves focus to Refresh per `R-JGA4K`, `R-F17SX`).
   - `crates/gui/farhelm-gui/src/settings/recipes/prepared.rs` and `crates/gui/farhelm-gui/src/settings/recipes.rs`:
     - Share one "`<age>` ago, else `local_time::minute`" helper/closure in `prepared_status`, use it on
       `PrepareView::Failed`, and return `true` from `prepared::shows_age` for `PrepareView::Failed`.
     - Display `at` on `BuildView::Failed` (`local_time::minute(*at, zone)`) in `snapshot_status`.
   - Update specs per `## Spec compliance`, `### Must change`: `CONTRACT/environments-containers.md` (`R-DNXMR`),
     `CONTRACT/environments-recipes.md` (`R-1927H` and `R-P2A7C`),
     `crates/gui/farhelm-gui/src/settings/tensorlake/CONTRACT.md` (`R-VB603`), and
     `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-SAQ39`).
   - Update/add tests in `settings/containers_tests.rs` (including verifying focus lands on `containers-refresh` when a
     dropped container goes with the leftovers Refresh drawn), `settings/tensorlake_sandbox_tests.rs` (including a read
     returning the row as `Running` while its Delete is out), `settings/recipe_place_tests.rs`, and
     `settings/recipe_tests.rs`; inspect and update any affected GUI goldens (`scripts/check-gui-goldens.py --update`
     and `scripts/gui-goldens.py publish`).
   - Remove `leftover-delete-shows-no-progress.md`, `leftover-refresh-gives-no-sign.md`,
     `leftover-sandbox-delete-shows-no-progress.md`, and `old-preparation-failure-shows-no-time.md` from
     `efforts/user-experience-tweaks/` and `INDEX.md` (updating area counts); add a changelog fragment under
     `releasing/changelog.d/`.

3. **PR 3 (`plan/container-and-sandbox-settings-ux/03-missing-recipe-name`):**
   - `crates/gui/farhelm-gui/src/components/select.rs`:
     - Widen `Select::retained` to `impl Into<Line>`, store `Option<(Line, HoverHelp)>`, and build the retained
       `SelectOption` directly from `Line`.
     - Update the stale `"Unavailable recipe (retained)"` example comments in `select.rs`.
   - `crates/gui/farhelm-gui/src/launcher/destination_rows.rs`:
     - When `!target.recipe().is_empty()` and `chosen_help.is_none()`, inspect `recipes`: for `Recipes::Listed(_)`,
       render `<recipe> (unavailable)` via `HostSentence` + `HostText::from_host` with remedy hover help on both the
       retained option and the closed `Select`; for `Recipes::Loading`, show the escaped recipe name alone with loading
       help (`LOADING_RECIPES`); for `Recipes::Unreadable(error)`, show the escaped recipe name alone with
       `"Couldn't load recipes: "` + escaped `error` help.
   - Update/add tests and stale doc comments in `crates/gui/farhelm-gui/src/components/tests/select.rs`,
     `crates/gui/farhelm-gui/src/launcher/entry_tests.rs` (covering missing, loading, and unreadable recipes), and
     `crates/gui/farhelm-gui/src/templates/editor_tests.rs` (covering missing, loading, and unreadable recipes); inspect
     and update any affected GUI goldens.
   - Remove `missing-recipe-shown-without-name.md` from `efforts/user-experience-tweaks/` and `INDEX.md` (updating area
     count), remove this plan's entry from `TODO.md`, and add a changelog fragment under `releasing/changelog.d/`.

### Validation approach

Follow `AGENTS.md`, "Tests and validation", `.agents/test-evidence.md`, and `.agents/validation.md` (`## Finishing work`
and only the applicable check entries). Run runtime tests through `python3 scripts/record-test-run.py` (using boats or
the SSH test worker when the maintainer's settings assign them, per `plans/.agents/outside-files.md`, "The maintainer's
settings"):

- PR 1: targeted `farhelm-helm` tests under `environment::podman` (`tests` and `failure_tests`).
- PR 2: targeted `farhelm-gui` tests (`settings::containers_tests`, `settings::tensorlake_sandbox_tests`,
  `settings::recipe_place_tests`, `settings::recipe_tests`) and `scripts/check-gui-goldens.py` for affected Settings
  golden scenes.
- PR 3: targeted `farhelm-gui` tests (`components::tests::select`, `launcher::entry_tests`, `templates::editor_tests`)
  and `scripts/check-gui-goldens.py` for any affected launcher/template golden scenes.
- Across touched PRs: `python -B scripts/check-test-sleeps.py` per `docs/test-sleep-check.md` when Rust tests change,
  `python3 -B scripts/spec-for check`, `python3 -B scripts/todo-picker.py check`,
  `python3 releasing/check-changelog.py format`, and `dprint check` on changed Markdown files.

## Scope reassessment

Before implementing a substantial departure from the outline above (for example, adding a new wire field or database
query path, adding a background timer or polling loop, changing Settings close/save guards, or inventing a new shared
Settings progress widget beyond the existing controls), run a fresh-context review at your own model and effort with
this exact charter:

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
ruled out. Repeated corrective reviews of the same component also trigger reassessment before another repair round. Keep
any same-model sub-agents within bounded units inside the outline; unapproved new mechanisms are outside their task and
must be reported back honestly rather than invented.

## PR discipline

- Build a linear stack of draft PRs using the `jjstack` skill on top of the step-6 base (`main@origin`, or this plan's
  own open `plan/container-and-sandbox-settings-ux/*` PRs on resume; never stack on another plan's PRs and never rebase
  onto `main@origin` mid-stack or before delivery, per `plans/.agents/executing.md`, "Executing one plan", steps 6, 8,
  and 11).
- Use bookmarks `plan/container-and-sandbox-settings-ux/01-recipe-delete-host-and-containers`,
  `plan/container-and-sandbox-settings-ux/02-leftover-progress-and-failure-times`, and
  `plan/container-and-sandbox-settings-ux/03-missing-recipe-name`.
- Keep every PR a draft; never mark a PR ready and never merge.
- Restructure an earlier PR in place rather than stacking a fixup PR on top, including PRs from an earlier run of this
  plan.
- Never edit anything under `plans/`.
- Follow `AGENTS.md`, "Conventional Commits" and "Changelog fragments" for every PR.

## Review gate

- **Per-PR code review (Option 4, explicit demand):** Before finishing each PR, launch a single fresh-context reviewer
  on **`gpt-6.3-astra` at `medium` reasoning effort** with no skill (natively if available, otherwise via
  `$scode-harness-shellout`). Supply the checkout root (filled in at run time), the commit range or bookmark to review,
  the relevant acceptance criteria from this goal, a private findings file in your scratch directory,
  `.agents/test-authoring.md` verbatim when tests or fixtures changed, and this complete charter:
  - Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against
    the goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether
    a simpler shape would), and idiomatic code for the languages involved.
  - Report findings to the named file, most severe first, with the file, the quoted code, what is wrong, and the
    smallest fix. Edit nothing and touch no VCS state.
  - Address every valid finding in the owning PR before moving on.
- **Whole-stack spec-compliance review (step 11):** Never commission a spec-compliance review per PR at step 8. Once the
  whole stack meets the done criterion, run one whole-stack spec-compliance review over `<stack-base>..<stack-tip>` at
  the executing session's own model and effort per `plans/AGENTS.md`, "Sub-agents this file requires", and
  `plans/.agents/executing.md`, "Executing one plan", step 11.
- **Holistic user-facing text review (step 11):** Because this stack adds and changes user-visible in-app wording
  (recipe-delete errors, leftover progress/refresh status lines, failed build/preparation timestamps, and missing-recipe
  labels/tooltips), run one holistic user-facing text review over `<stack-base>..<stack-tip>` right after the step-11
  spec-compliance review per `.agents/user-facing-text-review.md` (hard-coded to `gemini-4-neon` at `high` effort via
  Antigravity; never per PR at step 8), folding accepted wording fixes into their owning PRs and updating affected
  tests/goldens.

## Resource watchdog

Right after the resume protocol and before any delegation or heavy workload, start the `scode-build-goal` resource
watchdog to monitor memory and disk for the rest of the run:

- **Script and status file:** Resolve `scripts/watchdog` inside the `scode-build-goal` skill directory with `realpath`
  at run time. Put the status file at `farhelm-plan-container-and-sandbox-settings-ux-watchdog.json` in the parent
  directory of the executing checkout (derived per `scode-build-goal`, "Placing the files"; never inside the
  `plan/container-and-sandbox-settings-ux` record directory, per `plans/.agents/outside-files.md`, "Files outside the
  repository").
- **Watched paths and thresholds:** Pass `--status <file>` and `--interval 60`, with a separate `--path` for: the root
  of the checkout the executing session runs in, the user's home directory, the system temp directory, the directory
  holding the status file, your session scratch directory, and any worktree or build directory created on another
  filesystem (restart the sampler with it added). Keep the script's default alert thresholds (filesystem under 5 GiB
  free, or under a quarter for volumes smaller than 20 GiB, or under 10% while under 20 GiB; memory including cgroup
  limits under 10% available while under 4 GiB).
- **Verification first:** Once per session, before starting the real monitors, prove delivery on fresh throwaway status
  files in your scratch directory with `--interval 5` using the same mechanism as the real monitors: `--synthetic-alert`
  delivers `ALERT`, killing the test sampler via its status-file `pid` reports an exit, and `--stall-after 2` watched by
  an observer armed first produces `STALE` within two sample intervals. Stop all throwaway runs afterward.
- **Claude Code:** Run `watchdog observe --status <file>` under one Monitor tool first and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the 30-minute maximum timeout,
  keeping both in step whenever either is re-armed or restarted (observer first), then run
  `watchdog check --status <file>`.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first and `watchdog sample ...` second as two
  separate runs through `skillette-codex-wake-on-exit`, then run `watchdog check --status <file>`. On an observer exit
  10 callback, acknowledge it and arm a fresh observer; on `STALE`, also stop the hung sampler via `wake-on-exit stop`,
  act on any alert in its `stdout.log`, arm a new sampler, and run `check`.
- **Fallback:** If the harness lacks both mechanisms or verification fails, log that fact, run `watchdog sample` as a
  plain background process, and run `watchdog check --status <file>` before every new workload launch and at natural
  boundaries (never poll on a timer or lengthen the interval; missing `deno` is a dead monitor that pauses launches).
- **Acting and lifecycle:** On `ALERT`, `WORSE`, or a failing `check` for shortage, pause new launches, clean up owned
  worktrees/build caches or stop the responsible delegate, and resume only once `check` passes (or log a blocker if
  nothing owned can free enough). On `STALE`, `ERROR`, or a monitor exit, pause launches until monitoring is restored
  (stopping any hung sampler before restarting) and `check` passes. Log handles, paths, and mechanism in `log.md`,
  reconcile any fresh heartbeat on resume before starting new monitors, and stop owned monitors when closing the plan.

## Decision logging and unattended fallback

Log every non-trivial implementation choice and the alternatives considered in `log.md` with a scannable `DECISION`
label.

Follow `plans/AGENTS.md`, "Unattended means no questions": never ask the maintainer anything in conversation — no
harness question tool, no approval prompt, no optional next-step menus, and no waiting for confirmation. Settle routine
implementation forks within this plan's scope and log them as `DECISION`. If you encounter a genuine product decision,
material scope change, weakened guarantee, or an unlisted spec rule change that qualifies under
`.agents/spec-compliance-review.md`, "Rules that need the maintainer", block via `plans/.agents/executing.md`,
"Executing one plan", step 10 (`queue block`). Record things to know and possible follow-ups in the delivery report.

## Done criterion

The goal is complete when:

- Every PR in the three-PR linear draft stack exists on GitHub and has passed its `gpt-6.3-astra` (`medium` reasoning
  effort) per-PR review gate.
- All six kept finding files under `efforts/user-experience-tweaks/` and their `INDEX.md` entries (with updated area
  counts) are removed in their owning PRs, and this plan's `TODO.md` entry is removed in PR 3.
- Targeted runtime validations (recorded via `scripts/record-test-run.py`), `check-test-sleeps.py`, `spec-for check`,
  `todo-picker.py check`, `check-changelog.py format`, `dprint check`, GUI golden checks/updates, the step-11
  whole-stack spec-compliance review, and the step-11 holistic user-facing text review are complete.
- Any `## Decisions` entries added to this plan are satisfied.

## Effort

`efforts/user-experience-tweaks.md`

## Spec compliance

### Routing commands

- `python3 -B scripts/spec-for crates/farhelm-helm/src/environment/podman/build.rs crates/farhelm-helm/src/environment/CONTRACT.md crates/gui/farhelm-gui/src/settings/containers.rs crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs crates/gui/farhelm-gui/src/settings/recipes/prepared.rs crates/gui/farhelm-gui/src/settings/recipes.rs crates/gui/farhelm-gui/src/components/select.rs crates/gui/farhelm-gui/src/launcher/destination_rows.rs crates/gui/farhelm-gui/src/launcher/entry_tests.rs crates/gui/farhelm-gui/src/templates/editor_tests.rs CONTRACT/environments-containers.md CONTRACT/environments-recipes.md crates/gui/farhelm-gui/src/settings/tensorlake/CONTRACT.md crates/gui/farhelm-gui/src/components/CONTRACT.md`
- `python3 -B scripts/spec-for --part environments-containers`
- `python3 -B scripts/spec-for --part environments-recipes`
- `python3 -B scripts/spec-for --part launcher-flow`

### Must honor

- `CONTRACT/global.md` `R-0GZCQ`, `R-BN9KY`, `R-KJ5VF`: Surface concrete, actionable errors; keep host/Podman strings
  untrusted and escaped; keep both Refresh controls in Settings → Containers identical in action, hover help, and shared
  busy state.
- `INTERNALS.md` `R-48XTJ` and `crates/farhelm-helm/src/environment/CONTRACT.md` `R-0GR9Q`, `R-H9ZJQ`, `R-C2J4H`: Keep
  per-provider decisions in exhaustive homes; never add provider comparisons or wildcard arms in shared code.
- `CONTRACT/hosts-connection.md` `R-SD8RV` and `crates/farhelm-helm/src/manager/CONTRACT.md` `R-PBV73`, `R-FP9RZ`:
  Display host aliases via `HostRow::display_name()` (using `"this machine"` for the local host when unaliased) without
  exposing the raw SSH destination behind an alias.
- `CONTRACT/security.md` `R-07RYQ` and `crates/gui/farhelm-gui/src/components/CONTRACT.md` `R-7KPFS`, `R-BHA03`,
  `R-V21EK`, `R-N9C6S`, `R-95RYK`, `R-6JJR1`, `R-S3PJN`, `R-665XY`, `R-ZXHK1`: Render every host-, Podman-, or
  recipe-supplied string through `HostText::from_host` inside `HostSentence` (including widened `Select::retained` and
  its hover help); keep one 30-second clock per view, theme tokens, and golden coverage intact.
- `crates/farhelm-helm/src/environment/CONTRACT.md` `R-S8BCN`, `R-469ZQ`, `R-5ZPB9`, `CONTRACT/environments-recipes.md`
  `R-G6YCY`, `R-M101V`, and `crates/farhelm-helm/src/environment/INTERNALS.md` `R-Q0BDK`, `R-KHSX4`, `R-5TAAM`,
  `R-14XRN`, `R-CXHEN`: Keep the upfront and final in-use refusals; try every installed provider and recorded place
  without letting a host-name lookup abort cleanup; keep image removal non-forcing; keep every cleanup error bounded and
  control-escaped via `shown_failure`.
- `CONTRACT/environments-containers.md` `R-TV9YX`, `R-8A4M7`, `crates/farhelm-helm/src/environment/CONTRACT.md`
  `R-A7P8K`, and `crates/farhelm-helm/src/environment/INTERNALS.md` `R-ABRRK`, `R-G7968`: Preserve the 20-second
  leftover listing/delete reply bounds, `not_asked` checks before `"None found"`, and lingering focus recovery.
- `CONTRACT/environments-recipes.md` `R-JGA4K`, `R-F17SX`, `R-NQXPW`, `R-R0GSG`, `R-VSMGA`, `R-B47CD`, `R-BVTTT`,
  `crates/farhelm-helm/src/tensorlake/CONTRACT.md` `R-X4QRJ`, `crates/farhelm-helm/src/ui_channel/CONTRACT.md`
  `R-W1BBG`, and `crates/gui/farhelm-gui/src/settings/tensorlake/CONTRACT.md` `R-J1A8Q`
  (`crates/gui/farhelm-gui/src/settings/tensorlake/INTERNALS.md` `R-KB023`, `R-B0TBS`, `R-PCV5R`): A running sandbox
  cleanup keeps **Cleaning up…**, stays disabled, and moves focus to Refresh even while a Delete is out; readiness and
  ages remain display only; Settings and New sandbox share one build status; no extra reads or timed reads are added.
- `CONTRACT/launcher-flow.md` `R-2D97P`, `R-RHA5A`, `R-JWW47`, `R-B0KFE` and
  `crates/gui/farhelm-gui/src/templates/INTERNALS.md` `R-72V1B`, `R-BSNBS`, `R-GFBK1`, `R-MFVYP`: Distinguish loading,
  unreadable, and missing recipes cleanly in both the launcher and template editor, and keep a missing recipe chosen
  until changed.
- `CONTRACT/settings-and-preferences.md` `R-NR1D5`, `R-56SP9`, `R-818J3`, `CONTRACT/keyboard-focus.md` `R-R6TZG`,
  `R-DK175`, `R-8E0C9`, and `crates/gui/farhelm-gui/src/store/CONTRACT.md` `R-7P3DR`: Preserve closing-Save and import
  holds while leftover Deletes are out; keep `deleting` empty when a request cannot be sent; keep busy buttons focusable
  and exposed as unavailable/busy with their current label to assistive technology.

### Must change

All edits below are routine feature-level alignments that follow directly from the settled findings and existing
patterns; none changes a security boundary, a fundamental cross-cutting principle, or an unsettled product decision
under `.agents/spec-compliance-review.md`, "Rules that need the maintainer":

1. **`crates/farhelm-helm/src/environment/CONTRACT.md` — `R-GR406` (PR 1, follows directly from settled behavior):**
   - **Current summary:**
     `A recipe cleanup refusal names every provider with unresolved resources, including at the final deletion check. Late failures follow R-KF51V.`
   - **Proposed summary:**
     `A recipe cleanup refusal names every provider with unresolved resources, including at the final deletion check. A container host whose cleanup failed goes by its display name (R-PBV73), or "a removed container host" once its entry is gone, never by an internal number. When containers still use the images, the refusal names them, up to a fixed number. Late failures follow R-KF51V.`
   - **Detail & `enforced_by`:** Append to detail:
     `Containers go by Podman's name for them (falling back to the container ID if empty). A host that uses the recipe is refused before cleanup starts (R-S8BCN), so these are normally containers with no host entry here. Host display names are looked up only to explain a failure; if they cannot be read, cleanup goes on and its own reason is kept under "a container host".`
     Add the new `podman/tests.rs` and `podman/failure_tests.rs` test names to `enforced_by`.
2. **`CONTRACT/environments-containers.md` — `R-DNXMR` (PR 2, follows directly from settled behavior):**
   - **Ordering note:** Edit the summary and detail **as `container-recipe-diagnostics.md` leaves them**, preserving its
     opening sentences and second detail paragraph about leftover row contents and the Delete question.
   - **Current closing sentence (at baseline, preserved by `container-recipe-diagnostics.md`):**
     `When a refresh or a finished Delete drops the container whose Delete has focus, or a host's **Keep sessions running** button disappears while holding focus (or either would get focus back when a dialog or Delete question closes), focus goes to Refresh.`
   - **Proposed summary edit:** Change `focus goes to Refresh.` to
     `focus goes to the Refresh beside **Container hosts**.` and append:
     `Each read of that list shows Checking…, and an empty list that asked every host shows "None found · checked HH:MM" in the viewer's local time. A small Refresh beside its heading does the same as the one beside **Container hosts**. While a confirmed Delete is out, its row's busy button shows Deleting….`
   - **Detail & `enforced_by`:** In the first detail paragraph, change `Focus also goes to Refresh when` to
     `That focus goes to the Refresh beside **Container hosts**, as it does when`, and add the summary's new sentences
     about `Checking…`, `"None found · checked HH:MM"`, the compact Refresh beside the leftovers heading, and
     `"Deleting…"` on the confirmed row's busy button (keeping `container-recipe-diagnostics.md`'s row/question
     paragraph intact). Add the new `containers_tests.rs` test names to `enforced_by`.
3. **`CONTRACT/environments-recipes.md` — `R-1927H` (PR 2, follows directly from settled behavior):**
   - **Ordering note:** Edit the text as `environment-provider-diagnostics.md` leaves it.
   - **Current summary:**
     `While a build runs the recipe row names its step ("step 5 of 9"); afterwards it shows build time and agent versions, or the failed step and reason with Retry.`
   - **Proposed summary edit:** Change the ending `or the failed step and reason with Retry.` to
     `or, after a failure, the time it failed, the failed step and the reason with Retry.`
   - **Detail & `enforced_by`:** Add the new `recipe_tests.rs` failed-build-time test to `enforced_by`.
4. **`CONTRACT/environments-recipes.md` — `R-P2A7C` (PR 2, follows directly from settled behavior):**
   - **Ordering note:** Edit the text as `environment-provider-diagnostics.md` leaves it.
   - **Current summary:**
     `The recipe row shows preparation status below built-snapshot status: Ready (with age, version, 24-hour policy), preparing, stale reason, or failure/interruption with retry explanation. If the built snapshot exceeds the selected disk, show the disk blocker instead of promising readiness or automatic retry on the next creation.`
   - **Proposed summary edit:** Change `or failure/interruption with retry explanation.` to
     `or failure (with how long ago it failed) or interruption with retry explanation.`
   - **Detail & `enforced_by`:** Note in the preparation failure bullet that a failed preparation shows how long ago it
     failed (falling back to local timestamp when the clock is unavailable, ticking with the 30-second clock) — covering
     preparation only, not built-snapshot failures (`R-1927H`). Add the new `recipe_place_tests.rs` test to
     `enforced_by`.
5. **`crates/gui/farhelm-gui/src/settings/tensorlake/CONTRACT.md` — `R-VB603` (PR 2, follows directly from settled
   behavior):**
   - **Current summary:**
     `The leftover-sandbox list keeps the last successful discovery, the current cleanup snapshot, a local-time "checked HH:MM", and a failed Delete's reason until a read after the one its own answer starts has a successful discovery and lists the sandbox neither there nor in cleanup (other ends in detail).`
   - **Proposed summary edit:** Append:
     `While a confirmed Delete or Retry cleanup is out, its row's busy button shows Deleting… until a read shows its cleanup running (Cleaning up…, R-JGA4K).`
   - **Detail & `enforced_by`:** Record the same in-flight row-button behavior (and `Cleaning up…` precedence) in
     detail, and add the new `tensorlake_sandbox_tests.rs` tests to `enforced_by`.
6. **`crates/gui/farhelm-gui/src/components/CONTRACT.md` — `R-SAQ39` (PR 2, follows directly from settled behavior):**
   - **Summary:** Unchanged.
   - **Current detail clause:** `when a snapshot was built or prepared,`
   - **Proposed detail clause:** `when a snapshot was built or prepared, or when that build or preparation failed,`

### Concern checklist

- **Root `INTERNALS.md` concern triggers:**
  - `R-3BX7G` (helm–supervisor wire/framing/stored launches): No. No wire message, framing, hello, stream, or stored
    launch changes.
  - `R-6D400` (terminal/agent hosts across builds): No. No terminal-host or agent-host protocol or state changes.
  - `R-RDJKN` (fetches from `get.farhelm.io` / `farhelm.io` / feedback): No. No outbound fetches or feedback endpoint
    changes.
  - `R-ZM4W8` (what survives a restart / schema / file format / defaults): No. Uses existing `HostRow`,
    `PrepareView::Failed.at`, `BuildView::Failed.at`, and `LaunchTarget::recipe` fields as already persisted and pushed.
  - `R-QMPWJ` (older farhelm session / resumed conversation compatibility): No. No session creation, path, or
    resume-input changes.
  - `R-C5698` (installer / updater / release site / Mac bundle): No.
- **Path-independent concerns (`.agents/spec-compliance-review.md`, "Checks beyond the verdicts"):**
  - Older/newer component compatibility or snapshot fixtures: No wire or persisted format changes; GUI golden fixtures
    for affected Settings/launcher/template scenes are inspected and updated if rendered output changes.
  - Restart survival or running-session updates: No.
  - Installer/updater/Mac bundle/release site: No.
  - Agent CLI surface or agent terminal output: No.
  - Outbound connection, credential flow, trust decision, or destructive action: No new outbound connections, credential
    flows, trust decisions, or destructive actions; existing destructive confirmations (`Containers::ask`,
    `Sandboxes::ask`, recipe Delete) keep their consent guards and Cancel-first focus unchanged.
  - Per-harness or per-provider branches outside `AGENTS.md`, "Code rules": No. Podman recipe-delete diagnostics stay
    inside `crates/farhelm-helm/src/environment/podman/build.rs`.
- **Short UI operations (`.agents/spec-compliance-review.md`, "Short UI operations"):**
  - Leftover container Delete (`settings/containers.rs`) and leftover sandbox Delete
    (`settings/tensorlake_sandboxes.rs`) already hold every Delete button and Refresh busy (`self.deleting.is_some()`)
    and hold closing Settings Saves open (`delete_active`, `R-56SP9`) while the up-to-20-second host/API delete runs
    (`R-TV9YX`). This plan preserves those guards verbatim and adds only the `"Deleting…"` label on the confirmed row's
    busy button; it introduces no new overlap.
  - Leftover Refresh (`settings/containers.rs`) holds both Refresh buttons busy while
    `self.checking || self.deleting.is_some()`, matching `settings/tensorlake_sandboxes.rs` with no new overlap.

### Execution-time spec review

Run the whole-stack spec-compliance review once at `plans/.agents/executing.md`, "Executing one plan", step 11 (never
per PR at step 8), and govern any follow-up repairs strictly by `.agents/spec-compliance-review.md`, "Repeating a
review". Any unlisted rule change discovered during execution that meets `.agents/spec-compliance-review.md`, "Rules
that need the maintainer" is a block (`queue block`). Verified local prose, comment, and spec corrections do not restart
ordinary code review, scope reassessment, or unaffected runtime checks.

## Release note

No release note needed.
