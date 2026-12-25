# Tests: launcher and templates

After a quick launch, the suggested session name stays selected even when an agent or a command renames the session
while the naming dialog is open, so what you type replaces the name. Everything else here repairs or adds tests: ten
tests that could not catch what they claim to, or behavior that no test or picture covered.

NOTE: Unless a path says otherwise, code paths below are under `crates/gui/farhelm-gui/src/`.

## Goal

- When the title of a session changes while its quick-launch naming dialog is open and untouched, the dialog shows the
  new title. If the whole old title was selected, the whole new one is, so typing `fix` and pressing Enter names the
  session `fix`. If you had moved the caret, the new title is not selected again.
- A checkbox that starts to react to a click or to Space while it is unavailable fails its test, also when both do.
- Removing the check that the GUI test helper `keys` runs after its keys fails that helper's own test.
- The app's pictures show the Experimental badge on a highlighted recent setup and on a highlighted search result.
- The app's pictures show the Custom permission flags block, with parsed words and with a parse error, and the sidebar
  divider with its keyboard focus ring.
- A launch on a sleeping host that keeps answering that it is busy is proven to give up after one minute with its own
  words, and time the host spends on a Resume it accepted is proven not to use up that minute.
- The test that Replace with shows no checkout hint for an ordinary folder fails if the hint appears there.
- A test covers that searching the launcher for `neon` picks Antigravity (TUI)'s model unless Antigravity (Farhelm) is
  the chosen agent.
- The held Delete and Rename shortcut tests press the shortcuts the app itself installs, so a wrong binding fails them.
- The tests that a refused template shortcut changes nothing fail if anything that template sets is applied.
- The test that a second quick-launch press starts nothing fails if it starts a second preparation.
- The test that a bad wrapper prefix is explained reads the explanation itself, not the name of the field beside it.

## Outcomes

- `disabled-checkbox-test-presses-cancel-out.md`: `fix code`. Assert once after the click and again after Space. About 6
  lines. PR 4.
- `key-press-helper-self-test-cannot-fail.md`: `fix code`. In that test, focus the scene's button and let Enter open the
  bad menu, so that only the check after the keys can catch it. About 12 lines. PR 4.
- `experimental-badge-highlight-not-pictured.md`: `fix code`. Highlight the badged row in the narrow scene and the
  recent setup in the wide one, require the highlight before capture, and re-capture. About 25 lines. PR 6.
