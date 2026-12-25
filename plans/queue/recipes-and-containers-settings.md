# Recipe and container settings show the current state

The pages for recipes, containers and sandboxes say what is true now: a running preparation, a new credential, a
finished cleanup and a failed deletion all show. A paid snapshot build starts only from a button you could see.

## Goal

- A press on Build snapshot, Rebuild snapshot or Retry, in Settings or in the New sandbox form, does nothing until the
  screen has shown that button for that recipe. It never starts a different build because the button or the row changed
  just before the press. Once the button is shown, a press works as today.
- The request that builds a missing snapshot is written from the shared type and is the same as today.
- After a sandbox recipe is changed to a base that only runs in containers, its row still says that the base or packages
  changed since the snapshot was built, and no longer says to rebuild it.
- An environment with one CPU reads "1 CPU" in the recipe list of the launcher and in a host's details.
- While a container recipe is being prepared on a host, the recipe's row in Settings and the note in the launcher say
  so, also when the old image is outdated, an earlier build failed or the host is unavailable.
- With a recipe editor open, a credential added in Settings → Credentials is on offer when you return to Recipes. The
  draft and the credentials already chosen in it stay.
- After you confirm Delete on a leftover container with the keyboard, focus stays on that row's Delete while the
  deletion runs.
- A leftover container that Settings has deleted does not come back when an older listing answers late.
- The message about a failed or slow deletion of a leftover container or sandbox goes away once a later successful
  listing no longer has that item. A listing that names the container's host as not asked does not count, and neither
  does the one the sandbox list reads by itself right after the refusal. The message stays while the item is still
  listed.
- With compact rows on, a session whose sandbox or container failed to delete says "Delete failed" and points to Hosts,
  as the normal row does. While the deletion runs it says "Deleting…".

## Outcomes

- `trailing-snapshot-build-buttons-missing-action-frame.md` (`fix code`): accept a press on these build buttons only
  once the frame showing that button and recipe has been on screen, using the guard other Settings buttons use. About
  110 lines. PR 1.
- `trailing-gui-hand-writes-build-snapshot-json.md` (`fix code`): send the shared type instead of the hand-written
  object. About 5 lines. PR 2.
- `container-recipe-told-to-rebuild-snapshot.md` (`fix code`): leave out the "rebuild it" half when the recipe's base
  can't be built as a snapshot. About 30 lines. PR 2.
- `one-cpu-shown-as-plural.md` (`fix code`): use one small shared helper for the CPU count in both places, with a test.
  About 25 lines. PR 3.
- `recipe-line-hides-running-preparation.md` (`fix code`): show the running preparation first in both places, or have
  the helm leave the reason out while a job runs. About 70 lines. PR 4.
- `recipe-editor-misses-new-credential.md` (`fix code`): read the credentials again when the Recipes page is shown with
  an editor open. About 50 lines. PR 5.
- `container-delete-drops-keyboard-focus.md` (`fix code`): draw Delete and Refresh as busy instead of disabled while the
  deletion runs, as the sandbox list already does, with a test. About 25 lines. PR 6.
- `older-listing-revives-deleted-container.md` (`fix code`): start a new round for the read after a deletion so older
  answers are ignored, without dropping pending host-check refusals of the old round. About 35 lines. PR 6: the fix
  itself comes from `host-commands-do-not-wait`, see "Dependencies".
- `leftover-cleanup-message-never-clears.md` (`fix code`): remember which item the message is about and drop it once a
  later successful read no longer lists that item. The entry also names a simpler shape, dropping it on Refresh. About
  80 lines. PR 7.
- `compact-row-hides-failed-environment-delete.md` (`fix code`): in compact mode, name and explain the clock with the
  deletion's own words when there is one, and use them in the compact row's description. About 40 lines. PR 8.

None of these entries states a size gate, so the line counts are estimates.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

The maintainer decided on 2026-12-24:

- "How far should 'ignore stray input everywhere' reach?" "Go with the council's opinion.", which was to fix this one.
  PR 1.
- "Should these internal loose ends be tidied, although nothing goes wrong today?" "Fix the six small ones, drop the
  rest". The build request in PR 2.
- "Should every message that says something untrue, or gives advice that can't work, be corrected?" "Fix them all", each
  with the smallest correction that makes it true. The snapshot warnings in PR 2, and PRs 3, 4 and 8.
- "Should everything work with only the keyboard, and be read out by a screen reader?" "Fix them all". The focus fix in
  PR 6.
- "Should what's on screen catch up once the situation it describes is over?" "Fix them all": a message is tied to what
  it is about and goes away with it. PR 5, the older listing in PR 6, and PR 7.

On 2026-12-24 the maintainer also approved the new wording of R-DNXMR, R-4S0RT and R-HH78C as quoted under "Must
change".

The planner chose:

- One snapshot per surface covers all its build buttons, in the order drawn (PR 1). A row that moved up is then refused
  like a button whose words changed. The cost is that a change to one recipe's build holds the others back for one
  frame.
- The container image's Rebuild button is left alone (PR 1). The entry is about the paid snapshot builds.
- The app puts the running preparation first, and the helm keeps sending its reason (PR 4). The helm variant would still
  let the reason for an unavailable host hide the running work.
- While a preparation runs, the reason why the host is unavailable is added after it (PR 4), because R-7Y32C and R-CWJ7Q
  ask for that reason. The entry names only an outdated image and an earlier failure. Those are left out: the running
  work is replacing them.
