# Keep the warnings about replacing a session in view

## Goal

Replacing a session deletes the original with its open terminal tabs and unsent text. Farhelm warns about that, but the
warning can be out of view, can change while the user is already pressing the answer, or can belong to another launch
than the one the user is looking at. After this plan the user sees what replacing will cost at the moment they confirm,
and Open launcher and Dismiss act on the failed launch the notice showed.

The maintainer asked for these fixes in triage, then on 2026-12-28: "I want to move straight into the to-do planning
flow to execute the decisions", and agreed to group these outcomes in one plan. Each outcome below is quoted from
`TRIAGE_OUTCOMES.md`; its Decision and Completion criteria are requirements. The planning notes are the planner's
proposals: keep to them unless the code shows a better way within the same criteria.

## Outline

PR 1 adds Restart/Replace to the warnings the bulk Stop and Delete questions already pin above their list. PR 2 makes
the launcher's existing press protection notice a changed warning. PR 3 adds one pinned place to the shared dialog
frame, used only by the launcher while a question is open. PR 4 makes the waiting-launch notice remember which form it
showed, with the "shown before this press" check other surfaces already use, and names an untitled original session by
its folder and host. PR 3 and PR 4 are larger than the others because the frame's existing pinned place shares Launch's
row and notices keep no record of what was on screen. PR 1 is independent; PR 2, 3 and 4 follow one another because they
share the launcher's drawing code and tests.

## PR 1: trailing-bulk-replace-warning-below-fold.md

Bookmark `plan/keep-replace-warnings-visible/01-bulk-replace-warnings`, title type `fix`.

### Outcome as recorded

- Outcome: `fix spec+code`
- Assessment: When many sessions are replaced at once, only each session's own row says that its terminal tabs close. If
  a row out of view gains its first tab, nothing near the buttons changes. Even without such a change, a long list never
  sums up the losses, as bulk Stop and Delete do. Confirmed. A late tab is rare, a long list is ordinary. Checked on
  main (`18aa078e2`) by reading the code (`session_list/bulk.rs`, `warnings`), not reproduced. Bucket: `highest`.
- Decision: One question settled 2 findings: "Must a warning about closing a terminal stay visible while you answer a
  Replace question?" The maintainer chose "Keep the warning in view in both places" on 2026-12-28 and agreed with the
  council's opinion. For this finding that means `fix spec+code`. Rule to change: R-MVW5B.
- Completion criteria: The bulk Restart/Replace question has the same fixed summary above its list as Stop and Delete.
  It counts sessions that lose terminal tabs, unsent text or an agent that may still run. A session gaining its first
  tab changes the summary. Tests cover a long list and a late tab below the visible part.
- Execution: pending

### Planning notes: the code today

- `session_list/bulk.rs` `warnings(targets)` (~2117) builds the band pinned above the list. Its guard match has
  `Guard::Start(_) => continue`, so Restart/Replace never contributes a line.
- `question()` (~2182) already passes the result to `.top_band(..)`, so the pinned area exists and is just empty.
- Tab, draft and running-agent losses appear only in each row's consequence (`Target::starting`, ~536).
- A late first tab changes the guard and rewords the question in place. The reworded row can be below the fold, so
  nothing in view changes. The answers do wait for the new frame (R-45WFZ).

### Planning notes: the change

In `warnings()`, replace the `continue` with counts taken from the frozen `Start`:

| Count                | Condition                                                                                             |
| -------------------- | ----------------------------------------------------------------------------------------------------- |
| may still be running | `!start.ended`, for Restart and Replace                                                               |
| tabs will close      | `How::Replace(guard)` only, using the same `DeleteGuard` mapping as Delete. A Restart keeps its tabs. |
| unsent text lost     | `start.loses_draft`                                                                                   |

Move the `DeleteGuard -> (may_run, has_tabs)` match into a small helper that both arms use. Update the docstring of
`warnings` and the module header (~27), which mention only Stop and Delete.

Exact on-screen text, one line each, in this order:

- `1 session may still be running.` / `{n} sessions may still be running.` (existing)
- `Open terminal tabs in 1 session will close.` / `Open terminal tabs in {n} sessions will close.` (existing)
- `Unsent drafts or message copies in 1 session will be lost.` /
  `Unsent drafts or message copies in {n} sessions will be lost.` (**new**)

