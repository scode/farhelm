# Don't lose or misreport dictated speech

## Goal

Voice dictation can lose what the user said, or fail to say that it might be lost: switching away can drop audio already
captured, another recording can slide under a press on Discard, a warning that a recording isn't saved can stay hidden,
and the hint below the prompt says Escape does something else while Escape would throw the dictation away. After this
plan, switching away keeps the audio already received, Discard deletes the recording the user was looking at, a waiting
recording that Farhelm knows isn't saved is announced, and the hint no longer misdescribes Escape. Left out by the
maintainer's decision: a recording made while old ones are still loading can be called saved too early.

The maintainer asked for these fixes in triage, then on 2026-12-28: "I want to move straight into the to-do planning
flow to execute the decisions", and agreed to group these outcomes in one plan. Each outcome below is quoted from
`TRIAGE_OUTCOMES.md`; its Decision and Completion criteria are requirements. The planning notes are the planner's
proposals: keep to them unless the code shows a better way within the same criteria.

## Outline

All five extend the existing recording holder (`voice/recordings.rs`), microphone controller (`voice/controller.rs`) and
prompt strip. No new store, file format or background task. The largest piece is one flag that remembers whether a
waiting recording has its place in the order. PR 1 goes first because it is self-contained and has a size limit. PR 2
sets the order the bar uses. PR 3 and PR 4 edit the same rule as PR 2, so they follow it. PR 5 can go anywhere. The
triage text says that PR 3 and PR 4 share their fix: they stay two PRs, next to each other.

## PR 1: trailing-interrupted-microphone-buffer-loss.md

Bookmark `plan/protect-dictated-speech/01-keep-queued-audio`, title type `fix`.

### Outcome as recorded

- Outcome: `fix code`
- Assessment: The user dictates while the app is busy and then switches sessions. Audio that the app has received but
  not yet processed is dropped, so the kept recording lacks its last words, or there is no recording at all. Confirmed.
  The loss is as long as the app is behind. Checked on main (`18aa078e2`) by reading the code (`voice/controller.rs`,
  `stop_and_keep` and its siblings; the queue in `voice/mod.rs` is unbounded and drained only by a GUI task), not
  reproduced. R-22S1P (`crates/gui/farhelm-gui/src/voice/CONTRACT.md`): "Only cancellation discards audio already
  received". Bucket: `highest`.
- Decision: Recorded on 2026-12-28 without asking, under `review_feedback_queue/.agents/triage.md`, "Preparing each
  item": a rule states the behavior, the code contradicts it, and the fix follows. The page listed it, and the
  maintainer did not object.
- Completion criteria: On every ending except Cancel, audio already received goes into the recording it belongs to
  before that is kept or uploaded, never into a later one. A test sends samples and interrupts before the GUI task runs.
  If this takes more than about 100 lines of diff (code, tests and docs, without this file, the queue removal and the
  changelog fragment), block and bring it back.
- Execution: pending

### Planning notes: the code today

The assessment holds.

- `voice::events` makes an unbounded channel. Only the task in `Controller::open` (1232) reads it and passes audio to
  `Capture::hear`.
- `interrupt` takes the capture, and `stop_and_keep` (977) uses only `capture.recording`. Dropping the capture drops the
  task and the receiver with everything still queued. If the first audio was still queued, `recording` is `None` and
  nothing is kept.
- The same loss is in `retire` (962, reset), `never_ready` (1145) and `never_closed` through `failed` (1134).

### Planning notes: the change

- Keep a clone of the receiver in `Stream` (`async_channel` receivers can be cloned).
- Add `Capture::collect(&mut self, cx)`: take the stream, then `try_recv` until empty. Pass `Samples` and the samples of
  `Finished` to `hear`; ignore `Ready` and `Failed`. Dropping the stream closes the channel.
- Call it in three places, before anything reads `capture.recording`: in `wait_deadline`'s callback before
  `expired(state, capture, cx)`, which covers `never_ready` and `never_closed`; in `stop_and_keep`; and on the capture
  in `retire`. Not in `failed`: `never_closed` picks its words from `capture.recording` before it calls `failed`, so it
  could otherwise keep a recording while saying that nothing was recorded. `failed`'s other callers have nothing queued.
