# Tests: session list and pane

Nothing changes for someone using Farhelm. Seven checks of the session list, the session's pane, dictation and file
links now fail when what they guard breaks, so such a mistake is found before a release.

## Goal

- The reference pictures of a suspended session, and of the two toolbars with a Resume button, are taken only once that
  button accepts clicks.
- A test fails if Farhelm moves keyboard focus to the place an action named although the user has clicked since.
- A test fails if a long title pushes a session's age out of its row in the narrowest sidebar, or isn't cut short.
- A test fails if a held-back "the user is looking at this session" signal is sent after the session stopped waiting.
- Tests pin the card's heading, explanation and diagnostics for a host with a changed identity, a host managed by
  another Farhelm, one whose identity can't be verified, one whose connection was stopped, and one being deleted or
  whose deletion failed.
- Tests fail if the microphone stays open when the user holds the dictation key and leaves Farhelm's window, or records
  hands-free and opens a shell tab.
- The test for clicking a file path whose text has just changed clicks before the screen is redrawn, and nothing opens.
- No product code changes.

## Outcomes

- `suspended-card-golden-readiness-check-inert.md` (`fix code`), PR 1: check whether the button accepts clicks instead
  of the flag nothing sets. About 8 lines, tests included.
- `recovery-preference-moved-on-test-cannot-fail.md` (`fix code`), PR 2: hide the control in the same update as the
  action, and use a mouse press instead of a key press. About 12 lines, tests included.
- `narrow-row-test-cannot-see-age-pushed-out.md` (`fix code`), PR 3: assert that the age track's right edge lies inside
  the row's item, and that the painted title ends in an ellipsis. About 10 lines, tests included.
- `held-interaction-signal-drop-untested.md` (`fix code`), PR 1: add a test that holds a signal back, makes the session
  stop waiting, lets the delay pass, and expects no send. About 25 lines, tests included.
- `changed-path-click-test-draws-first.md` (`fix code`), PR 4: click before the redraw using the existing helper, and
  check that nothing opens. About 35 lines, tests included.
- `unavailable-card-tests-skip-host-states.md` (`fix code`), PR 5: add a table of the missing host states that asserts
  heading, explanation and diagnostics, in the same change as the card's wording fixes. About 80 lines, tests included.
- `voice-blur-and-tab-switch-untested.md` (`fix code`), PR 6: leave it to the queued plan `keep-dictated-speech`, which
  rewrites this behavior and its tests. Otherwise add two tests that go through the real window and tab events, after
  that plan. About 60 lines, tests included.

No entry sets a size gate. The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are
binding.

## Decisions already made

The maintainer's (2026-12-24):

- Faults in the maintainer's own tools: "Fix what gives a wrong result, touches your own settings or gets stuck, drop
  the rest". A check that passes wrongly counts as a wrong result. This covers the reference pictures.
- Tests that can't catch what they claim to: "Fix the ones with an obvious repair that guard real behavior, drop the
  rest". This covers the other six.

The planner's:

- **The card's table comes after the wording fixes, not in the same PR.** Those fixes belong to two other plans,
  `host-settings-keep-edits` and `session-pane-cards-offer-help`. This plan waits for both, so the table pins the
  corrected words once and no wrong sentence is ever written into a test.
- **Only the two fixes in the session pane share a PR.** The other small ones change different code (focus, the session
  list, the terminal), so each has its own PR.
- **PRs 1 to 4 wait with the rest.** They need none of the three plans under "Dependencies", but a plan waits as a
  whole, and tests that nobody is waiting for are no reason for a second plan.
- **The table covers the missing states, and the states whose diagnostics today's test throws away.** The finding names
  both. The others stay as they are.
- **A failed deletion is tested on a session's own sandbox and container only.** Only those keep a failed deletion. A
  standalone sandbox whose deletion fails connects again, so a test there would pin a card nobody can see.
- **The file click is checked by what the user sees, not by one guard alone.** Three checks each stop that click: the
  press compares the shown link, the press asks whether the new link's check is ready, and `FileLinks::clicked` asks
  again. With any one of them left, nothing opens, so the test fails only when all three are gone. Today's test passes
  even then. Pinning each check would need a new test-only view into the press, which the outcome doesn't ask for.
- **The voice tests assert that the microphone closes, not what happens to the speech.** What is kept, and where it is
  offered, belongs to `keep-dictated-speech` and its own tests.

## Implementation outline