"Message copies" is short for the row's "copies of failed or unconfirmed messages". The row keeps the full wording.

Ruled out:

- Counting individual tabs. The existing docstring says why: such a count goes stale without another reason to reword.
- Making the user scroll to every changed row. That is not part of the recorded decision.

Limit: a second tab in a session that already had one changes its row but not the band, because the band counts
sessions. That matches Stop and Delete.

Size: about 25-40 lines of code, 70-100 with tests.

### Tests

In `session_list/bulk_start_tests.rs`. Share `assert_warnings`, `MAY_RUN` and `CLOSE_TABS` from `bulk_tests.rs` (~4233).

1. **Counts.** A mixed batch: a Replace with tabs, a Replace with a draft, a Restart of a session not marked ended (a
   Replace of one needs Skip session confirmations), and a Restart with tabs. Shows each line's count, and that the
   Restart's tabs are not counted.
2. **Late tab below the fold.** A long list at the minimum window size (720x560), with one session already holding a
   tab. The last row, out of view, gains its first tab. The band goes from 1 to 2 sessions while in view. A click held
   across the change sends nothing; a fresh one sends the batch. Model:
   `bulk_stop_pins_tab_loss_even_when_every_session_has_ended` and `a_click_held_while_a_target_changes_stops_nothing`.

Reference images: no scene name covers the bulk question, so none should change.

## PR 2: trailing-launcher-replace-held-tab-count.md

Bookmark `plan/keep-replace-warnings-visible/02-changed-warning-press`, title type `fix`.

### Outcome as recorded

