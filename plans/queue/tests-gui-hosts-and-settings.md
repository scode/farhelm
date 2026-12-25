# Tests: hosts and settings pages

The Delete all question in Trash closes once everything it asks about is gone, and no longer starts with "Also" when
nothing comes before it. Ten tests of the hosts and settings pages now check what they claim to check, so a later
mistake there is caught before it reaches a user.

## Goal

- When Trash holds only entries that Farhelm could not check, the Delete all question begins "Try to delete 2 unchecked
  entries on …". After a sentence about checked checkouts it still begins "Also try to delete …". (PR 1)
- The footer's Delete all question closes by itself once none of the checkouts and entries it named is listed any more,
  on hosts whose listing has settled. It stays open while a host is being read, can't be read or isn't connected, and
  while anything it named is still listed. Closing this way deletes nothing. (PR 2)
- A test fails when closing Add host during the check of a machine still leads to an installation, with "Set up new
  hosts without asking" on. (PR 3)
- A test fails when closing Add host during the check of a sandbox still creates one, with "Create Tensorlake sandboxes
  without asking" on. (PR 3)
- A test fails when closing Add host ends the check's request, so that a host already running Farhelm would no longer be
  added. Closing still cancels an SSH sign-in that the check needs. (PR 3)
- A test fails when any of the three help texts under "Run farhelm commands without asking" shows for the wrong choice.
  (PR 3)
- A test fails when a host that waits for a sign-in, needs one, or is managed by another Farhelm gets the wrong words or
  color in Hosts, or the wrong cause on its sessions' rows. (PR 4)
- A test fails when the amber key is missing from a host that waits for or needs a sign-in, or shows on another host.
  (PR 4)
- A test fails when a switch for Muse's or Antigravity's folder-trust hint, or for Antigravity's hook reminder, saves
  another switch's setting, and when any of the six hint switches shows another's. (PR 5)
- The two tests of the locked ntfy form click the main switch where it is visible. (PR 5)
- A test fails when Settings → Recipes offers Build, or doesn't say why not, while Farhelm can't read its SSH key.
  (PR 5)

## Outcomes

- `trailing-trash-confirmation-dangling-also.md`, `fix code`, PR 1. Say "Try to delete" when no checked checkouts come
  first, and update the test.