- `flags-block-and-divider-ring-not-pictured.md`: `fix code`. Add two scenes: the flags block with parsed words and with
  an error, and the divider focused by keyboard. About 70 lines. Size gate: if the diff goes over about 100 lines (code,
  tests and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution blocks and
  brings the item back to the maintainer. PR 7.
- `busy-wake-minute-limit-untested.md`: `fix code`. Add a test that keeps answering busy past the limit, and check that
  a quiet period does not use up the limit. A single give-up test would be cheaper, about 30 lines. About 60 lines.
  PR 5.
- `replace-with-checkout-hint-test-cannot-fail.md`: `fix code`. Answer the folder check in the test with the existing
  helper, so that only the missing checkout explains the absent hint. About 15 lines. PR 3.
- `neon-search-agent-choice-untested.md`: `fix code`. Add a search test for `neon` with no agent chosen and with each
  Antigravity agent chosen, using the existing helpers. About 20 lines. PR 3.
- `naming-dialog-loses-selection-on-rename.md`: `fix code`. After a pushed title replaces untouched text in the naming
  dialog, select it all again if everything was selected before. Add a title change to the existing test. About 35
  lines. PR 1.
- `held-shortcut-tests-bind-own-chords.md`: `fix code`. Delete the helper's binding step so that the tests press the
  chords the app installs, and correct its doc. About 15 lines. PR 4.
- `refused-shortcut-tests-check-wrong-field.md`: `fix code`. Assert on what the template does set, or give the template
  a folder. About 15 lines. PR 2.
- `second-shortcut-press-test-cannot-fail.md`: `fix code`. Assert that only one catalog read was sent after the second
  press. About 8 lines. PR 2.
- `wrapper-refusal-test-matches-field-label.md`: `fix code`. Check the status line's own words. About 5 lines. PR 2.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

The maintainer's, all of 2026-12-24:

- "How much should be spent on tests that can't catch what they claim to?" was answered "Fix the ones with an obvious
  repair that guard real behavior, drop the rest". That settles every finding here except the two below, and it is why
  no new test machinery is built.
- "Should Farhelm always use what you typed or chose last, and never take it away?" was answered "Fix them all: Your
  last choice wins, Launch waits for or includes what you see being filled in, and focus and typed text stay where they
  are." That settles `naming-dialog-loses-selection-on-rename.md`.
- `flags-block-and-divider-ring-not-pictured.md` was recorded without a question: R-ZXHK1 already asks for a golden
  screenshot of each component, and main has none for these two.

The planner's:

- The naming dialog decides on its own whether to select again. If the whole text was selected before a push, it selects
  the whole text after it. When the push changed nothing, that is the same selection, so the shared draft code needs no
  change.
- Only naming mode selects again. Ordinary Rename opens with nothing selected (R-57DWE), and the outcome names only the
  naming dialog.
- The busy limit gets two tests, the outcome's first choice, not the cheaper single one. One more clock step in
  `a_folder_wake_releases_the_draft_after_the_connection_deadline` would show that an accepted Resume's wait is not
  counted, but not that busy time spent before it stays spent. R-VQZWW promises one budget for both, so the second test
  is separate.
- "A quiet period" is read as the time the launch waits for the answer to a Resume the host then accepts. R-4EK5D says
  the minute is paused then. No other wait after a busy answer stops the clock except the host's Resuming phase, which
  `a_folder_wake_releases_the_draft_after_the_connection_deadline` already covers.
- The finding also suggests a test for a host that another Resume wakes meanwhile. The completion criteria leave it out,
  so this plan does too.
- `a_held_app_shortcut_never_reaches_the_program` in `terminal/attached/tests.rs` binds Delete itself in the same way.
  Its one line goes in the same PR, because the finding names it and it has the same blind spot.
- PR 4 puts three small fixes together because all three are in the tests of the code that every screen of the app
  shares, and one PR each would add two more to a stack of seven.
- R-D2GV0 moves from one spec file of its module to the other, with the same words. It governs the test helper PR 4
  repairs, and `scripts/spec-for` does not list it for that file where it is now.
- The two picture findings come last in the stack. Publishing pictures needs access to the private picture storage, and
  a machine without it must not hold up the rest.

## Implementation outline

Every PR but the first changes only tests, screenshot scenes, rule citations and the place of one rule, so its title
type is `test` and it has no changelog fragment. For each repaired test, make the break its finding describes once
locally, see the test fail, and undo it. That is the only proof that the test can fail now. Run
`python -B scripts/check-test-sleeps.py` as `docs/test-sleep-check.md` describes.

### PR 1: keep the name selected (`fix`)

- `session_list/rename.rs`, `RenameEditor::pushed`: before the follow, note whether the subject is naming a session
  (`Subject::naming_session`) and `selected_range` of the input covers its whole text. After it, if both held, call
  `select_all`, as `RenameEditor::new` does. Text the user typed does not follow a push (`Draft::follow`), so it stays.
- Add a sentence to the "Naming mode" paragraph of the module doc: why the field is selected again, citing R-GSGD4.
- Add one sentence to R-GSGD4 (see "Must change").
- Test: in `templates/naming_tests.rs`, extend `the_created_name_stays_selected_through_pushes_of_its_row` with a push
  that also changes the title of `n`. The premise is that the field shows the new title. Then `f i x enter` still sends
  one rename to exactly `fix`. Without the fix the caret is no longer around the whole name and the request holds more
  than `fix`. Add the opposite case: after End, a push with a new title, a typed `x` and Enter send the new title with
  one more letter, so the title was not replaced. Do not assert where the caret lands: replacing the text moves it
  today, and that stays.
- Fragment `releasing/changelog.d/naming-dialog-selection.md`, `kind: fixed`.
- Not built: a change to `DraftInput`, or anything for ordinary Rename, group names or a refused save. In naming mode an
  untouched draft sends nothing, so there is no refusal to follow.
- Binding: R-GSGD4, R-57DWE, R-29D8Z, R-W077Z, R-RBT5F, R-67WK1, R-NNG26.

### PR 2: template tests that can fail

All in `templates/`, tests only.

- `dispatch_tests.rs`, the refused template `nowhere`: it sets the Command tab, a command, a YOLO answer and a host, and
  no folder, so looking for a folder proves nothing. In `a_refused_mark_opens_new_unchanged_with_the_refusal`,
  `presses_apply_to_the_open_launcher_in_order` (after the refused press) and `number_keys_apply_to_the_open_launcher`
  (after key 2), read the draft with `crate::launcher::view_tests::shown_draft` and assert that the tab is still Agent,
  the command is empty, the Command tab's YOLO answer is unset and the host is still 1. `check_retired_shortcut` in the
  same file does this for two of them. Keep the folder assertions of the last two, which show that the earlier
  template's folder survived, and replace the first one's.
- `dispatch_tests.rs`, `presses_during_a_preparation_wait_and_its_result_respects_the_moved_on_rule`: a hidden
  preparation sends one catalog read (`prepare_unseen` in `launcher/view.rs`). Replace the `creates` call near the end
  with one `answer_except` that holds only `/api/sessions` and counts paths ending in `launch-catalog` in a `Cell`, as
  `hold_account_read` does. Assert that no create came back and that the count is exactly one. Do not hold the catalog
  read itself: the fake helm accepts answers only in order, and another read is queued behind it.
- `editor_tests.rs`, `a_wrapper_prefix_that_does_not_parse_refuses_save`: assert that
  `label(cx, "templates-editor-status-text")` is "Wrapper prefix cannot contain Farhelm placeholders". Today's assertion
  finds "Wrapper prefix" in the field's own label. The two assertions it replaces go.
- Binding: R-94924, R-12PKE, R-QR5S8, R-2CBD0, R-Y78T9, R-Q0EMW, R-0QTCA, R-2TKVM, R-V4P1S, R-2EJVX, R-BKGDB, R-QC80N.

### PR 3: launcher search and Replace with tests

- `launcher/search_tests.rs`: a new test, `neon_prefers_antigravity_tui_until_its_farhelm_variant_is_chosen`. The
  catalog holds one row, `gemini-4-neon` of family `neon` for `LaunchHarness::Antigravity`. Searching `neon` preselects
  `model("gemini-4-neon", LaunchHarness::Antigravity)` with no agent and with Antigravity chosen, and
  `model("gemini-4-neon", LaunchHarness::AntigravityAcp)` with that agent chosen. Use the row and `model` helpers beside
  `exact_family_words_preselect_current_models_without_reordering`.
- Add the test to `enforced_by` of R-5N5HH, which states this behavior and cites no test for it.
- `launcher/replace_with_tests.rs`, `replace_with_of_an_unmanaged_source_has_no_checkout_hint`: after `replace_with`,
  call the existing `answer_folder_check` with the source's folder (`src/a` under the fixture's home), resolved to the
  fixture row's real folder (`src/widgets` there). The hint needs that answer to match the source, so until it arrives
  nothing could show. Then the two existing assertions prove something. Correct the test's doc.
