# Setting up a sandbox recovers from interruptions

When setting up a Tensorlake sandbox is interrupted or fails, Farhelm keeps offering to run setup again, also after the
app was reopened, and says truthfully what happened and what a rerun will do. Settings also says how to see the end of a
slow cleanup, and keeps keyboard focus on the leftover you chose.

## Goal

- A sandbox host whose setup ended before Farhelm recorded where it is installed there offers the setup rerun in its
  menu, also after Farhelm was closed and reopened. Update is not offered on it, inline or in Update all, because it
  could only be refused. The rerun is withheld where it is today: while setup or other work on the host is under way,
  and while Hosts shows the sandbox as suspended, changing state, being deleted or with a failed deletion.
- If such a sandbox was suspended, Hosts shows it as Suspended and offers Resume. Once it runs again, Hosts offers the
  setup rerun.
- On a Mac, clicking the button to Settings in Add host, saving a Tensorlake API key and closing Settings brings up the
  sandbox form. No further click is needed. The same holds on Linux.
- The question before a setup rerun on a sandbox Farhelm has recorded says that this sandbox is used. It names no
  snapshot build and no new sandbox, so its steps agree with "Setup will not build or prepare a snapshot."
- One connection attempt that gets no answer no longer ends sandbox setup. Farhelm keeps trying until its minute is
  over. A refused SSH key still ends the wait at once.
- After setup fails, the host no longer says that Farhelm is setting it up. It says that setup did not finish and to run
  it again, in the words it already uses after a restart.
- When the check for an existing Farhelm in an image cannot be completed, for whatever reason, the error says so. Only
  an image where the check found Farhelm's data is reported as containing it. Both still stop setup.
- When deleting a leftover sandbox takes too long, the message says to press Refresh to see how it ended.
- When the list of leftover sandboxes or containers is refreshed, keyboard focus on one item's Delete stays with that
  item. If the item is gone or is being cleaned up, focus moves to Refresh, not to another item's Delete.

## Outcomes