- Recipes reads the credentials again when it is shown, not when a credential is saved (PR 5). That is what the entry
  asks for, and it also covers a credential removed meanwhile.
- The older listing's fix is not built a second time (PR 6). Today every listing, check and deletion waits for the one
  before it, so an older listing cannot answer after a deletion. That changes with `host-commands-do-not-wait` PR 9,
  which numbers the listings for that reason. This plan waits for it, checks the case and adds its test.
- The message is tied to its item, instead of being dropped on Refresh (PR 7). A container that was refused has no other
  sign in the list, so Refresh would remove a reason that is still true.
- The sandbox list's own reading right after a refusal does not end the message (PR 7). Some refusals are about a
  sandbox that then leaves the list, such as one that a host of this helm now owns. The reason would vanish before it
  could be read. The finding asks for this care. The cost: after a slow deletion that has just ended, the message can
  stay until the next Refresh.
- The message does not name the item, and the two lists share no code for it (PR 7). Neither is asked for, and the lists
  answer in different shapes.
- A compact row's running deletion says "Deleting…" too, not only a failed one (PR 8), as the entry asks for "the
  deletion's own words when there is one".

## Implementation outline

All ten findings were compared with the code at main `affc0f2aa` by reading; nothing was run. Nine hold as described.
The tenth, `older-listing-revives-deleted-container`, cannot happen there yet (see the planner's choices). Paths are
relative to `crates/gui/farhelm-gui/src/` unless they start with another top-level directory.

### PR 1, `01-build-buttons-shown`

- Mechanism: `prompt::ActionFrame` and `ShownAction::shown_before_press`, as `presented_switch` in
  `settings/configured.rs` uses them. `shown_before_press` also covers a mouse button held down while the control
  changed.
- The snapshot holds, for each build drawn and in that order: the recipe's name, the button's action, whether a snapshot
  is missing, and whether the button can be pressed (enabled, and neither in flight nor running). An unchanged snapshot
  stays valid across redraws, so the pulse of a running build does not hold presses back.
- Settings: `Recipes::render` in `settings/recipes.rs` takes the snapshot before it draws the rows and hands it to the
  handler in `snapshot_lines` (`settings/recipes/places.rs`).
- Launcher: `recipe_builds` in `launcher/view/recipe_build.rs` does the same with the list `missing_builds` returns. The
  handler in `build_row` checks it before `build_recipe`.
- Keep each `ActionFrame` in `window.use_keyed_state`, as `presented_switch` does, and only while a build is drawn. It
  then goes when the buttons leave the screen, so buttons that come back unchanged count as not shown yet. A frame kept
  in the section or in `RecipeBuilds` would still count as shown.
- A refused press is dropped, not repeated later. The checks in `SnapshotBuild::start` stay, and `shown_missing` comes
  from the snapshot that admitted the press: the state can still change after the shown frame.
- In the module docs of `settings/recipes/build.rs`, "What was drawn decides" becomes what was shown. Correct the doc
  comment of `SnapshotBuild::start` there, which says that a press on a Rebuild not yet seen acts as delivered under
  R-5NHH8. In `settings/recipes/CONTRACT.md`, `implements_rules` names R-G9KB0 instead of R-5NHH8, which nothing else in
  that module cites.
- Not built: a notice about an ignored press, and any change to other buttons on these surfaces.
- Tests, with a frame that is drawn but not shown (`window.draw(cx).clear(cx)`, as in
  `settings/tests.rs::a_footer_drawn_but_not_yet_shown_takes_no_press`). In `settings/recipe_tests.rs`: Build turns into
  Rebuild, and Enter and Space send nothing; after the frame is shown, Enter rebuilds. In
  `launcher/recipe_build_tests.rs`: a running build fails and turns into Retry, with the same steps; and the first of
  two recipes finishes, so that a click lands on the second one's row before it was shown there, and sends nothing.
  Settings again: leave Recipes for another page and return with nothing changed; a press on the list, drawn but not yet
  shown, sends nothing. `a_build_pressed_as_another_finishes_never_rebuilds` stays as it is. Add the new tests to
  `enforced_by` of R-DT3YT.
- Rules: R-G9KB0, R-DT3YT, R-TS3VJ, R-2TZ5M, R-B0KFE, R-327ED, R-X40DV, R-8N38Y, R-BVTTT, R-VBYPY, R-045QW, R-KJ5VF.
  R-5NHH8 and R-XRNS6 allow early input elsewhere and do not require it here.

### PR 2, `02-snapshot-row-facts`

- `build_command` in `settings/recipes/build.rs` writes its body from
  `farhelm_proto::recipes::BuildSnapshot { only_missing: true }` with `serde_json::json!`. Do not turn a failed
  conversion into a missing body: a build without a body is a rebuild. The existing tests on the request's body cover
  it.
- `snapshot_status` in `settings/recipes.rs`: when `snapshot_place_runs(view)` is false, the two lines read "Base
  changed since this snapshot was built" and "Packages changed since this snapshot was built". For other bases they stay
  as they are. Extend `settings/recipe_tests.rs::container_bases_explain_their_provider_and_offer_no_tensorlake_build`
  to check both.
- Rules: R-1Q83D, R-8T4SM, R-M56KF, R-MV2BV, R-327ED.

### PR 3, `03-one-cpu`

- A helper in `environment_ui.rs` gives "1 CPU" or "<n> CPUs". `recipe_listing` there and `machine_line` in
  `hosts/identity/phase.rs` use it, and so does `CreationSummary::new`, which chooses the word itself today. Test it
  with one and two CPUs in both places.
- Not built: the short "2 CPU" form in the recipe row of Settings, which follows its mockup.
- Rules: R-C2J4H, R-48XTJ.

### PR 4, `04-running-preparation-first`

- `image_line` in `settings/recipes/places.rs`: when `place.building`, start with the building words and leave out the
  place's own reason (an outdated image or an earlier failure). The step follows as today, and then the place's
  unavailable reason, if it has one. The other segments, among them the one `containers-leave-nothing-behind` PR 5 adds
  for a changed recipe, stay as they are. Without running work nothing changes.
- `place_note` in `launcher/view/placement.rs`: when `build.building`, the building words come first, followed by one
  reason: the container host's own or, without one, the place's unavailable reason. Both come from the host's Podman
  check, so never show both. Without running work nothing changes, and the container host's own reason stays first.
  Correct its doc comment, which gives the order.
- Not built: new help for a Rebuild button that is unavailable because of the running work, and any change in the helm.
- Tests: in `settings/recipe_place_tests.rs`, a place with `building`, a step and a reason says that it is being
  prepared and does not show the reason; with an unavailable reason it shows both. In
  `launcher/environment_view_tests.rs`, beside `the_note_follows_the_recipe_place`, whose helper `push_web_place` needs
  a reason: a building place with an outdated image says only that it is being prepared; on a host whose Podman check
  failed, the note says so after the preparation, once.
- Rules: R-7Y32C, R-S3PE0, R-2D97P, R-CWJ7Q, R-Y8CT1, R-JGP9G, R-0YRVA, R-Y88XN, R-07RYQ, R-R6TZG.

### PR 5, `05-editor-reads-credentials`

- `SettingsDialog::show` in `settings.rs`: when Recipes is shown and its section already exists, ask it to read the
  credentials again. The section passes this to the open editor's `read_credentials`
  (`settings/recipes/editor/credentials.rs`) and does nothing without one. A new section needs nothing, because an
  editor reads when it opens.
- `Catalog::read` (`settings/named_credentials.rs`) already keeps the chosen names, and keeps the last good list when a
  read fails.
- The recipe editor inside Add host, and Host settings, still read once per opening. Neither is a page one returns to.
- Correct what describes the old behavior: the docs of `settings/recipes/editor/credentials.rs`,
  `settings/recipes/editor.rs`, `settings/named_credentials.rs` and `SettingsDialog::show`; the words "as the recipe
  editor reads it" in `hosts/settings/credentials.rs`; and two places in `docs/gpui/parity/settings-and-hosts.md`: "Not
  ported: the recipe editor's pickers following a credential added or deleted while it stays open", and the deviation
  "The recipe editor's pickers show the credential catalog as it was when the editor opened".
- Tests: `settings/recipe_editor_tests.rs::switching_sections_hides_the_answers_and_keeps_the_open_editor` expects no
  request on return today and now expects one read of the credentials. In `settings/recipe_credential_tests.rs`: with a
  draft open, go to Credentials and back; the new credential is offered and the draft and its chosen credential are
  unchanged. A failed read on return keeps the list and offers Retry.
- Rules: R-C5M7F, R-CNNSD, R-NHFCJ, R-VZESP, R-RBT5F, R-1AA63, R-WNTDZ.

### PR 6, `06-container-list-delete`

- `settings/containers.rs`: Delete in `leftover_row` and Refresh in `render` use `.busy(self.deleting)` instead of
  `.disabled(self.deleting)`. `ask`, `delete` and `refresh` already return early while a deletion runs. If
  `host-commands-do-not-wait` already draws Refresh busy during a listing, add the deletion to that condition. Correct
  the module docs ("Refresh and every Delete are unavailable").
- `sandbox-setup-recovers` PR 5 gives the rows IDs made of the item instead of its position (R-SAMRN). If it has not
  landed, do it here for this list, from the container's place and ID. Otherwise focus could move to another container's
  Delete when a listing changes the rows during the deletion.
- The older listing: confirm that the listing after a deletion gets a new number, so that a listing sent before the
  deletion is ignored, and that a refused host check from before the deletion still shows. If either is missing, repair
  it here, with a number per listing apart from `round`, which the host checks keep.
- Tests in `settings/containers_tests.rs`: after a keyboard confirmation, focus is on the row's Delete, which is busy,
  as `settings/tensorlake_sandbox_tests.rs::delete_asks_sends_the_sandbox_and_reads_the_list_again` checks for
  sandboxes. A listing sent before the deletion answers after it with the container in it: the container is not listed,
  and the newer answer is shown. A check sent before the deletion and refused after it still shows its reason. With two
  containers and a listing out, confirm Delete on the second and answer the listing without the first: focus is still on
  the second one's Delete.
- Rules: R-DK175, R-KR9GC, R-7P3DR (its rule for Save, applied here), R-SAMRN, R-DNXMR, R-TV9YX.

### PR 7, `07-cleanup-message-ends`

- `settings/containers.rs`: keep the container's place and ID with the failure text, and the number of the newest
  listing sent by then. When a listing with a higher number succeeds, drop the message if the listing lacks the
  container and does not name its host as one it did not ask (`containers-leave-nothing-behind` PR 3). Compare hosts by
  ID, and add the IDs to the listing if it has only names. That would touch
  `crates/farhelm-helm/src/environment/podman.rs`, the shared reply type in `crates/farhelm-proto/src/environment.rs`
  and the fixtures of both sides. The route has one client, in the same build (R-T9M0P), and the type stays in the
  shared crate (R-5MTN3), so no contract changes. A host that was removed from Farhelm is not named, so its container's
  message goes.
- `settings/tensorlake_sandboxes.rs`: keep the sandbox's ID with the failure text, and the number of the reading that
  the refusal itself starts. Drop the message when a newer reading succeeds with `OrphanDiscovery::Ok` and has the ID
  neither among the sandboxes nor among the cleanups, running or failed.
- A failed listing proves nothing and changes nothing. The message also goes when the next Delete is asked, and for
  sandboxes when the key changes, as today. Correct the docs of the two fields, which give that as the only end.
- Tests: in `settings/containers_tests.rs`, a refused deletion followed by Refresh keeps the message while the container
  is listed, after a failed listing, and after a listing that lacks it but did not ask its host; it drops the message
  when a listing lacks it and does not name its host, also after that host was removed. A listing that was already out
  when the Delete was sent, and answers after the refusal without the container, keeps the message. In
  `settings/tensorlake_sandbox_tests.rs`, after the reply at the time limit: the reading right after it keeps the
  message, also when it no longer has the sandbox; a later one that shows the cleanup keeps it, and so does a failed
  discovery; a later successful one without the sandbox drops it.
- Rules: R-DNXMR, R-VB603, R-T9M0P, R-5MTN3, R-0Z07M, R-TV9YX, R-JGA4K, R-XAR5F, R-A80CF, R-7XK88, R-M4MM3, R-KB023,
  R-B0TBS, R-PCV5R, R-0GZCQ.

### PR 8, `08-compact-delete-failed`

- `session_list/row.rs`: `deleting` is already computed for every row. In compact mode the clock takes its label as name
  and its help as hover help when it is set, and the cause's words otherwise. `compact_help` puts the same label where
  the cause goes. The clock itself, its color and the row's height stay.
- Correct the docs in `row.rs` ("Compact rows") and the sentence "A compact row keeps its stale clock and cause" in
  `docs/gpui/parity/sidebar-and-session-view.md`.
- Tests in `session_list/compact_tests.rs`, beside `a_compact_stale_row_draws_a_clock_named_and_helped_by_its_cause`: a
  running deletion and a failed one, each with the clock's name and help and the row's description. One of the two uses
  a container host.
- Rules: R-4S0RT, R-HH78C, R-MYHGM, R-Q77HK, R-EQYJ5, R-VPZTC, R-01W00, R-AJ1SR.

Uncertain: whether the reference pictures change. None is expected to, except one that draws a single CPU or a compact
row under deletion.

## PR stack

| # | Bookmark                       | Findings                                                                                    | Rough size | Rule files edited                                                                                                              |
| - | ------------------------------ | ------------------------------------------------------------------------------------------- | ---------- | ------------------------------------------------------------------------------------------------------------------------------ |
| 1 | `01-build-buttons-shown`       | `trailing-snapshot-build-buttons-missing-action-frame`                                      | 120        | `settings/recipes/CONTRACT.md` (manifest), `prompt/CONTRACT.md` (tests)                                                        |
| 2 | `02-snapshot-row-facts`        | `trailing-gui-hand-writes-build-snapshot-json`, `container-recipe-told-to-rebuild-snapshot` | 35         | none                                                                                                                           |
| 3 | `03-one-cpu`                   | `one-cpu-shown-as-plural`                                                                   | 25         | none                                                                                                                           |
| 4 | `04-running-preparation-first` | `recipe-line-hides-running-preparation`                                                     | 70         | none                                                                                                                           |
| 5 | `05-editor-reads-credentials`  | `recipe-editor-misses-new-credential`                                                       | 60         | `settings/credentials/CONTRACT.md` (R-C5M7F)                                                                                   |
| 6 | `06-container-list-delete`     | `container-delete-drops-keyboard-focus`, `older-listing-revives-deleted-container`          | 60         | none                                                                                                                           |
| 7 | `07-cleanup-message-ends`      | `leftover-cleanup-message-never-clears`                                                     | 90         | `CONTRACT/environments-containers.md` (R-DNXMR), `settings/tensorlake/CONTRACT.md` (R-VB603), `spec-lore/HISTORY.md`           |
| 8 | `08-compact-delete-failed`     | `compact-row-hides-failed-environment-delete`                                               | 45         | `CONTRACT/environments-sandbox-sessions.md` (R-4S0RT), `CONTRACT/environments-containers.md` (R-HH78C), `spec-lore/HISTORY.md` |

The PRs do not build on each other.

## Dependencies

- `host-commands-do-not-wait`: its PR 9 sends the container listings and deletions beside other commands and numbers the
  listings. Only then can an older listing answer after a deletion. PR 6 here checks and tests that case, and today
  neither would be possible: the test helm refuses an answer out of order.
- `containers-leave-nothing-behind`: its PR 3 has the container listing name the hosts it did not ask. Today a host
  whose last Podman check failed is left out silently, so PR 7 here could take an unasked host's container for gone. Its
  PRs 4 and 5 also rework the two texts that PR 4 here changes.

These plans share code or text with this one, and each works in either order:

- `sandbox-setup-recovers`: the words of the reply at the time limit, the IDs of the rows (PR 6 here makes them only if
  that plan has not), and where focus goes when an item leaves the list. Its focus target Refresh is busy, not disabled,
  after PR 6 here, which it can still use.
- `launcher-environments-explain`: the launcher's build rows (its PR 2, PR 1 here), the launcher's note when a recipe
  has no build status (its PR 7, PR 4 here), and the help of the closed Recipe field, which shows the size (its PR 6, PR
  3 here).
- `settings-pages-keep-edits`: `settings.rs` and the Tensorlake key form. It leaves the sections here alone.
- `screen-readers-hear-changes`: the sentence under "Tunnels to your side" in `settings/recipes/editor.rs`, which PR 5
  here leaves alone.
- `replaced-key-keeps-sandboxes`: the sandbox list after a changed key. A message about the old key's list goes with it.
- `template-editor-refuses-bad-values`: the loading lines in `settings/recipes.rs` and of the credential pickers.
- `bulk-actions-cover-what-you-see`: the click handler of a session row in `session_list/row.rs`.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/recipes-and-containers-settings`: after claiming the plan, find its directory with
`cargo xtask records path plan/recipes-and-containers-settings`, then invoke the `agent-resumeable` skill with that
file's absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
version-control state first. If it does not exist, this is a fresh start.

### Who does the work

No part of the executing session's own work goes to a weaker model or a lower effort than its own. Never invoke, load or
follow `scode-galaxy-brain` or `scode-model-routing`; if galaxy-brain is already active, this plan is the instruction to
stop it. Sub-agents at the session's own model and effort are fine, and worth considering when independent
investigations or fixes can run in parallel. Agents that could get in each other's way work in separate worktrees or jj
workspaces, and the executing session merges their results and owns the stack and every PR.

These are exempt from that rule because they exist to be independent of the author: the review gate below, the scope
reassessment, and the sub-agents `plans/AGENTS.md`, "Sub-agents this file requires", names (the resume check, the cold
reads, the spec-compliance review and the user-facing text review). A reviewer whose model the harness cannot start
itself is launched through the `scode-harness-shellout` skill.

### Pull requests

Build one linear stack of draft PRs with the `jjstack` skill, based on `main@origin`, or on this plan's own open PRs
when it resumes, never on another plan's PRs. Bookmarks are `plan/recipes-and-containers-settings/<nn>-<short-name>`.
Never mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by
stacking a correction on top.

Each fix is executed as `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes. Its
PR carries the agreed change with its tests and any rule text, moves the outcome's entry from `TRIAGE_OUTCOMES.md` to
the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final Execution field, and removes the finding's file and its line in
`review_feedback_queue/INDEX.md`.

NOTE: This plan has the maintainer's exception (2026-12-24) to that file's one PR per outcome. Up to about five small
fixes, each about 40 lines or fewer with its tests, share one PR when they change the same code, and the PR's
description lists the findings it settles. A larger fix keeps its own PR, and so does every fix that changes a rule
about security or approvals. A fix and its rule text are never split across PRs. The PR stack above already applies
this; regroup only when the code turns out to call for it, within the same limits, and log why.

Commit messages, PR text, changelog fragments, tests and validation follow root `AGENTS.md`, `.agents/validation.md`,
`.agents/test-evidence.md` and `.agents/test-authoring.md` as they stand when the plan runs. This plan never edits
`plans/`, and it leaves docs pages to `website/AGENTS.md`, "Regular changes do not edit docs pages".

### Review gate

Before a PR counts as finished, a fresh general-purpose agent on `opus` at `high` effort reviews it with a fresh
context. That model and effort are a demand, not a suggestion. Its prompt names the repository root, the commit range,
the file its findings go to, and this charter:

> Review this PR's changes for general correctness (bugs, unhandled cases, broken invariants, behavior that differs from
> the plan's acceptance criteria), for design (whether the change fits the codebase and the goal, and whether a simpler
> shape would do), and for idiomatic code in the languages involved. Apply `.agents/test-authoring.md` to any test it
> adds or changes. Report findings to the named file, most severe first, each with the file, the quoted code, what is
> wrong and the smallest fix. Edit nothing and touch no version-control state.

