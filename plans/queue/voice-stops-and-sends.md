# Voice recordings stop and send as shown

Dictation on a Mac does what the screen says when you press another key, press Send, clear the conversation, or your
agent ends. Nothing is typed at an ended agent or sent into a new conversation by itself, and a microphone that never
finishes closing no longer leaves you stuck.

## Goal

- Settings and import refuse Undo and Redo as the dictation shortcut on every platform, with the reason they already
  give for Copy and Paste.
- With dictation on a single modifier, using that modifier to type a character or shortcut where dictation can't start
  leaves no dictation message behind. The message goes as soon as the other key is pressed, and the key does its usual
  job. Pressing and releasing the modifier alone still shows the message for eight seconds.
- When a dictated recording finishes uploading and the session's status says that the terminal agent has ended, Farhelm
  types nothing. The recording stays at its session with its uploaded copy and says why.
- In the chat view, running `/clear` after you sent a recording and before its prompt arrives never sends that prompt
  into the new conversation by itself. It waits in the message box, or as a kept recording if the microphone was still
  closing when the new conversation opened.
- When you press Send and macOS doesn't close the microphone within ten seconds, Farhelm says so, sends nothing, keeps
  the recording with its Send button, and lets you record again.
- A microphone name or an error message in Hebrew or Arabic doesn't change the order of Farhelm's own words around it,
  in the microphone button's hover help or in the notice that the microphone couldn't be changed.

## Outcomes

- `voice-shortcut-can-take-undo.md` (`fix code`): reserve Undo and Redo for both platforms and add them to the test's
  expected list. PR 1.
- `trailing-lone-modifier-chord-leaves-voice-error-pill.md` (`fix spec+code`, R-6VHWT): either remember a refused press
  and clear its message when another key joins, or show the refusal only when the key is released alone. The rule states
  the behavior. This plan takes the first. PR 2.
- `trailing-terminal-voice-fails-open-on-ended-status.md` (`fix code`): match the session status exhaustively and show
  the saved path for ended ones. PR 3.
- `trailing-direct-agent-clear-allows-voice-autosubmit.md` (`fix spec+code`, R-27FD6): a clear turns off automatic
  sending for recordings already under way, so the text waits in the box. The rule states the behavior. PR 4.
- `voice-send-waits-forever-for-microphone.md` (`fix code`): start a short deadline when Send stops a listening
  microphone, and report it when it passes. Do this after the plan `keep-dictated-speech`, which can then offer the kept
  recording. PR 5.
- `trailing-voice-host-text-drops-bidi-isolation.md` (`fix code`): keep device names as host text and build the hover
  help and the failure notice as host sentences. **Size gate**: if the diff goes over about 100 lines (code, tests and
  docs, not counting `TRIAGE_OUTCOMES.md`, the queue removal or the changelog fragment), execution blocks and brings the
  item back to the maintainer. PR 6.

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

**By the maintainer** (2026-12-24, `TRIAGE_OUTCOMES.md`)

- Undo and Redo: "Fix them all", to "Should Farhelm refuse to save something that can never work?"
- The refusal message: "Fix them all", to "Should these separate, ordinary bugs be fixed?"
- The ended agent: "Fix them all", to "Should an action that fails, is refused or is dropped always say so where you are
  looking?"
- `/clear`: "Go with the council's opinion.", which was to fix this one.
- The microphone that doesn't close: "Fix the 13 where Farhelm would act wrongly or leave you stuck, leave the rest".
- Host text was recorded without asking, because R-N9C6S, R-95RYK and R-WJQ5D already require it.
- Earlier decisions that stay: pressing another key while holding to talk discards the recording and is consumed
  (2026-12-21). The checks for an automatic Enter start at Send, or at the handoff for the ten-minute automatic send
  (2026-12-22).

**By the planner**

- _Refusal message_: clear it when a key joins, instead of waiting for the release to show it. Someone who presses the
  key and starts talking has to see at once that nothing is recording.
- _Refusal message_: a microphone that fails before any audio counts as a refusal, since it leaves the same message.
- _Ended agent_: only delivery checks the ended status. After a Restart the row can go on saying "exited" until the
  host's next refresh, so checking it before recording, or before Send on a kept recording, would refuse a running
  agent. At delivery the same lag costs one more press of Send and loses nothing.
- _Ended agent_: "show the saved path" is met the way `keep-dictated-speech` shows it for a waiting agent: the recording
  stays at its session with the uploaded path, and Send inserts it without another upload.
- _`/clear`_: a recording counts as under way from Send until its prompt is delivered, including while the microphone
  delivers its last audio. This goes beyond the one line the triage sketched, which covers only the upload. The outcome
  says "recordings already under way", and the type for it exists. The ten-minute automatic send has no Send and starts
  at the handoff, as in a terminal.
- _`/clear`_: opening the new conversation makes the chat view attach again. As today, that ends a recording whose
  microphone is still open or closing. `keep-dictated-speech` keeps it for a new Send, and this plan leaves that alone.