- `failed-sandbox-setup-stranded-by-restart.md` (`fix code`): the helm marks a host whose first setup never finished,
  which it knows from the missing install locations. The app offers Re-run from that mark, in place of Update. PR 2, and
  PR 6 for a sandbox that was suspended meanwhile. The entry also allows, as optional, saying "Update" in Add host's
  sentence for an SSH host. That is left out (see the planner's choices).
- `mac-saved-key-not-noticed-in-add-host.md` (`fix code`): Add host reacts to Settings closing, the signal the launcher
  already uses, instead of to the button's focus. The new read is checked under both click rules. PR 3.
- `setup-rerun-confirmation-contradicts-itself.md` (`fix code`): the step description is told that a sandbox is already
  recorded, so it says that the existing one is used. PR 1.
- `sandbox-ssh-wait-stops-at-first-hang.md` (`fix code`): a timed-out attempt is treated like an unreachable one, and
  Farhelm keeps trying until the minute is over. PR 1.
- `failed-setup-still-shows-setting-up.md` (`fix code`): when setup fails, the hold on the connection stays, but its
  text becomes the one already used after a restart. PR 1.
- `dropped-connection-reported-as-copied-farhelm.md` (`fix code`): the check gives a distinct marker or exit status when
  the state exists, and every other failure is reported as a check that could not be completed. PR 1.
- `sandbox-cleanup-end-not-shown.md` (`fix code`): the message says to press Refresh, and the helm's comment is
  corrected. PR 4.
- `leftover-delete-buttons-keyed-by-position.md` (`fix code`): ids are built from the sandbox's id, and from the place
  plus the container's id. A test shows that a refresh does not move focus to another item's button. PR 5.
  - **Size gate, which blocks:** about 400 lines (code, tests and docs, not counting `TRIAGE_OUTCOMES.md`, the queue
    removal or the changelog fragment). If the diff goes over that, execution blocks and brings the item back to the
    maintainer. The maintainer's answer of 2026-12-24, "Up to 400", replaces the limit of about 100 lines in the
    outcome's entry, counted the same way. It is a ceiling, not a target: the scope stays as PR 5 describes it,
    estimated at about 180.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding, except for the size
limit replaced above.

## Decisions already made

**The maintainer's** (2026-12-24)

- "Should adding, updating, removing and resuming a host work from the host's real state, and never leave you stuck?":
  "Fix all, and let a container host's address change". This covers the stranded setup and the unnoticed key. The part
  about addresses and forgetting a host belongs to other findings.
- "Should a question or approval always show everything you are agreeing to?": "Fix all". This covers the rerun
  question.
- "Should one slow, failed or oversized thing be kept from breaking or blocking everything around it?": "Fix all", with
  "Farhelm retries a failed check before giving up". This covers the connection wait.
- "Should every message that says something untrue, or gives advice that can't work, be corrected?": "Fix them all",
  each with "the smallest correction that makes it true". This covers the failed setup's text and the copied-state
  check.
- "Should what's on screen catch up once the situation it describes is over?": "Fix them all". This covers the cleanup
  message.
- The leftover ids were recorded without asking, because R-SAMRN and R-ZQ9X6 already state the behavior.
- "When a sandbox was suspended before its setup finished, how should you get it going again?": "Offer Resume, then run
  setup again". PR 6 does this.
- How large the fix of the leftover ids may be: "Up to 400". This replaces the limit of about 100 lines in the entry for
  `leftover-delete-buttons-keyed-by-position.md` (see Outcomes).
- The rule texts marked "Approved" under "Must change": "Approve as shown". Use them word for word.
- Release note: "No release note needed".

**The planner's choices**

- _The mark is a field on the host's environment data, computed from the stored row._ The app already receives both
  install locations and could work the mark out itself, with no new field. The field is kept because the completion
  criteria say "Have the helm mark a host whose first setup never finished". It also keeps "both locations, or not
  installed" stated once, in the helm, which enforces it. Nothing new is saved, so it is right after every restart.
- _The mark also withholds Update on a container host, but offers no rerun there._ The helm refuses that Update today.
  Containers have no setup of their own to rerun, and `HostKind::setup_rerun` already says so.
- _The rerun keeps its menu words, "Try the failed setup again"._ They are true for an interrupted setup too.
- _Add host's sentence for an SSH host stays as it is._ The entry makes the change optional. Update is also missing on a
  host that another Farhelm owns, that runs a newer Farhelm or that is busy, so the new words could name a control that
  is not there. Today's words never do.
- _Add host reads the account on any Settings close while it is still asking for a key._ That replaces the flag that
  remembers who opened Settings, and also covers Settings opened by its shortcut.
- _A timed-out command is recognized by a typed fact on the failure, not by its text._ Text can be reworded.
- _The cleanup message takes the small shape._ The criteria describe both shapes and settle on "About 15 lines, tests
  included", which only the small one fits. R-PCV5R also allows no timer for this list.
- _The cleanup message and the leftover ids are separate PRs._ The second one has a size gate, and a block on it should
  not hold up the first.
- _When a leftover is gone or its Delete is disabled, focus goes to Refresh._ Without a named target it goes to the
  closest control, which can be another item's Delete. The criterion forbids that.
- _The way out for a suspended sandbox is a PR of its own, last in the stack._ It changes a security rule, and such a
  fix keeps its own PR. The other fixes then do not wait for it. PR 2 meets the outcome's completion criteria, so it
  does the outcome's bookkeeping (archive, queue file, index line). PR 6 adds only its change, tests, rule texts and
  fragment edit.

## Implementation outline

All eight findings were confirmed by reading the code. Nothing was run.

### PR 1: setup messages and the connection wait

The code is in `crates/farhelm-helm/src/provisioning/`: `tensorlake_add.rs`, `tensorlake_backend.rs` and `backend.rs`.

**Rerun question.** `prepared_host_steps` always passes `false` as the last argument of `steps()`, which says whether a
sandbox is recorded, and adds " from the prepared snapshot" to the create step. Give it that fact as a parameter, pass
it on, and leave the suffix out when it is true. The probe already has the value. `prepared_tensorlake_steps` gets it
from the plan's recovery data. (R-GD1VE, R-HW2HV, R-Q9K79, R-GR876, R-BQNDA)

- Test: `prepared_create_recovers_its_exact_install_facts_after_restart` with a recorded id also checks the step names
  against the confirmation. Without a recorded id the conditional words stay.

**Connection wait.** In `wait_sandbox_ssh` a timeout leaves the loop through `?`. Mark a timed-out capture on
`BackendFailure` where `capture_child_with_status` creates it, and handle it in the loop like `SshOutcome::Unreachable`.
Cap each attempt at the smaller of 15 seconds and the time left, so the wait still ends after a minute. At the end,
report "reaching the Tensorlake sandbox" with the last SSH error as the detail, or the timeout when no attempt gave one:
a short last attempt that times out must not hide the real error before it. Every other failure still ends the wait at
once. Do not wrap the call in another timeout: the capture has to end its own process group. (R-40V4W, R-ZSA5V)

- Tests, beside `clone_readiness_retries_transport_without_preparing_the_user_manager`: a first attempt that times out
  and a second that succeeds; attempts that all time out end at the deadline with the right message. Uncertain: that
  helper starts real child processes, so paused time may not work. If so, pass the two durations in rather than letting
  a test wait for real ones.
- Not built: an ssh `ConnectTimeout`, or a change to the snapshot builder's own loop in `tensorlake/build.rs`.

**Failed setup's text.** `start_tensorlake_add` holds the connection with "Farhelm is setting up this Tensorlake
sandbox". In the failure path of `execute_tensorlake_add`, when the row was read and lacks an install location, call
`hold_connection` again with the text of `initial_setup_refusal()` (`crates/farhelm-helm/src/environment/mod.rs`). Do it
before the failure is published. The hold itself stays. If the row cannot be read, change nothing. (R-W601X, R-DMMTA)

- Test: `copied_supervisor_state_refuses_before_installation` checks the host's state right after setup fails, before
  the test releases the hold itself, and that nothing was dialed.
- Not built: a new state, or a Retry that starts setup. The host's status words stay as R-JPHQX has them.

**Copied-state check.** `check_copied_state` passes the "already contains Farhelm supervisor state" sentence as the
context of every failure. Run a script with `run_shell` that exits 75 when `supervisor.db` exists or is a link and 0
when it does not. `read_agent_file` already uses 75 this way. Report 75 with today's sentence. Report every other result
as "Farhelm could not check whether this image or snapshot already contains Farhelm supervisor state":

- any other status, 255 included, with the status and stderr as the detail;
- any error `run_shell` returns (a timeout, a signal, a missing status record, a command that could not start or be
  read), with that error's own text as the detail. The typed session-limit refusal (`BackendFailure::session_limit`)
  keeps its own message.

All of these still stop setup. Say in the code why 75 can be translated here: it is this script's own status, read from
its status record. (R-DMMTA, R-1435D, R-0GZCQ, R-R73TB, R-TXR86, R-2TYD7)

- Tests: 0, 75, 255 and a timed-out command through the scripted launcher, and the real script against a file, a
  dangling link and nothing.

### PR 2: the setup rerun after a restart

- Add a defaulted `setup_unfinished: bool` to `EnvironmentHostView` (`crates/farhelm-proto/src/environment.rs`). Set it
  in the host list code of `crates/farhelm-helm/src/hosts.rs` from the existing `installed` value. Update
  `crates/farhelm-helm/http-contract/host-list.json` and the 11 literals of the type in tests.
- In `offers()` (`crates/gui/farhelm-gui/src/hosts/offers.rs`), a marked host offers `Rerun::Setup` under the conditions
  a failed run has today, and additionally not while a run is going on. It does not offer Update. The menu, the inline
  button and Update all read these offers, so they need no change. `menu.rs` already drops the rerun for kinds without
  one. Update the docs of `offers()` and of `Rerun`, which speak only of a failed run.
- The rerun itself needs no change. `setup.rs::rerun` sends the host's id, and the helm's probe works from the stored
  row, so the existing question, skip setting, SSH key note and billing checks apply. (R-2BNDN, R-F9GHF, R-VH3G7,
  R-PW287)
- Setup records the install locations before its last steps. If one of those fails, the host is not marked: the failed
  run offers its rerun until the app closes, and afterwards Update finishes the installation (R-12MHR).
- Rule texts: R-RHMWC, R-67TBP, R-45WQF.
- Tests: offers for a marked host with no run, with a run going on, with a request in flight, suspended, being deleted,
  after a failed deletion, and for a container; the menu says that the probe can create Farhelm's SSH key and sends the
  `tensorlake-host` probe for a marked host without a retained run (R-XJC7V; beside the existing rerun tests in
  `hosts/environment_tests.rs`); the helm marks the host after a failure and after its store is reopened; a setup that
  fails after the locations were recorded leaves the host unmarked, with Update offered, after the store is reopened.
  The offers tests for a failed SSH setup, which offer both the rerun and Update, must pass unchanged.
- Not built: saved runs, setup that continues by itself, or any work at startup. (R-7NVTN, R-5TXJT, R-S1AE1)
- Check while building: a session's sandbox is also marked during its launch. Its launch run should be listed as running
  for that whole time, which hides the rerun. An ordinary Add has the same short window between registering the host and
  listing its run. Confirm both, and test them if they are not already covered.

### PR 3: Add host notices the saved key

- In `crates/gui/farhelm-gui/src/hosts/add/tensorlake.rs`, replace the `on_focus` subscription with
  `cx.observe_global::<settings::Closings>`, as `launcher/view/recipe_build.rs` does. While the account is missing its
  key, take the focus mark and call `read_account`. Remove `settings_open`. Correct the module docs.
- Focus follows R-DK175, R-JAXZF and R-Y8MF7: when the key is there, Name gets focus only if the user has not moved on.
  The mark counts key presses and clicks, so focus returning from Settings does not disturb it. The move still goes
  through `focus_in_layer`, never through `window.defer` (R-MGT79).
- Rule text: R-9BKQW.
- Tests in `add/tensorlake_tests.rs`: extend
  `closing_settings_opened_from_add_host_returns_focus_where_it_was_in_add_host`, which runs both click rules. After a
  mouse click, closing Settings sends one account read, and a saved key shows the form. Keep
  `without_a_key_the_body_opens_settings_and_reads_the_account_again_when_it_closes`, which R-Y8MF7 cites.

### PR 4: how a slow cleanup ended

- In `delete` (`crates/farhelm-helm/src/tensorlake/orphans.rs`), change the timeout text to "Tensorlake did not finish
  within 20 seconds; the cleanup carries on. Press Refresh in Sandboxes not on this helm to see how it ended", with the
  number still taken from `HOST_REPLY_BOUND`. Correct the comments on `delete` and `delete_orphan` that say the list
  updates by itself.
- Rule texts: R-7XK88, R-XAR5F.
- In `crates/gui/farhelm-gui/src/settings/containers/CONTRACT.md`, add `crates/gui/farhelm-gui/src/store` to `depends`.
  The section already uses the store, and `scripts/spec-for check` warns about it. It is here because PR 5 has the gate.
- Tests: the message in `crates/farhelm-helm/src/tensorlake/tests.rs` and
  `crates/gui/farhelm-gui/src/settings/tensorlake_sandbox_tests.rs`.
- Not built: a pushed cleanup state or a timer.

### PR 5: leftover ids

- In `crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs`, `row` builds its id and those of its details,
  cleanup error and Delete from the sandbox's id. In `settings/containers.rs`, `leftover_row` uses the place and the
  container's id. The focus handles are kept under these ids, so focus follows an item that moves. Correct the docs that
  name the ids `tensorlake-sandbox-<n>`. (R-SAMRN, R-ZQ9X6)
- Ids are not enough when the item is gone, or when its button can no longer hold focus: `recover` in `focus.rs` then
  picks the closest control, which can be another item's Delete. So where each list applies an answer that drops a row,
  or that turns a sandbox's Delete into the disabled "Cleaning up…" (a cleanup that outlived its reply), name its
  Refresh as the target, with a mark taken at that moment. If Settings is the top layer, use
  `focus::recover_in_layer_to`. If another layer covers it, use `layers::return_instead_to` with Settings' layer.
  `launcher/view/recipe_build.rs::a_build_row_went` does both. Neither takes focus from a control that is still there.
  Each list needs a kept focus handle for Refresh, the window's handle and Settings' layer. The containers' Refresh is
  disabled while a Delete is out, so name it only after that has ended. (R-KR9GC, R-RW94D, R-8E0C9)
- That preference lasts one frame, so it does not cover an open Delete question about the item: focus is on the
  question's answer then, and is lost only when the question closes. So when a list's question closes and its item is
  gone or its Delete is disabled, name Refresh again at that moment, in the same way. When the item's Delete is still
  there, focus returns to it as today. (R-DK175, R-4F46F)
- Rule texts: R-RW94D, R-KR9GC. Update the matching sentences in the docs of `focus.rs` and of
  `layers::return_instead_to`. In `settings/containers/CONTRACT.md`, add `crates/gui/farhelm-gui/src/layers` to
  `depends`.
- The rows of the container hosts on the same page are also numbered. They have no controls, so leave them.
- Tests, one per list: focus an item's Delete, refresh so that another item appears above it, and check that focus is
  still on the first item's Delete; refresh again so that the item is gone, and check that Refresh has focus; the same
  with another dialog over Settings, after that dialog closes; the same with the item's Delete question open, where a
  read drops the item, Cancel closes the question, and Refresh has focus. The sandbox test also has a confirmed Delete
  that is answered with 504: when its row shows "Cleaning up…", Refresh has focus.
- Size: about 65 lines of code and docs, 42 lines in existing tests that name the numbered ids and have to change (28 in
  `tensorlake_sandbox_tests.rs`, 13 in `containers_tests.rs`, 1 in `goldens/settings.rs`), and about 75 lines of new
  tests. That is about 180 changed lines, an estimate.
- Going over about 400 lines blocks (see Outcomes). Do not use the room for more than this PR describes.

### PR 6: an unfinished sandbox that was suspended

Today the helm refuses to dial an unfinished host before it asks Tensorlake for the status, so the host never shows
Suspended and Hosts never offers Resume. A rerun then fails with "resume it and run setup again". The maintainer decided
that Hosts offers Resume for it, and then the setup rerun. In `attempt()` (`crates/farhelm-helm/src/manager.rs`), ask
for the status before the missing-location refusal, within these limits:

- Only for a Tensorlake sandbox. An unfinished container is refused before any check, as today. Otherwise a stopped one
  would be started by itself at startup (R-S1AE1, R-JXX48). The choice is an exhaustive method on `ProviderKind`, beside
  `when_status_unanswered`, not a comparison in `attempt()` (R-H9ZJQ, R-0GR9Q, R-48XTJ).
- Only when the row has a saved sandbox id or an outstanding create (`has_created_or_pending_resource`). Without either,
  the lookup by name could find somebody else's sandbox (R-37D2V, R-4KYSS, R-8HXRD, R-SQ526).
- Only Suspending and Suspended (a failed resume included) show as on any sandbox, and Hosts then offers Resume. A
  sandbox with a saved id that Tensorlake no longer has keeps the advice to delete the host (R-BPR6W, R-10Y8Q). Every
  other answer, and no answer, ends in today's refusal, which says to run setup again. A Running answer is still
  recorded first, as on any sandbox (`record_running`), so an older suspension time and cause are retired (R-YYZ4M,
  R-5KNES).
- "Not found" for an outstanding create shows nothing about that create, so it is not recorded as an observation. It
  still clears an earlier answer, so an old Running does not stay. A terminated sandbox and "not found" share one
  status, so the code has to tell them apart here. The host still counts as possibly billing (R-689P5, R-JKZVP).
- An unfinished host is never dialed, whatever the answer (R-W601X, R-DMMTA).
- The launcher does not wake it. Today it refuses such a host, because it never shows Suspended. Once it does, a launch
  would resume it, start charges and then wait for a connection that cannot come. So `host_refusal`
  (`crates/gui/farhelm-gui/src/launcher/request.rs`) no longer accepts a wakeable host that is marked
  `setup_unfinished`, and the present refusal, "Choose a connected host before launching", stays (R-6J06Y). Every wake
  checks that refusal first. Leave `can_wake` itself alone: with a repository chosen, Folder asks it before it explains
  why no checkout can be created (R-Q2JT9).

After a failure in the same app run, the hold on the connection stops status checks. So when a setup fails because it
found the sandbox suspended or suspending, release the hold instead of keeping it, after replacing its "setting up"
text. Recognize that by a typed fact on the failure. The missing-location refusal still prevents every dial, and the
checks go on at the ordinary interval (R-JGN2F, R-EGQGR). Every other failed first setup keeps the hold, as its outcome
demands. Remaining limit: if Tensorlake suspends the sandbox later in the same app run, the host shows it only after one
more rerun has failed or the user has chosen Suspend. R-EGQGR gets it as a known gap.

- Correct the comments that say the locations are required before any status check, in `attempt()` and in
  `crates/farhelm-helm/src/hosts.rs`, and those in `launcher/request.rs` that say every host that can be woken is
  accepted.
- Tests: a suspended unfinished sandbox shows Suspended after a restart, offers Resume and no rerun, and offers the
  rerun after Resume; a rerun that finds it suspending shows Suspending and then Suspended, and offers the rerun again
  once it runs, without a restart; a setup that failed before its create sends no status request and still says to run
  setup again; an outstanding create that is not found does the same and stays Uncertain; no answer from Tensorlake
  gives the same refusal; a stopped unfinished container is neither checked nor started; a sandbox the user suspended,
  that was then seen running and was suspended again, does not show the old time and cause. None of them dials. In the
  launcher: Launch on a suspended unfinished sandbox is refused and sends no Resume, and with a repository chosen,
  Folder says that the host hasn't been verified.
- Name the new method in the provider map in the module docs of `crates/farhelm-helm/src/environment/mod.rs`.
- About 140 lines. Rule texts, one of them about security: see "Must change".

## PR stack

| # | Bookmark                          | Findings                                                            | Rough size | Rule files edited                                                                                                                                  |
| - | --------------------------------- | ------------------------------------------------------------------- | ---------- | -------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1 | `01-setup-says-what-happened`     | the four marked PR 1 under Outcomes                                 | 130        | none                                                                                                                                               |
| 2 | `02-rerun-unfinished-setup`       | `failed-sandbox-setup-stranded-by-restart`                          | 120        | `CONTRACT/tensorlake-hosts.md`, `CONTRACT/hosts-provisioning.md`, `CONTRACT/environments-containers.md`                                            |
| 3 | `03-notice-saved-key`             | `mac-saved-key-not-noticed-in-add-host`                             | 50         | `CONTRACT/settings-and-preferences.md`                                                                                                             |
| 4 | `04-cleanup-refresh-words`        | `sandbox-cleanup-end-not-shown`                                     | 20         | the helm's `tensorlake/CONTRACT.md`, `CONTRACT/environments-recipes.md`, the manifest of the GUI's `settings/containers/CONTRACT.md`               |
| 5 | `05-leftover-ids`                 | `leftover-delete-buttons-keyed-by-position`                         | 180        | the GUI's `focus/CONTRACT.md`, `CONTRACT/keyboard-focus.md`, the manifest of the GUI's `settings/containers/CONTRACT.md`                           |
| 6 | `06-suspended-unfinished-sandbox` | `failed-sandbox-setup-stranded-by-restart`, for a suspended sandbox | 140        | `CONTRACT/security.md`, `CONTRACT/tensorlake-hosts.md`, the helm's `tensorlake/INTERNALS.md` and `environment/CONTRACT.md`, `spec-lore/HISTORY.md` |

All are `fix` changes. Each has a changelog fragment; PR 6 edits PR 2's, since it completes the same fix. The sizes
leave out rule texts and fragments.

## Dependencies

None. `deletes-spare-what-you-use` changes which snapshots a leftover's cleanup deletes and the question before it. This
plan changes the timeout message and the row ids in the same files, so only text can collide.

`replaced-key-keeps-sandboxes` edits three of the same rule texts: R-RHMWC, R-MB905 and R-QC2AG. It also changes when
"not found" counts as an answer (R-BPR6W), which PR 6 relies on. The edits add different things and can stand together.
That plan runs after this one, keeps both edits, and applies its new meaning of "not found" to unfinished sandboxes. If
its change is on `main` anyway when this plan runs, do the same here.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/sandbox-setup-recovers`: after claiming the plan, find its directory with
`cargo xtask records path plan/sandbox-setup-recovers`, then invoke the `agent-resumeable` skill with that file's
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/sandbox-setup-recovers/<nn>-<short-name>`. Never mark
a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking a
correction on top.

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
`farhelm-plan-sandbox-setup-recovers-watchdog.json` in the parent directory of the executing checkout, never in the
record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch directory,
and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run its `check`
before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

Setup, its question and its checks:

- R-DMMTA (`CONTRACT/tensorlake-hosts.md`), R-FBT5C (`CONTRACT/environments-recipes.md`): copied supervisor state is
  refused, and never connected to.
- R-1435D (`crates/farhelm-helm/src/tensorlake/CONTRACT.md`): a first install refuses an existing `supervisor.db`.
- R-W601X, R-14YW2 (`crates/farhelm-helm/src/tensorlake/INTERNALS.md`): no dial before both install locations exist, and
  setup holds the connection while it prepares and records them. An initial failure keeps the hold, except as PR 6 says.
- R-HTK3H, R-VJ73V (same file): the helm refuses SSH discovery and Update on an unfinished sandbox, and records both
  locations in one write after the copied-state check.
- R-HMYCS (same file): saved prepared facts are not admitted locations, so such a host still counts as unfinished.
- R-GD1VE, R-10Y8Q (same file): setup builds only when no sandbox is recorded, and never replaces a recorded one.
- R-40V4W, R-ZSA5V (same file): the bounded wait for SSH, and a refused key that fails at once.
- R-12MHR (same file): Update and later reruns install as usual.
- R-2N1JJ (`CONTRACT/global.md`): no added complexity for slow hosts beyond the retry the outcome decides.
- R-HW2HV, R-2BNDN, R-Q9K79 (`CONTRACT/tensorlake-hosts.md`): the sandbox question, what skips it, and which path a
  rerun takes.
- R-XJC7V (`CONTRACT/security.md`): before the probe, the user is told that it can create Farhelm's SSH key, also for a
  marked host and with questions skipped.
- R-E9DEE, R-BQNDA (`crates/farhelm-helm/src/tensorlake/CONTRACT.md`), R-GR876
  (`crates/farhelm-helm/src/provisioning/CONTRACT.md`): what the probe may do, and that the question and the progress
  use the same step descriptions.
- R-TXR86 (`CONTRACT/hosts-supported-setup.md`), R-2TYD7, R-6GT58 (`crates/farhelm-helm/src/provisioning/INTERNALS.md`):
  checks use the status the command reported, a missing record fails the step, and a signal beats the record.
- R-R73TB (`INTERNALS.md`): an exit status is translated only where the reasoning is written down.
- R-VY8PB, R-P2A7C (`CONTRACT/environments-recipes.md`): a failed preparation keeps the earlier record and shows its
  reason.
- R-0GZCQ (`CONTRACT/global.md`): failures show a concrete, actionable error.

When the rerun, Update, Suspend and Resume are offered:

- R-VH3G7, R-0YV8G (`crates/farhelm-helm/src/tensorlake/CONTRACT.md`): when a rerun is refused.
- R-C4QBW, R-WP8W5 (`crates/farhelm-helm/src/provisioning/CONTRACT.md`), R-Y79SG (`CONTRACT/tensorlake-hosts.md`): no
  Update or rerun while suspended, stopped, changing state or being deleted.
- R-MQH4Q, R-EGQGR (`CONTRACT/tensorlake-hosts.md`): a suspended sandbox shows as such, is not dialed and offers Resume.
  PR 6 makes this true for an unfinished one.
- R-JGN2F, R-5BZGG (same file): a suspended sandbox is checked again at an interval, status is asked before a connection
  attempt, and Farhelm never resumes a sandbox on its own.
- R-8HXRD, R-SQ526 (same file), R-37D2V, R-4KYSS (`crates/farhelm-helm/src/tensorlake/CONTRACT.md`), R-F94XZ
  (`crates/farhelm-helm/src/tensorlake/INTERNALS.md`): a name alone gives a host no claim on a sandbox.
- R-7KD19, R-Z8CBT (`crates/farhelm-helm/src/tensorlake/INTERNALS.md`): what each status does, including releasing both
  shared SSH connections when a sandbox is first seen suspending or suspended. For an unfinished sandbox R-W601X wins:
  neither Running nor an unanswered check leads to a dial.
- R-98BXK, R-BJG4Y, R-K6QAM (`crates/farhelm-helm/src/environment/CONTRACT.md`): an answer stays distinct from no
  answer, and an unknown state is never dialed.
- R-DMR7M (`crates/farhelm-helm/src/tensorlake/INTERNALS.md`), R-TYBE0, R-DG7E9
  (`crates/farhelm-helm/src/manager/INTERNALS.md`): a failed Suspend, Resume or Delete releases the hold, and what a
  release starts.
- R-M46JE (`crates/farhelm-helm/src/environment/INTERNALS.md`): the new `ProviderKind` method exists because `attempt()`
  uses it.
- R-XYM7C, R-75P3H (`CONTRACT/security.md`): Tensorlake requests are not retried and never show the key, and sandbox SSH
  keeps offering Farhelm's key first.
- R-6HA0W, R-8AHAF, R-2GEDF (`CONTRACT/tensorlake-hosts.md`): what Suspend and Resume show while they run, also on an
  unfinished sandbox, and that only an outstanding create is recovered by name.
- R-BPR6W (`CONTRACT/tensorlake-hosts.md`), R-689P5 (`crates/farhelm-helm/src/tensorlake/INTERNALS.md`): the advice to
  delete is only for a sandbox Tensorlake no longer has, and "not found" does not settle a recent create.
- R-YYZ4M (`crates/farhelm-helm/src/tensorlake/INTERNALS.md`), R-5KNES
  (`crates/farhelm-helm/src/environment/CONTRACT.md`): a newer Running answer retires the saved suspension time and
  cause, also on an unfinished sandbox.
- R-6J06Y (`CONTRACT/tensorlake-hosts.md`), R-MQ2SJ, R-H7CQF (`CONTRACT/launcher-flow.md`): a launch only wakes a host
  that can then connect.
- R-Q2JT9 (`CONTRACT/checkouts.md`): on a host that offers Resume but was never verified, Folder says why no checkout
  can be created.
- R-3B3G0 (`CONTRACT/environments-containers.md`), R-JXX48 (`crates/farhelm-helm/src/environment/CONTRACT.md`): when a
  stopped container is started by itself. An unfinished one never is.
- R-HDW0V (`crates/farhelm-helm/src/provisioning/CONTRACT.md`): confirming setup on a suspended host is refused.
- R-QPEP8 (`CONTRACT/hosts-connection.md`): no setup or Update on a host another Farhelm owns, also when it is marked.
- R-K8ZS0, R-9Z36J, R-6V03Q (`CONTRACT/hosts-ui.md`): the billing count, no attention row for an ordinary suspension,
  and what sets and clears a setup warning. The mark does neither.
- R-YPTV5, R-R7GRE (`CONTRACT/hosts-provisioning.md`): the skip setting for setup questions, and reruns as recovery.
- R-PW287 (`crates/gui/farhelm-gui/src/hosts/INTERNALS.md`): a sandbox rerun consults only its own skip setting.
- R-B6TC1, R-X1ZRS, R-CCWQD, R-KNYCP, R-X9NQB (`CONTRACT/hosts-ui.md`): the inline Update, the badge, attention rows and
  both Update all follow whether Update is available.
- R-JPHQX (same file): a failed first setup stays a problem row.
- R-1JVBZ, R-39HEM (`CONTRACT/hosts-provisioning.md`): what automatic updates start and skip.
- R-KJ5VF (`CONTRACT/global.md`): controls for the same operation behave the same.
- R-48K13 (`CONTRACT/tensorlake-hosts.md`): a session's sandbox host follows the host rules.
- R-F9GHF, R-S8H3A (`crates/farhelm-helm/src/environment/CONTRACT.md`), R-DS5H8
  (`CONTRACT/environments-sandbox-sessions.md`): ownership does not depend on sessions, also on a rerun, and a failed
  launch still cleans up its own sandbox.
- R-7NVTN (`INTERNALS.md`), R-5TXJT (`CONTRACT/environments-sandbox-sessions.md`), R-S1AE1
  (`CONTRACT/environments-containers.md`): nothing resumes or cleans up an interrupted setup or launch at startup.
- R-48XTJ (`INTERNALS.md`), R-H9ZJQ, R-0GR9Q (`crates/farhelm-helm/src/environment/CONTRACT.md`): no provider branches
  in shared code.
- R-5MTN3 (`crates/farhelm-proto/CONTRACT.md`): the new field lives on the one shared type.
- R-3FF5Q (`crates/farhelm-helm/INTERNALS.md`): every change of the pushed host list bumps the feed.

Add host and Settings:

- R-Y8MF7 (`CONTRACT/tensorlake-hosts.md`), R-JAXZF (`CONTRACT/settings-and-preferences.md`), R-DK175
  (`CONTRACT/keyboard-focus.md`): the sandbox form, and where focus goes when Settings closes.
- R-1AA63, R-8E0C9, R-V4P1S, R-DJG9G (`CONTRACT/keyboard-focus.md`), R-895Y0, R-V4D20, R-MGT79
  (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`): a late move to Name only if the user has not moved on, through
  `focus_in_layer` and never deferred.
- R-M4MM3, R-ZY79T, R-8FHSN (`crates/farhelm-helm/src/tensorlake/CONTRACT.md`), R-JGA4K, R-R0GSG, R-NQXPW, R-AGMPB
  (`CONTRACT/environments-recipes.md`): unfinished cleanup stays listed, Refresh reads the list, and Delete asks.
- R-DNXMR, R-TV9YX (`CONTRACT/environments-containers.md`): the container list, its Delete and its 20-second reply.
- R-PCV5R, R-ZJPRB, R-KB023, R-PWD01, R-B0TBS, R-9YM7E, R-A80CF
  (`crates/gui/farhelm-gui/src/settings/tensorlake/INTERNALS.md`), R-VB603
  (`crates/gui/farhelm-gui/src/settings/tensorlake/CONTRACT.md`): the list is never read on a timer, which answers
  change it, and which rows they drop. PR 5 names a focus target at those places and changes none of them.
- R-4F46F (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`): closing the inline question returns focus inside Settings.
- R-GTEKC, R-FZ5CF (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`): Refresh's kept focus handle is tracked only through
  `focus::track`, and the move to Name waits until the form is drawn.
- R-SAMRN (`crates/gui/farhelm-gui/INTERNALS.md`), R-ZQ9X6 (`CONTRACT/keyboard-focus.md`): ids come from the thing, and
  focus follows it.
- R-KR9GC (`CONTRACT/keyboard-focus.md`), R-RW94D (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`): when the focused
  control goes, focus stays in the dialog, and the update that removed it may name the target.
- R-J1A8Q (`crates/gui/farhelm-gui/src/settings/tensorlake/CONTRACT.md`), R-7JSJ7 (`CONTRACT/environments-recipes.md`):
  what the leftover list keeps, and no cleanup without the user.
- R-56SP9, R-NR1D5, R-818J3 (`CONTRACT/settings-and-preferences.md`), R-4PAGG (`CONTRACT/keyboard-focus.md`): what an
  open leftover Delete holds up, and that its question starts on Cancel.
- R-CYFE7, R-DT3YT, R-K0WA9 (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`): Delete's question stays bound to the item
  that was drawn, by its id.

### Must change

These follow from the outcomes and do not need the maintainer:

- **R-RHMWC** (`CONTRACT/tensorlake-hosts.md`), PR 2. Follows from the outcome.
  - Current summary: "Failed sandbox setup keeps host and sandbox listed for rerun; an unknown create outcome keeps the
    host listed until it settles, and absence settles after 15 minutes."
  - Proposed summary: "Failed or interrupted sandbox setup keeps host and sandbox listed. Until setup has recorded where
    Farhelm is installed, Hosts offers no Update and offers the setup rerun instead, also after the app restarts, unless
    work on the host is under way or Hosts shows the sandbox as suspended, changing state, being deleted or with a
    failed deletion; an unknown create outcome keeps the host listed until it settles, and absence settles after 15
    minutes."
  - Current detail, first sentence: "Rerunning continues against the same sandbox."
  - Proposed: "Rerunning continues against the same sandbox. Neither the rerun nor Update is offered while a setup or
    other work on the host is under way, in the states where R-C4QBW, R-Y79SG and R-WP8W5 withhold them, or after a
    failed deletion. A setup that fails after the install locations are recorded offers its rerun beside Update until a
    later setup or Update replaces that run or the app restarts. Update also finishes the installation (R-12MHR)." The
    rest of the detail stays.
  - Add PR 2's new tests to its `enforced_by`.
- **R-67TBP** (`CONTRACT/hosts-provisioning.md`), PR 2. Follows from the outcome.
  - Current detail: "A host's Update is available when it is a remote host with nothing running or in flight on it that
    does not run a newer Farhelm."
  - Proposed: the same, followed by "A host that another Farhelm owns has no available Update (R-QPEP8). Nor does a
    sandbox or container on which setup has not yet recorded where Farhelm is installed (for a sandbox, R-RHMWC), or one
    that is suspended, stopped, changing state, being deleted or whose deletion failed (R-C4QBW, R-WP8W5)."
  - Add PR 2's offers test for a marked host to its `enforced_by`.
- **R-45WQF** (`CONTRACT/environments-containers.md`), PR 2. Follows from the outcome. Wording approved.
  - Current summary: "A container's session-owned host appears in Hosts, update eligibility and the attention area, but
    has no rail icon and is no launch, template or agent destination."
  - Approved summary: "A container's session-owned host appears in Hosts, update eligibility (once its launch has
    recorded the installation) and the attention area, but has no rail icon and is no launch, template or agent
    destination."
  - Approved detail: "Host views keep the session-owned row in Hosts, update tracking and the ordinary attention area.
    Only the permanent rail icons and the ordinary launch, template and agent host choices leave it out. Hosts and
    attention name the row as in R-3YMM2. Hosts never offers a setup rerun for a container, and offers no Update until
    its launch has recorded where Farhelm is installed in it."
- **R-9BKQW** (`CONTRACT/settings-and-preferences.md`), PR 3. Follows from the outcome. Wording approved.
  - Current summary, one sentence of it: "When Settings closes, the launcher brings those messages up to date (limits in
    detail)."
  - Approved summary: "The messages listed in detail have a button (a menu entry in the Restart menu) that opens
    Settings or Host settings at the control that addresses them, or on its page when that control is not there. It
    changes no setting, and the dialog underneath keeps its draft. When Settings closes, the launcher and Add host bring
    those messages up to date (limits in detail). Other messages may name a setting in words only."
  - Approved second paragraph of the detail; the first, which lists the messages, stays: "The refusal about unavailable
    setup details goes away without a recheck, and the next Launch gives it again if it still holds; a launcher waiting
    behind its notice keeps it (R-G2CDR). Other settings keep their own rules: the checkout folder is reread only while
    its setup is needed (R-S17GV), and turning on sandbox creation without asking is never granted to a launcher that is
    already open (R-H5QV0). While Add host asks for a Tensorlake API key, it reads the account again when Settings
    closes, so a key saved there brings up its sandbox form without another click (R-Y8MF7)."
  - Add the test R-Y8MF7 cites to its `enforced_by`.
- **R-7XK88** (`crates/farhelm-helm/src/tensorlake/CONTRACT.md`), PR 4. Follows from the outcome.
  - Current summary: "Leftover cleanup runs on a helm-owned task and replies within the host reply bound; a cleanup
    still running gets a 504 saying it carries on."
  - Proposed summary: the same, ending "a 504 saying it carries on and to press Refresh to see how it ended."
  - Current detail: "The helm-owned task means closing Settings cannot cancel cleanup. The list shows the cleanup as
    running until it ends."
  - Proposed detail: "The helm-owned task means closing Settings cannot cancel cleanup. A list read while the cleanup
    runs shows it as running. A cleanup that ends after that reply does not itself make Settings read the list again, so
    its end shows at the next read (R-PCV5R), such as Refresh."
- **R-XAR5F** (`CONTRACT/environments-recipes.md`), PR 4. Follows from the outcome, R-PCV5R and R-ZJPRB.
  - Current detail: "A sandbox being cleaned up appears once, with its cleanup state, and its row goes away when cleanup
    finishes even if discovery is still unavailable."
  - Proposed: "A sandbox being cleaned up appears once, with its cleanup state. Its row goes away as soon as the
    Delete's answer says that cleanup finished. If cleanup outlives that answer, the row goes away the first time the
    list is read after cleanup finishes, even if discovery is still unavailable."
- **R-RW94D** (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`), PR 5. Follows from the outcome: "a refresh does not move
  focus to another item's button".
  - Current summary, in part: "an action, or a pushed update that takes a control away, may name where recovery goes"
  - Proposed: "an action, or an update that takes a control away (pushed, or an answer from the helm), may name where
    recovery goes"
  - Current detail, in part: "A pushed update can take a control away with no action of the user's at that moment (a
    finished snapshot build's button, R-X40DV)."
  - Proposed: "An update can take a control away with no action of the user's at that moment: a pushed one (a finished
    snapshot build's button, R-X40DV), or an answer from the helm to a read or a Delete (a leftover sandbox or container
    that is gone or being cleaned up)."
  - Add PR 5's tests to its `enforced_by`, and to R-ZQ9X6's.