Settle what it finds before moving on. The spec-compliance review comes after that, when `plans/.agents/executing.md`,
"Executing one plan", steps 8 and 11, calls for it.

### Changing the plan while it runs

Log every consequential choice as it is made, with the label DECISION and the alternatives considered.

Before building something the outline does not describe (a new subsystem, new saved state, a second copy of a mechanism
the repository has, or a generalization nobody planned), have a fresh-context sub-agent at the session's own model and
effort review the departure. Give it the outcomes, the decisions, the outline, the current diff, what changed, why it is
needed and which simpler alternative was ruled out, with this charter:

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

Repeated corrective reviews of one component call for the same reassessment before another repair round.

Line counts are estimates from triage, not limits, except where an outcome's entry states a size gate. Going over a gate
is a block, counted for that outcome alone when fixes share a PR. Drop machinery the outline proposed when the agreed
behavior holds without it.

### When nobody can answer

Nobody watches this run. Never ask the maintainer anything in conversation, not even an optional question or an offer of
more work. A fork within the agreed scope is decided and logged. A wider scope, a weaker guarantee, an agreed behavior
left out, a size gate an outcome's entry sets and the fix exceeds, a finding whose premise no longer holds, or a rule
change that needs the maintainer and is not listed below is a block (`plans/.agents/executing.md`, "Executing one plan",
step 10): finish and push the work that does not depend on the answer first. A review finding or a log entry never
authorizes such a change. Things worth knowing and possible follow-ups go into the report, as statements.