- _Deadline_: ten seconds. The recorder's code says that closing can be slow, and a report that comes too early costs
  the user another Send.
- _Deadline_: the recording is kept and not sent, although most of it is there. The last tenth of a second may be
  missing, and R-D30DP already says that a microphone that fails after Send sends nothing.
- _Deadline_: Send while the microphone is still opening, or while it is being switched, keeps its ten-minute limit.
- _Notice_: the refused microphone change gets its own `Notice` variant with the reason as host text, because the other
  voice notices hold only Farhelm's words and serve as their own withdrawal key.
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-6VHWT,
  R-D30DP, R-4MQ7F, R-27FD6, R-MC1DX, R-22S1P.

## Implementation outline

Names below are those on main and, for the voice module, in the first PR of `keep-dictated-speech`. That plan's later
PRs may move them. Follow the behavior, not the name.

**PR 1, Undo and Redo**

- Add `cmd-z`, `cmd-shift-z`, `ctrl-z` and `ctrl-y` to `RESERVED_VOICE_SHORTCUTS` (`crates/farhelm-proto/src/voice.rs`)
  and to the expected list in `voice_reservations_cover_fixed_shortcuts_on_both_platforms`
  (`crates/gui/farhelm-gui/src/actions_tests.rs`). These are the four that the text field toolkit binds. Settings, the
  helm and import already share this list (R-AM5N4, R-CTAZT).
- Not built: a migration. The helm already reads and exports a saved shortcut that has become reserved as unset
  (`unset_invalid_voice_preferences` in `crates/farhelm-helm/src/store.rs`), so dictation goes back to Right Option. An
  import of an older bundle that contains one is refused, as for every invalid shortcut. Dictation has not shipped in a
  release yet, so hardly anyone can have one.

**PR 2, the refusal message**

- In `actions.rs`, `voice_modifiers` drops a refused press at once, because `LonePress::applies` asks only for the
  cancel hint. Let `LonePress::Started` also apply while the shown status is the error that a lone modifier's press
  left. `Status` already remembers the gesture (`lone_modifier`).
- `discard_lone_press` cancels only an active recording, and only then returns `true`. For a refusal it removes the
  message through a small new function in `controller.rs` and returns `false`, so that the key, the second modifier or
  the press on the grid goes where it always went. Do not call `cancel` for this: it also ends the wait for the reason
  why an earlier recording was lost.
- A release with such a press pending does nothing, since `controller::release` needs a capture.
- A kept recording is not a message, so its bar is never affected (the rule "Keeping a recording").
- Tests in `session_pane/tests.rs`, beside `voice_option_chords_cancel_only_a_live_hold` and
  `voice_failed_hold_leaves_the_key_to_the_terminal`: in a shell tab, the modifier and then a key leaves no message and
  the key reaches the terminal once; the same with a press on the grid; the modifier alone leaves the message; a chord
  after the eight seconds does nothing.

**PR 3, the ended agent**

- In `upload_input` (`terminal/attached.rs`), replace the comparisons with one exhaustive `match` on the status for
  dictated uploads: Running and Idle paste and may submit, Unknown pastes without Enter, and Waiting, Exited, Error and
  Interrupted type nothing. No `_` arm.
- The recording then takes the path `keep-dictated-speech` built for a waiting agent, with the reason "Not sent to the
  agent, because its session was marked as ended." If that plan already has a reason that fits, use that one. Otherwise
  this adds one value to `Stopped` (`voice/files.rs`), whose names are stored. The file's version stays: an app without
  the name logs the recording's description and leaves it. The new reason is no microphone problem, so choosing a
  microphone doesn't continue the recording by itself.
- Say in a comment at the `match` why the check isn't made earlier: the row can still say ended after a Restart.
- `voice_destination_status` keeps its conditions. The finding also says that it ignores a stale row. That needs no
  check: a stale row already makes the pane inert, which withholds the prompt.
- Tests in `terminal/attachments/tests.rs`, beside `a_voice_upload_shows_the_path_instead_of_answering_a_waiting_agent`:
  each of the three ended statuses, with a terminal that has seen no exit, types nothing and keeps the recording with
  its path and reason; once the row says idle, Send inserts the prompt without another upload; a new recording can start
  while the row still says exited. If a `Stopped` value is added, `voice/tests.rs` checks that it survives a round trip,
  and `version_one_descriptions_stay_readable` passes unchanged.

**PR 4, `/clear`**

- `run_slash` (`direct_agent/view.rs`) advances `voice_generation` where it dispatches the clear, after every local
  refusal. `uploaded` already compares that number, and a prompt that doesn't match stays in the box. Do not call
  `cancel_voice`, which would also stop an open recording.
- `voice_attach` takes the number only when the recorder has finished. Take it at Send instead: `Surface::guard` in
  `controller.rs` returns a `SubmitGuard` for both kinds of surface, and the chat view uses the one it is given, or a
  fresh one for the ten-minute automatic send.