- **R-KR9GC** (`CONTRACT/keyboard-focus.md`), PR 5. Follows from the same outcome. Wording approved. Its detail stays.
  - Current summary, in part: "(or one named by the action or pushed update that removed it, R-RW94D)"
  - Approved summary: "Inside a dialog or menu focus stays inside; when the focused control goes, focus moves to the
    closest remaining control there (or one named by the action or update that removed it, R-RW94D), never out."

The rest is for PR 6 and follows from the maintainer's answer of 2026-12-24, "Offer Resume, then run setup again". The
maintainer approved the texts marked "Approved" the same day, the security rule R-QC2AG and the known gap in R-EGQGR
included. R-MQH4Q stays as it is and becomes true for these sandboxes. Add PR 6's tests that such a host is never dialed
to the `enforced_by` of R-W601X, R-MB905 and R-3RFY3.

- **R-QC2AG** (`CONTRACT/security.md`). A security rule about when the saved API key is used, approved by the maintainer
  on 2026-12-24. Record the whole answer in `spec-lore/HISTORY.md` (R-SMCM7), in one entry:
  - "2026-12-24 (R-QC2AG, R-W601X, R-EGQGR, R-6J06Y): the maintainer decided that a sandbox suspended before its setup
    finished shows as Suspended and offers Resume, and that the user then runs setup again. Charges start only on
    Resume, and a launch on such a sandbox stays refused. Farhelm may use the saved Tensorlake API key to check its
    status while it is listed. The maintainer accepted that a sandbox suspended later in the same app run, after a setup
    that failed for another reason, is not noticed by itself."
  - Current summary: "The helm uses the saved Tensorlake API key as a bearer token only for user actions (detail) and,
    on registered sandboxes, status checks before dialing or while suspended or suspending and idle auto-suspend when
    enabled (R-AM9XZ)."
  - Approved summary: "The helm uses the saved Tensorlake API key as a bearer token only for user actions (detail) and,
    on registered sandboxes, status checks before dialing, while suspended or suspending, or while setup has not yet
    recorded where Farhelm is installed (limit in detail), and idle auto-suspend when enabled (R-AM9XZ)."
  - Approved detail: "At `https://api.tensorlake.ai`, user actions cover Test (list sandboxes), Add host/setup, Delete
    sandbox (R-ZSN74), recipe build, preparation and deletion (R-G6YCY, R-YT976), session launch/Delete, Suspend/Resume
    and listing/deleting leftovers, including completion checks and cleanup on failure. An unfinished sandbox is checked
    only if the host has a saved sandbox ID or an outstanding create (R-W601X)."
