# A folder choice stays with the machine it was made for

In the session launcher, a folder you took from a machine is never launched on a different machine without you choosing
the host or the folder again, and going back from a new sandbox or container brings your folder back. The folder field
and saved templates also stop saying things that are not true.

## Goal

- A folder taken from a host's history still refuses Launch after that host starts connecting to a different machine,
  also when the user switched to a managed checkout and back in between.
- A click on a recent folder that lands just as the host starts connecting to a different machine ties the folder to the
  machine whose list offered it. Launch then refuses with the message history folders already use.
- A template that names both a machine and a folder ties that folder to that machine. If the host connects to another
  machine before Launch, Launch refuses with the message history folders already use.
- Choosing New container or New sandbox and going back to an existing host brings back the folder the form had before.
  Picking a different host then replaces it only if the user had not typed or picked it, as any host change does. When
  the form opened on a new environment, so there was no such folder, the host's usual default loads, also when a managed
  checkout was chosen in between.
- After a launch is refused because of the folder, the red mark on the folder goes away as soon as the host's connection
  changes. A new check marks it again only if the folder is still wrong. The refusal beside Launch stays.
- After a template, or Undo of its permission change, sets the folder, the folder list opens unfiltered.
- New's folder and Replace with's name show hidden and direction-changing characters visibly, as Clone's do, and an
  unedited value is sent exactly as it was. They stay visible after an edit too.
- The template editor refuses to save a new sandbox or container with no recipe, and says to choose one.
- The template editor refuses to save a new sandbox or container together with a folder other than its home, and says so
  at the folder.
- Save as template on a clone offers the default name without its number.
- Save as template does not tick Permissions because the session was cloned from a command. It ticks them after the
  user's own choice. Cloning an agent session counts as that choice.

## Outcomes

- `checkout-detour-drops-folder-machine-check.md` (`fix code`): stop clearing the folder's tie to its machine on the
  detour through a managed checkout, by removing the two small blocks, and add the return trip to the existing test.
  About 25 lines. PR 1.
- `recent-folder-click-binds-live-machine.md` (`fix code`): refuse the click when the host's current history no longer
  lists the folder, as search does, or carry the machine with the drawn row. About 35 lines. PR 1.
- `template-folder-follows-host-to-new-machine.md` (`fix code`): when a template names both a machine and a folder, bind
  the folder to that machine as history folders are, so Launch refuses with the existing message. About 45 lines. PR 2.
- `leaving-new-environment-leaves-folder-at-home.md` (`fix code`): either restore the folder the form had before the new
  environment was chosen, or treat the folder as untouched and load the host's usual default again. Update the test that
  pins home. About 90 lines. PR 3.
- `folder-refusal-mark-survives-reconnect.md` (`fix code`): remember the host connection the refusal came from, and stop
  using its words for the folder mark once the connection changes. About 50 lines. Size gate: a diff over about 100
  lines blocks. PR 4.
- `permission-undo-leaves-folder-list-filtered.md` (`fix code`): turn the folder list's filtering off whenever a
  template or its undo sets the folder. About 25 lines. Size gate: a diff over about 100 lines blocks. PR 5.
- `new-folder-field-shows-hidden-characters-raw.md` (`fix code`): show New's folder, and Replace with's name, with the
  revealed view Clone uses while the text is still the prefilled one. About 25 lines. PR 6.
- `template-editor-saves-missing-recipe.md` (`fix code`): refuse saving while the recipe is empty, with the words the
  other save path uses. About 25 lines. PR 7.
- `template-editor-saves-folder-with-new-environment.md` (`fix code`): either refuse saving and point at the folder, or
  reset the folder when a new environment is chosen. About 40 lines. PR 7.
- `cloned-checkout-saves-numbered-base-name.md` (`fix code`): offer the unnumbered name for a clone's default name too,
  with a test. About 25 lines. PR 7.
- `cloned-command-preselects-template-approvals.md` (`fix code`): keep a separate signal for the escalation notice, and
  let the template editor tick Permissions only after the user's own choice. About 50 lines. PR 8.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding, except for the one
phrase that the maintainer's later answer about hidden characters after an edit replaces (below).

## Decisions already made

### The maintainer's

- Launcher behavior, 2026-12-24, "Fix them all": the last choice wins, Launch waits for or includes what the user sees
  being filled in, and focus and typed text stay where they are.
- Templates that act wrongly or leave the user stuck, 2026-12-24: fix those, leave the rest. The template folder is one
  to fix.
- Saving something that can never work, 2026-12-24, "Fix them all": the editor refuses with the reason, or the limit
  goes away. Templates that are already stuck can be deleted.
- Hidden text, 2026-12-24, "Fix all": every question and card shows the whole action or says what it can't show.
- The click on a recent folder follows the product council's opinion, 2026-12-24.
- The refusal mark and the list filter were settled by existing rules (R-6F1W6, R-ZW3TV), with the size gates above.
- Saving a cloned agent session as a template, 2026-12-24, "Yes, keep them ticked": Permissions starts ticked, as today,
  because the session's level counts as the user's choice. An older session that recorded no level starts with it
  unticked. This settles what the outcome's "only after the user's own choice" means for these clones.
- Hidden characters after an edit, 2026-12-24, "Keep showing them": New's folder and Replace with's name work as in
  Clone for as long as the characters are there. A spelling such as `<U+200B>` typed there by hand stands for that
  character. This widens the outcome's "while the text is still the prefilled one", which it replaces.
- Rule wording, 2026-12-24, "Approve as shown": the texts marked approved under "Must change" are used word for word.

### The planner's

- Recent folder: carry the machine with the row, the outcome's second alternative. It is smaller than a new check shared
  with search, it is what R-CK99T says word for word, it does not depend on when the list redraws, and the user gets the
  existing explanation instead of a click that does nothing. Search keeps its own check.