- Binding: R-5N5HH, R-98DHP, R-J31VM, R-8885F.

### PR 4: tests of the GUI's shared parts

- `components/tests/checkbox.rs`, end of `a_checkbox_toggles_on_a_click_or_space_and_not_on_enter`: assert that the box
  is still on after the click and again after Space, with a message for each.
- `test_support.rs`, `self_tests::keys_checks`: do not break the window beforehand. Tab to the scene's `opener` button,
  assert that it has focus, and send Enter through `keys`, so the key itself opens the bad popover. `keys` shows a frame
  and checks before it sends anything, which is why today's version panics there. `click_checks` is the model. The
  premise's message must not contain "invariant broken", which the test expects from the check. If Enter opened nothing,
  the test would not panic and so would fail.
- `actions_tests.rs`: remove `Opened::bind_session_shortcuts`. Its four users call `session_shortcuts()` directly, and
  the one that only wanted the binding drops the line. The harness already loads the app's whole keymap
  (`test_support::install`), which binds these chords in `actions.rs`. The doc of `session_shortcuts` says a chord
  changed there by mistake fails these tests. That becomes true.
- `terminal/attached/tests.rs`, `a_held_app_shortcut_never_reaches_the_program`: remove its `bind_keys` line and imports
  that become unused. Correct the doc, which calls the quick switcher unbound. It is bound today, and the harness's root
  has no handler for it.
- Correct the doc of `app_shortcuts_bound_in_farhelms_context_still_work_from_a_terminal` in `actions_tests.rs`, which
  also says no feature binds these shortcuts yet. Leave the binding in `the_linux_delete_chord_leaves_this_field_alone`.
  It checks the Linux chord on every platform on purpose.