- **R-W601X** (`crates/farhelm-helm/src/tensorlake/INTERNALS.md`). Follows from that answer.
  - Current summary, in part: "Connection actors never dial a Tensorlake row until both install coordinates exist, and
    setup records them only after the copied-state check"
  - Approved summary: "Connection actors never dial a Tensorlake row until both install coordinates exist, whatever a
    status check answers, and setup records them only after the copied-state check, so the gate survives restart."
  - Current detail: "Beyond R-DMMTA (Farhelm never connects to a supervisor whose copied state it refused): an initial
    failure keeps the explicit hold too."
  - Approved detail: "Beyond R-DMMTA (Farhelm never connects to a supervisor whose copied state it refused): an initial
    failure keeps the explicit hold too, unless setup failed because the sandbox was suspended or suspending. Then the
    hold is released so that status checks can follow the sandbox. A Suspend or Resume by the user also ends it. A host
    without both coordinates is checked only if it has a saved sandbox ID or an outstanding create, and is never dialed,
    whatever the answer (this wins over R-7KD19 and R-Z8CBT). Suspending and suspended show as on any sandbox. A saved
    sandbox that is gone keeps the advice to delete the host. Every other answer, or none, says to run setup again."
- **R-MB905** (`CONTRACT/tensorlake-hosts.md`). Follows from R-DMMTA and R-W601X.
  - Current summary: "When Tensorlake cannot answer at all (no key, an outage), Farhelm dials the sandbox anyway."
  - Approved summary: "When Tensorlake cannot answer at all (no key, an outage), Farhelm dials the sandbox anyway,
    unless setup has not yet recorded where Farhelm is installed there (R-W601X)."
  - Current detail: "This is when Tensorlake cannot answer the status question at all."
  - Approved first paragraph of the detail; the "Why" line stays: "This is when Tensorlake cannot answer the status
    question at all. A sandbox whose setup has not recorded where Farhelm is installed is not dialed even then (R-DMMTA,
    R-W601X)."