- `delete-all-question-outlives-trash.md`, `fix code`, PR 2. Also close the global question once none of its frozen
  checkouts is listed any more on hosts whose listing has settled. Size gate: if the diff goes over about 100 lines
  (code, tests and docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution
  blocks and brings the item back to the maintainer.
- `cancelled-add-host-install-untested.md`, `fix code`, PR 3. Add a test: close during the check, let the reply arrive,
  assert that nothing is sent.
- `cancelled-sandbox-creation-untested.md`, `fix code`, PR 3. Add a test: Continue, close with Escape or Cancel, let the
  plan arrive, and assert that nothing is sent.
- `closed-add-host-probe-test-reads-early.md`, `fix code`, PR 3. Take the request's key before closing, and read the
  store after closing.
- `commands-permission-help-untested.md`, `fix code`, PR 3. Extend the existing test to assert all three texts, pushing
  the missing state.
- `host-phase-words-test-omits-sign-in.md`, `fix code`, PR 4. Add the three missing states to the test's table.
- `host-state-cause-test-skips-sign-in-states.md`, `fix code`, PR 4. Assert the three missing states in that test, and
  add a stale row whose host has an open sign-in question.
- `avatar-marks-test-ignores-sign-in-key.md`, `fix code`, PR 4. Add the key to the marks that test expects to be absent,
  and a small case with a sign-in question open that expects it.
- `switch-save-test-covers-six-of-eighteen.md`, `fix code`, PR 5. Make the save test's table cover every choice, and set
  one dismissal at a time in the read test. The entry also allows a smaller shape that adds only the three switches with
  no save test, and this plan uses that one.
- `ntfy-lock-tests-click-hidden-switch.md`, `fix code`, PR 5. Scroll the switch into view before both clicks.
- `unreadable-ssh-key-test-missing-case.md`, `fix code`, PR 5. Add the second case to the test. (The entry's
  alternative, dropping the claim from the docstring, is not used.)

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

### By the maintainer (2026-12-24)

- "How much should be spent on tests that can't catch what they claim to?" Answer: "Fix the ones with an obvious repair
  that guard real behavior, drop the rest". It covers the ten findings of PRs 3 to 5. A repair that turns out to need
  new test machinery is therefore outside the agreed scope.
- "Should every message that says something untrue, or gives advice that can't work, be corrected?" Answer: "Fix them
  all", each with the smallest correction that makes it true. It covers PR 1.
- The fix in PR 2 was recorded without asking, because R-2805S already requires it.

### By the planner

- **PR 2 changes only the footer's question.** The outcome asks for no more, and `trash-counts-and-warnings` changes the
  rule for a question about one host in the same expression. The new method takes a plain list of targets, so a host's
  question can use it later.
- **A host that Farhelm no longer lists counts as gone in PR 2,** as it does for a question about one host: R-2805S is
  about the thing being gone, and a removed host's trash can't be deleted from here.
- **An item that is listed as being removed keeps the question open.** The outcome's test is whether anything named is
  still listed, and a confirmed deletion of such an item is harmless.
- **No explicit "is Add host still open" check is added to the app in PR 3.** Both findings suggest one, but both
  outcomes ask only for the test, and the app behaves correctly.
- **PR 5 adds three switches to the save test rather than looping over all 18.** The other switches' saves are tested
  elsewhere. The loop would repeat those tests, and needs an updater with release highlights and different replies for
  each page. The cost: a switch added later doesn't force a new row.
- **PR 5 also scrolls to the priority choice and the topic field before clicking them.** Scrolling up to the main switch
  can move them out of view, which would create the same fault in the checks that follow.

## Implementation outline

All twelve findings were compared with the code at main `159763350` by reading, and all still hold. Nothing was run.
Paths are relative to `crates/gui/farhelm-gui/src/`. Nothing outside the desktop app changes. PRs 3 to 5 change tests
only, apart from `enforced_by` lines. Docstrings of changed tests follow what they now check.

Each repaired test should be seen to fail once: break the guarded code in the way its finding describes, run that one
test, and put the code back. Those runs belong in the log, not in a PR.

### PR 1: "Try to delete"

`confirmation_text` (`trash/listing.rs`) starts the sentence about unchecked entries with "Also try to delete" when
`count > 0`, and with "Try to delete" otherwise. The rest of the sentence and the next line stay.

Test: `the_confirmation_names_counts_size_and_hosts_and_warns` (`trash/listing/tests.rs`) pins the old words for
unchecked entries alone and changes. It keeps "Also" for the mixed case.

Rules: R-ADFJ2, R-HYK37.

### PR 2: the footer's question goes with its subject

- `Asked` (`trash/dialog.rs`) keeps the `Vec<Target>` that `TrashDialog::ask` froze, beside `host`.
- `Snapshot` (`trash/listing.rs`) gets a method that says whether everything in a list of targets is gone. It is true
  when `hosts_known`, and for each target either the host is not in the snapshot, or the host is not `pending`, its last
  answer is a listing, and that listing names none of the target's IDs, neither as a checkout nor as an issue. A
  disconnected host is `pending` without a listing, so it proves nothing.
- `TrashDialog::render` works out `subject_gone` with that method when `asked.host` is `None`. A host's question keeps
  its expression. What follows is shared and stays: the question and its return target are dropped, `fence` restarts the
  pause of the entries' Delete buttons because the open question is part of the layout, and focus moves to the closest
  control left (R-KR9GC).
- Correct the docs of `asked`, which say when a question is dropped.
- Not built: removing single IDs from an open question, dropping refusals from Trash, or a check in `delete_batches`.

Tests:

- In `trash/dialog/tests.rs`, beside `a_host_question_releases_trash_when_its_targets_are_gone`: open Delete all over
  the fixture hosts and move both reachable hosts' trash epoch. The question stays while the reads are out, and after
  the first host answers without its checkouts. It goes when the second answers with a different checkout only. No
  delete was sent.
- In `trash/listing/tests.rs`, only the cases that test doesn't reach: an ID still listed as an unchecked entry, a
  failed read, a disconnected host, a host that is no longer registered, and an unreadable registry.
- Focus, the pause and Close after a question goes by itself are shared code, which
  `a_question_that_vanishes_does_not_leave_focus_on_an_entrys_delete` and the host question's test already pin. Do not
  repeat them: the size gate leaves no room.
- `delete_all_sends_one_frozen_delete_per_reachable_host` keeps passing: its checkouts stay listed.

Add the dialog test to the `enforced_by` of R-2805S (`CONTRACT/keyboard-focus.md`). The rule's text stays.

Rules: R-2805S, R-3Q9K1, R-HYK37, R-ADFJ2, R-SD38R, R-KR9GC, R-1AA63, R-3N7MJ, R-HVZFM.

### PR 3: Add host and host permissions

- **Install after a close.** New test in `hosts/setup/tests.rs`, which has `preferences(true)` and `plan_reply`: open
  Add host, type a destination, press Add, take the probe. Assert the premises: `asks_first` is false, and the dialog's
  key holds `Work::Probe`. Close with Escape, reply with the plan, and assert that nothing is open, `helm.commands()` is
  empty and the key is free. The neighbor `with_the_preference_on_a_plan_is_submitted_without_asking` shows that the
  same plan is sent while the dialog is open. One way of closing is enough:
  `escape_and_cancel_close_the_dialog_while_a_probe_is_out` covers both.
- **Sandbox after a close.** The same shape in `hosts/add/tensorlake_tests.rs`: `filled_form(cx, true, …)`,
  `continue_to_probe`, close with Escape, reply with `plan(…)`, assert the same. The neighbor
  `only_the_tensorlake_setting_sends_the_plan_without_asking` shows that the plan is sent otherwise.
- **The running check.** In `escape_and_cancel_close_the_dialog_while_a_probe_is_out` (`hosts/add/tests.rs`), take
  `dialog_key` before closing and assert after the close that the key still holds `Work::Probe`. `probe_work` can't do
  that, since it finds the key through the open dialog. The helper `work` in `hosts/setup/tests.rs` reads by key: move
  it to `hosts/add/tests.rs`, whose helpers both files share, and let `probe_work` call it.
- **Commands help.** In `each_permissions_help_follows_its_switch` (`hosts/settings/tests.rs`), add one distinctive
  phrase of the commands help to each state, and a state with own sessions on and commands off. That state also turns
  YOLO on: the test expects the words "Farhelm asks you to confirm each YOLO launch" in its first state only.
  - both off: "must ask before managing sessions or launch templates"
  - commands on: "can manage sessions on any host and edit or delete launch templates"
  - own sessions only: "can manage sessions on this same host under"

  No phrase may also occur in another permission's help, or the check proves nothing.

`enforced_by`: add the first test to R-KTTYS (`CONTRACT/hosts-provisioning.md`) and the second to R-HRGRZ
(`hosts/INTERNALS.md`, which writes test paths relative to `hosts/`). The rules' text stays.

Rules: R-KTTYS, R-YPTV5, R-HRGRZ, R-7QNC4, R-2BNDN, R-V4P1S, R-RF83A, R-1ZM6T, R-S6GA7, R-M77NW, R-0HEFD, R-2AJ7R,
R-050NV, R-532BN.

### PR 4: sign-in and ownership states

`owned_elsewhere` in `session_list/environment_tests.rs` already builds the state of a host managed by another Farhelm,
and `question` and `questions` in `sign_in/tests.rs` build an open sign-in question.

- **Hosts.** In `every_phase_has_its_words_and_tone` (`hosts/identity/phase/tests.rs`), add: a connection attempt at
  `ConnectionStage::WaitingForSignIn`, "Waiting for sign-in", `Tone::Advisory`; `SignInNeeded`, "Sign-in needed",
  `Tone::Advisory`; `OwnedElsewhere`, "Managed by another Farhelm", `Tone::Attention`.
- **Session rows.** In `each_host_state_names_its_cause` (`session_list/row_tests.rs`), assert "Waiting for sign-in",
  "Sign-in needed" and "Host managed by another Farhelm" for the same states. Then call `status::stale_cause` for a
  stale row whose host is in `SignInNeeded`: with an open question for that host it says "Waiting for sign-in", without
  one "Sign-in needed".
- **Rail.** In `each_avatar_draws_its_dot_and_names_its_phase` (`session_list/host_rail/tests.rs`), add
  `host-rail-sign-in-<id>` to the marks that must be absent. Add a small test over the local host, a host with an open
  question and one in `SignInNeeded`: only the last two draw the key. `open_main` takes the questions collection beside
  the ones `status_rail` passes. The test asserts the mark only, not the avatar's name.

`enforced_by`: add the rail test to R-GN80N (`CONTRACT/hosts-connection.md`), beside `review`. The rule's text stays.

Rules: R-GN80N, R-8E8QE, R-X5SGW, R-MYHGM, R-A3JGM, R-15A3P.

### PR 5: Settings

- **The three switches with no save test.** In `each_switch_saves_its_own_preference_field_under_the_preferences_key`
  (`settings/tests.rs`), add rows for `ShowMuseTrustHint`, `ShowAntigravityTrustHint` and `ShowHookSetupHint` for
  Antigravity, each with its section and its stored field as a written literal. A hint switch stores its dismissal: it
  shows on, and a click sends `…_dismissed: true`. The table therefore holds what the switch shows apart from what is
  sent. A first visit to a page sends its reads: answer them with `answer_trust` before the click, since `one_save`
  allows one command. The second Antigravity row is on a page already read. Bring each switch into view with
  `into_view`. The docstring stops saying "for every switch" and names the tests that cover the others. The test keeps
  its name, which three rules cite.
- **Each hint reads its own dismissal.** In `name_sessions_on_quick_launch_reads_as_on_when_the_helm_stored_no_choice`,
  for each of the six hints store only its own dismissal, taking the field from an array beside `hints`. That hint is
  off and the other five stay on. This replaces the check that stores all six at once. The check with an explicit
  `false` stays.
- **The locked ntfy form.** Call `into_view(cx, "ntfy-enabled")` before the click on it in
  `nothing_edits_the_form_while_its_save_is_in_flight` and in
  `send_test_sends_nothing_of_the_form_and_reports_how_it_went`. In the first, also bring `ntfy-priority-Urgent` and
  both `ntfy-topic` clicks into view.
- **The unreadable key.** `without_a_readable_ssh_key_build_is_unavailable_and_says_why` (`settings/recipe_tests.rs`)
  runs its body for two cases, each in a window of its own: `not_created`, as today, and
  `{ "state": "unavailable", "reason": "permission denied" }`, whose hint reads "Farhelm's local SSH key is unavailable:
  permission denied".

Uncertain: whether the main switch really was out of view at the two clicks, which only a run shows. The repair is right
either way.

Rules: R-GP73S, R-FX96Y, R-YP0AY, R-DWXAQ, R-QSAZ4, R-2743Q, R-0CP42, R-P63VN, R-YAFDH, R-VBYPY.

## PR stack

| # | Bookmark                     | Findings                                                                                                                                                    | Size | Rule files (`enforced_by` only)                                                   |
| - | ---------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- | ---- | --------------------------------------------------------------------------------- |
| 1 | `trash-try-to-delete`        | `trailing-trash-confirmation-dangling-also`                                                                                                                 | 8    | none                                                                              |
| 2 | `trash-question-closes`      | `delete-all-question-outlives-trash`                                                                                                                        | 85   | `CONTRACT/keyboard-focus.md`                                                      |
| 3 | `add-host-and-permissions`   | `cancelled-add-host-install-untested`, `cancelled-sandbox-creation-untested`, `closed-add-host-probe-test-reads-early`, `commands-permission-help-untested` | 100  | `CONTRACT/hosts-provisioning.md`, `crates/gui/farhelm-gui/src/hosts/INTERNALS.md` |
| 4 | `sign-in-states`             | `host-phase-words-test-omits-sign-in`, `host-state-cause-test-skips-sign-in-states`, `avatar-marks-test-ignores-sign-in-key`                                | 90   | `CONTRACT/hosts-connection.md`                                                    |
| 5 | `settings-switches-and-keys` | `switch-save-test-covers-six-of-eighteen`, `ntfy-lock-tests-click-hidden-switch`, `unreadable-ssh-key-test-missing-case`                                    | 55   | none                                                                              |

Sizes are lines with tests, without the bookkeeping. No fix in PRs 3 to 5 is over about 40 lines. PRs 1 and 2 are `fix`
and get a changelog fragment; PRs 3 to 5 are `test`.

## Dependencies

None.

Shared text or code only, no need to wait. The executor starts from what is on main and keeps the other plan's words. A
test checks the behavior on main when this plan runs, also where another plan has changed it since:

- `trash-counts-and-warnings`: edits the same two Trash files. It changes when a question about one host closes, in the
  expression where PR 2 adds the footer's case, and leaves checkouts already being removed out of new questions. PR 2
  reads only what is listed and what was frozen, so both work in either order. It leaves both Trash findings here to
  this plan.
- `host-settings-keep-edits`: rewrites the help of "Manage sessions on this host without asking" for when the commands
  switch is on, and updates the same test. The three texts that PR 3 checks stay.
- `host-setup-questions-hold` and `sandbox-setup-recovers`: change Add host's questions and its sandbox form, and add
  tests to the same files. Neither changes what a close during a check does.
- `ssh-sign-in-completes`: changes the sign-in form that Add host also uses, not the words, the key or the closing that
  PRs 3 and 4 check.
- `session-pane-cards-offer-help`: changes the words that the rail puts in an avatar's name for a sign-in. PR 4 checks
  only the key there.
- `settings-pages-keep-edits` and `recipes-and-containers-settings`: edit the ntfy form, the recipe list and their
  tests. Neither changes the locks or the SSH key hint that PR 5 checks.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/tests-gui-hosts-and-settings`: after claiming the plan, find its directory with
`cargo xtask records path plan/tests-gui-hosts-and-settings`, then invoke the `agent-resumeable` skill with that file's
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/tests-gui-hosts-and-settings/<nn>-<short-name>`. Never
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
`farhelm-plan-tests-gui-hosts-and-settings-watchdog.json` in the parent directory of the executing checkout, never in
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

- R-2805S, R-SH3DN: a question goes away when what it is about is gone, not while that is unknown, and nothing else
  closes it.
- R-3Q9K1, R-HYK37, R-ERKQK, R-D4W55: a confirmed bulk delete sends the frozen IDs, one request per host.
- R-ADFJ2, R-61PDF, R-MF0AN, R-B2D43: the question names hosts, counts and size, and asks once in place. An unknown or
  unsettled listing proves nothing.
- R-MSEN9: the answer covers only the hosts and checkouts the question named.
- R-DNR1S, R-548ED, R-BTF02: trash on an unreachable host never counts as gone, and an accepted checkout stays listed as
  removing until a later listing confirms it gone.
- R-SD38R, R-DK175, R-KR9GC, R-1AA63: where the footer's question sits, where cancelling it returns focus, and that
  focus stays inside Trash and off an entry's Delete when it goes.
- R-HVZFM, R-3N7MJ: an entry's Delete, which asks nothing, waits out the pause.
- R-KTTYS, R-YPTV5, R-Y3802: setting up a host goes ahead only on a confirmation, or on the setting that replaces it.
- R-HRGRZ, R-F21VA, R-7QNC4, R-2BNDN: a cancelled opening never authorizes a billed sandbox, with the setting on too.
- R-1ZM6T, R-S6GA7, R-RF83A: closing Add host leaves an accepted check running, and cancels the check's SSH sign-in.
- R-V4P1S: a late result opens nothing and moves no focus.
- R-M77NW, R-0HEFD, R-2AJ7R, R-050NV, R-532BN, R-4WE27: what the commands and same-host permissions cover, which the
  help states.
- R-GN80N, R-8E8QE, R-CF9KE, R-X5SGW: the rail's key, dot and marks.
- R-A3JGM, R-15A3P, R-MYHGM, R-SKZ9H, R-QPEP8, R-K0SBY, R-9ZQ3Y, R-ZE16Y, R-MX1T3: the words for host states, and the
  cause on a stale row.
- R-QSAZ4, R-2743Q, R-0CP42: they cite the save test by name, so it keeps its name and what it proves for them.
- R-GP73S, R-8WHZV, R-P63VN, R-EJJ1R, R-ZV6NH: a switch saves only its own field, and a failed save goes back.
- R-FX96Y, R-YP0AY, R-RR75A: hint dismissals are shared, and each agent's is independent.
- R-DWXAQ: the hook setup reminder has one shared dismissal per agent, which its Settings switch can undo.
- R-YAFDH, R-8BSR6, R-QDXYX: Send test uses the saved settings, and the form can't change under its save.
- R-VBYPY: a build needs a readable SSH key.

### Must change

None. No rule's summary or detail changes. R-2805S already requires the new behavior in PR 2, and no rule quotes the
words that PR 1 corrects. Four rules get a test added to `enforced_by`: R-2805S (PR 2), R-KTTYS and R-HRGRZ (PR 3), and
R-GN80N (PR 4).

### Concerns

- R-3BX7G (supervisor wire): no. No message or field changes.
- R-6D400 (terminal and agent host wire): no.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): no. An open question lives in the window's memory.
- R-QMPWJ (running sessions): no.
- R-C5698 (installer and updater layout): no.
- What an older or newer component sees: no.
- What survives a restart: no.
- Installer, updater, bundle or release site: no.
- The CLI agents are taught, or an agent's terminal: no.
- Outbound connection, credential, trust or destructive action: yes, for a destructive action. PR 1 rewords the question
  before a permanent deletion and PR 2 closes one unanswered. Neither sends anything new, and no confirmation is skipped
  (R-ADFJ2 in `CONTRACT/checkouts-trash.md`, R-2805S in `CONTRACT/keyboard-focus.md`, R-MSEN9 in
  `CONTRACT/destructive-consent.md`). No trigger covers it; the manifest of
  `crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, which implements all three parts, does.
- Per-harness or per-provider branch: no.

## Release note

No release note needed.

## Decisions

### 2026-12-25: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-25 (claim 66e036).
>
> ### What is done
>
> This plan fixes two small mistakes in Trash and closes ten gaps in the tests of the hosts and settings pages. It
> settles twelve review findings. Everything is built, tested and reviewed, in five draft pull requests:
> [#6507](https://github.com/scode/farhelm/pull/6507/changes),
> [#6508](https://github.com/scode/farhelm/pull/6508/changes),
> [#6509](https://github.com/scode/farhelm/pull/6509/changes),
> [#6510](https://github.com/scode/farhelm/pull/6510/changes) and
> [#6511](https://github.com/scode/farhelm/pull/6511/changes).
>
> One step is left that this run can't do itself: the review of the wording.
>
> For your information, not a question: the fix that closes an outdated question in Trash has 108 changed lines, 96
> added and 12 removed. Its triage entry says to stop if it goes over about 100. I read 108 as about 100 and carried on.
>
> ### Question: how should the wording review be settled?
>
> Every plan that changes text a user sees gets one last review of that wording. The repository's rules allow only one
> reviewer for it, Gemini Neon through the Antigravity command line tool, and forbid a substitute. That tool is signed
> out on the machine this plan ran on, and signing in needs your account.
>
> The plan changes the start of one sentence. It appears in the question that "Delete all" asks in Trash, for all hosts
> or for one. On 2026-12-24 you decided that messages that are untrue or advise something that can't work should all be
> corrected, each with the smallest change. When Trash holds only entries that Farhelm couldn't check, the "Delete all"
> question used to begin "Also try to delete 2 unchecked entries on …", with nothing before it for "also" to refer to.
> It now begins "Try to delete 2 unchecked entries on …". When a sentence about checked checkouts comes first, it still
> says "Also try to delete". No other text in the app changes.
>
> 1. **Run the review on a machine where Antigravity is signed in, and give its findings in the answer** (recommended).
>    The range is `7e724eb178b8206f9a34edd6ec70c209fac1b059..464bb144ca29bc85e338204f7e86df5a5ca79ba4`. Earlier plans
>    that stopped for this reason were settled this way, on the machine of the agent that lands the plans. It needs
>    nothing from you while that machine is signed in, and one sign-in to Antigravity otherwise.
> 2. **Accept the sentence as it is, for this plan only.** The next agent delivers without the review, and the report
>    says so. The risk is small: the new wording is the old sentence without its first word.
>
> If no machine is signed in and that can't change soon, take the second.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**The answer is the first option. The wording review is done, so nobody has to sign in for this plan, and nothing is
waived.** The landing monitor's machine is signed in to Antigravity. The monitor ran the review there as
`.agents/user-facing-text-review.md` requires: on `gemini-4-neon` at `high` effort, over the whole stack as pushed
(`7e724eb178..464bb144ca`, #6507 to #6511). Its findings follow in full. The list below says which to take. Keep the
meaning, and say in the report which ones you took and who ran the review.

- Don't run the review again, unless you change user-visible wording beyond these findings. If you have to and
  Antigravity is signed out where you are, block again and name the changed sentences.
- Take the first finding: the sentence that this plan changes then ends with a question mark, like the one above it.
  Applying it needs no second wording review.
- Leave the other three alone. They are about older words that this plan doesn't change (one entry called "these", and
  the button's hover help when Trash holds only unchecked entries). The maintainer decided on the smallest change for
  each message, and the plan says that the next line stays. List them in the report as possible follow-ups, with that
  reason. The hover help comes first among them, because it says that the folders will be deleted when Farhelm can only
  try.
- 108 changed lines for the fix that closes an outdated question in Trash count as "about 100". Keep saying so in the
  report, as you do now.
- Where a rule, a test, a changelog draft or a reference picture quotes a sentence you change, change it too. The rules'
  meaning stays as it is.
- Then rerun the tests that quote the messages and deliver.

### Findings

1. **Location**: `crates/gui/farhelm-gui/src/trash/listing.rs:270-280` — Trash -> Delete all / Delete all on `<host>`
   confirmation prompt
   - **Before**: `"{attempt} to delete {unchecked} unchecked {noun} on {hosts}."` (where `attempt` is `"Try"` when
     `count == 0` and `"Also try"` when `count > 0`)
   - **After**: `"{attempt} to delete {unchecked} unchecked {noun} on {hosts}?"`
   - **Why**: Composed-string hygiene and natural phrasing — ending
     `"Try to delete 2 unchecked entries on this machine."` with a period makes the standalone confirmation title read
     as an imperative instruction rather than a question (unlike `"Delete {count} trashed ...?"` right above it); ending
     with `?` makes both the unchecked-only title and the `"Also try"` follow-up read naturally as questions (`R-ADFJ2`
     does not quote exact wording).

2. **Location**: `crates/gui/farhelm-gui/src/trash/listing.rs:281-284` — Trash -> Delete all / Delete all on `<host>`
   confirmation prompt (unchecked-entry explanation)
   - **Before**:
     `"Farhelm will delete any of these it can verify, permanently losing any uncommitted or unpushed work in them. Anything it can't verify stays on disk and may disappear from Trash."`
     (used for both `unchecked == 1` and `unchecked > 1`)
   - **After**:
     - `unchecked == 1`:
       `"If Farhelm can verify this entry, it will be deleted and any uncommitted or unpushed work in it will be lost permanently. Otherwise, it stays on disk and may disappear from Trash."`
     - `unchecked > 1`:
       `"Farhelm will delete any of these it can verify, permanently losing any uncommitted or unpushed work in them. Anything it can't verify stays on disk and may disappear from Trash."`
   - **Why**: Composed-string hygiene (broken plural/pronoun agreement) — `"1 unchecked entry"` is immediately followed
     by plural `"any of these"` and `"in them"`.

3. **Location**: `crates/gui/farhelm-gui/src/trash/listing.rs:264-265` — Trash -> Delete all / Delete all on `<host>`
   confirmation prompt (checked-checkout loss warning)
   - **Before**: `"Work in them that was never committed or pushed is lost permanently."` (used for both `count == 1`
     and `count > 1`)
   - **After**:
     - `count == 1`: `"Work in it that was never committed or pushed is lost permanently."`
     - `count > 1`: `"Work in them that was never committed or pushed is lost permanently."`
   - **Why**: Composed-string hygiene (broken plural/pronoun agreement) — `"1 trashed checkout"` is immediately followed
     by plural `"Work in them"`.

4. **Location**: `crates/gui/farhelm-gui/src/trash/dialog.rs:980-986` — Trash -> Delete all / Delete all on `<host>`
   confirmation -> `Delete permanently` button tooltip
   - **Before**: `"Permanently delete these folders. Uncommitted or unpushed work in them will be lost."` (used for all
     cases)
   - **After**:
     - `count == 0 && unchecked == 1`:
       `"Try to permanently delete this entry. If Farhelm can verify it, uncommitted or unpushed work in it will be lost."`
     - `count == 0 && unchecked > 1`:
       `"Try to permanently delete any of these entries Farhelm can verify. Uncommitted or unpushed work in deleted entries will be lost."`
     - `count == 1 && unchecked == 0`:
       `"Permanently delete this folder. Uncommitted or unpushed work in it will be lost."`
     - Otherwise (`count > 1` or `count > 0 && unchecked > 0`):
       `"Permanently delete these folders. Uncommitted or unpushed work in them will be lost."`
   - **Why**: Surface accuracy and plural agreement — when confirming only unchecked entries, the tooltip
     unconditionally claims `"Permanently delete these folders"` even though unverifiable entries stay on disk, and uses
     plural `"these folders"` / `"in them"` for a single checkout or entry (keep the `Delete permanently` button label
     itself unchanged so the permanent-deletion warning is not softened).

### Notes on non-in-app text checked

- **Neighboring Trash copy**: Vocabulary (`trashed checkout`, `unchecked entry`, `Trash`, `on disk`,
  `uncommitted or unpushed work`) is consistent across the confirmation, host card headers, and neighboring notices.
- **Changelog fragments** (`releasing/changelog.d/trash-try-to-delete.md`,
  `releasing/changelog.d/trash-question-closes.md`): Both are plainspoken and accurate, and `trash-try-to-delete.md`
  (`now begins "Try to delete"`) remains accurate if the `?` and singular-agreement fixes above are folded in.
- **Spec rules**: No spec rule edited in the range (nor `R-ADFJ2` in `CONTRACT/checkouts-trash.md`) quotes the
  confirmation wording verbatim.