- Outcome: `fix code`
- Assessment: The user holds the mouse on a Replace with answer while the warning changes from one terminal tab to two,
  lets go, and both close. Confirmed. Extremely unlikely. Checked on main (`18aa078e2`) by reading the code
  (`launcher/view.rs`, `SourceConsent` has no tab count; `prompt.rs`, `answer`), not reproduced. R-45WFZ
  (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`): the wait starts again after "each change to the live warning", and
  "If the frame that shows the current words came between the mouse button going down and coming up, an answer other
  than Cancel does nothing." R-7KJS4 accepts losing the second tab, but not the held press. Bucket: `other` suggested.
- Decision: Recorded on 2026-12-28 without asking, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": a rule states the behavior, the code contradicts it, and the fix follows. The page listed it, and the
  maintainer did not object.
- Completion criteria: Any change to the warning's words restarts the question's wait. Keep what the launch permits as
  it is: different tab counts still carry the same permission. A test holds a press across a change from one tab to two.
  If this takes more than about 100 lines of diff (code, tests and docs, without this file, the queue removal and the
  changelog fragment), block and bring it back.
- Execution: pending

### Planning notes: the code today

- `launcher/view.rs` `source_warning_line` (~1981) prints the tab count.
- `SourceConsent` (~715), which the inline question carries, holds the permission but not the count or the words.
- Each draw passes it through `HookQuestion::show_launch` or `YoloState::show_launch` to `Inline::refresh_value`
  (`prompt.rs` ~1715). That restarts the wait only when the carried value changed.
- One tab becoming two gives an equal value, so a press held across the change still answers.
- The hook-setup question has the same hole as the YOLO question.

### Planning notes: the change

- Split `source_warning(&self, cx) -> Option<String>` out of `source_warning_line`.
- Add `warning: Option<String>`, the words drawn beside the question, to `YoloAsk` and `HookAnswer`. Set it in all three
  `show_launch` calls (`launcher/view.rs`, about 1605, 3618 and 3651). Their derived equality then restarts the wait
  whenever the words change.
- The permission check reads only `ask.shown`, so what the answer permits does not change.

Ruled out: putting the words or count in `SourceConsent`. It is also compared with the submitted launch
(`still_applies`, ~2450), so a changed count would then cancel a launch already waiting, which changes the permission.
Also ruled out: `Inline::wait_for_frame`, which exists for something put beside a question. It would need its own change
detection, and it notifies, while the warning is computed during drawing. The carried value gets both from the existing
comparison.

Size: about 25 lines of code and 50 of tests, within the stated limit. No new on-screen text.

### Tests

In `launcher/replace_with_tests.rs`, once for the YOLO question and once for hook setup. Add a source fixture with a
chosen tab count. Press down on the answer with one tab, list two tabs, show the frame, release: nothing is sent and the
question stays. A fresh click sends the replacement with the same guard as before. No image changes.

## PR 3: trailing-launcher-replace-hidden-tab-warning.md

Bookmark `plan/keep-replace-warnings-visible/03-pinned-source-warning`, title type `fix`.

### Outcome as recorded

- Outcome: `fix spec+code`
- Assessment: In Replace with, the warning about the old session is at the top of a small scrolling area and the
  permission question's answers are at the bottom. If the session gains its first terminal while the answers are in
  view, the new warning isn't seen. Confirmed from the code (`launcher/view.rs`, `components/dialog.rs`) on main
  (`18aa078e2`), not reproduced; that both don't fit at ordinary window heights is calculated. Bucket: `highest`.
- Decision: One question settled 2 findings: "Must a warning about closing a terminal stay visible while you answer a
  Replace question?" The maintainer chose "Keep the warning in view in both places" on 2026-12-28 and agreed with the
  council's opinion. For this finding that means `fix spec+code`. Rule to change: R-6DWQA or R-SK9D8, whichever governs
  where the warning is shown.
- Completion criteria: The launcher's warning about the old session stays in view while an inline question is answered.
  If the window is too small for that, a changed warning is brought into view. A test covers 720x560 with a tab
  appearing while the answers are in view. Update the reference images.
- Execution: pending

### Planning notes: the code today

- The launcher (`launcher/view.rs` ~4098-4195) puts the source warning and the inline question in one notices region.
- `components/dialog.rs` caps that region at 24% of the content height (`NOTICES_MAX_SHARE`), at most 134 px at 560, and
  scrolls it.
- Moving to an answer scrolls the region down.
  `yolo_tests.rs::the_yolo_warning_can_be_read_from_cancel_in_a_small_window` already shows the start of the question
  itself hidden at 720x560. The source warning is drawn above that, so it is hidden too (inferred).

### Planning notes: the change

1. **Pin the warning.** Add a `DialogFrame` slot drawn in the footer between the action row and the scrolling notices.
   The launcher puts the source warning there while an inline question is open. With no question open it stays where it
   is, so existing layouts do not change. This covers YOLO and hook setup, and Restart with's "agent is working" line.
2. **Too-small window.** When the pinned parts do not fit, the whole card already scrolls (R-GN61V). The launcher
   remembers the warning words it last drew. When they change with a question open, it asks the frame once to scroll the
   card to the footer, which holds the warning and the answers. Focus does not move. The footer is the card's last
   child, so `scroll_to_bottom()` behind a one-shot flag is enough (as `notices_from_start` and `reveal_wait` do it).
3. **Keep Launch still under a held press.** `footer_lines_height` holds the footer's height during a press on the model
   field. It must include the pinned line and its gap.

By calculation the card needs about 390 px of the 504 available at 720x560, so the fallback should be rare. Confirm this
in the test with real text.

Ruled out:

- `footer_lead`, the frame's existing pinned place that the launcher doesn't use: it shares a row with Launch, so a
  warning that appears or wraps there could move Launch under a held press.
- Pinning the warning also when no question is open: simpler, but it changes today's layout for no stated need.
- The top band: far from the answers, already used by the sandbox-escalation banner, and contrary to R-169ME.
- Only scrolling the notices back to the start: it hides the answers, and the warning can be scrolled away again.
- Raising the 24% cap: long questions would still hide the warning.

Size: about 50-70 lines of code, 80 of tests, plus a reference image. No new on-screen text.

### Tests

- `launcher/replace_with_tests.rs`, real text at 720x560: open the YOLO question on an ended source without tabs and
  move to the answers. A tab appears. The warning is painted whole, the answers are still in view and focus has not
  moved. Repeat for hook setup.
- The same file, in a window where the card must scroll: the changed warning is scrolled into view, once.
- `components/tests/dialog.rs`: the new slot sits between the actions and the notices and does not scroll with them.
- The existing held-press test for the model field, extended to a pinned warning.
- Images: add `launcher-replace-yolo-question` at 720x560. The scene's fake helm answers only `/api/sessions` today, so
  it also needs the replace path. Existing YOLO and hook scenes appear to start from New, with no source warning, and
  should not change (inferred).

## PR 4: trailing-shared-replace-notice-changes-target.md

Bookmark `plan/keep-replace-warnings-visible/04-notice-keeps-launch`, title type `fix`.

### Outcome as recorded

- Outcome: `fix spec+code`
- Assessment: Two Replace with launches fail one after the other. The second takes over the notice as the user clicks
  Open launcher, and its form opens. Mostly fixed by #6868, which names titled sessions in the notice and form. What
  remains: the button and Dismiss act on the newest failed launch, not the one shown, and for an untitled session the
  form says only "delete the current one", which may not be the session on screen. Checked on main (`18aa078e2`) by
  reading the code (`launcher/launch.rs`, `launcher/view/search.rs`), not reproduced. Bucket: `high` for the untitled
  case, otherwise `other`.
- Decision: One question settled 9 findings: "Which remaining stray clicks and key presses should Farhelm ignore?" The
  maintainer chose "Fix items 1-5, drop 6-9" on 2026-12-28. For this finding that means `fix spec+code`. The item's text
  named both parts below. Rules to change: R-9JKB8, and R-G2CDR if its text needs it.
- Completion criteria: The form identifies an untitled session by folder and host. Open launcher and Dismiss act on the
  failed launch the notice showed when the press began. Tests cover both.
- Execution: pending

### Planning notes: the code today

- `notices.rs` `WaitingLaunch` is identified by its kind alone, so a newer failed launch takes over the same notice.
- In `main_view.rs` `open_launcher_banner` (~735), the button captures only the kind. `launcher/launch.rs`
  `open_behind(kind)` (~1776) then opens the newest form of that kind. Dismiss withdraws whatever notice has that kind.
- Button ids are per kind, so a press held across the takeover completes on the newer launch.
- For an untitled source, `Launcher::source_title` returns none. Replace with then says "Start a new session, then
  delete the current one" and does not say which session. The dialog title does not either.

### Planning notes: the change

**Presses**

- Add `form: EntityId` (the launcher behind the notice) to `WaitingLaunch`, set in `Returned::notice` (launch.rs ~143)
  and compared in `update_if_posted`. There is still one notice per kind, and button ids stay the same so focus survives
  a takeover.
- In the main view, use the existing `ActionFrame` / `ShownAction` "shown before this press" check per kind. The frame
  holds only one snapshot, so when the form changes, keep the old `ShownAction` beside it. A press tries the current
  one, then the previous one, and otherwise does nothing. Keep no more history than that.
- `open_behind(kind, form, ..)` opens that form. If it no longer exists, nothing happens.
- Dismiss withdraws the notice only if it still shows that form. If a newer launch took over, its notice stays.
- `banner()` then needs the window and app, or the forms, passed in. That touches its callers in the goldens and in
  `settings/transfer_tests.rs`.

Ruled out: `shown_before_press` alone. It is simpler, but would ignore the press, while the criterion says the button
acts on the launch the notice showed.

**Untitled session.** Exact on-screen text:

| Where                          | Titled (unchanged) | Untitled (new)                                                                |
| ------------------------------ | ------------------ | ----------------------------------------------------------------------------- |
| Replace with, help line        | names the title    | `Start a new session, then delete the untitled session in {folder} on {host}` |
| Restart with, help line        | names the title    | `Resume the untitled session in {folder} on {host} with different settings`   |
| Replace with, accessible title | names the title    | `Replace session · untitled session in {folder} on {host}`                    |
| Restart with, accessible title | names the title    | `Restart session · untitled session in {folder} on {host}`                    |

- If the host's name is unknown, leave out ` on {host}`.
- Read the folder and host from the draft, which holds the original's in both modes even after its row is gone. Name the
  host live (`hosts::identity::display_name`). Store no second copy.
- Folder and host are drawn as escaped host text. A long value uses `command_summary`'s existing layout: the name is cut
  on its own line, the consequence stays visible, and the accessible name is whole.
- Restart with is included because R-9JKB8 covers both modes in one sentence.

Limit: two untitled sessions in the same folder on the same host still read the same. The decision asks only for folder
and host.

Size: about 90-120 lines of code and 120 of tests. Most of it is the presses, because banners hold no frame state today.

**Confirmed (planning page, 2026-12-28).** The notice about a failed Replace with stays as it is: it doesn't name an
untitled session.

### Tests

- `launcher/replace_with_tests.rs`, near `open_launcher_takes_the_newest_waiting_form_first`: press down on Open
  launcher while it shows launch 1, let launch 2 be refused and shown, release. Launch 1's form opens. A fresh press
  opens launch 2's.
- The same for Dismiss: launch 2's notice stays, and launch 1's form can still be reached.
- `launcher/restart_with_tests.rs`, beside `waiting_forms_follow_the_source_title_until_it_disappears`: an untitled
  source in both modes, listed and then gone, with hostile characters in the folder. Also a long folder with a host: the
  consequence stays visible and the accessible name is whole.
- The notice changes twice during one held press: nothing opens.
- Update `view_tests.rs::restart_with_starts_on_cancel_and_says_restart_error` (~2308), which asserts the old untitled
  text and the accessible title "Restart session". Add the new field to the `WaitingLaunch` literals in
  `main_view_tests.rs`, and the new argument in `templates/dispatch_tests.rs` (~1589).
- Images: none should change; the scenes read during planning use titled sessions (inferred).

## How to run this plan

**The checkout.** This goal runs in the checkout the executing session runs in: the nearest Git or jj working tree
containing the session's working directory. First confirm that one of its remotes is the GitHub repository
`scode/farhelm`. If not, stop before the resume protocol, write nothing, and say that the plan has to be started from a
checkout of that project. Every path here is relative to the checkout's root. Read the state of `main`, bookmarks and
PRs when you start; nothing here records it.

**Governing files.** Follow `plans/AGENTS.md` (the executor's reading list) and `plans/.agents/executing.md`, "Executing
one plan". Execute each outcome per `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes".
Where this plan and those files differ on procedure, those files win.

**Working log and resuming.** The log is this plan's record, `plan/keep-replace-warnings-visible`: after claiming the
plan, run `cargo xtask records path plan/keep-replace-warnings-visible` and use `log.md` in the directory it prints
(`plans/.agents/outside-files.md`). Run the `agent-resumeable` skill on that file's absolute path right after the
checkout check. If the log exists, read all of it, compare it with the open PRs and version control, and continue from
there. If it doesn't, this is a fresh start. Never keep a log beside the checkout.

**Execution mode: no-workhorse.** The maintainer's planning rules choose this mode explicitly. Give no unit of your own
work to a weaker model or a lower effort than your own. Never invoke, load or follow `scode-galaxy-brain` or
`scode-model-routing`; if galaxy-brain is active, this file is the instruction to stop it. Sub-agents at your own model
and effort are fine where they save time without costing quality, in worktrees or jj workspaces of their own if they
could conflict. You own the stack and every PR. The sub-agents that `plans/AGENTS.md`, "Sub-agents this file requires",
lists (the spec-compliance review among them) and the review gate are exempt from this paragraph and keep the model and
effort their rules name. Use `scode-harness-shellout` for a model you can't launch natively.

**Resource watchdog.** Mandatory, right after the resume protocol and before the first delegation. Use the script
`scripts/watchdog` of the installed `scode-build-goal` skill, its path resolved with `realpath`, and follow "Resource
watchdog" in that skill's `SKILL.md` for how your harness runs, verifies, restarts and falls back from it. The status
file is `farhelm-plan-keep-replace-warnings-visible-watchdog.json` in the parent directory of the executing checkout,
never in the record's directory. Watch the checkout's root, the home directory, `/tmp`, the status file's directory,
your scratch directory and any build directory on another filesystem, every 60 seconds at the script's default alert
levels. Prove an alert, a sampler exit and a stale heartbeat on throwaway status files before relying on it. Run
`watchdog check` before each new workload and at natural boundaries. On a shortage, stop launching work, delete
worktrees and build output this run owns, and carry on only once `check` passes. While monitoring is broken, launch
nothing new until it is restored. Log the handles, and stop the monitors when the plan closes.

**Stack and PRs.** Use the `jjstack` skill. One PR per outcome, in the order this plan gives, on `main@origin`, or on
this plan's own open PRs when resuming, never on another plan's. Bookmarks are
`plan/keep-replace-warnings-visible/<nn>-<short-name>`. PRs stay drafts; never mark one ready and never merge. Don't
rebase onto `main@origin` during the run. Fix a PR of this stack in its own commit, not with a correction on top. Commit
messages, changelog fragments and validation follow `AGENTS.md` ("Conventional Commits", "Changelog fragments", "Tests
and validation") and `.agents/validation.md`. Each PR also removes its feedback file and index entry and moves its
ledger entry to the archive, as `execute-outcomes.md` says. Never edit `plans/`, `website/src/content/docs/` or
`scripts/docs-shots/`.

**Reading the rules.** Before editing a PR's code, run `scripts/spec-for` on the paths it will touch and read its
must-read list in full. The planning notes above come from reading the code; nothing was built, run or reproduced for
them. Sizes are estimates, not targets. Line numbers are approximate. Check each claim against the code before relying
on it.

**Review gate.** Before a PR is finished, have it reviewed by `opus` at high effort, launched with fresh context. Give
it the checkout's root, the commit range, this plan's path, the outcome's text, and a findings file in your scratch
directory. A PR that changes tests or fixtures also supplies the full text of `.agents/test-authoring.md`. Its charter:
"Review this PR for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the plan's
completion criteria), design (whether the change fits the codebase and the goal, and whether a simpler shape would do)
and idiomatic code. Write findings to the named file, most severe first, each with the file, the quoted code, what is
wrong and the smallest fix. Edit nothing and touch no version-control state." Resolve what it finds before moving on.

**Scope reassessment.** Before a substantial departure from the outline (a new mechanism, a second copy of an existing
one, a generalization nobody asked for), and before a third round of repairs to one component, have a fresh-context
sub-agent at your own model and effort review it. Give it the outcomes, this plan, the current diff, and the departure
with the simpler alternative you ruled out. Its charter: "Identify where this does more than the user needs, and where
it duplicates a mechanism the repository already has. For each substantial new mechanism, say which requirement makes it
necessary and whether an existing facility or narrower supported behavior would do. Where it does the same job as an
existing mechanism, say whether that one could be reused as it stands or generalized for the uses in hand, or whether
separate is better because sharing would blur two contracts. Propose the smallest coherent design. Mark any
simplification that would change an explicit requirement, and any close call. Don't manufacture objections or add
safeguards or abstraction to justify the design. Write findings to the named file; change nothing else." A reuse choice
within the agreed scope is then yours: decide it and log it.

**Decisions and questions.** Log each consequential choice in the working log as `DECISION`, with the alternatives.
Never ask the maintainer anything in conversation: no question, optional or not, no offer of more work, no harness
question or approval prompt. A fork within the agreed scope is decided and logged. A change of scope, a weakened
guarantee, a dropped completion criterion, or a rule change that needs the maintainer and that "Spec compliance" below
doesn't approve is a block, per `plans/.agents/executing.md`, "Executing one plan", step 10. Finish independent work
before blocking. Things worth knowing and possible follow-ups go into the report as statements.

**Finishing.** When every PR has passed its gate, do step 11 of `plans/.agents/executing.md`: one spec-compliance review
of the whole stack, then one user-facing text review if in-app words changed, then the report. Goal reached: a linear
stack of open draft PRs, one per outcome, that together meet every completion criterion and have each passed the review
gate, with the latest `## Decisions` entry, if any, satisfied. Delivering the report is the executor's closing step.

## Spec compliance

Each rule edit listed here is a step of the PR it is listed under, in the PR whose code makes the old text false. The
whole stack gets one spec-compliance review before delivery (`plans/.agents/executing.md`, "Executing one plan", step
11); `.agents/spec-compliance-review.md`, "Repeating a review", decides about further passes. A rule change not listed
here is a block if it needs the maintainer.

Edits marked **Confirmed** were approved by the maintainer on the planning page on 2026-12-28. The text shown there is
reproduced word for word; a summary line, test reference or comment edit listed with it only follows from it. Unmarked
edits follow directly from the outcome's recorded decision.

### PR 1: trailing-bulk-replace-warning-below-fold.md

**Confirmed (planning page, 2026-12-28).** **Change R-MVW5B** (`CONTRACT/destructive-consent.md`, summary line 80,
detail line 472).

Summary, current:

> Bulk Delete and Stop keep sidebar order and pin warnings above the scrolling list (whole-frame fallback per R-GN61V).
> Warn of permanent environment loss (Delete) and count sessions that may still be running separately from those whose
> open tabs will close.

Proposed:

> Bulk Delete, Stop and Restart/Replace keep sidebar order and pin warnings above the scrolling list (whole-frame
> fallback per R-GN61V). Warn of permanent environment loss (Delete). Count separately the sessions that may still be
> running, those whose open tabs will close and, for Restart/Replace, those whose unsent draft or recoverable message
> will be lost (R-WP6AH).

Detail, current:

> Bulk Delete and Stop keep each row's details in sidebar order even when the only warning concerns the last row. Above
> the scrolling list, summarize the risks across the listed sessions. Count sessions that are or may still be running
> separately from sessions with open terminal tabs. A session whose program ended can still lose tabs. Include permanent
> loss for environment Deletes (R-FMMJV).

Proposed:

> Bulk Delete, Stop and Restart/Replace keep each row's details in sidebar order even when the only warning concerns the
> last row. Above the scrolling list, summarize the risks across the listed sessions. Count sessions that are or may
> still be running separately from sessions with open terminal tabs. A session whose program ended can still lose tabs.
> For Restart/Replace, count tabs only in sessions that will be replaced, since a Restart keeps its tabs. Also count
> sessions whose unsent draft or recoverable message the replacement would lose (R-WP6AH). Include permanent loss for
> environment Deletes (R-FMMJV).

The rest of the detail is unchanged. Add the new tests to `enforced_by`, and this entry to `spec-lore/HISTORY.md`:

- 2026-12-28 (R-MVW5B): the maintainer chose to keep the warning in view while a Replace question is answered, so bulk
  Restart/Replace gets the fixed summary that the 2026-12-26 decision gave bulk Delete and Stop. It also counts sessions
  that lose unsent text. Source: triage outcome `trailing-bulk-replace-warning-below-fold.md`.

**Must stay true:** R-G7ACS and R-45WFZ (reword in place, then wait for the frame), R-4B1FS (one question, each
replacement named), R-7KJS4 (what tab consent covers), R-CR7XB (when it asks), R-WP6AH (what counts as unsent input),
R-GN61V (very short windows), R-9BG71, R-4V48E, R-16YDR, R-HEN3Y.

### PR 2: trailing-launcher-replace-held-tab-count.md

No text changes. R-45WFZ already requires the wait after "each change to the live warning". R-7KJS4, R-6DWQA, R-SK9D8,
R-2PHC8 and R-9BG71 must stay true. Optionally add the test to R-45WFZ's `enforced_by`.

### PR 3: trailing-launcher-replace-hidden-tab-warning.md

**Confirmed (planning page, 2026-12-28).** **Change R-6DWQA** (`prompt/CONTRACT.md`, summary line 41, detail line 155).

Summary, current:

> The launcher's YOLO and hook setup questions keep their source warnings live until answered, except that Replace with
> pins its captured (or first observed) non-ended direct-agent failed_run across non-ended Error refreshes once the
> inline confirmation opens (R-2PHC8).

Proposed:

> The launcher's YOLO and hook setup questions keep their source warnings live and in view until answered (a window too
> small for that scrolls a changed warning into view), except that Replace with pins its captured (or first observed)
> non-ended direct-agent failed_run across non-ended Error refreshes once the inline confirmation opens (R-2PHC8).