- **R-3RFY3** (`crates/farhelm-helm/src/environment/CONTRACT.md`). Follows from the same rules.
  - Current summary: "An unanswered status lookup dials anyway for Tensorlake, showing the API error only if that dial
    fails, and retries later for Podman."
  - Approved summary: "An unanswered status lookup dials anyway for Tensorlake once setup has recorded the install
    locations (R-W601X), showing the API error only if that dial fails, and retries later for Podman."
  - Current detail ends its first paragraph with "(`DialAnyway` for Tensorlake, `RetryLater` for Podman)."
  - Approved first paragraph of the detail; the rest stays: "Beyond R-MB905 (when Tensorlake cannot answer at all,
    Farhelm dials anyway): the choice is a consumed exhaustive provider-kind method,
    `ProviderKind::when_status_unanswered` (`DialAnyway` for Tensorlake, `RetryLater` for Podman). An environment
    without recorded install locations is never dialed (for a sandbox, R-W601X). A sandbox may still be asked for its
    status then (R-W601X), but a container is neither checked nor started."
- **R-EGQGR** (`CONTRACT/tensorlake-hosts.md`). Follows from that answer. The summary, the detail's first paragraph
  ("When Tensorlake reports a suspension in progress, …") and "Why" stay. The rest of the detail, between them, is
  approved as these three paragraphs. The first two are today's text, so the only change is the third.
  - Approved paragraph 1: "Once Tensorlake confirms suspension or reports a failed resume, the host shows grey
    **Suspended**. This holds whether Tensorlake's idle timeout or anything else suspended the sandbox. Details show the
    recorded completion time and cause (Suspend, Stop and suspend or idle auto-suspend). A migrated time with unknown
    cause stays unattributed. For an external suspension they show when Farhelm noticed it without claiming to know who
    asked (R-VX6TW)."
  - Approved paragraph 2: "An existing ownership refusal stays visible through both stages, with **Take over** still
    available (R-QPEP8). It stops automatic checks (R-Y54PP). If **Retry** finds the sandbox suspending, Hosts also
    shows **Suspending…** and withholds competing actions (R-Y79SG). Another **Retry** checks again."
  - Approved paragraph 3: "Known gap: after a first setup failed for another reason, Farhelm does not check that sandbox
    until a rerun finds it suspended, the user suspends it in Hosts, or the app restarts. If Tensorlake suspends it
    meanwhile, Hosts shows it as unreachable and offers the setup rerun instead of Resume (R-W601X)."