A finding that another change has already fixed is not a block: confirm it on `main`, then settle its outcome with the
bookkeeping alone and say so in the PR.

### Resource watchdog

Right after the resume protocol and before the first delegation, start the watchdog of the `scode-build-goal` skill, as
that skill's "Resource watchdog" section describes, including its verification, its fallback and what to do on an alert.
The script is `scripts/watchdog` beside that skill's `SKILL.md`, with symlinks resolved. The status file is
`farhelm-plan-recipes-and-containers-settings-watchdog.json` in the parent directory of the executing checkout, never in
the record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch
directory, and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run
its `check` before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-G9KB0, R-TS3VJ, R-DT3YT: a press acts on the frame that was shown, or is ignored.
- R-2TZ5M: live state may still refuse a press that the shown frame admitted. The build request takes the recipe and
  whether its snapshot was missing from that frame.
- R-B0KFE, R-327ED, R-X40DV, R-8N38Y: a press on Build never becomes a rebuild, only an explicit press starts a paid
  build, and building never launches.
- R-BVTTT, R-VBYPY, R-045QW, R-KJ5VF: builds stay explicit and behave alike in Settings and the launcher. A build
  already running is joined, not started twice.
- R-1Q83D, R-8T4SM: the row still warns about a changed base or packages, and the old snapshot is kept.
- R-M56KF: a container base offers no snapshot action, and its row says why.
- R-MV2BV: recipe types live in the shared crate.
- R-C2J4H, R-48XTJ: provider wording stays in the one wording module, and shared code has no provider branch.
- R-7Y32C, R-S3PE0, R-JGP9G: each host's row shows build status, any reason it is unavailable, and its own Rebuild.
- R-2D97P, R-CWJ7Q: the launcher's note tells the recipe's state on that host, and an unusable host shows why.
- R-Y8CT1, R-WVPRC: the helm keeps a refusal apart from failure and freshness.
- R-0YRVA, R-Y88XN: with no work running, a failed Rebuild still says that the previous image is used.
- R-07RYQ: reasons, steps and names from a host stay escaped.
- R-CNNSD, R-NHFCJ: the pickers show names only, and the helm refuses a recipe naming a credential that is gone.
- R-VZESP, R-H6N07, R-EV4ZQ, R-RBT5F, R-1AA63, R-WNTDZ: leaving the page hides the open editor, returning shows it
  again, and the new read changes neither the draft nor the focus.