Detail, add after "Each answer uses the warning shown at that moment.":

> The warning sits beside the answers, outside the region the question scrolls in. In a window so small that the whole
> launcher scrolls (R-GN61V), a changed warning is scrolled into view without moving focus.

**Confirmed (planning page, 2026-12-28).** **Change R-169ME** (`CONTRACT/launcher-composer.md`, summary line 42, detail
line 232).

Summary, current:

> Refusals, destructive warnings and the YOLO question stay next to the actions in a bounded scroll region so long
> content cannot displace them (the save-as-template panel, its Escape order and hover help in detail).

Detail, current:

> Refusals, destructive warnings and the inline YOLO question remain adjacent to the actions in a bounded scroll region.

Add to each:

> While an inline question is open, the warning about the original session is pinned beside the actions, outside that
> region (R-6DWQA).

In the summary put it before the parenthesis about details, so that it reads as a sentence of its own. Add this PR's
tests to `enforced_by` of both rules, and this entry to `spec-lore/crates/gui/farhelm-gui/src/prompt/HISTORY.md`:

- 2026-12-28 (R-6DWQA; R-169ME follows): the maintainer chose to keep the launcher's warning about the original session
  in view while an inline question is answered. In a window too small for that, a changed warning is brought into view.
  Source: triage outcome `trailing-launcher-replace-hidden-tab-warning.md`.