- **R-6J06Y** (same file). Follows from that answer, which lets charges start only on Resume. Add PR 6's launcher test
  to its `enforced_by`.
  - Current summary: "A launch on a suspended host resumes it and waits for a fresh connection, retrying within one
    minute while another operation holds the host (failure cases in detail)."
  - Proposed summary: the same, followed by "It is refused, without a Resume, while the sandbox's setup has not recorded
    where Farhelm is installed."
  - Detail, added at the end: "Such a sandbox cannot connect until its setup is run again in Hosts (R-RHMWC)."
- **R-JKZVP** (`crates/farhelm-helm/src/environment/CONTRACT.md`). Follows from that answer.
  - Current detail, in part: "This includes unfinished setup, a pending create without confirmation"
  - Approved list item: "Every unresolved case is `Uncertain`. This includes unfinished setup without a status answer, a
    pending create without confirmation, unknown status and an unanswered status check. An unanswered check supersedes
    an earlier Running answer even if the connection failure looks the same."

### Concerns

- R-3BX7G (helm and supervisor messages): no. The new field is between the helm and its own window.
- R-6D400 (running terminal and agent hosts): no. None of that code changes.
- R-RDJKN (release site and feedback): no.
- R-ZM4W8 (what survives a restart, stored data): yes. Until the install locations are recorded, the rerun offer now
  survives a restart, computed from columns that exist with their present meaning. No schema, file format or default
  changes.