- Leaving a new environment: restore the folder instead of loading the default. It keeps typed text, which is the
  maintainer's stated principle. The default is loaded only where the form never had a folder for a real host.
- Clone of a sandbox or container session, moved to Existing host: load the host's default. The cloned folder is a path
  inside the old environment, so restoring it would name a path on the wrong machine.
- A template that names only a folder stays untied, and so does a folder and a host from two separate templates. The
  outcome covers a template that names both.
- Template editor and folder: refuse instead of resetting. A refusal covers every way to reach the combination,
  including older templates, matches R-BKGDB, and does not discard typed text.
- A host's default waits while a managed checkout is chosen, on every route and not only after a new environment. That
  is one existing condition; limiting it to one route would need extra state. So New with a checkout chosen before the
  recent folders loaded also gets the host's default on going back to Folder, where it showed home before.
- The connection behind a refusal is kept on the launcher, not passed through the launch request, because only the
  folder mark needs it.

## Implementation outline

Paths are under `crates/gui/farhelm-gui/src/`. All findings were confirmed by reading the code, and none was reproduced.

### PR 1: history folders keep their machine

- `launcher/draft.rs`: in `choose_destination` and `choose_repository`, remove the blocks that set `folder_install` to
  `None` when the folder is touched. `folder_installation_moved` already ignores the tie while a checkout is chosen, so
  the checkout itself is not refused. Correct the comment that says the folder gives up its installation (R-EJQPF,
  R-AQDRR, R-YX48Z, R-RQJD1).
- `launcher/view/folder_list.rs`: `FolderChoice::Recent` holds the folder and the `Install` of the host whose history
  offered it. `folder_choices` fills it in, and `choose_folder` passes it to `LaunchDraft::take_history_folder`. When
  the host has moved, the existing `folder_installation_moved` refusal and message apply (R-CK99T, R-GTHSB, R-505C2).
- Manifest: add `R-505C2` to `implements_rules` in `launcher/CONTRACT.md`. The launcher decides that promise, and
  nothing routes the rule to it today.
- History, in `spec-lore/HISTORY.md`: "2026-12-24 (R-EJQPF): the maintainer decided that a folder from a host's history
  stays bound to its installation when the user switches to a managed checkout and back, and approved the wording. Until
  then the launcher dropped the tie there on purpose. Source: triage outcome
  `checkout-detour-drops-folder-machine-check.md`, plan `folders-stay-with-their-machine`."
- Not built: a check of the live history shared with search, or a new message. The keyboard path re-reads the rows and
  needs no change.
- Tests: extend `draft_tests.rs::a_history_folder_stays_on_its_installation` with the return trip through both
  functions. In `folder_default_tests.rs`, take a row's choice, retarget the host to a machine that lists the same path,
  deliver the choice, and expect the refusal. `choose_folder` is private, so the test needs a small test-only way in,
  like `folder_field_list_for_tests`. No click has to land before a redraw.

### PR 2: a template's folder is tied to the template's machine

- `templates/apply.rs`, `replay`: keep `Install::of` for the host the template matched. When the same template also sets
  a Folder destination, call `LaunchDraft::take_history_folder` with it instead of `edit_folder`. Both have the same
  guards. A later host or folder choice ends the tie as it does today, and `launcher/request.rs` already refuses with
  `FOLDER_INSTALLATION_MOVED` (R-N5PTQ, R-EJQPF, R-P14BV, R-VBXRE).
- Update the docs of `folder_install` and `take_history_folder`, which speak only of history.
- Manifest: add `crates/gui/farhelm-gui/src/launcher/launch` to `depends` in `templates/CONTRACT.md`. `apply.rs` already
  uses that module, and this PR relies on its refusal.
- History, in `spec-lore/HISTORY.md`: "2026-12-24 (R-EJQPF, R-N5PTQ): the maintainer decided that a folder set by a
  template that also names its host stays bound to that installation, as a folder from the host's history does, and
  approved the wording. Source: triage outcome `template-folder-follows-host-to-new-machine.md`, plan
  `folders-stay-with-their-machine`."
- Not built: a tie for a folder-only template or across templates, or a new message.
- Tests, in `templates/apply_tests.rs`: after applying a template with host and folder, retargeting the row makes
  `folder_installation_moved` true; a folder-only template stays untied; choosing the folder again clears the refusal.

### PR 3: the folder comes back after a new environment

- `launcher/draft.rs`: add one field that holds the folder and its tie while a new environment is chosen. `place_on`
  fills it when going from Existing host to an environment, leaves it alone between two environments, and puts it back
  when the target becomes none. `choose_host` clears the target directly today: when one is set it calls
  `place_on(None)` first, then applies the ordinary host-change rules (R-QNDMB, R-GHNGD). `pick_host` in
  `launcher/view/host_picker.rs` then no longer needs its own `choose_runs_on` call.
- Picking a host is also choosing the host again under R-EJQPF, so a folder the user took comes back without its tie on
  that route, as today. The tie comes back when the environment is left without picking a host.
- `seed_target` always sets aside an untouched `~` with a pending default, in place of whatever the draft held. New
  beside an environment session has that underneath already, and Clone of one must not bring back a path from inside the
  old environment (R-WF938, R-9Y3T0, R-QFTN1). No branch on the mode is needed.
- `settle_folder_default` in `launcher/view/history.rs`: go on only while `LaunchDraft::folder_default_waiting()`, in
  place of the test for a pending default. The default then survives an environment and a managed checkout, and settles
  when the folder shows again (R-6F4V1, R-XH3G1). `folder_default_waiting` is already false in both cases, so Launch
  does not start waiting. The method of the same name in `draft.rs` keeps its behavior. The target test before the call
  in `launcher/view/hook_question.rs` becomes redundant and can go.