- A clear that opens a new conversation detaches the view, and `stream_changed` then calls `cancel_voice`, which
  advances the same number (R-BWGME). For an upload already under way, neither the clear nor this reattach counts as
  leaving the view: the view is still shown, so the prompt goes into the box and not back to the bar. If
  `keep-dictated-speech` has come to use the number to decide that the user left, count clears and reattachments apart.
- Tests in `direct_agent/tests.rs`, beside `voice_loses_auto_send_when_the_view_is_hidden`: a clear during the upload
  leaves the preamble and the chip in the box and sends no prompt, both before and after the view attaches again; a
  clear that the app refuses changes nothing. In `session_pane/tests.rs`: a clear while the last audio drains sends
  nothing by itself, with the prompt in the box, or a kept recording if the view attached again first; a clear during a
  recording that opens a new conversation leaves a kept recording, whose Send then sends.

**PR 5, the microphone that doesn't close**

- `Capture::send` (`voice/controller.rs`) starts a ten-second `ticker::Deadline` when it stops a capture in
  `Phase::Listening`. Keep it in the capture's existing `wait_timeout`, so that it ends with the capture. Give
  `wait_deadline` the duration and what to do on expiry instead of copying it. A second Send doesn't restart it. Holding
  and releasing, the shortcut and the Send button all come through this function.
- On expiry, take the capture and use the existing `failed` path with the reason "The microphone didn't close in time,
  so nothing was sent. If your Mac still shows it in use, quit and reopen Farhelm." What was heard becomes a kept
  recording. If nothing was heard, the pill shows the reason. No new `Stopped` value: its names are a file format.
- Taking the capture drops its stream, so a late answer is ignored, the sandbox hold ends (R-AM9XZ) and the shortcut
  works again. Each recording has its own recorder thread, so a stuck one doesn't block the next. The recorder's own
  warning that macOS couldn't confirm the shutdown still arrives as a notice.
- Uncertain: nobody has seen macOS hang there. The test uses the fake recorder.
- Not built: a retry of the close, and a deadline for the automatic stop at ten minutes of audio, where the pill stays
  visible and Send starts the ten seconds.
- Tests in `session_pane/tests.rs`, with the fake `Mic`: after Send without an answer, ten seconds leave a kept
  recording with the reason, no upload and no hold on the sandbox; a new recording starts; a late answer changes
  nothing; an answer just before the deadline uploads as usual. `voice_send_cannot_extend_a_stalled_opening` still
  passes.

**PR 6, host text**

- `Status::label` (`voice/controller.rs`) becomes an optional `Line`: Farhelm's own words for System Default and
  Unavailable, a host sentence for a device name, and none before an input was tried.
- The picker (`voice/overlay.rs`) builds "Microphone: …" with `Line::followed_by`, shows it through `HoverHelp::line`,
  and takes its accessible name from `accessible_text`.
- Add `Notice::MicrophoneNotChanged` with the action's words and the reason as `HostText`. `picker_error` posts it, and
  `banner` in `main_view.rs` draws its sentence as it does for an interrupted upload (R-V5WP6). `Notice` derives `Hash`,
  which `HostText` has and `Line` lacks. The words and the look stay as they are (R-M97AP), and so does a screen-reader
  node for the text (R-R6TZG).
- `devices()` returns names as `HostText`, the menu rows' hover help becomes a sentence, and `settings/voice.rs` uses
  `SelectOption::sentence`. This is part of the outcome ("keep device names as host text", R-7KPFS). If the whole diff
  exceeds the size gate, block. Don't leave this part out to fit.
- Tests: with a Hebrew microphone name and a Hebrew refusal, the hover help and the banner are drawn as sentences whose
  host part is isolated, and their accessible text is unchanged.

## PR stack

| PR | Bookmark              | Finding                                                   | Size         | Rule files edited                                                                                                             |
| -- | --------------------- | --------------------------------------------------------- | ------------ | ----------------------------------------------------------------------------------------------------------------------------- |
| 1  | `01-undo-shortcut`    | `voice-shortcut-can-take-undo.md`                         | 8            | none                                                                                                                          |
| 2  | `02-refusal-message`  | `trailing-lone-modifier-chord-leaves-voice-error-pill.md` | 65           | `CONTRACT/voice-dictation.md`                                                                                                 |
| 3  | `03-ended-agent`      | `trailing-terminal-voice-fails-open-on-ended-status.md`   | 50           | `CONTRACT/voice-dictation.md`, `CONTRACT/agent-integration.md`, manifest of `crates/gui/farhelm-gui/src/terminal/CONTRACT.md` |
| 4  | `04-clear`            | `trailing-direct-agent-clear-allows-voice-autosubmit.md`  | 40           | `CONTRACT/voice-dictation.md`                                                                                                 |
| 5  | `05-microphone-close` | `voice-send-waits-forever-for-microphone.md`              | 60           | `CONTRACT/voice-dictation.md`, `crates/gui/farhelm-gui/src/voice/CONTRACT.md`                                                 |
| 6  | `06-host-text`        | `trailing-voice-host-text-drops-bidi-isolation.md`        | 90, gate 100 | manifest of `crates/gui/farhelm-gui/src/layers/CONTRACT.md`                                                                   |