- R-QMPWJ (sessions from an older Farhelm): no. A host without install locations has no sessions.
- R-C5698 (installer, updater, uninstall, releases): no.
- Does an older or newer component see the change? No in practice. The app contains its helm, and the field has a
  default. The contract fixture changes with it.
- Does it survive a restart? Yes. Until the install locations are recorded, the rerun offer now does, from the stored
  host (R-RHMWC). Nothing new is stored.
- Installer, updater, Mac bundle or release site: no.
- Commands agents are taught, or what an agent sees: no command, flag or state word is added. `farhelm agent hosts`
  shows a suspended unfinished sandbox with the existing word for suspended. A launch into a new sandbox that fails can
  show the changed connection or copied-state error.
- Outbound connection, credential, trust decision or destructive action: yes. The saved Tensorlake API key is used for
  status checks in a new case, on an unfinished sandbox (R-QC2AG, approved 2026-12-24). Otherwise no new kind. The wait
  makes more attempts to the same sandbox within the same minute. The rerun and both Deletes keep their questions.
  Charges start in no new place: only Resume starts them.
- A branch per harness or provider outside its place: no. The mark is set for every environment host, and
  `HostKind::setup_rerun` decides who gets a rerun. Sandboxes and containers differ in `attempt()`, and a method on
  `ProviderKind` decides that.

## Release note

No release note needed.

## Decisions