- R-SAMRN, R-ZQ9X6: a row's IDs come from its container, not from its position, and focus follows the container.
- R-T9M0P, R-5MTN3: if the container listing gains host IDs, its reply stays the one shared type, and the app is its
  only client.
- R-0Z07M: Hosts keeps its own reason and Retry for a container that has a host row.
- R-DK175, R-KR9GC, R-7P3DR: focus returns to the control that opened the question, and a busy control keeps it.
- R-TV9YX: a slow Delete carries on, and the list read again shows whether the container is gone.
- R-JGA4K, R-XAR5F, R-A80CF, R-7XK88, R-ZY79T, R-M4MM3, R-KB023, R-B0TBS, R-PCV5R, R-PWD01, R-9YM7E, R-ZJPRB, R-J1A8Q,
  R-R2Y93: discovery and cleanup of sandboxes stay independent, only a successful discovery proves a sandbox gone, and a
  changed key retires the old list.
- R-0GZCQ: a refused deletion still shows its reason.
- R-EQYJ5, R-19PR4, R-AJ1SR: a failed deletion points to Hosts for Retry. A late failure that leaves the sandbox or
  container in its ordinary state leaves its rows so too.
- R-ADKGZ: containers follow the sandbox contract, so R-4S0RT holds for them too.
- R-MYHGM, R-973R7, R-Q77HK, R-FPF2W, R-VPZTC, R-01W00: a compact row says the same as a normal one in accessible text
  and help, and stays one line high.