- Move R-D2GV0 and cite `keys_checks` there, with the two edits around it (see "Must change").
- Binding: R-D2GV0, R-8GH0R, R-SSWX3, R-17VXP, R-R94TA, R-QG05J, R-WTM2M, R-QHKAV, R-QZBPF.

### PR 5: the busy minute

Two tests in `launcher/wake_tests.rs`, with its helpers `open`, `press`, `wake_commands`, `push` and `advance` and
`helm.reply_marked` with `HelmMarker::HostBusy`. An immediate busy answer would not catch the most likely break, giving
the time back on a busy answer (`ResumeWait::replied`), because no time has passed. So each Resume waits nine seconds
for its answer. With the one-second retry that makes rounds of ten.

- `a_host_that_stays_busy_ends_the_launch_after_a_minute`: six rounds of busy answers. The launch is still waiting after
  the sixth answer, at 59 seconds. One second later it shows "Not launched. This host stayed busy for 60 seconds. Try
  again once the other action finishes.", no longer shows the Resuming preparation, and has sent no seventh Resume and
  no create.
- `waiting_on_an_accepted_resume_does_not_spend_the_busy_minute`: five busy rounds use 50 seconds. The sixth Resume is
  answered 19 seconds after it was sent, and accepted. The helm always answers within 20 seconds (R-XZHA5). Push the
  host as connecting. The launch still waits nine seconds later, and one second after that it gives up with "The host
  resumed but did not connect within 60 seconds; try again when it connects". It fails both when the accepted wait
  counts, since the minute would be over at the answer, and when acceptance starts a new minute.

Add the tests to `enforced_by` of R-VQZWW, R-H7CQF, R-6J06Y and R-4EK5D (see "Must change"). Share a small helper for
one busy round.

- Binding: R-VQZWW, R-H7CQF, R-6J06Y, R-4EK5D, R-EZK2T, R-TFC91, R-A4G88, R-XZHA5, R-HSMRA.

### PR 6: the badge on a highlighted row

- `goldens/launcher.rs`, `show_experimental`: once the badge and the callout are both drawn, press Down once with the
  existing `press_down` and go to a last stage that requires `selected == Some(true)` on the row before capture. The row
  is the recent setup in the wide scene and "Harness: Antigravity (Farhelm) · Experimental" in the narrow one. Follow
  `highlight_recent_flags` and `expect_recent_flags`, which already do this for another scene: the key press belongs to
  a stage of its own that runs once, since a press on every redraw would never settle.
- In the narrow scene the first result should be Antigravity (TUI), so one Down reaches the badged row. The requirement
  fails the scene if that is wrong. Then press as often as the drawn order needs.
- Correct the doc of `launcher_experimental_setup`, which already claims this picture.
- Re-capture. Only the four pictures of `launcher-experimental-agent` and `launcher-experimental-agent-narrow` may
  change.
- Binding: R-X7A0R, R-QXVGM, R-X617Z, R-1A6DV, R-EC8PY, R-ZXHK1.

### PR 7: the flags block and the divider's ring

- `goldens/foundations.rs` and `SCENES` in `goldens/mod.rs`, two scenes:
  - `custom-flags`: two `CustomFlags` blocks, built as in `components/tests/custom_flags.rs`: one that parses
    `--a 'b c'` and a word with a hidden character, and one with an open quote.
  - `divider-focus`: a `Divider` strip with its `grip()` drawn over it, laid out as in `components/tests/divider.rs`, on
    the scene's `state.ring` handle, with the existing `focus_ring_setup`, which presses Tab.
- Name both in the module doc of `goldens/mod.rs`.
- Add both to `foundation_goldens` in `docs/gpui/screenshot-scenes.json` with `"reference": null`. The batch script
  refuses a golden that this list lacks. Run `python3 -B scripts/test-gui-screenshot-batch.py`.
- Capture. Only the four new pictures may appear, and no other may change.
- The gate of about 100 lines applies to this PR's diff. The estimate is 70.
- Binding: R-ZXHK1, R-QA2VK, R-BHA03.

Pictures in PRs 6 and 7: follow the entry for `scripts/check-gui-goldens.py` in `.agents/validation.md`. Check single
scenes with `--scene` while working, then run one full `--update`, inspect the changes page, and publish with
`python3 scripts/gui-goldens.py publish` before any rebase. Never edit `crates/gui/farhelm-gui/tests/goldens.txt` by
hand. If this machine cannot reach the storage, finish and push the other PRs first and block on the access.