- `cancel` doesn't call it, so it still discards queued audio.
- It can't reach a later recording: the audio goes to this capture's own recording, or `begin` makes one from this
  capture's own session, and the receiver is gone before another capture can start.
- No audio is in between: the task handles each event before it waits again.
- A queued last buffer counts too, so leaving right after Send uploads all of it.

Ruled out: letting the task finish in the background, since a recording would then change after it was kept or uploaded;
and having the recorder write to the holder directly, which runs on the main thread.

about 35 code, 45 test, 5-10 docs, so 85-95. It fits, but with little room. One test with a few cases keeps it there.

Quit is the one ending other than Cancel this PR leaves alone (see the rules under "Spec compliance"). If the change
grows past the size the outcome sets, stop and block, as the outcome says.

### Tests

No reference image changes.

- `session_pane/tests.rs`, after `listen`: queue `Samples` with `try_send` and no `settle`, then call
  `controller::interrupt` directly inside `cx.update`, so the task can't run first. A simulated click would let it run.
  - Some audio was heard before: the kept recording has all samples in order.
  - None was heard before: a recording exists with the queued audio.
  - After Send, with `Finished` queued: the upload has every sample.
  - Then dictate again: the new recording has only its own audio.
  - Cancel with audio queued: nothing is kept.
  - The Send timeout with the first audio still queued: the kept recording has every sample, and the message says that
    it is kept, not that nothing was recorded.
- The reset and the opening timeout share `collect`. Add a case for them only if the size allows.
- Add the test to R-22S1P's `enforced_by`.

## PR 2: trailing-upload-failure-shifts-discard.md

Bookmark `plan/protect-dictated-speech/02-steady-recording-bar`, title type `fix`.

### Outcome as recorded

- Outcome: `fix spec+code`
- Assessment: You sent one dictated recording and are looking at a second. The first upload fails, and that recording
  takes the second's place under the same buttons just before you click Discard. The first recording, possibly the only
  copy, is deleted at once. Confirmed, and wider than the finding: the swap only has to beat the user's reaction time,
  not a single frame. Old recordings that finish loading at startup can cause the same swap. Checked on main
  (`18aa078e2`) by reading the code (`voice/recordings.rs`, `kept` and `offer`), not reproduced. Bucket: `highest`.
- Decision: One question settled 9 findings: "Which remaining stray clicks and key presses should Farhelm ignore?" The
  maintainer chose "Fix items 1-5, drop 6-9" on 2026-12-28. For this finding that means `fix spec+code`. The option's
  explanation said that the recording on screen stays in place until the user deals with it. Rule to change: R-3J7J9
  ("Show the oldest first").
- Completion criteria: A recording shown in its session's bar stays there until the user deals with it. One that comes
  back or is loaded meanwhile waits behind it, and the count updates. Tests cover a failed upload and a late startup
  load.
- Execution: pending

### Planning notes: the code today

The assessment holds.

- `recordings::kept` (678) picks the first recording in `Recordings::all` that is waiting. An uploading one is skipped.
- `upload_ended` (796), `not_sent`, `cut_uploads` and the end of `start` make an uploading recording wait again at its
  old position. If that is before the one on the bar, it takes the bar.
- `offer` (902) puts recordings loaded from disk before all of this run's.
- `overlay::kept_bar` binds each button to the recording drawn, so the press deletes what is drawn at that moment. The
  per-recording element ID protects only a press that spans the swap, and `first_click_only` only a double-click.
- One more route, not in the finding: Continue an older recording, press Send, and the pill goes away while the
  microphone closes. The bar then shows another waiting recording. If the microphone fails (`Controller::failed`), the
  older one returns in front of it.

### Planning notes: the change

Order waiting recordings by when they started waiting, instead of by age.

- Add `placed: bool` to `Recording`: it has its place among the waiting ones. False in `begin`, true in `offer`.
- In `Recordings::change`, which every other return to waiting passes through: if the recording now waits and isn't
  placed, set `placed` and move it to the end of `all`.