PRs 2 to 5 also add the history entries named under "Must honor".

Dictation is still unreleased: its entry is the fragment `releasing/changelog.d/voice-dictation.md`. While that holds,
each PR edits that fragment instead of adding one (root `AGENTS.md`, "Changelog fragments"). PR 3 adds the ended agent
to its paragraph on automatic submission, PR 4 the clear, and PR 5 says what happens when the microphone doesn't close.
If dictation has shipped by then, each PR adds a `fixed` fragment.

## Dependencies

- `keep-dictated-speech.md`: it changes what every recording does after an interruption, in the same controller, upload
  and rules. PRs 3 and 5 hand their recordings to it, and the outcome of PR 5 asks for this order. That outcome also
  names `voice-blur-and-tab-switch-untested.md`, which `keep-dictated-speech` settles or leaves queued. It is not part
  of this plan.

Shared text or code only, with no order needed; whichever lands second keeps both changes:

- `files-arrive-whole.md`: `upload_input`, the refusal in `voice_attach`, and R-4MQ7F. It leaves R-D30DP alone.
- `bulk-actions-cover-what-you-see.md`: other sentences of R-4MQ7F.
- `chat-answers-match-the-screen.md` and other chat plans: `run_slash`. `direct-agent-codex.md`: R-27FD6.
- `held-keys-stay-put.md`: it cites R-6VHWT and works beside the same key handling in `actions.rs`.
- `screen-readers-hear-changes` (being planned): it makes the readiness line and the notice area announce themselves, in
  the same functions as PR 6. The new notice needs nothing special for that.
- `keyboards-type-their-letters` (being planned): shortcut faults on other keyboard layouts are its business.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/voice-stops-and-sends`: after claiming the plan, find its directory with
`cargo xtask records path plan/voice-stops-and-sends`, then invoke the `agent-resumeable` skill with that file's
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/voice-stops-and-sends/<nn>-<short-name>`. Never mark a
PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking a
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
`farhelm-plan-voice-stops-and-sends-watchdog.json` in the parent directory of the executing checkout, never in the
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

`keep-dictated-speech` adds two rules this plan refers to: "Keeping a recording" in `CONTRACT/voice-dictation.md` and
"The holder and its files" in `crates/gui/farhelm-gui/src/voice/CONTRACT.md`. This plan names them by title because
their IDs aren't on main when it is written. In the rule texts below, replace `R-<Keeping a recording>` with that rule's
ID. The maintainer approved the texts with the ID in that place.

### Must honor

- R-AM5N4, R-CTAZT (`CONTRACT/voice-dictation.md`): fixed shortcuts are refused, with the same validation on import.
- R-PPJJJ, R-EF4P7, R-2P4J5 and the rule "Keeping a recording" (same file): microphone choice, readiness, what discards
  and what keeps a recording.
- R-WJQ5D, R-QSGV2 and the rule "The holder and its files" (`crates/gui/farhelm-gui/src/voice/CONTRACT.md`): device
  names are external text, a chord goes to its usual recipient unless it cancelled a recording, and one holder owns the
  audio.
- R-07RYQ, R-N9C6S, R-95RYK, R-7KPFS, R-V21EK: host text is escaped, isolated and put beside Farhelm's words only in a
  host sentence.
- R-Y35VV, R-REG31, R-R3P45, R-X7RG1, R-174A5: what may take a key before the terminal, and Escape's order.
- R-K1MAG: a shell tab refuses dictation visibly.
- R-3N5WK, R-PR742: delivery reads the row's status, ignores the blocked mark, and that status can lag.
- R-QHC43, R-BWGME, R-P8XKC, R-F8PMQ, R-1S9PD, R-51AQN: `/clear` keeps chips and makes viewers attach again, a preamble
  is never a command, and the draft survives.