## PR stack

| # | Bookmark                 | Findings                                                                                                                   | Size                        | Rule files edited                                                                                                                  |
| - | ------------------------ | -------------------------------------------------------------------------------------------------------------------------- | --------------------------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| 1 | `01-name-stays-selected` | naming-dialog-loses-selection-on-rename                                                                                    | ~35                         | `CONTRACT/templates-quick-launch.md`                                                                                               |
| 2 | `02-template-tests`      | refused-shortcut-tests-check-wrong-field, second-shortcut-press-test-cannot-fail, wrapper-refusal-test-matches-field-label | ~28                         | none                                                                                                                               |
| 3 | `03-launcher-tests`      | neon-search-agent-choice-untested, replace-with-checkout-hint-test-cannot-fail                                             | ~35                         | `CONTRACT/launcher-composer.md` (citation)                                                                                         |
| 4 | `04-shared-gui-tests`    | disabled-checkbox-test-presses-cancel-out, key-press-helper-self-test-cannot-fail, held-shortcut-tests-bind-own-chords     | ~35, and a rule moved       | `INTERNALS.md` and `CONTRACT.md` in `crates/gui/farhelm-gui/src/layers/`                                                           |
| 5 | `05-busy-minute`         | busy-wake-minute-limit-untested                                                                                            | ~60                         | `CONTRACT/launcher-flow.md`, `CONTRACT/tensorlake-hosts.md`, `crates/gui/farhelm-gui/src/launcher/launch/INTERNALS.md` (citations) |
| 6 | `06-badge-pictures`      | experimental-badge-highlight-not-pictured                                                                                  | ~25, 4 pictures             | none                                                                                                                               |
| 7 | `07-component-pictures`  | flags-block-and-divider-ring-not-pictured                                                                                  | ~70 (gate ~100), 4 pictures | none                                                                                                                               |

## Dependencies

None. No other plan changes a behavior checked here in a way that would make one of these tests wrong. These plans touch
the same text, and either order works. Whichever lands second keeps the other's change:

- `launcher-lists-stay-steady` changes the ids of recent-setup rows and gives tests and `goldens/launcher.rs` a helper
  that finds a row by position. PR 6 uses whichever is on main.
- `launcher-finds-agents-and-models` rewrites R-5N5HH and edits `launcher/search_tests.rs`. It keeps the `neon` promise.
  PR 3 adds only its citation to the text then on main.
- `launcher-environments-explain` edits `launcher/wake_tests.rs`, `launcher/replace_with_tests.rs` and the context line
  in `session_list/rename.rs`. `host-settings-keep-edits` and `sandbox-setup-recovers` edit R-6J06Y or its citations.
- `launch-answers-tell-the-truth` edits `templates/dispatch_tests.rs`. A press while a launch is being prepared still
  does nothing there, which is what PR 2 checks.
- `template-editor-refuses-bad-values`, `templates-apply-what-they-show`, `direct-composer-keys` and
  `folders-stay-with-their-machine` edit `templates/editor_tests.rs`. None changes the refusal PR 2 reads.
- `bulk-actions-cover-what-you-see`, `session-pane-cards-offer-help` and `replies-match-session-changes` edit other
  parts of `session_list/rename.rs`.
- `direct-composer-keys` and `tab-closes-ask-and-report` edit other rules in `layers/CONTRACT.md`, and
  `rules-reach-their-code` and `screen-readers-reach-controls` its `depends`. `menus-and-help-stay-clear` edits R-3Q60E
  in `layers/INTERNALS.md`.
- `held-keys-stay-put`, `keyboards-type-their-letters` and `voice-stops-and-sends` edit `actions_tests.rs`.
  `screen-readers-reach-controls` edits the checkbox.