### 2026-12-25: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-25 (claim 9625bd).
>
> ### In short
>
> Setting up a Tensorlake sandbox can be interrupted: Farhelm is closed, the connection hangs, or a step fails. This
> plan fixes eight problems with what happens then, and with the lists of leftover sandboxes and containers in Settings.
> All of it is built, tested and reviewed, in six draft pull requests.
>
> One required step is left: the review of the text users see in the app. It has to run on Gemini 4 Neon through
> Antigravity, and the repository's rules allow no other model. Antigravity is signed out on the machine this plan runs
> on.
>
> ### The text to review
>
> Two messages are new:
>
> - "Farhelm could not check whether this image or snapshot already contains Farhelm supervisor state", followed by the
>   cause. Setup of a sandbox stops with this when the check could not be completed, for example because the connection
>   dropped. Before, Farhelm claimed that the image did contain it.
> - "Tensorlake did not finish within 20 seconds; the cleanup carries on. Press Refresh in Sandboxes not on this helm to
>   see how it ended". Settings shows this after Delete on a leftover sandbox when Tensorlake is slow. "Sandboxes not on
>   this helm" is the name of the list. Before, the message promised that the list would show the end by itself.
>
> Four existing messages now appear in more places:
>
> - "initial Tensorlake setup has not passed the supervisor state check; run setup again to continue" is now also shown
>   in Hosts right after a setup failed. Before, it appeared only after a restart of Farhelm.
> - "Use the host's recorded sandbox (no snapshot build)", followed by the step "Use the recorded sandbox NAME with N
>   CPUs, N GB memory and N GB disk", now appears whenever setup is run again on a sandbox Farhelm already created, both
>   in the question and in the progress. Before, some of these reruns named a snapshot build and a new sandbox instead.
> - "reaching the Tensorlake sandbox" now also starts the error when every connection attempt during setup hangs. The
>   cause follows it. Before, that error said only that the command timed out.
> - "Tensorlake has no running sandbox NAME; it was deleted outside Farhelm. Delete this host to remove it from the
>   list" is now also shown in Hosts when setup never finished and the sandbox is gone. Before, Hosts said to run setup
>   again.
>
> ### The question
>
> How should this text get its review? The options:
>
> 1. **The landing monitor runs the review on its own machine and sends the findings back as the answer** (recommended).
>    It did this for earlier plans, because it is signed in there. The range is `938d65a9..0b922856`. Nobody has to sign
>    in, and nothing is waived. The cost is one more pass through the queue. It also depends on the monitor's machine
>    still being signed in; if it isn't, option 2 is left.
> 2. **Sign in to Antigravity on the machine that ran this plan, and send the plan back.** Start `agy` there without
>    arguments and follow the sign-in. Any executor can pick the plan up again, so if you run them on several machines,
>    each needs the sign-in. The executor that takes it then runs the review. This takes your time now, but later plans
>    that change text in the app won't stop for this reason while the sign-in lasts.
> 3. **Judge the messages above yourself, and waive the review for this plan.** This is the quickest, but the text then
>    skips the check you require for all text in the app. The risk is small: a clumsy message that a later change can
>    fix. Name any change you want in your answer.
>
> ### Where the work stands
>
> - #6190: setup says what really happened. It holds the message about the check, and the ones about the recorded
>   sandbox and about reaching the sandbox.
> - #6194: setup can be run again after Farhelm was reopened.
> - #6207: Add host notices a Tensorlake key saved in Settings on a Mac.
> - #6218: the message about a slow cleanup.
> - #6233: keyboard focus stays with the leftover you chose when a list is refreshed.
> - #6245: a sandbox that was suspended before its setup finished offers Resume.
>
> What remains after the review is to apply its findings to the pull request that holds the message, update the tests
> that quote it, and deliver the report. A draft of that report is in the plan's record (`plan/sandbox-setup-recovers`).

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**The answer is the first option. The wording review is done, so nobody has to sign in for this plan, and nothing is
waived.** The landing monitor's machine is signed in to Antigravity. The monitor ran the review there as
`.agents/user-facing-text-review.md` requires: on `gemini-4-neon` at `high` effort, over the whole stack as pushed
(`938d65a9..0b922856`, #6190 to #6245). Its findings follow in full. Treat them like the findings of a review you ran
yourself: take what is right, keep the meaning, and say in the report which ones you took and who ran the review.

- Don't run the review again, unless you change user-visible wording beyond these findings. If you have to and
  Antigravity is signed out where you are, block again and name the changed sentences.
- Several findings replace a cause with a plainer one: that setup "hasn't finished", that the sandbox "already" exists,
  or that Tensorlake "no longer has" it. Check in the code that the new sentence is true wherever the message appears,
  above all when the check for an earlier supervisor's data failed or found some. Keep that difference where the user
  needs it to decide what to do.
- Some of these messages were on main before this plan and are joined to other text. Change those only if every place
  that joins them still reads right, and otherwise leave them and say so in the report.
- Where a rule, a test, a changelog draft or a reference picture quotes a sentence you change, change it too. The rules'
  meaning stays as it is.
- Then rerun the tests that quote the messages and deliver.

### Findings

1. **Location**: `crates/farhelm-helm/src/provisioning/tensorlake_backend.rs:28` (`Hosts -> <Tensorlake host> -> Setup`
   failed step and run message, `Settings -> Recipes` snapshot/image preparation failure, and session launcher
   `Not launched.` error)
   - **Before**: `"Farhelm could not check whether this image or snapshot already contains Farhelm supervisor state"`
   - **After**: `"Could not check whether this image or snapshot already has Farhelm supervisor state"`
   - **Why**: Repeats `"Farhelm"` twice in one clause and uses stiff `"contains"` instead of plain `"has"` (AI/robotic
     phrasing, `scode-voice`).

2. **Location**: `crates/farhelm-helm/src/tensorlake/orphans.rs:366-367`
   (`Settings -> Tensorlake -> Sandboxes not on this helm` inline failure line when `Delete` outlives the 20-second
   reply bound)
   - **Before**:
     `"Tensorlake did not finish within {} seconds; the cleanup carries on. Press Refresh in Sandboxes not on this helm to see how it ended"`
   - **After**:
     `"Tensorlake did not finish within {} seconds, so cleanup is still running. Press Refresh in Sandboxes not on this helm to check if it finished."`
   - **Why**: Chains clauses with a semicolon, uses robotic phrasing (`"the cleanup carries on"`,
     `"to see how it ended"`), and omits the trailing period on a two-sentence message; matches the card's own
     `"Click Refresh to check if it finished."` tooltip (AI/robotic phrasing, composed-string hygiene; behavioral rule
     `R-7XK88`, not quoted verbatim).

3. **Location**: `crates/farhelm-helm/src/environment/mod.rs:380` (`Hosts -> <Tensorlake host>` row status line after a
   failed or interrupted setup, Connection failure details, and refused Update/probe)
   - **Before**: `"initial Tensorlake setup has not passed the supervisor state check; run setup again to continue"`
   - **After**: `"Setup for this Tensorlake sandbox hasn't finished. Run setup again to continue."`
   - **Why**: Exposes internal admission-gate jargon (`"has not passed the supervisor state check"`) even when setup
     failed before reaching that check (build, SSH timeout, or app restart), starts lowercase as a standalone error, and
     chains clauses with a semicolon without a trailing period (settled vocabulary/banned internals, composed-string
     hygiene; behavioral rule `R-W601X`, not quoted verbatim).

4. **Location**: `crates/farhelm-helm/src/environment/mod.rs:382` (`Hosts -> <container host>` row status line,
   Connection failure details, and refused Update/probe)
   - **Before**: `"initial container setup has not passed the supervisor state check"`
   - **After**: `"Setup for this container hasn't finished."`
   - **Why**: Exposes internal admission-gate jargon (`"has not passed the supervisor state check"`) and starts
     lowercase as a standalone error (settled vocabulary/banned internals, composed-string hygiene; keeps `R-45WQF` by
     omitting any rerun instruction).

5. **Location**: `crates/farhelm-helm/src/provisioning/tensorlake_add.rs:193` (`Hosts -> <Tensorlake host> -> Re-run`
   confirmation dialog plan, `Copy plan`, and live setup progress)
   - **Before**: `"Use the host's recorded sandbox (no snapshot build)"`
   - **After**: `"Skip snapshot build (this host already has a sandbox)"`
   - **Why**: `"recorded sandbox"` is internal database/spec jargon (`website/EDITORIAL_RULES.md`, "Jargon"), and
     leading both step 1 and step 2 with `"Use the [host's] recorded sandbox"` repeats the same action across
     consecutive steps (behavioral rules `R-GD1VE`, `R-GR876`, not quoted verbatim).

6. **Location**: `crates/farhelm-helm/src/provisioning/tensorlake_add.rs:215-225`
   (`Hosts -> <Tensorlake host> -> Re-run` and `Add host -> Tensorlake` confirmation dialog plan, `Copy plan`, and live
   setup progress)
   - **Before**: `"{} sandbox {sandbox} with {} CPUs, {} GB memory and {} GB disk"` (with `"Use the recorded"` when
     `recorded_sandbox` is true)
   - **After**: `"{} sandbox {sandbox} with {} {}, {} GB memory and {} GB disk"` using `"Use existing"` instead of
     `"Use the recorded"` and `"CPU"` / `"CPUs"` based on `size.cpus`
   - **Why**: `"recorded"` is internal database/spec jargon (`website/EDITORIAL_RULES.md`, "Jargon") and hardcoded
     `"CPUs"` produces a broken plural (`"1 CPUs"`) for single-CPU sandboxes (composed-string hygiene).

7. **Location**: `crates/farhelm-helm/src/provisioning/tensorlake_backend.rs:102, 131`
   (`Hosts -> <Tensorlake host> -> Setup` failed step/run message, `Settings -> Recipes` snapshot preparation failure,
   and session launcher `Not launched.` error)
   - **Before**: `const CONTEXT: &str = "reaching the Tensorlake sandbox";` (composed as
     `"reaching the Tensorlake sandbox: the host command timed out"` on line 131 and
     `"reaching the Tensorlake sandbox: host stderr ..."` on lines 125–129)
   - **After**: `const CONTEXT: &str = "Could not reach the Tensorlake sandbox";` and, on line 131's timeout arm,
     `"Could not reach the Tensorlake sandbox: SSH timed out"`
   - **Why**: Lowercase, verb-less standalone error fragment (`"reaching the Tensorlake sandbox: ..."`) and vague
     internal wording (`"the host command timed out"`) when the SSH readiness wait times out (composed-string hygiene,
     AI/internal phrasing).

8. **Location**: `crates/farhelm-helm/src/tensorlake/hosts.rs:128-129` (`Hosts -> <Tensorlake host>` row status line and
   Connection failure details `Checking host status · ...`, now also shown for unfinished sandboxes with a saved sandbox
   ID)
   - **Before**:
     `"Tensorlake has no running sandbox {sandbox}; it was deleted outside Farhelm. Delete this host to remove it from the list"`
   - **After**:
     `"Tensorlake no longer has sandbox {sandbox} (it was terminated or deleted outside Farhelm). Delete this host to remove it from the list."`
   - **Why**: `"no running sandbox"` conflates suspended sandboxes with gone ones, `"it was deleted outside Farhelm"`
     overstates the cause when Tensorlake itself terminated the sandbox, and the message chains clauses with a semicolon
     without a trailing period (accuracy, AI/robotic phrasing, composed-string hygiene; behavioral rules `R-BPR6W`,
     `R-W601X`, not quoted verbatim).

9. **Location**: `crates/farhelm-helm/src/tensorlake/hosts.rs:574` (`Hosts -> <Tensorlake host> -> Setup` failed
   step/run message via `tensorlake_add.rs:1278`, and session launcher `Not launched.` error)
   - **Before**: `"the sandbox is suspended; resume it and run setup again"` (renders in setup as
     `"the sandbox is suspended; resume it and run setup again; run setup again to continue"`)
   - **After**: `"The sandbox is suspended. Resume it first"`
   - **Why**: Appending `tensorlake_add.rs:1278`'s `"; run setup again to continue"` duplicates `"run setup again"`,
     starts lowercase, and tells a failed session launch to run setup again; matches the adjacent `Suspending` message
     on line 579 (composed-string hygiene, surface accuracy).

10. **Location**: `crates/gui/farhelm-gui/src/hosts/offers.rs:485` and `crates/gui/farhelm-gui/src/hosts/menu.rs:449`
    (`Hosts -> <host> -> Actions menu -> Re-run` description and tooltip, now also offered for unfinished setups after
    app restart with no failed run)
    - **Before**: Description `"Try the failed setup again"`; tooltip `"Re-run: try this host's failed setup again"`
    - **After**: Description `"Run this host's setup again"`; tooltip `"Try setting up this host again"`
    - **Why**: Calling an interrupted setup `"the failed setup"` is inaccurate after a restart when no failed run is
      shown, and the tooltip repeats the `"Re-run: "` label prefix already shown on the menu item (surface accuracy,
      tooltip hygiene).