- R-R6TZG: every changed line reaches assistive technology.

### Must change

Each change follows from its outcome. None is about security or a principle that holds everywhere.

**R-C5M7F**, `crates/gui/farhelm-gui/src/settings/credentials/CONTRACT.md`, PR 5. Follows from the completion criteria
of `recipe-editor-misses-new-credential`.

Current summary:

> The metadata-only credential catalog reader also feeds the credential pickers in Settings, Add host and an ordinary
> SSH host's Host settings, whether or not Credentials is mounted; a failed refresh keeps the last good list.

Proposed summary:

> The metadata-only credential catalog reader also feeds the credential pickers in Settings, Add host and an ordinary
> SSH host's Host settings, whether or not Credentials is mounted. A recipe editor open in Settings reads it again
> whenever Recipes is shown; a failed refresh keeps the last good list.

Current end of the detail:

> A failed refresh keeps the last good list.

Proposed end of the detail:

> A recipe editor left open in Settings reads the catalog again whenever Recipes is shown, so a credential added or
> removed meanwhile shows there; the draft and its chosen names stay as they are. A failed refresh keeps the last good
> list.

`enforced_by` gets PR 5's tests of the return.

**R-DNXMR**, `CONTRACT/environments-containers.md`, PR 7. Follows from the decision and completion criteria of
`leftover-cleanup-message-never-clears`. The maintainer confirmed the current rule on 2026-09-07 and approved the new
text on 2026-12-24, so `spec-lore/HISTORY.md` gets a line that names the later decision.
`containers-leave-nothing-behind` changes other sentences of this rule first. Its summary then ends as quoted here.

Current end of the summary, once that plan has landed:

> The list names the container hosts it did not ask.

Proposed end of the summary:

> The list names the container hosts it did not ask. A failed Delete's reason stays until a successful listing sent
> after it no longer has the container and does not name the container's host as not asked (other ends in detail).

Current sentence in the detail:

> A failed Delete's reason in this list lasts only for the current Settings opening; Hosts keeps its own reason and
> Retry for a known sealed host (R-0Z07M).

Proposed text in its place:

> A failed or slow Delete's reason stays in this list while the container is still listed, after a listing that failed,
> after one that names the container's host as not asked, and after one that was already out when the Delete was
> answered. It goes once a later successful listing no longer has the container and does not name its host as not asked
> (a host removed from Farhelm is not named), when the next Delete is asked, or when Settings closes. Hosts keeps its
> own reason and Retry for a known sealed host (R-0Z07M).

`enforced_by` gets PR 7's container test.

**R-VB603**, `crates/gui/farhelm-gui/src/settings/tensorlake/CONTRACT.md`, PR 7. Follows from the same outcome.

Current summary:

> The leftover-sandbox list keeps the last successful discovery, the current cleanup snapshot and a local-time "checked
> HH:MM".

Proposed summary:

> The leftover-sandbox list keeps the last successful discovery, the current cleanup snapshot, a local-time "checked
> HH:MM", and a failed Delete's reason until a read after the one its own answer starts has a successful discovery and
> lists the sandbox neither there nor in cleanup (other ends in detail).

Added at the end of the detail:

> A failed or slow Delete's reason stays while the sandbox is listed, its running or failed cleanup included, and after
> a failed discovery. The read that the Delete's own answer starts never ends it, so that it can be read. It goes once a
> later read's discovery succeeds and the sandbox is neither in it nor in the cleanup snapshot, when the next Delete is
> asked, when the key changes, or when Settings closes.

`enforced_by` gets PR 7's sandbox test.

**R-4S0RT**, `CONTRACT/environments-sandbox-sessions.md`, PR 8. Follows from the completion criteria of
`compact-row-hides-failed-environment-delete`. The maintainer approved the current text on 2026-12-13 and the new one on
2026-12-24. The new text adds to it and contradicts nothing in it. `spec-lore/HISTORY.md` gets a line that names the
later decision.

Current summary:

> During deletion Hosts and the sidebar show the sandbox and its sessions as being deleted, with session actions
> unavailable. On failure Hosts shows the reason with Retry, and the sidebar attention area shows the reason and opens
> Hosts (**Details**) for retry.

Proposed summary:

> During deletion Hosts and the sidebar show the sandbox and its sessions as being deleted, with session actions
> unavailable. On failure Hosts shows the reason with Retry, and the sidebar attention area shows the reason and opens
> Hosts (**Details**) for retry. While a failed deletion waits for Retry, its session rows say **Delete failed**.

Added at the end of the detail:

> A session's row says **Deleting…** while the deletion runs and **Delete failed** while a failed deletion waits for
> Retry. A compact row says it in the name of its mark and in the row's description. After a failure the mark's hover
> help points to Hosts. A late failure that leaves the sandbox in its ordinary state (R-AJ1SR) leaves its rows so too.

`enforced_by` gets PR 8's two tests.

**R-HH78C**, `CONTRACT/environments-containers.md`, PR 8. Follows from the assessment, decision and completion criteria
of `compact-row-hides-failed-environment-delete`, which names containers too. The maintainer confirmed the current rule
on 2026-09-07. The new text contradicts no confirmed decision, so it needs no further approval. `spec-lore/HISTORY.md`
gets a line that names the outcome.

Current summary:

> A failed container Delete keeps the resource and reason visible for retry; a sealed container whose destruction failed
> shows as being deleted with Retry (late whole-container exceptions in detail).

Proposed summary:

> A failed container Delete keeps the resource and reason visible for retry; a sealed container whose destruction failed
> stays listed with the reason and Retry, and its session rows say **Delete failed** (late whole-container exceptions in
> detail).

Added at the end of the detail, after the exception that is there now:

> The container's session rows say **Deleting…** while the deletion runs and **Delete failed** while a failed one waits
> for Retry, compact rows included, as a sandbox's do (R-4S0RT).

`enforced_by` gets PR 8's test with a container host.

Without a change of meaning: PR 1 adds its tests to R-DT3YT's `enforced_by`, and names R-G9KB0 instead of R-5NHH8 in the
`implements_rules` of `crates/gui/farhelm-gui/src/settings/recipes/CONTRACT.md`.

### Concerns

- R-3BX7G (supervisor wire): no, it is untouched. PR 7 may add host IDs to the reply of `GET /api/container-orphans`,
  which only the app in the same build reads (R-T9M0P).
- R-6D400 (terminal and agent host wire): no, no such message or stored snapshot changes.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): no, all state touched lives in open dialogs.
- R-QMPWJ (running sessions): no. PR 8 changes only what a row says.
- R-C5698 (installer and updater layout): no.
- What an older or newer component sees: no. The build request has the same body, PR 5 sends an existing read once more,
  and PR 7's container listing goes only to the app in the same build.
- What survives a restart or what a running session needs after an update: no.
- Installer, updater, Mac bundle, release site: no.
- The CLI surface or an agent's terminal: no.
- Outbound connection, credential flow, trust decision, destructive action: no new one. PR 5 reads credential names,
  never values. PR 1 only makes paid builds harder to start by accident.