Names and lines are those on main today. In every PR, show once that each new or repaired test can fail: switch off the
guard named below, run only that test, see it fail, and restore the guard. Record this in the working log, not in the PR
text. All tests are in `crates/gui/farhelm-gui/src/`. The commits are of type `test`, and no changelog fragment is
needed.

### PR 1: the session pane's reference pictures and held-back signal

- **Reference pictures.** `session_pane_unready` in `goldens/session_pane.rs` reads `node.disabled` for the card's
  Resume and for the two toolbar Resume buttons. Read `node.flags.click` instead, as
  `new_is_disabled_while_a_host_change_is_in_flight` (`session_list/order/tests.rs`) does: `Button` registers a click
  only while it is available and not busy. The toolbar comparison then expects `true`, and the messages say that the
  button doesn't accept clicks yet. No reference picture should change; if one does, look at why before accepting it. To
  see the check fail, draw the card's Resume as disabled for one local run: staging must end with the message instead of
  a picture.
- **Held-back signal.** A new test beside `the_interaction_signal_is_throttled_but_not_lost`
  (`session_pane/interaction_tests.rs`), for example `a_held_back_signal_is_dropped_once_the_session_stops_waiting`.
  Open blocked `a` in an active window. One wheel step sends at once. After 300 ms a second step sends nothing. Push `a`
  as neither blocked nor waiting with `change` and `listing_meta` from `session_list/tests.rs`, and assert that
  `reads_waiting` is now false. Let `INTERACTION_GAP` pass and expect no signal from `aged`, which sees delayed ones
  too. Guard to switch off: `reads_waiting` in the deadline closure of `SessionPane::signal` (`session_pane.rs`). Add
  the test to the `enforced_by` of R-11XY6.
- Binding rules: R-11XY6, R-0Y33Y, R-12H9H, R-ZXCRA, R-3N5WK.

### PR 2: focus after the user moved on

- In `a_recovery_preference_is_refused_once_the_user_moved_on` (`focus_tests.rs`), do three things inside one
  `cx.update`: set `near_shown` to false, press the mouse with `test_support::click_before_redraw`, and read
  `focus::has_moved_on`. Then redraw and expect focus on `start`.
- Press on the empty space in the dialog's body below the near control. A press on a control moves focus, which drops
  the preference by another route, and the test would pass for the wrong reason. Assert as premises that the point is
  inside `tall-body` and outside all three controls, and, still inside the update, that the near control has focus after
  the press.
- Say in the test's docs why the control is hidden in the same update, as the NOTE on
  `a_recovery_preference_is_dropped_when_its_layer_closes_and_reopens` does.
- Guard to switch off: `has_moved_on` in `preferred_target` (`focus.rs`). Focus then goes to the target.
- Binding rules: R-RW94D, R-8E0C9, R-KR9GC, R-K8WN2, R-PCB77.

### PR 3: the age in the narrowest row

- In `a_long_title_directory_and_error_stay_inside_the_row_at_the_narrowest_sidebar` (`session_list/row_tests.rs`), add
  to the loop over both rows: the age track's `bounds.right()` is at most the item's right edge plus the half pixel the
  test allows elsewhere, and the painted title ends with `…`, as
  `a_chosen_hosts_long_alias_is_cut_inside_its_chip_at_the_narrowest_sidebar` checks a name. `bounds` is not clipped,
  unlike `visible_bounds`. Name both in the test's docs. Guard to switch off: `min_w_0().truncate()` in `title_element`
  (`session_list/row.rs`).
- Binding rules: R-D7JN9, R-ECEWD, R-Q77HK, R-VE9DD.

### PR 4: a click on a path that just changed

- Rewrite `a_click_right_after_output_changed_the_path_is_judged_on_the_new_text` (`terminal/files/tests.rs`) and keep
  its name, which R-M5XPE and R-PZMVY cite. In one `cx.update`, apply the new rows and their frame to the terminal's
  view, check the premises, and call `test_support::click_before_redraw`, as
  `a_printed_address_extended_on_the_next_row_opens_its_new_address` (`terminal/attached/tests.rs`) does.
- The view is `AttachedTerminal::committed`, which is private to `terminal/attached.rs`. Add a small function to
  `terminal/attached/tests.rs` that applies output to it inside the caller's update and returns the address of the link
  now hovered. Each test clicks by itself. Let the web address test use the function too.
- Premises, between the output and the click: the hovered link is `plans.txt`, and the old path's panel is still held
  and was painted (`disclosure_drawn`).