**Must stay true:** R-SK9D8, R-45WFZ, R-2PHC8 (the pinned failed run), R-GN61V, R-Q8HQG (the wait message is still
revealed), R-E3V4R (Tab order; the warning has no controls), R-930QX, R-4QMTF.

### PR 4: trailing-shared-replace-notice-changes-target.md

**Change R-9JKB8** (`CONTRACT/launcher-composer.md`, summary lines 27-30, detail lines 163-171).

- Summary, current: "Replace with and Restart with name the original session in that help and in the dialog's accessible
  title when it has a name. Use its live title while listed, otherwise its title at opening. Only the visible title may
  be shortened." Proposed: "Replace with and Restart with name the original session in that help and in the dialog's
  accessible title, or identify it by its folder and host when it has no title. Use its live title while listed,
  otherwise its title at opening. Only the visible title, or folder and host, may be shortened."
- Detail, current: "An untitled session is not named. A long title can be shortened on screen, but the explanation stays
  visible and the accessible name keeps the whole title." Proposed: "An untitled session is identified there by its
  folder and host instead, escaped the same way. Leave out a host that is no longer in the list. A long title, or folder
  and host, can be shortened on screen, but the explanation stays visible and the accessible name keeps it whole."

**Change R-2YBBH** (`CONTRACT/sessions-lifecycle.md`), which would otherwise still ask for a name only when there is a
title.