- The field is part of the draft, so a permission Undo restores it with the rest (R-JDHR5).
- Not built: any change to a Clone whose environment cannot be identified. It opens on an existing host with the
  session's directory, as today (`open_clone` in `launcher/entry.rs`).
- Update the docs that this makes untrue: `choose_runs_on` ("with the folder left at `~`"), `seed_target`, `place_on`,
  `settle_folder_default`, and those of the tests named below. `checkout_tests.rs` quotes R-6F4CH's summary; quote the
  new one.
- Tests to change: `environment_view_tests.rs::leaving_new_container_shows_the_drafts_folder_in_the_field` expects the
  original folder in the draft and in the field, and `environment_tests.rs`'s
  `a_seeded_environment_has_the_segments_effects_and_chooses_nothing` expects the pending default on leaving.
  `entering_a_container_sets_the_home_folder` and `draft_tests.rs::a_managed_checkout_neither_waits_nor_is_seeded`
  should hold as they are, since both work on the draft alone.
- Tests to add: a typed folder and an untouched one, each left for the same host and for another host; environment to
  environment and back; the tie restored on the draft through `choose_runs_on(ExistingHost, None)`; New beside an
  environment session, then a host, a typed folder, New container and back, which keeps the typed folder; Clone of an
  ordinary session; Clone of an environment session; Clone of a container session with a managed checkout, then an
  existing host, then Folder, which gets the host's default; Clone of an ordinary managed-checkout session, then New
  container, then Folder, which gives the container's home, then the source's host, which gives the source's directory
  again; the same Clone moved to another existing host, then Folder, which gives that host's default; a first history
  reply that arrives while an environment is chosen, a reconnect, and the default taken from the second reply.
- Uncertain: this is the largest change. Other view tests may pin a default that settles behind a managed checkout.

### PR 4: the folder mark follows the connection

- `launcher/view.rs`, `submit`: just before `launch::start`, keep the `CheckKey` (host, connection and folder) that
  `check_key` in `launcher/view/folder_check.rs` gives. `folder_problem` uses the refusal's words only while `check_key`
  still gives an equal key (R-6F1W6, R-X1DWV). An absent key never matches: there is none for a managed checkout or a
  host that is not connected (R-E2B4V). It must not be taken earlier: a press that wakes a host returns from `submit`
  before that point, and the launch goes out on a later connection.
- Not built: a second definition of "same connection", or any change to the refusal beside Launch or to how folder
  checks run. On the same connection the refusal still wins over an earlier passing check, as
  `folder_check_tests.rs::a_folder_refusal_marks_the_field` pins.
- Test: refuse a launch for its folder, reconnect the host, and expect no mark before the new check answers, and none
  after it succeeds.

### PR 5: a folder that was set does not filter the list

- Call the existing `folder_picked` in `apply_now` (`launcher/view.rs`) when an applied template carries a folder or the
  folder draft changed, and in `undo_escalation` (`launcher/view/escalation.rs`) when the folder draft changed. A
  template that sets the very text the user typed leaves the draft equal, so `BatchApplied` has to say that a folder was
  set. Call `drop_folder_highlight` first: it also clears `enter_can_submit`, and `folder_picked` clears the highlight
  it tests. When nothing set the folder, a typed filter stays (R-ZW3TV).
- Manifest: add `crates/gui/farhelm-gui/src/launcher/search` to `depends` in `launcher/launch/CONTRACT.md`.
  `escalation.rs` already uses it.
- Tests: extend `escalation_tests.rs` and `folder_list_tests.rs` (model:
  `a_path_from_search_does_not_filter_the_next_list`), including a template that sets the path already typed.

### PR 6: hidden characters are visible

- In `Input::spelling` (`launcher/view/shown_text.rs`), use the `Editable` spelling for the folder and for the name in
  Clone and Replace with (R-07RYQ, R-3K9DF, R-YQCPT). The folder needs no test of the mode, because Replace with and
  Restart with hold it. New's own name stays as it is, because the outcome does not cover it. A name from a template
  saved before R-MHSFN's check can still show hidden characters raw (R-GAE06).
- The spelling stays after an edit, as the maintainer decided. A complete spelling such as `<U+200B>` typed by hand in
  these fields then stands for that character, as in Clone's fields and the command line, which the maintainer accepted
  for the fields that were editable on 2026-11-18.
- Update the module docs: the list of fields, the "Raw" entry and the sentence about 2026-11-18.
- History, in `spec-lore/HISTORY.md`: "2026-12-24 (R-YQCPT, R-3K9DF): the maintainer decided that New's folder and
  Replace with's session name keep showing hidden characters spelled out after an edit, as Clone's fields do, rather
  than only until the first edit. A spelling typed there by hand stands for that character. This extends the acceptance
  of 2026-11-18 to those fields. Source: planning question `new-folder-after-edit` of
  `folders-stay-with-their-machine`." In `spec-lore/crates/gui/farhelm-gui/src/components/HISTORY.md`, record R-3K9DF's
  second exception with the same date and source.
- Tests: New beside a session whose folder holds U+202E shows `<U+202E>` and sends the original bytes, untouched and
  after an edit beside the spelling. The same for Replace with's name. A picked recent folder that holds U+202E shows
  the spelling too.

### PR 7: templates that work and are named right

- Both refusals read the environment through `TemplateFields::launch_target()`, so an older template that stores only a
  recipe name meets them too (R-43XN2).
- `templates/fields.rs`, `Draft::refusal`: when the recipe is empty, refuse with the words of `without_recipe` in
  `templates/save.rs`, shared instead of copied. This checks presence only, not readiness (R-JWW47).