- R-TQJ0F, R-D864S, R-BP6YV, R-XQSR9 (`gui_api`, the helm's preferences and store): both platforms reserve the same
  shortcuts, a stored one that became reserved reads and exports as unset, and an import that holds one is refused.
- R-R6TZG: the new notice and the deadline's message reach assistive technology.
- R-06NS4: only an explicit choice about a microphone problem opens a microphone.
- R-AM9XZ: the sandbox hold ends with the recording.
- R-48FS7, R-M97AP, R-V5WP6, R-GP73S: the notice center owns notices, keeps their look, and draws host names as
  sentences.
- R-4K6V3, R-S6WTM, R-8MRC4: deadlines use the GUI's own ticker, with no thread and no system clock.
- R-0GZCQ: an error says what to do.
- R-SMCM7, R-4DGJ9: PRs 2 to 5 change rules the maintainer confirmed before. Each adds a dated entry to
  `spec-lore/HISTORY.md` with the rule IDs, the decision of 2026-12-24 and the triage outcome. PR 5 adds the one for
  R-22S1P to `spec-lore/crates/gui/farhelm-gui/src/voice/HISTORY.md`, and says that the ten seconds are the planner's
  choice.

### Must change

Except for R-6VHWT and R-4MQ7F, "current" is the text that `keep-dictated-speech` leaves, as its plan states it. Start
from the text on main, add only the change shown here, and keep other wording that plan chose. `enforced_by` gains each
new test. The outcomes of PRs 3 and 5 are `fix code` and name no rule. Their rule edits only record the behavior those
outcomes ask for, which the current texts contradict or leave out.

**R-6VHWT** (`CONTRACT/voice-dictation.md`), PR 2. Follows from the outcome.

- Current summary, the sentence that changes: "A chord or terminal grid press cancels the lone modifier gesture."
- Proposed summary: "On macOS hold Right Option by default to talk or tap to toggle in the focused live agent terminal
  or prompt editor outside IME composition. Ignore repeats. A chord or terminal grid press cancels the lone modifier
  gesture and clears any refusal or microphone error it left. Consume the key that cancels an active hold and its
  repeats in Farhelm. This takes precedence over ordinary Farhelm shortcuts and editing, after armed capture and
  Escape’s existing priorities (R-2P4J5). Mouse presses pass through. See detail for system and input method limits.
  Leave a prompt already being sent alone. Keep typing live in hands-free mode. Refuse shell tabs."
- Current detail: no text on this. The new paragraph follows the one that begins "If another key or a press on the
  terminal grid joins a lone modifier before release".
- Proposed new paragraph: "If that press was refused, or its microphone failed before any audio, clear the message as
  soon as the other key or press joins, since the user probably meant to type. Nothing was cancelled, so don't consume
  the key. A modifier pressed and released alone leaves the message up for its usual time."

**R-D30DP** (`CONTRACT/voice-dictation.md`), PR 3. Follows from the outcome. It is stricter: Farhelm types less by
itself.

- Current summary: "Type nothing for a reported Waiting status at delivery or after a switch, detach or inert state.
  Keep the recording at its session, where a new Send inserts the uploaded path without uploading again. Otherwise paste
  the preamble and shell-safe path into the live terminal it was sent to. Skip Enter for unknown status, or if from Send
  (or the automatic send's handoff) through upload any terminal input arrives, a focus-taking layer is open at any
  point, or marked text is present at either end or when the audio is handed over for upload. A missed permission prompt
  can still receive Enter."
- Proposed summary: "Type nothing for a reported Waiting or ended status at delivery or after a switch, detach or inert
  state. Keep the recording at its session, where a new Send inserts the uploaded path without uploading again.
  Otherwise paste the preamble and shell-safe path into the live terminal it was sent to. Skip Enter for unknown status,
  or if from Send (or the automatic send's handoff) through upload any terminal input arrives, a focus-taking layer is
  open at any point, or marked text is present at either end or when the audio is handed over for upload. A missed
  permission prompt can still receive Enter."
- Current detail, first paragraph: "When the upload succeeds, check the status the session row carries at delivery,
  ignoring the blocked mark (R-3N5WK). If the status reads Waiting, type nothing and keep the recording at its session,
  where a new Send inserts the uploaded path without uploading again. Do the same if the terminal detached, became inert
  or the user switched tabs or sessions during upload. Switching back does not restore permission to type. Only a new
  Send does."
- Proposed first paragraph: "When the upload succeeds, check the status the session row carries at delivery, ignoring
  the blocked mark (R-3N5WK). If the status reads Waiting or ended (exited, failed or interrupted), type nothing and
  keep the recording at its session, where a new Send inserts the uploaded path without uploading again. Do the same if
  the terminal detached, became inert or the user switched tabs or sessions during upload. Switching back does not
  restore permission to type. Only a new Send does. An ended status alone doesn't refuse a new recording, since the row
  can lag after a Restart."

**R-4MQ7F** (`CONTRACT/agent-integration.md`), PR 3. Aligns with R-D30DP. The summary stays.

- Current detail, one sentence: "When a voice upload finishes, a terminal agent reading waiting gets neither paste nor
  Enter, and one reading unknown gets no automatic Enter (R-D30DP)."
- Proposed: "When a voice upload finishes, a terminal agent reading waiting or ended gets neither paste nor Enter, and
  one reading unknown gets no automatic Enter (R-D30DP)."

**R-27FD6** (`CONTRACT/voice-dictation.md`), PR 4. Follows from the outcome. It is stricter: Farhelm sends less by
itself.

- Current summary, the sentence before the change: "Auto-send only into an otherwise empty draft on the same visible
  live surface with no history walk, other upload, permission request, waiting form (open or put away) or focus-taking
  layer."
- Proposed summary: "For a directly integrated agent, check the attachment limit before recording. Preserve drafts and
  IME composition. Attach the WAV as a removable chip. Insert the preamble literally even for a later Enter, except
  during composition (explain the omission). Auto-send only into an otherwise empty draft on the same visible live
  surface with no history walk, other upload, permission request, waiting form (open or put away) or focus-taking layer,
  and no `/clear` since Send. Bypass slash-command dispatch."
- Current detail: no text on this. The new sentences follow "Otherwise, while that surface is still shown, keep the
  prompt as a draft. If it is no longer shown when the upload ends, keep the recording for a new Send instead."
- Proposed new sentences: "A `/clear` that Farhelm runs between Send and delivery counts too, including while the
  microphone delivers its last audio. The prompt then waits in the draft, so that it doesn't open the new conversation
  by itself. A fresh conversation also makes the surface attach again. That stops a recording whose microphone is still
  open or closing and keeps it for a new Send (R-<Keeping a recording>), while an upload already under way still ends in
  the draft. A `/clear` that opens no new conversation leaves an open recording alone, with its ordinary Send. The
  ten-minute automatic send counts from its handoff."

**R-MC1DX** (`CONTRACT/voice-dictation.md`), PR 5. Follows from the outcome.

- Current summary: "Send closes the microphone and uploads a WAV as a session attachment. If the upload fails, keep the
  recording with the reason, Send to retry and Discard. At ten minutes of audio send automatically and tell the user.
  Never upload empty audio."
- Proposed summary: "Send closes the microphone and uploads a WAV as a session attachment. If a listening microphone
  doesn't close within ten seconds of Send, send nothing, keep the recording and say so (R-<Keeping a recording>). If
  the upload fails, keep the recording with the reason, Send to retry and Discard. At ten minutes of audio send
  automatically and tell the user. Never upload empty audio."
- Current detail: no text on this. The new sentences follow "On send, stop capture and remove the recording indicator
  immediately."
- Proposed new sentences: "If macOS hasn't closed a listening microphone ten seconds after Send, treat it as a
  microphone that failed: nothing is sent, anything heard is kept, and the user can record again. The last moment of
  speech may be missing (accepted). The automatic stop at ten minutes of audio has no such limit (known gap). Its
  controls stay, and Send there starts the ten seconds. Send during opening keeps the opening's limit (R-2P4J5)."

**R-22S1P** (`crates/gui/farhelm-gui/src/voice/CONTRACT.md`), PR 5. Follows from the outcome.

- Current summary: "Only the first nonempty PCM buffer signals readiness, even if silent. Publish RMS atomically without
  per-buffer redraws. Report input loss. Bound each opening (including live switches) with a ten-minute
  `ticker::Deadline` that survives Send during opening. On expiry stop, keep earlier audio, release `RecordingActivity`
  immediately and post a persistent, actionable `Notice::VoiceInputFailed` even in an inactive window. Cancellation or
  an interruption prevents a late grant, callback or chunk from starting, reviving or affecting capture; only
  cancellation discards the audio already received. Preserve shutdown warnings (R-2P4J5)."
- Proposed summary: "Only the first nonempty PCM buffer signals readiness, even if silent. Publish RMS atomically
  without per-buffer redraws. Report input loss. Bound each opening (including live switches) with a ten-minute
  `ticker::Deadline` that survives Send during opening. On expiry stop, keep earlier audio, release `RecordingActivity`
  immediately and post a persistent, actionable `Notice::VoiceInputFailed` even in an inactive window. Bound a Send from
  Listening with a ten-second one, whose expiry counts as input loss. Cancellation or an interruption prevents a late
  grant, callback or chunk from starting, reviving or affecting capture; only cancellation discards the audio already
  received. Preserve shutdown warnings (R-2P4J5)."
- Current detail: no text on this. The new sentences follow "Send during opening keeps the original deadline until
  completion or cancellation."
- Proposed new sentences: "Send from Listening starts a ten-second deadline for the recorder's final report, and a
  second Send doesn't restart it. On expiry, handle it as a failed input: keep what was heard with the reason and send
  nothing (R-MC1DX)."

**Manifests.** PR 3 adds `crates/farhelm-helm/src/session_list` to `wire_depends` in
`crates/gui/farhelm-gui/src/terminal/CONTRACT.md`, because delivery relies on what the row's status means (R-PR742). PR
6 adds R-07RYQ to `implements_rules` in `crates/gui/farhelm-gui/src/layers/CONTRACT.md`, because its notices draw host
text. The other modules already declare these parts and rules.

### Concerns

- R-3BX7G (supervisor wire): no. Uploads and prompts keep their form.
- R-6D400 (terminal and agent hosts): no.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): yes, small. Four shortcut values stop being valid. One saved earlier reads as unset, as
  existing code does for every newly reserved shortcut. PR 3 adds one reason name to the description of a kept
  recording, unless `keep-dictated-speech` already has one that fits. Its version stays. A build without the name logs
  the file and leaves it (the rule "The holder and its files"), and earlier descriptions stay readable. Contracts:
  `CONTRACT/durability-and-upgrades.md`, `CONTRACT/settings-and-preferences.md`, `CONTRACT/voice-dictation.md`,
  `crates/gui/farhelm-gui/src/voice/CONTRACT.md`.
- R-QMPWJ (older sessions): no.
- R-C5698 (installer, updater, uninstall): no.
- What an older or newer component sees: yes, the shortcut list and that one reason name. A newer helm refuses the four
  values from an older app or bundle with the usual reason.
- What survives a restart: no new state. A recording kept by PR 3 or PR 5 survives as `keep-dictated-speech` says.
- Installer, updater, Mac bundle or release site: no.
- Commands agents are taught, or what an agent sees in its terminal: no new text. An ended agent gets less.
- Outbound connection, credential, trust decision or destructive action: no. PRs 3 and 4 only withhold automatic input.
- A branch per harness or provider: no. The status `match` is over statuses, not harnesses.

## Release note

No release note needed.

## Decisions

### 2026-12-25: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-25 (claim ee68e1).
>
> ### What is done
>
> This plan makes dictation on a Mac do what the screen says when you press another key, press Send, clear the
> conversation, or your agent ends. It fixes six findings. On 2026-12-24 you decided on five of them; the sixth was
> recorded without asking you, because an existing rule already requires it. All six are built, tested and reviewed,
> each in its own draft pull request: [#6477](https://github.com/scode/farhelm/pull/6477/changes),
> [#6478](https://github.com/scode/farhelm/pull/6478/changes),
> [#6479](https://github.com/scode/farhelm/pull/6479/changes),
> [#6480](https://github.com/scode/farhelm/pull/6480/changes),
> [#6481](https://github.com/scode/farhelm/pull/6481/changes) and
> [#6482](https://github.com/scode/farhelm/pull/6482/changes).
>
> Five of them are finished as you decided. For example, a prompt you dictated is no longer typed at an agent that has
> ended, and a microphone that never closes no longer leaves you waiting without a word. Two things are left that this
> run may not settle by itself.
>
> ### Question 1: may the fix for microphone names be larger than its limit?
>
> The sixth fix ([#6482](https://github.com/scode/farhelm/pull/6482/changes)) is about a microphone name or an error
> message in Hebrew or Arabic. The finding said that such text could swap the order of Farhelm's own words around it in
> two places: the hover help of the microphone button, and the notice that the microphone couldn't be changed. The
> triage gave this fix a limit: if it goes over about 100 lines, it comes back to you. It doesn't say whether removed
> lines count. Earlier fixes mostly counted them, so I do too.
>
> - **Size.** It adds 112 lines and removes 63, so about 175 changed lines. 38 of the added lines are its test. Most of
>   the rest replaces plain text with the type Farhelm uses for text from outside, everywhere a microphone name is
>   shown.
> - **Benefit.** It is smaller than the finding suggested. In both places the name or the error stands at the end of an
>   English line. A code reviewer concluded, from how such text is laid out and without drawing it, that Farhelm's words
>   keep their order there even without the fix. So you probably won't see a difference today. What the fix does is
>   follow Farhelm's rule for all text from outside (R-N9C6S), so that a later change to these lines is less likely to
>   bring the problem in.
>
> The options:
>
> 1. **Accept it at this size** (recommended). It is built, its tests pass, and the reviews found no bug in it. It does
>    what the rule asks, and it makes the microphone button, its menu, the notice and Settings all treat text from
>    outside the same way.
> 2. **Drop it.** The next agent closes this one pull request and puts the finding back in the queue, or discards it if
>    you say so. The other five don't depend on it. The code then goes on breaking the rule in these places, probably
>    with no effect that you can see.
> 3. **Cut it down to the two places the finding names.** The microphone menu and Settings would stay as they were. That
>    saves about a fifth and leaves about 136 lines, still over the limit, and it leaves out part of what the triage
>    asked for.
>
> ### Question 2: how should the wording review be settled?
>
> Every plan that changes text a user sees gets one last review of that wording. The repository's rules allow only one
> reviewer for it, Gemini Neon through the Antigravity command line tool, and forbid a substitute. That tool is signed
> out on the machine this plan ran on, and signing in needs your account.
>
> The plan adds one message. It appears when you press Send and macOS hasn't closed the microphone ten seconds later:
> "The microphone didn't close in time, so nothing was sent. If your Mac still shows it in use, quit and reopen
> Farhelm." The recording is then kept at its session with a Send button, which the message itself doesn't say.
>
> An existing message, "Not sent because the agent ended.", now also appears when only the session's status says that
> the agent has ended. Right after a Restart that status can lag, so for a moment the message can be untrue: the new
> agent is already running. The recording is kept then too, and pressing Send again sends it.
>
> 1. **Run the review on a machine where Antigravity is signed in, and give its findings in the answer** (recommended).
>    The range is `a07501e4127184f0b73ccadb5b302f302a0f3f5d..a16cde84f64743d30f7c66932f2cd8b6e9237b54`. Earlier plans
>    that stopped for this reason were settled this way, on the machine of the agent that lands the plans. It needs
>    nothing from you while that machine is signed in, and one sign-in to Antigravity otherwise.
> 2. **Accept both messages as they are, for this plan only.** The next agent delivers without the review, and the
>    report says so. The risks are one clumsy sentence in a case that nobody has seen happen yet, and the untrue
>    sentence right after a Restart.
>
> If no machine is signed in and that can't change soon, take the second.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**Question 1, the fix for microphone names that is over its limit: the first option. Accept it at this size.** It is
built, tested and reviewed, and without it the code keeps breaking the rule for text from outside (R-N9C6S), as the
review finding said. Most of the extra lines are the same small replacement in each place that shows a microphone name.
Don't cut it down or split it. In the report, give its size against the limit, and say that users probably see no
difference today. A TODO entry records this call, so that the maintainer can revisit it.

**Question 2, the wording review: the first option. It is done, so nobody has to sign in for this plan, and nothing is
waived.** The landing monitor's machine is signed in to Antigravity. The monitor ran the review there as
`.agents/user-facing-text-review.md` requires: on `gemini-4-neon` at `high` effort, over the whole stack as pushed
(`a07501e4..a16cde84`, #6477, #6478, #6479, #6480, #6481, #6482). Its findings follow in full. Treat them like the
findings of a review you ran yourself: take what is right, keep the meaning, and say in the report which ones you took
and who ran the review.

- Don't run the review again, unless you change user-visible wording beyond these findings. If you have to and
  Antigravity is signed out where you are, block again and name the changed sentences.
- The first two findings are about one sentence that shows in two cases. If audio was heard, the recording is kept and
  the sentence should say so; if nothing was heard, there is nothing to send. Use two sentences only if the code can
  tell the cases apart where it writes the message. If it can't, use one that is true in both, for example: "The
  microphone didn't close in time, so nothing was sent. If your Mac still shows it in use, send any recording kept here
  first, then quit and reopen Farhelm."
- The third finding settles the message that could be untrue right after a Restart. Check that the new sentence is also
  true wherever else the same reason is shown, and test it there.
- The plan's Mac parts stay untried on a Mac. Say so in the report, as planned.
- Where a rule, a test, a changelog draft or a reference picture quotes a sentence you change, change it too. The rules'
  meaning stays as it is.
- Then rerun the tests that quote the messages and deliver.

### Findings

1. **Location**: `crates/gui/farhelm-gui/src/voice/controller.rs:1140` — Voice dictation -> Kept recording bar and
   off-screen kept-recording notice (when audio was heard)
   - **Before**:
     `"The microphone didn't close in time, so nothing was sent. If your Mac still shows it in use, quit and reopen Farhelm."`
   - **After**:
     `"The microphone didn't close in time, so nothing was sent. What was recorded so far is kept so you can send it. If your Mac still shows the microphone in use, send the recording first if you can, then quit and reopen Farhelm."`
   - **Why**: Surface accuracy and data-loss safety — when audio was heard, the current text omits that the partial
     recording is kept and advises quitting and reopening without suggesting sending first, which directly conflicts
     with the `"Not saved: it will be lost if Farhelm quits"` warning when disk saving failed (and leaves a stale bar
     after reopen even when saved); no spec rule quotes this string verbatim (`R-MC1DX`, `R-22S1P`).

2. **Location**: `crates/gui/farhelm-gui/src/voice/controller.rs:1140` — Voice dictation -> Recording error pill (when
   nothing was heard)
   - **Before**:
     `"The microphone didn't close in time, so nothing was sent. If your Mac still shows it in use, quit and reopen Farhelm."`
   - **After**:
     `"The microphone didn't close in time, so nothing was recorded or sent. If your Mac still shows it in use, quit and reopen Farhelm."`
   - **Why**: Surface accuracy and clarity — when no audio arrived, this message stands alone in the 8-second error pill
     with no kept recording, so saying nothing was recorded or sent makes it clear nothing is waiting to be sent and
     quitting is safe; no spec rule quotes this string verbatim (`R-MC1DX`, `R-22S1P`).

3. **Location**: `crates/gui/farhelm-gui/src/voice/files.rs:140` — Voice dictation -> Kept recording bar and off-screen
   kept-recording notice (`Undelivered::AgentEnded`)
   - **Before**: `"Not sent because the agent ended."`
   - **After**: `"Not sent because the session's status showed the agent had ended."`
   - **Why**: Surface accuracy — terminal delivery now produces this reason from the session's status alone, so flatly
     saying `"the agent ended"` is false right after a Restart when the new agent is already running while status lags;
     referring to the session's status stays true in both cases, uses settled vocabulary (`session`, `status`, `agent`),
     and fits beside `"Not sent because the agent was waiting for an answer."`; no spec rule quotes this string verbatim
     (`R-D30DP`).