- `revert` uses the same step (place the recording if it waits and isn't placed), so that a Cancel handled just after
  Send can't leave it unplaced and let a later rename move it. An ordinary cancelled continuation is still placed and
  stays.
- Clear `placed` when the user sends it: in `sending`, and through a small new function called from `Capture::send` when
  the capture already has a recording. The second call closes the extra route above.
- Continue does not clear it. The recording comes back to its own place if it stops or is cancelled without a Send.
  `voice_double_click_on_the_kept_bar_acts_once` requires this. Nothing is swapped, because the pill hides the bar
  meanwhile.
- `offer` appends (`self.all.extend(..)`) instead of prepending. `Folder::read` already sorts by start time, so an
  ordinary start still shows the oldest first.
- `kept` and `waiting` need no logic change. Update the comments that say "oldest": `Recordings::all`, `Kept::count`,
  `kept`, `waiting`, `offer`, `overlay::kept_bar`, `notice::wanted`.

Ruled out:

- `shown_before_press` (the finding's proposal): it covers only a frame not shown yet. The decision covers the user's
  whole reaction time.
- Remembering in the render path what the bar drew: drawing would then change state.
- Always moving a recording to the end when it stops: Continue would then return to a different recording.

About 35 lines of code, 80 of tests, 25 of docs.

### Tests

No reference image changes: the golden scenes have one recording.

- `terminal/attachments/tests.rs` (helpers `record`, `answer`, `kept`): the first recording uploads, a second is kept
  and shown, and the first upload is refused. The bar still shows the second, with "1 of 2 recordings". Discard removes
  the second and then shows the first.
- `session_pane/tests.rs`, next to `voice_a_late_read_puts_the_bar_on_screen` (reuse its hand-written files): a
  recording is on the bar when `recordings::open` finds an older one. The bar keeps its recording and the count
  becomes 2.
- `session_pane/tests.rs`: two are waiting; Continue and Send the first, then fail the microphone. The second stays.
- `voice_a_press_on_one_recordings_bar_spares_the_next` still passes (inferred), but its comment names a failed upload
  as a cause. Correct that.
- Add the new tests to R-3J7J9's `enforced_by`.

## PR 3: trailing-saved-take-hides-quit-warning.md

Bookmark `plan/protect-dictated-speech/03-unsaved-others-warning`, title type `fix`.

### Outcome as recorded

- Outcome: `fix code`
- Assessment: One undelivered recording is waiting, the disk fills, and a second is kept only in memory. The bar says "1
  of 2 recordings" and "Saved on this computer", which is true only of the first, so quitting loses the second.
  Confirmed. A warning added in #6829 shows only while recording. Checked on main (`18aa078e2`) by reading the code
  (`voice/recordings.rs`, `voice/notice.rs`), not reproduced. Bucket: `highest`.
- Decision: One question settled 4 findings: "Should Farhelm fix misleading messages about whether dictated speech is
  safe?" The maintainer chose "Fix items 10, 11, 13, drop 12" on 2026-12-28. For this finding that means `fix code`.
  R-3J7J9 already requires saying that quitting loses a recording the disk can't take.
- Completion criteria: While any recording waiting in a session isn't saved, the user is told that quitting loses it,
  also when the bar shows a saved one, and it is clear that the warning is about another recording than the one shown. A
  test covers two waiting recordings with different outcomes. Shares its fix with `trailing-dismissed-save-failure.md`.
- Execution: pending

### Planning notes: the code today

The assessment holds.

- `kept` returns `saved: first.saved` and a plain `count`. `overlay::kept_bar` (552) prints "Saved on this computer"
  from it.
- `notice::notice` (398) returns nothing for any recording of the session whose bar is on screen.
- `Status::not_saved` covers only the live recording.

### Planning notes: the change

Say it on the bar.

- Add `unsaved_others: usize` to `Kept`: this session's recordings other than the one shown that aren't saved. Count
  uploading ones too, since quitting interrupts the upload and loses them the same way.
- In `kept_bar`, add a line of its own in the warning colour, between the reason and the detail line. Proposed words:
  - one: "Another recording isn't saved: it will be lost if Farhelm quits"
  - more: "{n} other recordings aren't saved: they will be lost if Farhelm quits"
- Add the same words to `help`, which supplies the accessible name and hover help.
- The redraw exists already: `not_saved` notifies, and both surfaces watch the holder.
- Room: `kept_room` needs no change, because the chat's text box has a fixed maximum height and scrolls. Beside a
  question it shows two lines, so after a long reason the warning can need scrolling. That is already so for "Not saved"
  on the recording shown. Placing the warning before the detail line helps.

Ruled out: letting the window notice through for unsaved recordings while the bar shows. It would say "Voice recording
for X is not saved" beside a bar for the same session that says "Saved on this computer", which reads as a
contradiction. The council's decision on this question also puts the warning on the bar.

About 25 lines of code, 45 of tests.

### Tests

No reference image changes.

- `session_pane/tests.rs`: `save_recordings`, `lose_the_microphone`, then block the folder with a regular file as
  `voice_a_failed_append_warns_now_and_after_recovery` does, advance one second, `lose_the_microphone` again. The bar
  says "1 of 2 recordings", "Saved on this computer" and the new warning. After Discard it says "Not saved" about the
  second and no longer mentions another.
- Add it to R-3J7J9's `enforced_by`.

## PR 4: trailing-dismissed-save-failure.md

Bookmark `plan/protect-dictated-speech/04-failed-save-notice`, title type `fix`.

### Outcome as recorded

- Outcome: `fix spec+code`
- Assessment: The user switches sessions while dictating, is told the recording is saved, and hides the notice. Saving
  then fails and nothing tells them. Confirmed. Needs a disk that is slow for seconds and then fails. Checked on main
  (`18aa078e2`) by reading the code (`voice/recordings.rs`, `not_saved`), not reproduced. Bucket: `highest`.
- Decision: One question settled 4 findings: "Should Farhelm fix misleading messages about whether dictated speech is
  safe?" The maintainer chose "Fix items 10, 11, 13, drop 12" on 2026-12-28. For this finding that means
  `fix spec+code`. Rule to change: R-3J7J9 (how long Hide notice lasts).
- Completion criteria: A failed save brings a hidden notice back with the warning. Hiding the notice that already says
  so still works. A test covers hiding first and failing later, with another session open.
- Execution: pending

### Planning notes: the code today

The assessment holds.

- `begin` sets `saved` when the write is queued, not when it succeeds.
- Hide notice sets `dismissed` (`recordings::dismiss`). Only `keep`, `sending` and `revert` clear it.
- `not_saved` (923) sets `saved = false` and notifies, but leaves `dismissed`, so `notice::notice` still returns
  nothing.

### Planning notes: the change

In `not_saved`, also set `recording.dismissed = false`. The presenter already watches the holder and posts the notice
with its existing words, "is not saved and will be lost if Farhelm quits."

- Hiding that notice works: the writer reports `NotSaved` once per recording (`failed.insert(id)`), so nothing clears
  the flag again.
- With the session on screen, the bar shows the state instead (PR 3 covers a recording behind another).
- Update the comments on `Recording::dismissed` and `dismiss`.

Ruled out: a separate failure notice, as the finding proposes. It would duplicate the recording's own notice and need
its own withdrawal.

Existing behaviour to know: a failed write of only the description also counts as "not saved", even with the audio on
disk. The returning notice can then overstate the risk. This fix doesn't change that.

One line of code plus comments, about 40 of tests.

### Tests

No reference image changes.

- `session_pane/tests.rs`, next to `voice_cancel_brings_back_a_hidden_notice`: save a recording, switch to session b,
  and hide the notice. Block the folder, then push a listing that renames session a. `notice::follow_sessions` stores
  the new title, which queues a write that fails. This makes the order certain without a slow disk. The notice returns
  with the warning. Hide it, rename again, and it stays hidden.
- Add it to R-3J7J9's `enforced_by`.

## PR 5: trailing-escape-hint-discards-dictation.md

Bookmark `plan/protect-dictated-speech/05-dictation-key-hint`, title type `fix`.

### Outcome as recorded

- Outcome: `fix spec+code`
- Assessment: While dictating in a chat, the hint below the prompt can say "Esc closes" (the slash menu) or "Esc cancels
  the turn". Escape discards the recording first. Confirmed. The hint shows only for agents that report no model, effort
  or permission setting. Checked on main (`18aa078e2`) by reading the code (`direct_agent/view/prompt_strip.rs`), not
  reproduced. Bucket: `highest`, borderline, since nobody has shown a user acting on the hint.
- Decision: One question settled 4 findings: "Should Farhelm fix misleading messages about whether dictated speech is
  safe?" The maintainer chose "Fix items 10, 11, 13, drop 12" on 2026-12-28. For this finding that means
  `fix spec+code`. The item's text said that the hint is hidden while dictating and Escape itself stays as it is. Rule
  to change: R-P8XKC.
- Completion criteria: The hint, visible and accessible, is hidden from when the microphone opens until dictation ends,
  and returns afterwards. No change to what Escape does. A test covers an open slash menu and a running turn.
- Execution: pending

### Planning notes: the code today

The assessment holds.

- `DirectAgentView::prompt_strip` (`direct_agent/view/prompt_strip.rs`, 1304-1335) picks the hint from the menu, the
  form and the turn, and never asks about dictation.
- `actions.rs::voice_key_down` (992) gives plain Escape to dictation while `controller::active` is true.
- The hint exists only with no setting, queued prompt or picked command on the strip.

### Planning notes: the change

Add `&& !crate::voice::controller::active(cx)` to the condition for `hint`.

- `active` is the test Escape itself uses, so the hint and the key can't disagree. It is true from opening the
  microphone until Cancel, Send or an interruption. After Send, while the last audio arrives, Escape means the menu or
  the turn again, and the hint is back.
- One `HostSentence` supplies both the visible and the accessible hint, so both go.
- `controller::redraw` already notifies the view on every start and end.
- The strip keeps its height: with no settings it always uses the single row. A context reading may use the free room.
- The whole hint goes, including "Enter sends", as decided.

Ruled out: rewording the hint (the decision says hide), and `overlay::for_surface`, which is also true for a microphone
error message after dictation.

About 4 lines of code, 50 of tests.

### Tests

No reference image changes: the goldens draw dictation with `show_listening`, for which `active` is false.

- `session_pane/tests.rs`, next to `voice_escape_leaves_the_slash_menu_open`, with `live_editor` (its snapshot reports
  no settings, so the hint shows) and `test_support::label(cx, HINT_ID)`. `HINT_ID` and its modules are `pub(crate)`, so
  the test can use it.
  - Menu: the hint is absent while opening and while listening with the menu open. Escape ends dictation, the menu stays
    open, and its hint is back.
  - Running turn: the same, and "Esc cancels the turn" is back afterwards.
- `show_listening` can't be used in the direct-agent tests for this, because it creates no real capture.
- Add it to R-P8XKC's `enforced_by`.

## How to run this plan

**The checkout.** This goal runs in the checkout the executing session runs in: the nearest Git or jj working tree
containing the session's working directory. First confirm that one of its remotes is the GitHub repository
`scode/farhelm`. If not, stop before the resume protocol, write nothing, and say that the plan has to be started from a
checkout of that project. Every path here is relative to the checkout's root. Read the state of `main`, bookmarks and
PRs when you start; nothing here records it.

**Governing files.** Follow `plans/AGENTS.md` (the executor's reading list) and `plans/.agents/executing.md`, "Executing
one plan". Execute each outcome per `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes".
Where this plan and those files differ on procedure, those files win.

**Working log and resuming.** The log is this plan's record, `plan/protect-dictated-speech`: after claiming the plan,
run `cargo xtask records path plan/protect-dictated-speech` and use `log.md` in the directory it prints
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
file is `farhelm-plan-protect-dictated-speech-watchdog.json` in the parent directory of the executing checkout, never in
the record's directory. Watch the checkout's root, the home directory, `/tmp`, the status file's directory, your scratch
directory and any build directory on another filesystem, every 60 seconds at the script's default alert levels. Prove an
alert, a sampler exit and a stale heartbeat on throwaway status files before relying on it. Run `watchdog check` before
each new workload and at natural boundaries. On a shortage, stop launching work, delete worktrees and build output this
run owns, and carry on only once `check` passes. While monitoring is broken, launch nothing new until it is restored.
Log the handles, and stop the monitors when the plan closes.

**Stack and PRs.** Use the `jjstack` skill. One PR per outcome, in the order this plan gives, on `main@origin`, or on
this plan's own open PRs when resuming, never on another plan's. Bookmarks are
`plan/protect-dictated-speech/<nn>-<short-name>`. PRs stay drafts; never mark one ready and never merge. Don't rebase
onto `main@origin` during the run. Fix a PR of this stack in its own commit, not with a correction on top. Commit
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

### PR 1: trailing-interrupted-microphone-buffer-loss.md

Loss of the user's data; no security or credentials. Only Cancel may destroy audio.

- R-22S1P already says "Only cancellation discards audio already received", and R-2P4J5 "Stopping a working microphone
  this way can cost about the last tenth of a second." Only the exception for quitting, below, needs text.
- Must stay true: R-22S1P (a late chunk never affects a later recording), R-37E83 (order of writes), R-D30DP (after
  Send, leaving uploads what was heard).
- Correct the comment on `voice::Recording` in `voice/mod.rs` ("Discard the receiver with it so already queued events
  can't reach a new prompt"): only cancellation discards what is queued.
- **Confirmed (planning page, 2026-12-28).** Quit is left alone, an exception to the criterion "every ending except
  Cancel". Quit keeps what was already saved (R-2P4J5) but never goes through these functions, and R-37E83 says "Quit
  saves nothing extra". R-3J7J9 accepts losing about the last second. If the app is further behind than that at Quit,
  more is lost. This PR doesn't make that worse. Saving it would mean draining the queue and waiting for the disk at
  Quit. Edits in this PR:
  - R-3J7J9 detail (`CONTRACT/voice-dictation.md`). Current: "Quitting or a crash may lose about the last second, and a
    power loss more (accepted)." Proposed: "Quitting or a crash may lose about the last second, or more if Farhelm has
    fallen behind on incoming audio, and a power loss more (accepted)."
  - R-22S1P summary (`voice/CONTRACT.md`). Current: "only cancellation discards audio: all of a first recording, ..."
    Proposed: "apart from what a quit or a crash can cost (R-3J7J9), only cancellation discards audio: all of a first
    recording, ..." The rest stays.
  - R-22S1P detail. Current: "Only cancellation discards audio already received: all of it on a first recording, ..."
    Proposed: "Apart from what a quit or a crash can cost (R-3J7J9), only cancellation discards audio already received:
    all of it on a first recording, ..." The rest stays.
  - `spec-lore/HISTORY.md`: "- 2026-12-28 (R-22S1P, R-3J7J9): the maintainer accepted that quitting while Farhelm is
    behind on incoming audio can lose more than the last second. Every other ending except Cancel keeps audio already
    received. Source: triage outcome `trailing-interrupted-microphone-buffer-loss.md` and its planning page."

### PR 2: trailing-upload-failure-shifts-discard.md

This concerns consent to destroy something: Discard acts at once and can delete the only copy.

- Must stay true: R-G9KB0 (input acts on the frame shown), R-6V6DF (double-click), R-2P4J5 (Cancel returns to the kept
  recording), R-MC1DX, R-37E83 (order of writes; this fix changes none). **Confirmed (planning page, 2026-12-28).**

- Change R-3J7J9 detail. Current: "A session can have several. Show the oldest first, with how many there are. A new
  dictation starts another one." Proposed: "A session can have several. Show one at a time, with how many there are. The
  one shown stays until the user sends, continues or discards it, so that another can't slide under a press on Discard.
  One that starts waiting meanwhile, for example because its upload failed or a start has just found it, waits behind
  it. A continued one that stops without a Send keeps its place. A start offers the oldest first. A new dictation starts
  another one."
- Change the R-3J7J9 summary. After "...warns plainly if it was recovered and audio may be missing." add: "With several,
  the one shown stays until the user deals with it, and later ones wait behind it."
- Add to `spec-lore/HISTORY.md`, "Maintainer-confirmed decisions": "- 2026-12-28 (R-3J7J9): the maintainer chose that
  the recording on a session's bar stays there until the user deals with it. A failed upload or a late startup load
  could put another one under a press on Discard. This replaces showing the oldest first. Source: triage outcome
  `trailing-upload-failure-shifts-discard.md`."

### PR 3: trailing-saved-take-hides-quit-warning.md

Risk of losing the user's data; no security, credentials or deletion.

- Must stay true: R-3J7J9 ("If the disk can't take the recording, go on in memory and say that quitting loses it"),
  R-37E83 (redraw on the first failed write), R-EF4P7 (the bar's reason alone is announced), R-DCCV6 (no retry).
- The outcome is `fix code`, so no rule has to change. Since PR 2 and PR 4 edit R-3J7J9 anyway, add after that sentence
  in the detail: "The bar says so for any recording of its session. When that isn't the one shown, it says that another
  recording is meant."
- Add to the R-3J7J9 summary, before "Farhelm saves it privately on this computer": "If saving fails, say that quitting
  loses the recording, on the bar also for one it isn't showing."

### PR 4: trailing-dismissed-save-failure.md

Risk of losing the user's data; no security, credentials or deletion.

- Must stay true: R-37E83, R-DCCV6, R-48FS7 (the notice center posts).
- Change the R-3J7J9 summary. Current: "Hide notice lasts until the recording stops again (including a cancelled
  continuation) or Farhelm restarts, unless the session is gone." Proposed: "Hide notice lasts until the recording stops
  again (including a cancelled continuation), saving it first fails or Farhelm restarts, unless the session is gone."
- Change the R-3J7J9 detail. Current: "It hides the notice until the recording stops again or Farhelm restarts.
  Cancelling a continuation counts as stopping again." Proposed: "It hides the notice until the recording stops again,
  saving it first fails or Farhelm restarts. Cancelling a continuation counts as stopping again. After that first
  failure the notice returns with the warning that quitting loses the recording, and can be hidden again."
- Add to `spec-lore/HISTORY.md`: "- 2026-12-28 (R-3J7J9): the maintainer chose that a first failed save brings a hidden
  notice back, because the user hid one that said the recording was saved. Source: triage outcome
  `trailing-dismissed-save-failure.md`."

### PR 5: trailing-escape-hint-discards-dictation.md

No security, credentials or consent. Wrong guidance here can cost speech.

- Must stay true: R-Y35VV and R-2P4J5 (Escape cancels dictation first), `CONTRACT/direct-agents.md` line 1249 ("During
  voice dictation, Esc cancels dictation and leaves the menu open"), R-QHC43 (what the strip shows).
- Change the R-P8XKC summary. Current: "The menu hint names Enter and Tab only with a highlight, otherwise just Esc."
  Proposed: append "Dictation hides the ordinary and menu hints, not the steering hint, until the user sends or cancels
  or something interrupts it."
- Add to the R-P8XKC detail, as a paragraph of its own after the one that ends "Enter there requires a choice made with
  Up or Down (R-N40W8).": "From when the microphone opens until the user sends or cancels, or something interrupts it,
  show neither the ordinary nor the menu hint, visibly or to assistive technology: Escape then cancels the dictation
  (R-Y35VV). The steering hint stays."
- The steering hint is the separate "Enter steers · Ctrl+Enter queues" line, which doesn't mention Escape.
- Add to `spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`: "- 2026-12-28 (R-P8XKC): the maintainer chose
  to hide the prompt strip's key hint while dictating. It named another use of Escape while Escape would discard the
  recording. What Escape does stays. Source: triage outcome `trailing-escape-hint-discards-dictation.md`."

### Concerns

R-3BX7G, R-6D400, R-RDJKN, R-ZM4W8, R-QMPWJ, R-C5698: no; recordings keep their file format, and the waiting order isn't
stored, so a restart goes back to oldest first. Destructive action: yes, Discard and Cancel keep their meaning and PR 2
makes Discard safer (`CONTRACT/voice-dictation.md`). Losing the user's data: yes, the subject of the plan. No CLI,
agent-visible terminal, outbound connection or per-harness or per-provider branch changes. Short UI operations: no new
operation; saving a recording already runs in the background.

## Release note

No release note needed.