- `templates/fields.rs`, `Field::refusal` for the destination: when a new environment is set and the folder is neither
  empty nor `~`, refuse with wording like "a new environment starts in its home directory. Remove it, enter ~, or choose
  a managed checkout." It shows on the row and at Save (R-BKGDB, R-43XN2, R-72V1B).
- `templates/apply.rs`, `snapshot`: for a default name use `numbered_base()` when there is one, else `shown_name()`.
  `numbered_base` needs wider visibility. The name stays unticked (R-XHRZ4).
- History, in `spec-lore/HISTORY.md`: "2026-12-24 (R-NNAQK): the maintainer approved the wording that only the shared
  save check decides between Delete and "Delete permanently". The template editor's own further refusals do not count,
  because Undo can still restore such a template. Source: the rule wording approved during planning of
  `folders-stay-with-their-machine`."
- Manifest: add `crates/farhelm-helm/src/environment` to `wire_depends` in `templates/CONTRACT.md`. The template editor
  shows the helm's recipes and words them through the provider module (R-C2J4H), and nothing routes that rule to it
  today.
- Update the test comment in `templates/leave_tests.rs` that quotes R-NNAQK's old words, and the docs of `snapshot` and
  the name comment in `Candidate::from_draft`: a clone's default name is read without its number.
- Not built: a check in the shared template format or in export, which would strand templates that already exist.
- Tests: extend `editor_tests.rs::retained_choices_and_an_unusable_only_host_stay_in_reach` through Save; add both
  refusals to `fields_tests.rs`, also for a template with only the older recipe name; add a clone's numbered default
  name to `save_tests.rs`, beside `save_as_template_keeps_the_unnumbered_base_after_the_name_moved_on`. A stored
  template with an empty recipe still shows plain Delete, with Undo.

### PR 8: only chosen approvals are ticked

- `launcher/draft.rs`: add a flag to `AgentChoices`, for example `permissions_chosen`, so Reset choices clears it.
  `choose_permissions` and `edit_permission_flags` set it. Seeding from a cloned command or a legacy launch does not.
  `templates/save.rs` reads it wherever it now reads `permissions_explicit`, which stays as it is for the escalation
  notice, the recent-setups filter and the cleared-choice notice (R-VB8K5, R-GESSP, R-5RZZ4, R-T7TEN, R-QGM1Z). Update
  the module docs of `save.rs`, which name the old flag, and the docs of `wrapper_explicit`, which quote R-VB8K5's old
  words.
- An agent switch (`reconcile`) keeps the flag only when the held permission survives it: the draft held one, it is not
  the previous agent's default, and the reconciled permission equals it. Any other switch clears the flag. The previous
  agent's default counts as dropped even when the new agent's default is the same level, because R-8RFZD clears it and
  the new default is then filled in. With no previous agent, only the equality counts. Choosing the same agent again
  changes nothing. Otherwise a cloned Guarded Claude or YOLO Pi session switched to Goose would tick Goose's own
  default, which nobody chose (R-VB8K5, R-8RFZD). `permissions_explicit` is not touched, so the escalation notice stays
  as it is.
- Clone of an agent session, Restart with (its Reset choices included) and recent setups set the flag too, but only when
  the stored launch recorded a permission its agent offers. It is read from the launch as stored, before
  `request_permission` or `stored_permission` fills a missing one in (R-MHZA5, R-Q190K): for Restart with that is
  `Restart::opened`, not the baseline.
- History, in `spec-lore/HISTORY.md`: "2026-12-24 (R-VB8K5): the maintainer decided that Save as template starts with
  Permissions checked for the Clone of an agent session, because that session's level counts as the user's choice. The
  alternative was to check it only after a change in the form. A launch that recorded no level chooses none. Source:
  planning question `clone-permissions-ticked` of `folders-stay-with-their-machine`."
- Not built: removing `permissions_explicit` from command seeding. It looks as if that would not change the notice, and
  it would be smaller, but the outcome asks for a separate signal.
- Tests, in `save_tests.rs`: clone a command session and a legacy session, choose an agent, and expect Permissions not
  ticked. With no permission set the row is not offered at all, so the test accepts a missing row. After the user's own
  choice it is ticked. Clone and Restart with of an agent session that recorded no permission do not tick it either. A
  recent setup ticks it only when it recorded one. Clone a Guarded Claude session, or a YOLO Pi session, and switch to
  Goose: not ticked. Apply a template that resets Claude's permission, then switch to Goose: not ticked. Clone a YOLO
  Claude session and switch to Codex: still ticked, as YOLO. The escalation tests stay as they are.
  `clone_checks_its_launch_choices_and_offers_its_placement_unchecked` stays as it is.

## PR stack

| # | Bookmark                      | Findings                                                                                                                                | Size | Rule files edited                                                                                                                              |
| - | ----------------------------- | --------------------------------------------------------------------------------------------------------------------------------------- | ---- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| 1 | `01-history-folder-machine`   | `checkout-detour-drops-folder-machine-check`, `recent-folder-click-binds-live-machine`                                                  | 60   | `CONTRACT/launcher-flow.md`, `launcher/CONTRACT.md`, `spec-lore/HISTORY.md`                                                                    |
| 2 | `02-template-folder-machine`  | `template-folder-follows-host-to-new-machine`                                                                                           | 50   | `CONTRACT/templates.md`, `CONTRACT/launcher-flow.md`, `templates/CONTRACT.md`, `spec-lore/HISTORY.md`                                          |
| 3 | `03-folder-after-environment` | `leaving-new-environment-leaves-folder-at-home`                                                                                         | 110  | `CONTRACT/launcher-flow.md`, `CONTRACT/checkouts.md`, `CONTRACT/sessions-lifecycle.md`, `launcher/INTERNALS.md`                                |
| 4 | `04-folder-mark-connection`   | `folder-refusal-mark-survives-reconnect`                                                                                                | 50   | none                                                                                                                                           |
| 5 | `05-folder-list-filter`       | `permission-undo-leaves-folder-list-filtered`                                                                                           | 25   | `launcher/launch/CONTRACT.md`                                                                                                                  |
| 6 | `06-hidden-characters`        | `new-folder-field-shows-hidden-characters-raw`                                                                                          | 40   | `CONTRACT/session-creation.md`, `components/CONTRACT.md`, `spec-lore/HISTORY.md`, `spec-lore/crates/gui/farhelm-gui/src/components/HISTORY.md` |
| 7 | `07-template-saves`           | `template-editor-saves-missing-recipe`, `template-editor-saves-folder-with-new-environment`, `cloned-checkout-saves-numbered-base-name` | 90   | `CONTRACT/launcher-flow.md`, `CONTRACT/templates.md`, `templates/CONTRACT.md`, `spec-lore/HISTORY.md`                                          |
| 8 | `08-template-approvals`       | `cloned-command-preselects-template-approvals`                                                                                          | 60   | `CONTRACT/templates.md`, `templates/INTERNALS.md`, `spec-lore/HISTORY.md`                                                                      |