- Afterwards take the new path's check unanswered, as today's test does, and expect no download and no refusal.
- To see it fail, switch off all three checks named under the planner's choices. `notes.txt` is then downloaded.
- Binding rules: R-M5XPE, R-PZMVY, R-7V1TS, R-HS80C, and R-ESYF1 for the web address test.

### PR 5: the card's words for the missing host states

- In `session_pane/unavailable_tests.rs`, add `the_card_words_the_remaining_host_states` beside
  `the_cards_words_name_the_cause_the_remedy_and_the_evidence`: a table of host, state, heading, explanation and
  diagnostics. Use `lines`, `notice` and the host fixtures as they stand then. Rows:
  - `IdentityMismatch`, `IdentityUnverified`, `Retired` with a reason, and `OwnedElsewhere` with a connected owner, on
    an ordinary SSH host.
  - `Deleting` with a failure, on a session's own sandbox and a session's own container. This needs a host that belongs
    to a session, as `environment_host` in `session_list/environment_tests.rs` builds, not the fixture `words_for` uses.
    `session-pane-cards-offer-help` tests the sentence that sends the user to Hosts. If its test can take the heading
    and the diagnostics, add them there instead of repeating the case.
- `Deleting` without a failure on a standalone sandbox is in the tests `host-settings-keep-edits` plans. Check that all
  three lines are asserted there, and add what is missing. The same goes for any row it already has.
- Expected words are written out in the test, never built with the functions under test. Take them from main when the
  plan runs. Today's are in `phase::remedy` and `phase::evidence` (`hosts/identity/phase.rs`), `cause`
  (`session_list/status.rs`) and `environment_notice` (`session_pane/unavailable.rs`). If words on main contradict a
  rule, that is a block, not a reason to pin them.
- In the existing test, compare the diagnostics of the version mismatch and of the duplicate, which are bound to `_`,
  the first two lines of the connecting case, and the heading and diagnostics of the suspending case. Correct the lists
  of cases in both tests' docs.
- Guards to switch off: move `IdentityMismatch` to the arm of `Connected` in `notice` (`session_pane/unavailable.rs`),
  and drop the evidence line there.
- Add the test to the `enforced_by` of R-08DR0, and the two manifest entries under "Must change".
- Not built: a check that every future state has a row. The matches over the states are exhaustive already.
- Binding rules: R-08DR0, R-4S0RT, R-HH78C, R-NEN0F, R-JWFRY, R-DRFP1, R-NQMYN, R-QPEP8, R-T95MM, R-7H7DZ, R-HECB1,
  R-SD8RV, R-ZTSHZ, R-07RYQ, R-9BKQW, R-VHDXM, R-2K0SM, R-6E0GJ, R-SKZ9H, R-SRMYE.

### PR 6: the microphone closes when you leave

First look at what `keep-dictated-speech` left on main. Its second PR settles this finding if its tests go through the
real window and tab events. If the entry is gone, there is no PR 6. If both tests exist and only the bookkeeping is
missing, PR 6 is that bookkeeping. If one is missing, add that one. Otherwise add both to the `voice` module in
`session_pane/tests.rs`, with its fake `Mic`:

- **Leaving the window during a hold**, `voice_leaving_the_window_ends_a_hold`. Start with `option(61, true)`. Premises:
  one stream started, the sandbox hold is on (`recording_host`), and the window is active. Call `deactivate_window` and
  settle. The window is inactive, the stream's receiver is closed and the hold is off. The late `option(61, false)`
  starts no stream and uploads nothing. Guard to switch off: the call to `actions::voice_blur` in the activation
  observer in `focus.rs`.
- **Opening a shell tab**, `voice_opening_a_shell_tab_closes_the_microphone`. Give `a` a shell tab by a push, since
  `live` opens without one, and assert that the tab is drawn. Start hands-free with `hands_free_opening`, so that losing
  a hold can't be what stops it. Click `session-terminal-tab-tab-0`. The tab is shown, the receiver is closed, the hold
  is off and nothing is uploaded. Guard to switch off: `leave_voice_target` in `AttachedTerminal::tab_hidden`
  (`terminal/attached.rs`), or what replaced it.
- The docs of `voice_cancellation_drops_pending_streams` and of any test that calls `controller::blur` itself must not
  claim to cover the window's event. Correct them where they still do.