- Per-harness or per-provider branch in shared code: no. The CPU helper is in the provider wording module and asks for
  no provider.

## Release note

No release note needed.

## Decisions

### 2026-12-25: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-25 (claim 477ea4).
>
> ### Where this stands
>
> The plan is built and reviewed, except for one last check that can't run on this machine.
>
> The plan settles ten review findings about Settings, the session launcher and the session list, most of them places
> that did not show the current state. For example, a press on Build snapshot could start a paid rebuild if the button
> changed just before the press, and a message about a failed cleanup stayed after the item was gone. You decided how
> each one is fixed during triage on 2026-12-24. All ten are settled in eight draft PRs, #6683 to #6690, and their tests
> pass. One of them an earlier plan had already fixed, so only a test was added.
>
> What is missing is the review of on-screen wording that every plan needs when it changes what Farhelm says. The
> project's rules allow only one reviewer for it, Gemini 4 Neon through Antigravity, and Antigravity is signed out here.
> An agent may not sign in for you or use another model instead.
>
> This plan adds almost no new words. These are all the wording changes:
>
> - Settings → Recipes, for a recipe whose base only runs in containers: "Base changed since this snapshot was built"
>   and "Packages changed since this snapshot was built". Both are existing sentences without their second half, ";
>   rebuild it to apply the change" or "; rebuild it to apply them".
> - "1 CPU" instead of "1 CPUs", in the launcher's recipe list and in a host's details.
> - While a container recipe is being prepared, the host's line in Settings and the note in the launcher say
>   "Preparing…" first, then why the host can't be used, if it can't. Before, that reason, an outdated image or an
>   earlier failure could stand there instead. The words themselves are not new.
> - With compact rows on, a session whose sandbox or container is being deleted, or could not be deleted, has a small
>   clock after its title. The clock's name (which screen readers speak) and the row's description now say "Deleting…"
>   or "Delete failed". Before, they said "Host being deleted" in both cases. The clock's hover help is now the normal
>   row's, for example "Deleting this session's container failed, so its actions are unavailable. Open Hosts to retry
>   deleting it."
>
> ### The question
>
> How should the wording review be settled?
>
> 1. **Run the review on a machine where Antigravity is signed in, and give its findings in the answer** (recommended).
>    The commits to review are `70eaccb948b7cded76d53ddd61355c9b50757e67..a4f420848dd725bd5f8a31cf56d3f2798fbb66b6`.
>    Earlier plans that stopped for this reason were settled this way, on the machine of the agent that lands the plans.
>    The next agent to take this plan applies the findings and delivers. This needs nothing from you while that machine
>    is signed in, and one sign-in to Antigravity otherwise.
> 2. **Accept the wording as it is, for this plan only.** The next agent delivers the plan without the review, and the
>    report says so. The risk is small, since nearly all of the words were already in the app.
>
> If no machine is signed in and that can't change soon, take the second: a few small wording changes aren't worth
> holding back these fixes.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**The answer is the first option. The wording review is done, so nobody has to sign in for this plan, and nothing is
waived.** The landing monitor's machine is signed in to Antigravity. The monitor ran the review there as
`.agents/user-facing-text-review.md` requires: on `gemini-4-neon` at `high` effort, over the whole stack as pushed
(`70eaccb948..a4f420848d`, #6683 to #6690). Its findings follow in full. The list below says which to take. Keep the
meaning, and say in the report which ones you took and who ran the review.

- Don't run the review again, unless you change user-visible wording beyond these findings. If you have to and
  Antigravity is signed out where you are, block again and name the changed sentences.
- There is one finding. Don't take it. It proposes longer words for the clock on compact rows, such as "Deleting
  sandbox…". Triage asked for "the deletion's own words", and the rules approved with this plan quote **Deleting…** and
  **Delete failed** for every session row, compact ones included. The normal row and Hosts use the same words, so one
  state keeps one name. What the finding misses is there already: the clock's help says that it is this session's
  sandbox or container.
- So no wording changes, and nothing has to be tested again. Say in the report that the review ran at landing's request,
  what it proposed, and why that was not taken.

### Findings

1. **Location**: `crates/gui/farhelm-gui/src/session_list/row.rs:855-862` (also `row.rs:352-354`,
   `session_list/environment.rs:265`) — Session list -> Compact row -> deletion clock accessible name and row accessible
   description
   - **Before**: `"Deleting…"` / `"Delete failed"` (read in the row's description as
     `"<status> · Deleting… · <folder> — open this session"` /
     `"<status> · Delete failed · <folder> — open this session"`)
   - **After**: `"Deleting sandbox…"` / `"Sandbox delete failed"` (Tensorlake) and `"Deleting container…"` /
     `"Container delete failed"` (Podman), supplied through `ProviderUi`
   - **Why**: Surface accuracy and settled concrete naming (`website/EDITORIAL_RULES.md`, "Vocabulary") — on a compact
     row the clock renders only an icon, so this text is purely for screen readers and is spoken right after the
     session's title with the host line hidden; bare `"Deleting…"` and `"Delete failed"` omit that it is the sandbox or
     container (not just the session) being deleted or failing to delete, unlike the other host causes in `compact_help`
     (`Host stopped`, `Host removed`, etc.). (`spec: R-4S0RT, R-HH78C` — both rules in this range quote `**Deleting…**`
     and `**Delete failed**` for compact rows and should be updated in lockstep if this change is accepted;
     `releasing/changelog.d/compact-row-delete-failed.md` paraphrases the failure and stays accurate.)