- Summary, current: "The mode explanation and accessible dialog title name the session when it has a name (R-9JKB8)."
  Proposed: "The mode explanation and accessible dialog title identify the session (R-9JKB8)."
- Detail, current: "The explanation below the command field names the session when it has a title, and the dialog's
  accessible title does too (R-9JKB8)." Proposed: "The explanation below the command field and the dialog's accessible
  title identify the session (R-9JKB8)."

**Change R-G2CDR** (`CONTRACT/launcher-flow.md`, summary line 118, detail line 593).

- Summary, add at the end: "Open launcher and Dismiss act only on the launch the notice showed when the press began, or
  do nothing (detail)."
- Detail, current: "A notice opens the newest form behind it, and dismissing it keeps the forms." Proposed: "A notice
  shows the newest form behind it. Open launcher opens the form shown when the press began, even if another launch has
  since taken over the notice. It does nothing if that form is gone or the notice has changed more than once since the
  press began. A Dismiss begun on an earlier form leaves the newer notice up. Dismissing keeps the forms."

Add this PR's tests to `enforced_by` of R-9JKB8 and R-G2CDR, and this entry to `spec-lore/HISTORY.md`:

- 2026-12-28 (R-9JKB8, R-G2CDR): the maintainer chose to identify an untitled original session by folder and host, and
  to have Open launcher and Dismiss act on the failed launch shown when the press began. Before, a newer failure could
  take over the notice under a held click. Source: triage outcome `trailing-shared-replace-notice-changes-target.md`.

Manifests: add `crates/gui/farhelm-gui/src/prompt` to `depends` in `crates/gui/farhelm-gui/CONTRACT.md`, because
`main_view.rs` starts using it. If the folder and host are named in `launcher/view/search.rs`, add R-SD8RV to
`implements_rules` in `launcher/search/CONTRACT.md`.

**Must stay true:** R-DT3YT, R-CYFE7, R-MSEN9 (the replacement deletes only its own source), R-1ZYR9, R-AMCX3 (a count
or form change does not announce again), R-07RYQ and R-TRNS6 (escaping), R-S5F31, R-Q8HQG.

### Concerns

R-3BX7G, R-6D400, R-RDJKN, R-ZM4W8, R-QMPWJ, R-C5698: no; which form a notice shows is app memory only. Destructive
action: yes, all four concern consent to delete the original session (`CONTRACT/destructive-consent.md`,
`prompt/CONTRACT.md`, `CONTRACT/launcher-composer.md`). They make what the user confirms clearer and allow nothing new.
No CLI, agent-visible terminal, outbound connection or per-harness or per-provider branch changes. Short UI operations:
no new operation.

## Release note

No release note needed.