- Add the new tests to the `enforced_by` of R-2P4J5.
- Uncertain: whether another path also stops the recording on a tab change. Switching off the guard shows it. If the
  test still passes, find that path and name it in the test's docs.
- Binding rules: R-2P4J5, R-6VHWT, R-AM9XZ, R-K1MAG, R-DVRZ1, R-9CBSD.

## PR stack

| # | Bookmark                | Findings                                                                               | Rough size | Rule files edited                                                                                               |
| - | ----------------------- | -------------------------------------------------------------------------------------- | ---------- | --------------------------------------------------------------------------------------------------------------- |
| 1 | `01-pane-checks`        | `suspended-card-golden-readiness-check-inert`, `held-interaction-signal-drop-untested` | 35         | `crates/gui/farhelm-gui/src/session_pane/CONTRACT.md`, citation only                                            |
| 2 | `02-focus-moved-on`     | `recovery-preference-moved-on-test-cannot-fail`                                        | 12         | none                                                                                                            |
| 3 | `03-narrow-row-age`     | `narrow-row-test-cannot-see-age-pushed-out`                                            | 10         | none                                                                                                            |
| 4 | `04-changed-path-click` | `changed-path-click-test-draws-first`                                                  | 35         | none                                                                                                            |
| 5 | `05-card-words`         | `unavailable-card-tests-skip-host-states`                                              | 80         | `CONTRACT/session-view.md`, citation only; `crates/gui/farhelm-gui/src/session_pane/CONTRACT.md`, manifest only |
| 6 | `06-microphone-closes`  | `voice-blur-and-tab-switch-untested`                                                   | 60         | `CONTRACT/voice-dictation.md`, citation only                                                                    |

## Dependencies

- `keep-dictated-speech`, for PR 6: it rewrites what ends a recording and may settle the voice finding itself. The
  outcome asks for this order.
- `host-settings-keep-edits`, for PR 5: it corrects words that the table pins, and changes the function and the test
  helper that the table calls.
- `session-pane-cards-offer-help`, for PR 5: it holds the card's other wording fix, for a failed deletion. The outcome
  asks for the table together with these fixes.

Shared code or text only, with no order needed. Whichever lands second keeps both changes:

- `screen-readers-reach-controls` makes unavailable buttons report themselves as disabled, which would bring today's
  check of the reference pictures to life. Reading whether the button accepts clicks is right with and without it.
- `voice-stops-and-sends` changes the message after a refused press and what Send does. PR 6 tests neither.
- `sandbox-setup-recovers` changes other sentences of R-RW94D and the docs of `recover_in_layer_to`.
- `files-arrive-whole`, `terminal-links-open-whole` and `direct-transcript-reads-right` work on file links. None changes
  that a click on changed text opens nothing.