- `menus-and-help-stay-clear` edits other entries of `docs/gpui/screenshot-scenes.json`.
- Any plan that lands new pictures changes `tests/goldens.txt`. PRs 6 and 7 capture against the manifest then on main.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/tests-launcher-and-templates`: after claiming the plan, find its directory with
`cargo xtask records path plan/tests-launcher-and-templates`, then invoke the `agent-resumeable` skill with that file's
absolute path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/tests-launcher-and-templates/<nn>-<short-name>`. Never
mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking
a correction on top.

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
`farhelm-plan-tests-launcher-and-templates-watchdog.json` in the parent directory of the executing checkout, never in
the record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch
directory, and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run
its `check` before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The execution-time review runs as `plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, describe, and
repeats only as `.agents/spec-compliance-review.md`, "Repeating a review", says. A rule change not listed here that
needs the maintainer is a block.

### Must honor

- R-GSGD4: the naming dialog selects the created name; unchanged Enter or Escape sends no rename.
- R-57DWE: only naming mode preselects the whole name.
- R-29D8Z: the naming dialog is the rename editor in naming mode.
- R-W077Z, R-67WK1: the rename editor's draft and selection survive listing updates; an untouched field follows a push
  and a touched one does not.
- R-RBT5F: a refresh never changes text, caret or focus of what the user is typing.
- R-PRE6K, R-Y88B9: when the naming dialog opens, and every way out of it returns focus to the new terminal.
- R-NNG26: the dialog's body appears only for an escaped title, unavailability or a refusal.
- R-0QTCA, R-Y78T9, R-Q0EMW: a press in the open launcher applies to its draft in order and leaves Launch to the user.
- R-2EJVX, R-BKGDB: the wrapper editor refuses Farhelm placeholders, and a field that does not fit blocks saving.
- R-94924, R-12PKE, R-QR5S8, R-2CBD0: a refused template applies nothing and shows its refusal.
- R-QC80N: on the page, a template press while a quick launch is being prepared is taken without effect.
- R-2TKVM, R-V4P1S: a preparation holds the launch slot; a result after the user moved on opens nothing.
- R-5N5HH, R-98DHP: with no agent chosen, a borrowed catalog does not own its families.
- R-J31VM: Replace with marks and names a managed checkout only when the source's directory is in one.
- R-8885F: Replace with keeps the source's host and folder.
- R-VQZWW, R-6J06Y, R-4EK5D: busy retries, once a second, and the connection wait share one minute, paused by an
  accepted Resume and the Resuming phase.
- R-H7CQF, R-EZK2T, R-TFC91: the launcher shows its Resuming preparation, and an expired wait returns the draft with
  "Not launched." and the reason.
- R-A4G88: only the busy marker is retried.
- R-XZHA5: a Resume unfinished after 20 seconds is answered that it carries on.
- R-MQ2SJ, R-0MWZD: the launcher stays hidden through a wake, and every retry keeps the wake's one tag.
- R-SSWX3, R-17VXP, R-R94TA: Delete and Rename act once per press from a terminal, and their chord never reaches the
  program.
- R-QG05J: a held repeat is dropped only when the binding tried first runs a listed action.
- R-QZBPF: the Linux Delete chord leaves text editors other than the terminal alone.
- R-WTM2M, R-QHKAV: the quick switcher's shortcut works from a terminal and never reaches its program.
- R-D2GV0: after every in-process test step every open popover's anchor was drawn; the harness's self-tests break that
  on purpose, `keys_checks` among them.
- R-8GH0R: exactly one drawn element holds focus after every in-process test step.
- R-X617Z, R-1A6DV, R-EC8PY: Down from the command field highlights a row while focus stays in the field.
- R-BHA03: the flags block's words are drawn through the escaping element.
- R-X7A0R, R-QXVGM: the Experimental badge uses inverse contrast on highlighted rows.
- R-ZXHK1: each component has a golden screenshot.
- R-QA2VK: the focus ring shows only after a key press.
- R-HSMRA, R-T7BJX, R-8MRC4: GUI tests use the fake channel and executor timers, park outside updates, and never sleep.

### Must change

One rule extended in its detail and its summary line, one rule moved and five edits of citations. Only R-GSGD4's summary
line changes. All follow from the outcomes except the move, which is routing upkeep and changes no word of the rule.
Under **Proposed**, each detail section is given in full. A plan that lands first may have changed other words of the
same section. Then make only the edit named.

1. R-5N5HH, `CONTRACT/launcher-composer.md`, PR 3. Follows from the outcome. Current `enforced_by`:

   > enforced_by:
   > test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::exact_family_words_preselect_current_models_without_reordering,
   > test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::bare_grok_can_choose_its_agent_before_the_catalog_arrives,
   > test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::a_registered_agent_id_and_a_family_word_share_the_bare_shortcut

   Proposed:

   > ### R-5N5HH: Family words in search
   >
   > When a word names both an agent and a model family, such as `grok`, typing it alone chooses that agent if none is
   > selected, even while models are loading. For custom agents the exact word is the registration ID. The display name
   > is searchable (R-DG1QC) but has no such priority. With an agent selected, the word searches for models on that
   > agent. `model:grok` explicitly searches for the model family. An experimental variant that borrows another
   > harness's catalog does not own its families: with no agent chosen, `neon` preselects Antigravity (TUI)'s model,
   > never Antigravity (Farhelm)'s (R-98DHP).
   >
   > enforced_by:
   > test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::exact_family_words_preselect_current_models_without_reordering,
   > test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::bare_grok_can_choose_its_agent_before_the_catalog_arrives,
   > test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::a_registered_agent_id_and_a_family_word_share_the_bare_shortcut,
   > test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::neon_prefers_antigravity_tui_until_its_farhelm_variant_is_chosen

2. R-6J06Y, `CONTRACT/tensorlake-hosts.md`, PR 5. Follows from the outcome. Current `enforced_by`:

   > enforced_by:
   > test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_busy_wake_retries_then_fails_on_a_new_suspension,
   > test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_wake_uses_the_fresh_connection_and_the_unsuffixed_host_name

   Proposed:

   > ### R-6J06Y: Launching on a suspended host
   >
   > While another operation on that host (a Suspend or Resume from elsewhere, setup, an update) holds it, the launch
   > keeps asking within the same minute it allows for the connection, and a Resume that finishes elsewhere meanwhile is
   > enough. If the host is suspended again while the launch waits, the launch fails at once and says so. Any other
   > refusal fails it at once.
   >
   > enforced_by:
   > test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_busy_wake_retries_then_fails_on_a_new_suspension,
   > test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_host_that_stays_busy_ends_the_launch_after_a_minute,
   > test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_wake_uses_the_fresh_connection_and_the_unsuffixed_host_name

3. R-4EK5D, `crates/gui/farhelm-gui/src/launcher/launch/INTERNALS.md`, PR 5. Follows from the outcome. Current
   `enforced_by`:

   > enforced_by:
   > test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_busy_wake_retries_then_fails_on_a_new_suspension, review

   Proposed:

   > ### R-4EK5D: Retrying a busy host
   >
   > Beyond R-6J06Y (the launch keeps retrying within one minute while another operation holds the host), only the busy
   > marker is retried, once a second.
   >
   > enforced_by:
   > test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_busy_wake_retries_then_fails_on_a_new_suspension,
   > test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_host_that_stays_busy_ends_the_launch_after_a_minute,
   > test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::waiting_on_an_accepted_resume_does_not_spend_the_busy_minute,
   > review

4. R-VQZWW, `CONTRACT/launcher-flow.md`, PR 5. Follows from the outcome. Current `enforced_by`:

   > enforced_by:
   > test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_busy_wake_retries_then_fails_on_a_new_suspension,
   > test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_504_before_the_provider_phase_keeps_the_launch_preparing,
   > review

   Proposed:

   > ### R-VQZWW: One 60-second budget
   >
   > A checkout preview can finish after the minute once the host has connected.
   >
   > enforced_by:
   > test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_busy_wake_retries_then_fails_on_a_new_suspension,
   > test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_host_that_stays_busy_ends_the_launch_after_a_minute,
   > test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::waiting_on_an_accepted_resume_does_not_spend_the_busy_minute,
   > test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_504_before_the_provider_phase_keeps_the_launch_preparing,
   > review

5. R-H7CQF, `CONTRACT/launcher-flow.md`, PR 5. Follows from the outcome. Current `enforced_by`:

   > enforced_by:
   > test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_folder_wake_releases_the_draft_after_the_connection_deadline,
   > test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_wake_refusal_reveals_the_draft_without_a_create,
   > test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_late_checkout_connection_cannot_spend_the_expired_press

   Proposed:

   > ### R-H7CQF: An expired wait
   >
   > A failure of the launch's own Resume (R-6J06Y) ends the wait before the minute does, with the same return of the
   > launcher and its draft.
   >
   > enforced_by:
   > test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_folder_wake_releases_the_draft_after_the_connection_deadline,
   > test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_host_that_stays_busy_ends_the_launch_after_a_minute,
   > test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_wake_refusal_reveals_the_draft_without_a_create,
   > test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::a_late_checkout_connection_cannot_spend_the_expired_press

6. R-GSGD4, `CONTRACT/templates-quick-launch.md`, PR 1. Follows from the outcome: "After a pushed title replaces
   untouched text in the naming dialog, select it all again if everything was selected before." Today's text speaks only
   of the created name. Current summary line and detail:

   > - R-GSGD4: The naming dialog selects the created name; unchanged Enter or Escape sends no rename; the terminal
   >   takes no input while it is open.

   > The actual created name is focused and fully selected. A changed name uses ordinary rename. Closing returns to the
   > new terminal.

   Proposed:

   > - R-GSGD4: The naming dialog selects the created name, and a title pushed before the user edits it replaces it,
   >   still selected if all of it was; unchanged Enter or Escape sends no rename; the terminal takes no input while it
   >   is open.
   >
   > ### R-GSGD4: The naming dialog
   >
   > The actual created name is focused and fully selected. If something else renames the session before the user edits
   > the field, the field shows the new title, fully selected if the old one still was. A changed name uses ordinary
   > rename. Closing returns to the new terminal.
   >
   > enforced_by:
   > test:crates/gui/farhelm-gui/src/templates/naming_tests.rs::unchanged_enter_and_escape_keep_the_created_name,
   > test:crates/gui/farhelm-gui/src/templates/naming_tests.rs::the_created_name_stays_selected_through_pushes_of_its_row,
   > review

7. R-D2GV0, PR 4. Moves from `crates/gui/farhelm-gui/src/layers/INTERNALS.md` to `CONTRACT.md` beside it, with its ID
   and words. The citation follows from the outcome, and the move is routing upkeep. The summary line goes unchanged to
   the end of the group "Overlays and how they close", and the detail to the matching place under `## Rules`. Current
   summary line and `enforced_by`:

   > - R-D2GV0: After every test step every open popover's anchor was drawn and a never-focus popover holds no focus.
   >
   > enforced_by: test:crates/gui/farhelm-gui/src/test_support.rs::redraw_checks,
   > test:crates/gui/farhelm-gui/src/test_support.rs::click_checks,
   > test:crates/gui/farhelm-gui/src/test_support.rs::advance_checks, review

   Proposed, besides the unchanged summary line:

   > ### R-D2GV0: The overlay invariant
   >
   > The overlay invariant (`layers::invariant_violation`) is checked after every in-process test step: every open
   > popover's anchor was drawn, and a popover that never takes focus does not hold focus. The step harness runs it with
   > the focus invariant (`check_invariants` in `crates/gui/farhelm-gui/src/test_support.rs`), and the harness's own
   > self-tests break the anchor clause on purpose to prove each step checks.
   >
   > enforced_by: test:crates/gui/farhelm-gui/src/test_support.rs::redraw_checks,
   > test:crates/gui/farhelm-gui/src/test_support.rs::keys_checks,
   > test:crates/gui/farhelm-gui/src/test_support.rs::click_checks,
   > test:crates/gui/farhelm-gui/src/test_support.rs::advance_checks, review

   Two texts around it follow from the move. The opening paragraph of `layers/INTERNALS.md` stops naming the overlay
   invariant:

   > Rules for changing the layer manager itself: who decides a new kind of layer, how nested help is decided, and the
   > beside placement of hover help, whose geometry `crates/gui/farhelm-gui/src/layers/beside.rs` also documents (the
   > edges its callers register are in the contract); and the host rail's notices panel
   > (`crates/gui/farhelm-gui/src/rail_notices.rs`).

   In the summary allowance of `layers/CONTRACT.md`, "84 rule summaries" becomes "85 rule summaries", or one more than
   the number then on main.

### Concerns

- R-3BX7G (supervisor wire): no. Nothing sent to or accepted from a supervisor changes.
- R-6D400 (terminal and agent hosts): no. No host, handshake or replay code is touched.
- R-RDJKN (release site and web): no. Nothing is fetched or posted differently.
- R-ZM4W8 (persisted state): no. No stored file, schema or default changes. The naming dialog's selection lives only in
  the open dialog.
- R-QMPWJ (running sessions): no. Launch and resume stay as they are.
- R-C5698 (installer and updater layout): no. Nothing installed or published to users changes.
- What an older or newer component sees: no.
- What survives a restart: no.
- The installer, the Mac bundle or the release site: no.
- The CLI agents are taught, or what an agent sees in its terminal: no.
- An outbound connection, a credential flow, a trust decision or a destructive action: no. The Delete shortcut tests
  press the app's real binding against a recording handler, so nothing is deleted.
- A per-harness or per-provider branch: no. The `neon` test names harnesses as test data only.

## Release note

No release note needed.