Sizes are lines with tests. Module files are under `crates/gui/farhelm-gui/src/`. "None" allows for new tests added to a
rule's `enforced_by` list. PR 3 builds on PR 1, which keeps the tie that PR 3 restores. PRs 6 and 8 stand alone because
they change rules about security and approvals.

## Dependencies

None. The queued plan `approvals-show-hidden-text` also edits `launcher/view/shown_text.rs`. The two changes agree in
either order, so only text can collide.

The queued plan `launch-answers-tell-the-truth` changes other parts of `launcher/view.rs` (`apply_now` included) and
`launcher/view/hook_question.rs`, and it also adds `launcher/launch` to `depends` in `templates/CONTRACT.md`. The order
does not matter: keep both changes in `apply_now`, and skip the manifest entry if it is already there.

The queued plan `trust-stays-with-its-machine` rewrites R-43XN2, which PR 7 relies on. What PR 7 needs from it (a
missing recipe, or a folder other than home, is inapplicable) stays true.

Two pending outcomes that this plan does not carry also change R-EJQPF. `trailing-r-ejqpf-pick-vs-choose.md` asks for
the "Choose" that PR 1's approved text brings, so only its bookkeeping is left; it stays with the plan that carries it.
`clone-and-browse-folders-not-tied-to-machine.md` wants the rule to say that only history folders are tied to a machine.
If that text is on `main` first, keep it, with PR 2's exception for a template that also names its host.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/folders-stay-with-their-machine`: after claiming the plan, find its directory with
`cargo xtask records path plan/folders-stay-with-their-machine`, then invoke the `agent-resumeable` skill with that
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/folders-stay-with-their-machine/<nn>-<short-name>`.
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
`farhelm-plan-folders-stay-with-their-machine-watchdog.json` in the parent directory of the executing checkout, never in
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

- R-YX48Z: the launcher is the only guard against starting in another machine's folder of the same name.
- R-AQDRR: an applied recent setup or saved folder keeps its installation claim until the host or folder is rechosen.
- R-CK99T: a history pick carries the installation that offered it, so a replacement with the same rows cannot satisfy
  it.
- R-GTHSB: a recent folder suggestion stays bound to the installation whose history offered it.
- R-505C2: the default host and recent setups stay tied to the install the user saw.
- R-5NHH8: an action in the moment before the screen updates may be carried out as delivered; PR 1 is stricter.
- R-RQJD1, R-CPPQK: the Folder segment restores the earlier path, and picking or typing a folder leaves a checkout.
- R-9T3AG, R-H68JG: no launch without a repository, and typing never turns a checkout into a folder launch.
- R-KEN4X: Clone of a managed-checkout session starts on a new checkout.
- R-YVWZJ, R-M7QSN, R-42FHY: how a checkout's name is chosen and numbered.
- R-J31VM: Replace with keeps the source's directory.
- R-FB2G4, R-BE3BQ, R-P46SB: which folder is prefilled, also when the history cannot be read.
- R-GHNGD, R-1H5PE: picking the host already chosen re-seeds nothing, and browsing the hosts changes nothing.
- R-XH3G1, R-P2NN2: when Launch and a quick launch wait for the folder's default.
- R-JDHR5: whether the default is still waiting is part of the draft, and Undo restores it.
- R-W2PMD: choosing an existing host leaves the new environment.
- R-WF938, R-9Y3T0: New beside an environment session starts in a new environment's home.
- R-G5A4N, R-GMYWK: in a new sandbox or container the folder is its home.
- R-RHA5A, R-9E7MH, R-SM6K2: a recipe and its place travel together, and a recent setup restores them, not the old host.
- R-QFTN1, R-AZ03K, R-ADKGZ: Clone of a sandbox or container session targets a fresh one, never the old disk.
- R-NNPK9: Replace with and Restart with stay in the existing sandbox.
- R-MQ2SJ, R-1ZYR9, R-G2CDR: a launch goes on after a wake, and a refused one comes back with its draft.
- R-6F1W6: the folder mark lasts only while the form names that host, connection and folder.
- R-Q8HQG: the refusal beside Launch stays.
- R-6S59J, R-WEB5Y, R-X1DWV: folder checks are advisory, and stale answers are discarded.
- R-ZW3TV, R-0XVZ2: the folder list filters only by what the user typed, and choosing a row never launches.
- R-07RYQ, R-BHA03, R-7KPFS: hidden characters in host text are shown visibly, through the one shared spelling.
- R-MHSFN: a template cannot be saved with hidden characters in its session name.
- R-VBXRE, R-P14BV, R-SAH4H, R-01R5P: applying a template equals making its edits by hand. A folder named together with
  a host counts as picked from that host's history.
- R-BKGDB, R-72V1B: incompatible template fields stay visible and block saving.
- R-43XN2: a missing recipe, or a recipe with a folder other than home, is inapplicable, also in older templates.
- R-E3M68, R-0ZDVS, R-PQZPJ: Save as template validates as the editor does and reads the one launcher snapshot.
- R-95N90: deleting a template judges the stored copy by the shared save check, which PR 7 leaves alone.
- R-XHRZ4: a base name is saved without its number.
- R-5RZZ4, R-2456G, R-T7TEN, R-TBNWK, R-4XYRN: when the escalation notice appears.
- R-QGM1Z, R-8RFZD, R-P2C21: what Reset choices and an agent switch do to permissions.
- R-0S4WZ: only explicit selections teach defaults; the new flag is read by Save as template alone.
- R-C2J4H, R-H9ZJQ: provider wording stays in its one module.
- R-48XTJ: shared code does not branch on one agent type or provider.
- R-DSP39, R-GGHZ4: a template sets kind, then agent type, then the rest, and a later template wins where they overlap,
  so a later host or folder ends the tie.
- R-94924, R-JCMPE: a refused template applies nothing, and a template that repeats a held value changes nothing.
- R-MDN9D, R-GTD84: whether fields fit a launch is not part of the shared save check, so stored templates still load,
  export and import.
- R-GAE06: an older template with hidden characters still launches.
- R-392EN, R-E2B4V: folder checks run one at a time, keyed by folder and connection, and not for a managed checkout or a
  host that is not connected.
- R-VBMRS: the escalation notice keeps the draft from before the switch, never connection evidence.
- R-NE0C2: when the folder list closes and what reopens it.
- R-5QZ93: history belongs to one installation, and a retargeted host never shows the old one's.
- R-MXNY1: a host entry is one host to the user; the folder tie is a check on the launcher's form, not on operations.
- R-MHZA5: Clone fills in the default for a missing or unsupported permission. That is not a choice the user made.
- R-6PJ1J, R-Q190K: a stored launch with a missing or unsupported permission counts as YOLO.
- R-05AM3, R-RMC2Y: what an agent switch drops, and what is remembered between launches.
- R-QTED7: Custom permission flags are literal words.
- R-W6DDZ: an unnamed checkout launch shows its `repo-N` as the placeholder.
- R-ZKWC6, R-VG5KV: Replace with stays in its container and sends the source's folder unchanged.
- R-0GZCQ, R-KJ5VF: a refusal says what to do, and the same operation behaves the same everywhere.
- R-G9KB0: a click uses the target of the frame the user was shown.
- R-Q6GC6: a recent setup fills every saved choice and its destination, also right after leaving an environment.
- R-DVF7R: a host without an identity is compared by its row alone, an accepted gap.
- R-8885F, R-QV5GD: Replace with and Restart with hold the source's folder, and no template or default changes it.
- R-28N2Z, R-KBF6F: when history is read again, and the Folder line behind a managed checkout shows the preview's path.
- R-EGXWB: a title with control characters is refused, also one typed as a spelling into Replace with's name.
- R-FFS9P: the template editor shows hidden characters escaped and read-only, unlike the launcher's fields.
- R-6E2MM, R-7G3WV: the editor offers the launcher's placement choices, and how the snapshot reads the destination.
- R-YXP5M, R-MH24P: Clone still fills in omitted defaults, and a new launch records the default it was given.
- R-2NW45, R-XTVNJ: Custom and its words are saved and cleared together.
- R-4KRJE: no folder row is highlighted until an arrow key moves to one, so Enter launches the typed path.
- R-82KPV, R-1V9GY: a template's environment stays apart from a host's identity, and the editor refuses an older
  template instead of rewriting it.
- R-KQFHG, R-ERPMS, R-EK891: an agent switch loads the new agent's wrapper prefix, and wrapper words stay as typed.

### Must change

Module files are under `crates/gui/farhelm-gui/src/`. Each new promise gets its new test in `enforced_by`. "Summary" and
"Detail" name the part of the rule that a text belongs to; text not quoted stays.

- R-EJQPF, `CONTRACT/launcher-flow.md`, PR 1. Approved by the maintainer as worded here, 2026-12-24.
  - Current. Detail: A folder the user took from a host's history (a recent setup, a saved folder), and New's folder
    from the open session or the history, stays bound to the installation it came from. Once that host row names another
    installation, a folder the user took is refused at Launch with "This host now connects to a different machine or
    Farhelm setup than the one that folder came from. Pick the host or folder again before launching.", said under the
    host too, until the user chooses the host or a folder again.
  - Approved. Detail: A folder the user took from a host's history (a recent setup, a saved folder), and New's folder
    from the open session or the history, stays bound to the installation it came from. Switching to a managed checkout
    and back does not end that. Once that host row names another installation, a folder the user took is refused at
    Launch with "This host now connects to a different machine or Farhelm setup than the one that folder came from.
    Choose the host or folder again before launching.", said under the host too, until the user chooses the host or a
    folder again.
- R-EJQPF, `CONTRACT/launcher-flow.md`, PR 2, on top of PR 1's text. Approved by the maintainer as worded here,
  2026-12-24.
  - Current. Summary: A folder taken from a host's history stays bound to its installation; if the host row now names
    another installation, Launch refuses it with a fixed message until re-chosen. Detail: A folder the user took from a
    host's history (a recent setup, a saved folder), and New's folder from the open session or the history, stays bound
    to the installation it came from. Switching to a managed checkout and back does not end that. Once that host row
    names another installation, a folder the user took is refused at Launch with "This host now connects to a different
    machine or Farhelm setup than the one that folder came from. Choose the host or folder again before launching.",
    said under the host too, until the user chooses the host or a folder again.
  - Approved. Summary: A folder taken from a host's history, or set by a template that also names its host, stays bound
    to that installation; if the host row now names another installation, Launch refuses it with a fixed message until
    the host or folder is chosen again. Detail: A folder the user took from a host's history (a recent setup, a saved
    folder), a folder set by a template that also names an ordinary host (R-N5PTQ), and New's folder from the open
    session or the history stay bound to the installation they came from. Switching to a managed checkout and back does
    not end that. Once that host row names another installation, a folder the user took, or a template set this way, is
    refused at Launch with "This host now connects to a different machine or Farhelm setup than the one that folder came
    from. Choose the host or folder again before launching.", said under the host too, until the user chooses the host
    or a folder again.
- R-N5PTQ, `CONTRACT/templates.md`, PR 2. Approved by the maintainer as worded here, 2026-12-24.
  - Current. Summary: A template names an ordinary host by recorded install identity; a retargeted registry row makes
    the host field inapplicable. Detail, first sentence: Exactly like the launcher's host default, so a retargeted
    registry row makes the host field inapplicable rather than silently aiming at the successor.
  - Approved. Summary: A template names an ordinary host by recorded install identity; a retargeted registry row makes
    the host field inapplicable, and a folder the same template sets in the launcher stays bound to that installation
    (R-EJQPF). Detail, first two sentences: Exactly like the launcher's host default, so a retargeted registry row makes
    the host field inapplicable rather than silently aiming at the successor. A folder from a template that names no
    host is bound to nothing.
- R-QNDMB, `CONTRACT/launcher-flow.md`, PR 3. Follows from the outcome.
  - Current summary: "Changing the host re-seeds a folder the user has not typed or picked in that draft; a
    recent-setups refresh never rewrites an open draft's folder." The detail has no prose.
  - Proposed summary: "Changing the host re-seeds a folder the user has not typed or picked in that draft; leaving a new
    environment first brings back the folder held before it, or loads the host's default when there was none; a
    recent-setups refresh never rewrites an open draft's folder."
  - Proposed detail: "Choosing New container or New sandbox sets the folder aside, and choosing an existing host brings
    it back. If that is a different host, a folder the user has not typed or picked is then re-seeded, as on any host
    change. A form that opened on a new environment (New beside an environment session, or Clone of one) has no folder
    to bring back until an existing host has been chosen once. It gets the host's default folder (R-FB2G4), never the
    path inside the source's environment. A Clone whose environment cannot be identified does not open on one, and keeps
    the session's directory."
- R-6F4V1, `launcher/INTERNALS.md`, PR 3. Follows from the outcome.
  - Current summary: "An untouched folder is seeded once per opening or host change, from the first reply for that
    target; a later re-read never reseeds it."
  - Proposed summary: "An untouched folder is seeded once per opening or host change, from the first reply for that
    target available while the form shows the host's folder, not a new environment's home or a managed checkout; a later
    re-read never reseeds it."
- R-6F4CH, `CONTRACT/checkouts.md`, PR 3. Follows from the outcome and R-QFTN1.
  - Current summary: "In Clone, choosing an existing folder again restores the source's directory and title; choosing
    the source repository again restores the default name unless edited."
  - Proposed summary: "In Clone, choosing an existing folder again restores the source's directory and title, except
    that a new environment gives its home, and an existing host gives its default folder when the host was changed or
    the Clone opened on a new environment; choosing the source repository again restores the default name unless
    edited."
  - Proposed detail, added: "A changed host re-seeds the folder as anywhere else, and a folder the user typed or picked
    stays (R-QNDMB). A sandbox or container session's directory is inside its own environment, so a Clone that opened on
    a new environment never offers that path on an existing host. A Clone whose environment cannot be identified opens
    on an existing host and does restore it (R-QNDMB)."
- R-ZBF54, `CONTRACT/checkouts.md`, PR 3. Follows from R-QFTN1 and R-AZ03K, so that it agrees with R-4M5QD's new text.
  - Current summary: "Clone of other sessions and plain Replace start from the source's actual directory; such a Clone
    needs an explicit repository, saved setup or template to use a checkout." The detail has no prose.
  - Proposed summary: "Clone of other sessions and plain Replace start from the source's actual directory, except that a
    Clone that opens on a new environment starts in its home; a Clone of a session without a managed checkout needs an
    explicit repository, saved setup or template to use a checkout."
  - Proposed detail: "A sandbox or container session is cloned into a fresh environment (R-QFTN1, R-AZ03K), which does
    not hold the source's directory. A Clone whose environment cannot be identified opens on an existing host and keeps
    the directory (R-QNDMB)."
- R-4M5QD, `CONTRACT/sessions-lifecycle.md`, PR 3. Follows R-6F4CH and R-QFTN1.
  - Current summary: "Cloning a managed-checkout session starts on a new managed checkout named `<title>-clone` (first
    free numeric suffix); other clones keep the directory."
  - Proposed summary: the same, ending "; other clones keep the directory, except that a Clone that opens on a new
    environment starts in its home."
  - Current detail, last sentence: "The `<title>-clone` naming and its suffixes are R-YVWZJ, other sessions' directories
    R-ZBF54, and choosing an existing folder, which restores the source's directory and title, R-6F4CH."
  - Proposed: "The `<title>-clone` naming and its suffixes are R-YVWZJ, other sessions' directories R-ZBF54, a sandbox
    or container session's fresh environment R-QFTN1 and R-AZ03K, and choosing an existing folder again R-6F4CH. A Clone
    whose environment cannot be identified opens on an existing host and keeps the directory (R-QNDMB)."
- R-YQCPT, `CONTRACT/session-creation.md`, PR 6. Approved by the maintainer as worded here, 2026-12-24. The Custom
  permission flags already work this way.
  - Current. Summary: In the launcher's editable command fields a spelled-out invisible character such as `<U+200B>`
    stands for that character.
  - Approved. Summary: In the launcher's editable command fields, its Custom permission flags and its folder, and in the
    session name of Clone and Replace with, a spelled-out invisible character such as `<U+200B>` stands for that
    character.
- R-3K9DF, `components/CONTRACT.md`, PR 6. Approved by the maintainer as worded here, 2026-12-24.
  - Current. Summary, first sentence: Host text yields only its escaped spellings, its raw value and its plain stretches
    to act on; an escaped spelling never becomes a saved value. Detail, second paragraph: One exception puts an escaped
    spelling in a text field the user edits: a directly integrated agent's command or choice completed into its prompt
    editor, or a command name in a prompt put back there (its whole name, words after a space included), goes in
    escaped, so the agent's invisible or direction-changing characters never sit there unseen; [the rest of this
    paragraph does not change]
  - Approved. Summary, first two sentences: Host text yields only its escaped spellings, its raw value and its plain
    stretches to act on; an escaped spelling never becomes a saved value. A launcher field that R-YQCPT names shows
    hidden characters spelled out and reads each complete spelling back as its character, for as long as that rule says.
    Detail, second paragraph: Two exceptions put an escaped spelling in a text field the user edits. First, a directly
    integrated agent's command or choice completed into its prompt editor, or a command name in a prompt put back there
    (its whole name, words after a space included), goes in escaped, so the agent's invisible or direction-changing
    characters never sit there unseen; [the rest of this paragraph does not change] New paragraph after it: Second, a
    launcher field that R-YQCPT names shows each hidden character in its value spelled out, and an edit reads every
    complete spelling in the field back as its character, one the user typed by hand included. This lasts as long as
    R-YQCPT says for that field. The draft and the launch hold the raw text, and a value nobody edited is sent byte for
    byte.
- R-JWW47, `CONTRACT/launcher-flow.md`, PR 7. Follows from the outcome `template-editor-saves-missing-recipe`. No rule
  says today that a new environment needs a recipe to be saved.
  - Current summary: "The template editor offers placement through Runs on without checking readiness; only a recipe
    whose base the provider cannot run is disabled (details in detail)."
  - Proposed summary: "The template editor offers placement through Runs on without checking readiness; only a recipe
    whose base the provider cannot run is disabled, and a new environment cannot be saved without a recipe (details in
    detail)."
  - Proposed detail, after the sentence that ends "is disabled.": "Saving New container or New sandbox with no recipe
    chosen is refused with the reason; whether the recipe is ready is still not checked."
- R-NNAQK, `CONTRACT/templates.md`, PR 7. Approved by the maintainer as worded here, 2026-12-24. Delete does not change
  (R-95N90).
  - Current. Summary: A template failing current save rules shows "Delete permanently" with no undo; the label the user
    saw decides whether undo is offered. Delete removes the named template at whatever revision is currently stored.
    Detail, first sentence: For a stored template that fails current save rules, the control says "Delete permanently"
    before deletion and no undo is offered.
  - Approved. Summary: A stored template that fails the shared save check, so that Undo could not restore it, shows
    "Delete permanently" with no undo; the label the user saw decides whether undo is offered. Delete removes the named
    template at whatever revision is currently stored. Detail, first sentence: For a stored template that fails the
    shared save check (R-95N90; the editor's own further refusals do not count), the control says "Delete permanently"
    before deletion and no undo is offered.
- R-VB8K5, `CONTRACT/templates.md`, PR 8. Approved by the maintainer as worded here, 2026-12-24.
  - Current. Detail: Permissions and a wrapper prefix are checked only after an explicit choice (the user changed or
    cleared them);
  - Approved. Detail: Permissions and a wrapper prefix are checked only after an explicit choice: the user changed or
    cleared them, or took them with a template, a recent setup, or an agent session opened through Clone or Restart with
    (a launch that recorded no permission its agent offers chooses none: a command launch, a session from before launch
    kinds, or an older agent session);
- R-GESSP, `templates/INTERNALS.md`, PR 8. Approved by the maintainer as worded here, 2026-12-24.
  - Current. Detail: The marks are the launcher draft's own, set by its hand-edit methods (which applying a template
    goes through too):
  - Approved. Detail: The marks are the launcher draft's own, set by its hand-edit methods (which applying a template
    goes through too) and, for the permission and the wrapper prefix, by restoring a stored launch as R-VB8K5 says:

### Concerns

Triggers in root `INTERNALS.md`:

- R-3BX7G, supervisor wire: no. No request, reply or message changes.
- R-6D400, terminal and agent host wire: no. Neither host is touched.
- R-RDJKN, release site and web: no. Only the desktop app's launcher and template editor change.
- R-ZM4W8, persisted state: no. The new state lives in the open form. The template format is unchanged; the editor
  refuses to save two combinations, and stored templates that have them still load and export.
- R-QMPWJ, running sessions: no. Nothing a running or resumed session sends or reads changes.
- R-C5698, installer and updater layout: no.

Path-independent checklist:

- Could an older or newer component meet this change? No. It stays inside the desktop app, and no stored format changes.
- Does it change what survives a restart? No.
- Does it change what the installer, updater or uninstaller reads or writes? No.
- Does it change a command line or what agents see? No.
- Does it touch outbound connections, credentials, trust or destructive actions? Yes, narrowly: PRs 1 and 2 strengthen
  the check on which machine a folder launches on, PR 6 extends the visible spelling of hidden characters, and PR 8
  changes which approvals a saved template holds by default. No connection, credential or destructive action is added.
- Does it branch on one agent type or environment provider in shared code? No. The recipe words use the existing
  provider noun.

## Release note

No release note needed.