- `launcher-environments-explain` changes how `notice` gets the host's name, not the words.
- `tests-gui-hosts-and-settings` extends another test in `session_list/row_tests.rs`.
- `ssh-sign-in-completes` and `hosts-reconnect-with-reasons` work beside the card and edit other tests in the same file.
- `replies-match-session-changes`, `status-follows-the-agent` and `tab-closes-ask-and-report` change none of the
  behavior tested here.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/tests-gui-sessions`: after claiming the plan, find its directory with
`cargo xtask records path plan/tests-gui-sessions`, then invoke the `agent-resumeable` skill with that file's absolute
path. If the log exists, read it and carry on from where it stops, checking it against GitHub and the version-control
state first. If it does not exist, this is a fresh start.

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
when it resumes, never on another plan's PRs. Bookmarks are `plan/tests-gui-sessions/<nn>-<short-name>`. Never mark a PR
ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking a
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
`farhelm-plan-tests-gui-sessions-watchdog.json` in the parent directory of the executing checkout, never in the record.
Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch directory, and any
build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run its `check` before
every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-11XY6, R-0Y33Y, R-12H9H: when the signal is sent, and that a delayed one is dropped only once the session no longer
  reads as waiting. A blocked session reads as waiting.
- R-ZXCRA, R-3N5WK: a blocked session reads as waiting, and the mark doesn't change the supervisor's status.
- R-RW94D, R-8E0C9, R-KR9GC: the named place takes focus only if the user has not acted since. Otherwise the closest
  control does.
- R-K8WN2, R-PCB77: a press on empty space keeps focus in a dialog that asks for that.
- R-D7JN9, R-ECEWD, R-Q77HK: a row's first line shows the title and the age, and an ended row wraps its status.
- R-M5XPE, R-PZMVY, R-7V1TS, R-HS80C: a file click needs an unchanged link and a ready check of that link.
- R-ESYF1: a click on a web link needs the cell that was painted.
- R-08DR0: the card names the cause, with the remedy and the diagnostics beneath it.
- R-4S0RT, R-HH78C: after a failed deletion, Retry is in Hosts, so the card sends the user there.
- R-NEN0F, R-JWFRY, R-NQMYN, R-QPEP8, R-T95MM, R-SD8RV, R-9BKQW: what the card says about a changed identity, a
  duplicate and a host managed elsewhere, and how it names hosts.
- R-DRFP1: a host whose identity can't be verified offers no Adopt, and Farhelm keeps retrying.
- R-VHDXM, R-2K0SM, R-6E0GJ, R-SKZ9H, R-SRMYE: what a stopped connection, an unverified identity and a version mismatch
  mean. Only Retry revives a stopped connection.
- R-7H7DZ, R-HECB1: an incompatible version is refused with a clear error that says what to update.
- R-ZTSHZ, R-07RYQ: how host IDs and host text are spelled in the diagnostics.
- R-2P4J5, as `keep-dictated-speech` leaves it, and R-DVRZ1: leaving the window during a hold, and hiding the tab, stop
  the microphone.
- R-6VHWT, R-AM9XZ, R-K1MAG: the lone-modifier gesture, the sandbox hold that ends with the recording, and no dictation
  into a shell tab.
- R-VE9DD, R-9CBSD, R-T7BJX, R-RQX27: how GUI tests measure text, drive window activation and flush effects, and no
  test-only branches in product code.

### Must change

No rule changes its meaning, and no summary or detail text changes. Three `enforced_by` lists gain the new tests, and
one manifest names rules the module already serves. Each follows from an outcome or corrects routing only, and none
needs the maintainer.

- **R-11XY6** (`crates/gui/farhelm-gui/src/session_pane/CONTRACT.md`), PR 1.
  - Current: "enforced_by: test:interaction_tests.rs::the_interaction_signal_is_throttled_but_not_lost"
  - Proposed: "enforced_by: test:interaction_tests.rs::the_interaction_signal_is_throttled_but_not_lost,
    test:interaction_tests.rs::a_held_back_signal_is_dropped_once_the_session_stops_waiting"
- **R-08DR0** (`CONTRACT/session-view.md`), PR 5. Its list keeps what it holds then and gains
  "test:crates/gui/farhelm-gui/src/session_pane/unavailable_tests.rs::the_card_words_the_remaining_host_states".
- **R-2P4J5** (`CONTRACT/voice-dictation.md`), PR 6. Its list, as `keep-dictated-speech` leaves it, gains before the
  final "review" whichever of these PR 6 adds:
  "test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_leaving_the_window_ends_a_hold" and
  "test:crates/gui/farhelm-gui/src/session_pane/tests.rs::voice_opening_a_shell_tab_closes_the_microphone".
- **Manifest of the session pane** (`crates/gui/farhelm-gui/src/session_pane/CONTRACT.md`), PR 5, unless another plan
  has made these entries by then. The card decides whether these promises hold, but a change to it alone doesn't lead a
  reviewer to them.
  - `implements_rules` ends "R-27FD6","R-PPJJJ" today and gains "R-NEN0F","R-JWFRY".
  - `wire_depends` is "crates/farhelm-helm/src/session_list","crates/farhelm-helm/src/ui_channel" today and gains
    "crates/farhelm-helm/src/manager", which produces the states the card words and holds R-DRFP1.

### Concerns

Every PR changes only test code, reference-picture staging, `enforced_by` lists and one manifest, so nothing that ships
changes.

- R-3BX7G (messages between helm and supervisor): no.
- R-6D400 (running terminal and agent hosts, stored snapshots): no.
- R-RDJKN (what is fetched from the release site): no.
- R-ZM4W8 (what survives a restart or is read back): no.
- R-QMPWJ (sessions started by an older Farhelm): no.
- R-C5698 (installer, updater, release contents): no.
- What an older or newer component sees: no.
- What survives a restart of the helm, the supervisor or the desktop app: no.
- The installer's or updater's layout, the Mac bundle, the release site: no.
- The commands agents are taught, or what an agent sees: no.
- An outbound connection, credential flow, trust decision or destructive action: no.
- A branch per harness or provider: no. The table's sandbox and container rows name host kinds in a test fixture only.

## Release note

No release note needed.
