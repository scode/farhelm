# Keep dictated speech

NOTE: This is a plan for an unattended run, not a spec. The module spec tree wins over it, except where this file
carries a rule edit as an explicit step.

You are the executing agent. This file is your goal, and you have no other context from its planning. It schedules
triage outcomes recorded in `TRIAGE_OUTCOMES.md`, which the maintainer decided on 2026-12-24.

This plan starts only once `direct-agent-viewport-rendering.md` is on main: both change the chat view.

## Where to run, and how to resume

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace
containing your working directory. Confirm first that one of that checkout's remotes points at the repository (SSH and
HTTPS URLs both match). If none does, stop, write nothing, and say that the goal has to be started from a checkout of
the project. Project paths in this file are relative to the checkout's root.

Then follow `plans/.agents/executing.md`, "Executing one plan". The working log is `log.md` in the directory that
`cargo xtask records path plan/keep-dictated-speech` prints, once you hold the plan's claim. Invoke the
`agent-resumeable` skill with that file's path. If the log exists, read it and resume where it left off, checking it
against the version control state and the open `plan/keep-dictated-speech/` pull requests. If it does not exist, this is
a fresh start.

Before the first change, read what the "Executing triage outcomes" section of `review_feedback_queue/AGENTS.md` lists.
For each finding, read its ledger entry and its feedback file. The code has moved since the triage: confirm each problem
still exists before fixing it, and put a problem that is already gone in the report instead of inventing work.

## How to work

- The maintainer requires that no part of your own work goes to a weaker model or a lower effort than your own. Do not
  invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, stop it: this
  file is the maintainer's instruction to do so. Sub-agents at your own model and effort are fine, and worth considering
  where they finish the work sooner at the same quality. Agents that could conflict can work in separate worktrees or jj
  workspaces, and you merge the results. You own the stack and every pull request. Launch a model you cannot reach
  natively through `scode-harness-shellout`.
- The reviews this file and the plans flow require are not delegation of your work and are exempt from that rule: the
  review gate, the scope reassessment (at your own model and effort), and the sub-agents `plans/AGENTS.md`, "Sub-agents
  this file requires", lists, the spec-compliance review among them.
- Build a linear stack with the `jjstack` skill, on `main@origin` or on this plan's own open pull requests when
  resuming, never on another plan's. One draft pull request per triage outcome, as
  `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", requires, with the bookmarks given
  under "Pull requests". When a pull request turns out wrong, restructure it instead of stacking a correction on top.
  Never mark one ready, and never merge.
- Never edit anything under `plans/`. The plan's state moves only through the queue script.
- Log design decisions that could have gone another way in the working log as they happen, labelled DECISION.

### Resource watchdog

Right after the resume protocol and before any delegation, start the watchdog that ships with the `scode-build-goal`
skill: `scripts/watchdog` next to that skill's `SKILL.md`, with symlinks resolved. Follow the skill's "Resource
watchdog" item for arming, proving, acting on and stopping it. Write no watchdog of your own.

- Status file: `farhelm-plan-keep-dictated-speech-watchdog.json` in the parent directory of the executing checkout
  (`plans/.agents/outside-files.md`, "Files outside the repository").
- Watched paths: the checkout's root, the home directory, `/tmp`, the status file's directory, your scratch directory,
  and any build directory you later create on another filesystem. Interval 60 seconds, default alert levels.
- Run `watchdog check` before every launch of a delegate or a large build, and at natural boundaries. A shortage means:
  stop launching, free what this run owns, and resume once the check passes.

### Scope reassessment

Before you build something substantially different from the outline below (a new subsystem, persistent state or a
compatibility layer it does not name, or a second copy of an existing mechanism), have a fresh-context sub-agent review
the departure. Give it this file, the outcomes, the current diff, what you want to change and why, and the simpler
alternative you ruled out, with this charter:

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

Do the same when a component keeps needing corrections after repeated reviews, before another round of repairs.

### Review gate

Before you finish a pull request, one fresh-context agent reviews its changes. The maintainer requires Opus at high
effort for it. Give the reviewer the checkout's root, the commit range, the file its findings go to, this file's goal
and acceptance criteria, and this charter in full. When tests or fixtures changed, include the whole text of
`.agents/test-authoring.md`.

> Review the changes of one pull request in the range you are given. Look for general correctness (bugs, unhandled
> cases, broken invariants, behavior that departs from the goal's acceptance criteria), design (whether the shape of the
> change fits the codebase and the goal, and whether a simpler shape would do) and idiomatic code for the languages
> involved. For changed tests, also apply the checklist included in this prompt. Report findings to the named file, most
> severe first, each with the file, the quoted code, what is wrong and the smallest fix. Say so when you find nothing.
> Edit nothing and touch no version control state.

Address the findings before moving on. Then run the spec-compliance review on every pull request that needs one, as
`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, describe.

### When something is unclear

Nobody is watching this run. Never ask the maintainer anything in conversation: no question tool, no approval prompt, no
offer of more work, no turn that ends waiting for a reply. Decide a fork that stays within the agreed scope yourself and
log it. If a decision only the maintainer can make is missing (a real change of scope, a weakened guarantee, dropped
behavior, or a rule change that needs them and that this file does not list), finish what does not depend on it, then
block as `plans/.agents/executing.md`, "Executing one plan", step 10, describes. Things worth knowing and possible
follow-ups go in the report as statements.

## Goal

What you dictate is kept until it is delivered or you throw it away. A microphone that disconnects, an agent that exits
while you talk, a failed upload, switching sessions, quitting Farhelm or a crash no longer loses it. The recording waits
at its session, where you can send it, add to it or discard it. If its session is gone, you can send it to another one.
Farhelm never sends a kept recording by itself.

Until it is delivered, the recording is saved privately on your computer. The findings are
`lost-microphone-discards-dictation.md`, `dictation-lost-when-agent-exits.md`, `failed-voice-upload-loses-recording.md`
and `sent-dictation-lost-on-quick-switch.md`.

## Acceptance criteria

- When the microphone disconnects or reports a failure while recording, everything heard until then is kept, and the
  session offers Send, Continue and Discard with the reason. Choosing another microphone continues the same recording.
  (`lost-microphone-discards-dictation.md`)
- When the agent exits, is stopped or crashes while you talk, the microphone closes and the speech is kept. After a
  Restart you can send it. (`dictation-lost-when-agent-exits.md`)
- The same holds when you switch session or tab, the session or its host becomes unavailable, the host suspends, the
  window loses focus during a hold, the window is rebuilt, or opening a microphone times out after something was already
  recorded. (the decision's "Switching sessions while talking stops the microphone but keeps what you said")
- After quitting, a crash or a force-quit, everything up to about the last second is there. The next start offers it and
  sends nothing by itself. (the decision's "saved privately on your computer until it's delivered")
- When an upload fails, the recording stays, with the reason, Send to try again, and Discard. If the upload may have
  arrived after all, the text says that sending again may add a second copy. (`failed-voice-upload-loses-recording.md`)
- Pressing Send and switching away at once no longer loses the recording. It finishes uploading, and nothing is typed
  into a session you left. When you return, one Send puts the prompt in. (`sent-dictation-lost-on-quick-switch.md`)
- A kept recording whose bar isn't being drawn has a window notice that names the session. That includes another session
  or tab on screen, and a card (interrupted, unavailable, retired) in place of the agent. If the session no longer
  exists, the notice offers to send the recording to the open session, by name, or to discard it. (the decision, for the
  cases where its own session cannot show it or take it)
- Plain Escape and Cancel while recording, and Discard on a kept recording, delete it from memory and from disk. So does
  the one existing exception, the cancel gesture of a held modifier: pressing another key or the terminal grid before
  letting go (R-6VHWT). Nothing else does, except delivery. (the decision's "Only Escape, Cancel or Discard throws
  speech away")
- A kept recording holds no microphone and does not keep a sandbox awake. (R-AM9XZ)
- The files can be read only by the user. (the decision's "privately")

## Settled decisions

**Decided by the maintainer** (`TRIAGE_OUTCOMES.md`, 2026-12-24)

- To "What should happen to dictated speech when something interrupts it?" the maintainer chose "Keep it, even if you
  switch away or quit": "Only Escape, Cancel or Discard throws speech away. Switching sessions while talking stops the
  microphone but keeps what you said. The recording is saved privately on your computer until it's delivered, so
  quitting or a crash doesn't lose it."
- Lost microphone: "Keep what was recorded and offer Send". Agent exit: "Stop the microphone but keep the speech, to
  send after a restart". Quick switch: "A sent recording no longer depends on the view it came from". Upload: "Keep the
  recording until the host has it, with Retry and Discard".
- Every fix: "Covered by a test. The rule states the behavior."
- 2026-12-24, on the planning page: the kept-recording bar and the window notice are built as sketched there and
  described under "The planner's choices". The notice for a deleted session has no Dismiss, because it is the only way
  to reach that recording.
- 2026-12-24, on the planning page: pressing another key while holding to talk still cancels and discards the recording,
  as the screen says while the key is held.

This replaces the maintainer's choice of 2026-12-21 that a ten-minute timeout discards the recording. The limits on how
long a microphone may stay open for nothing, and on how long that keeps a sandbox awake, remain.

**Repository constraints**

- Quit does not wait for uploads (R-WP6AH), and state is saved as it changes, not at quit (R-PHJV3).
- Farhelm types nothing into a terminal the user left, or into an agent that waits for an answer (R-D30DP).
- No new start-up sweep or lock between processes (R-7NVTN). Leftover files are fine when a rare, explicit user action
  makes them (R-CH45P). A broken disk gets no recovery machinery (R-DCCV6).
- Attachments still go to the host through the helm (R-49MEY) and live there until the session is deleted (R-A24HN).
- A filtered, cut or failed session list never proves that a session is gone (R-YAEY1, R-CTQCG).
- Escape belongs to the terminal's program unless the user is dictating (R-Y35VV).
- Level updates cause no redraw per buffer (R-22S1P). Nothing may allocate or block in the audio callback.
- A stream that goes silent without reporting an error is not detected. The maintainer accepted that (R-AM9XZ).
- Tests never change environment variables of the test process.

**The planner's choices**

_Where recordings live_

- A `voice-recordings` folder in the desktop app's state directory, folder mode 0700, files 0600. That directory already
  holds the app's private state, and one app at a time uses it, so no lock is needed.
- Two files per recording, under a random ID: the raw samples (16 kHz mono 16-bit, no header), appended while recording,
  and a small versioned description (the full session ID, title, preamble, time, whether an upload was started, why it
  stopped, and the host path once uploaded). Raw samples have no header that a crash could leave wrong.
- New audio is handed over and written about every 100 ms. There is no forced disk sync, so a power loss may cost more
  than an app crash.
- Quit is treated like a crash. It stops the recorder as today and writes nothing extra.
- An interruption keeps the audio already handed over and drops the stream as a cancel does today. At most the last
  tenth of a second is lost, and nothing has to outlive the view to fetch it.
- No expiry, no total limit and no eviction. A recording is at most ten minutes, about 19 MB, exists only because the
  user made it, and stays visible until handled. An automatic limit would throw speech away, which the decision rules
  out.
- Uninstall leaves the folder as it leaves other state. Exported settings never include it.
- If the disk cannot take it, recording goes on in memory, and Farhelm says that it will be lost on quit.

_The bar_

- A kept recording shows a bar where the recording pill is, on its session's main surface. The bar takes no focus. Its
  first line says why the recording was kept. Its second line reads "Voice recording · 0:42 · Saved on this computer".
  With more than one, "Voice recording" becomes "1 of 3 recordings"; the oldest comes first.
- Its buttons are Discard, Mic (the microphone choice), Continue and Send. Discard and Send sit where the pill's Cancel
  and Send were. Discard acts at once, like Cancel. Its hover help stays "Discard this recording".
- The first line, by reason:
  - The microphone failed: the recorder's own message, such as "Microphone unavailable. Reconnect it or choose another
    input."
  - No microphone opened in ten minutes: "The microphone wasn't ready after 10 minutes."
  - Another session or tab was opened: "Recording stopped when you switched away."
  - The window lost focus during a hold: "Recording stopped when you left Farhelm."
  - The agent exited or was stopped: "Recording stopped because the agent ended."
  - The connection was lost, or a rebuild: "Recording stopped because the session disconnected."
  - The host suspended: "Recording stopped because the host was suspended."
  - Quit or crash while recording: "Farhelm closed while you were recording."
  - The upload was refused: "Couldn't upload the recording:" and the reason
  - The upload may have arrived: "The upload was cut off and may have arrived. Sending again may add a second copy."
  - Uploaded, but the user had left: "Not sent to the agent, because you switched away."
  - Uploaded, but the agent was waiting: "Not sent to the agent, because it was waiting for an answer."
- If the disk could not take the recording, the second line ends with "Not saved: it will be lost if Farhelm quits"
  instead of "Saved on this computer".
- While the agent is not running or the host is not connected, Send, Mic and Continue are disabled. Their hover help
  says what to do: "Restart the agent first" or "Wait for Farhelm to reconnect, or resume the host".
- Continue adds to the recording within its ten minutes; at the limit, Mic and Continue are absent. Choosing a
  microphone continues by itself only when a microphone problem stopped the recording, as today. Otherwise only Continue
  opens one. While it records again, the pill is back, and its Cancel or Escape discards the whole recording.
- While an upload runs, the bar says "Uploading the recording…" and has no buttons.
- Escape does nothing to a kept recording. The user is no longer dictating, and Escape must reach the agent.
- Starting a new dictation while one is kept makes a second recording.
- In the chat view, a kept recording does not count as the prompt editor holding something. A form still opens by
  itself, and another dictated prompt can still send itself.

_The window notice_

- It is shown for each kept recording whose bar isn't being drawn. While an upload runs, there is none.
- If the session exists: `Voice recording for "fix login" (0:42) is saved on this computer.` and then the bar's first
  line. Its buttons are Open session, Discard and Dismiss. Open session shows the session's main tab and is absent when
  that is already open, as with a suspended host's card.
- Dismiss hides it until the next start; it does not discard. The bar in the session stays.
- If the session is gone: `The session "fix login" is gone. Its voice recording (0:42) is still saved on this computer.`
  Its buttons are `Send to "docs cleanup"`, which names the open session, and Discard. It has no Dismiss, and it comes
  back if the user had dismissed the earlier notice, because nothing else shows the recording. With no session open, or
  one whose agent isn't running, the button reads "Send to the open session" and is disabled, with the hover help "Open
  a session with a running agent first".
- A session counts as gone only when `session::listing_proves_gone` says so. A session hidden by a filter or a list
  limit, or on a host that can't be reached, still exists.
- If the disk could not take the recording, both notices say "is not saved and will be lost if Farhelm quits" instead.

_When it counts as delivered_

- When the host has the file and the prompt has been put into the agent's terminal, or added to the session's draft in
  the chat view (during composition, only the file, R-27FD6). Then the local copy is deleted.
- If the upload finished but the prompt could not be typed, the recording stays with its host path. A later Send to the
  same session inserts the path without a second upload. Sending to another session uploads there.
- Every Send is a new Send for the rules on pressing Enter (R-D30DP) and on sending from the chat view (R-27FD6).

_What stays the same_

- The ten-minute audio limit still sends by itself, also for a continued recording (R-MC1DX).
- Something stopped before any sound arrived leaves nothing to keep, and is handled as today.

**Fallbacks**

- If the state directory gives no usable folder, keep recordings in memory only and show the same warning.
- If the bar does not fit a narrow pane, wrap its text and keep Send and Discard visible; drop the microphone choice
  first.
- If `direct_agent/view.rs` has changed shape, attach the bar wherever the recording status then sits.

## Implementation outline

**One owner for recordings.** Today `voice::controller::Controller` belongs to the UI session, `Capture.samples` lives
in it, and an uploading recording belongs to the terminal's or chat view's `Attachments` queue. Each goes away with a
view. Add one app-wide holder in `crates/gui/farhelm-gui/src/voice/`, a GPUI global that outlives views and connection
resets, as `Carried` for interrupted uploads already does (`terminal/attachments.rs`). It owns each recording's samples,
files and upload. The controller keeps what concerns the microphone (state, deadlines, guard, `RecordingActivity`) and
refers to its recording by ID. This is the only new subsystem. The four findings share one cause, and patching each
queue would need four copies of the same handover.

**Audio during recording.** The native recorder (`crates/farhelm-desktop/src/voice.rs`) hands over samples only at the
end, and drops them on an error. Let its worker loop, never the audio callback, pass on new samples about every 100 ms
as a new `VoiceEvent`, and pass on what it still holds before it reports `Finished` or `Failed`. The channel in
`voice::events()` becomes unbounded, since the ten-minute limit already bounds it. Handing a chunk to the holder
notifies no view.

**Disk.** `bootstrap::Host` gets the folder as an optional path; `crates/farhelm-desktop/src/lib.rs` fills it from its
state directory, and tests pass a temporary folder or none. Write off the main thread, one write at a time per
recording, with the private-file helpers of `crates/farhelm-common/src/files.rs` where they fit. Write the description
when the first audio arrives, before the samples, and replace it whole when it changes. Delete the samples first and the
description last, so that no crash leaves speech without a description. At start, offer each description that has
samples, drop an odd last byte, and log and leave anything else. A description that still says "recording" is one that a
quit or crash cut off.

**Interruptions.** Every caller of `controller::cancel`, `discard` and `cancel_target` that is not Escape, Cancel or the
cancel gesture moves to one "stop and keep" path: `session_pane.rs` (`sync`), `terminal/attached.rs`
(`leave_voice_target`), `direct_agent/view.rs` (`cancel_voice`), `session.rs` (`retire`), and in `controller.rs` `blur`,
`host_changed`, `failed` and `wait_deadline`. It drops the stream as `cancel` does now, releases the sandbox hold at
once, and records the reason in the holder. Late events of a dropped stream still do nothing. The separate paused state
goes away: a recording whose microphone failed is a kept one.

If the user had already pressed Send and then left the view, or the agent ended, the holder uploads what it has instead
of offering it. If the microphone itself failed or never opened after Send, or the connection was lost, the recording is
kept and offered like any other, and only the next Send counts (R-D30DP).

**Upload.** The holder starts and owns the upload task (`Transfers::upload_bytes`), so leaving a view does not abort it.
A reset of the helm connection still ends the upload (R-PFA82, R-6YTCT). The recording goes back to the bar with the
reason, and nothing retries it. The `Attachments` queue still gives it its place and counts it against the chat view's
limit, through a source that names the recording instead of holding its bytes. `hand_over` leaves recordings out of the
interrupted-upload notice. When the host confirms, the holder asks the view that sent it to insert the prompt. If that
view is gone, detached or was left, or a terminal's agent waits, it keeps the path and shows the bar. A chat view that
is still shown takes the prompt as a draft while its agent waits (R-27FD6).

**The surface.** `voice/overlay.rs` draws the bar with the pill's parts (`Controls`, `Picker`, `composer_room`). The bar
is looked up by session key, not by the surface that recorded, since a Restart, a reset or a card replaces that surface.
The notice is a new `Notice` variant in `notices.rs`, drawn in `main_view.rs`.

**Out of scope:** detecting a microphone that goes silent without an error, playing a recording back, listing old
recordings, recording while another session is shown, picking a session from a list (the open one is offered),
encrypting the files, and keeping chat drafts after a quit.

## Pull requests

The first PR carries the shared groundwork. Between PRs, an interruption that a later PR covers still behaves as today.

1. `plan/keep-dictated-speech/01-lost-microphone`: `fix(gui): keep dictated speech when the microphone fails`
   - Finding: `lost-microphone-discards-dictation.md`.
   - Adds the holder, the chunks from the recorder, the files, the offer at the next start, and the bar with Send,
     Continue and Discard, for a microphone that fails, or cannot be opened or replaced in time, and for quit and crash.
   - Rules: R-PPJJJ, R-2P4J5, R-EF4P7, R-E29QB, R-YC4WY, R-AM9XZ, R-Y35VV, R-X7RG1, R-B6QNX, R-DBDAA, R-R3P45, R-22S1P,
     R-EX0PX, R-06NS4, R-F8C4B, R-D30DP, R-TQH4R, a new product rule on kept recordings and two new rules on their
     files.
   - Tests: in `session_pane/tests.rs`, with the existing fake microphone, a failure after audio offers Send and the
     sent file holds that audio; another microphone continues it; Discard, and Escape while recording or continuing,
     remove the files; Escape leaves a kept recording alone; the sandbox hold ends; a form still opens beside a kept
     recording. Rewrite `voice_paused_audio_is_discarded_on_escape_blur_or_switch`, `voice_paused_retry_times_out` and
     `voice_live_switch_opening_times_out` for what this PR changes.
     `voice_retry_after_a_failed_send_watches_from_the_new_send` still holds, adapted to the bar: a microphone that
     fails after Send sends nothing until the next Send. In `voice/tests.rs`: files round-trip, modes, the order of
     writing and deleting, an odd byte, a failed write, and a start that offers and does not send. In the desktop crate:
     the recorder hands over the audio before an error.
   - Changelog fragment (`fixed`), ledger and queue bookkeeping.
2. `plan/keep-dictated-speech/02-agent-exits`: `fix(gui): keep dictated speech when its session is interrupted`
   - Finding: `dictation-lost-when-agent-exits.md`.
   - Moves every remaining interruption to "stop and keep", and adds the notice with Open session and Send to the open
     session.
   - Rules: R-2P4J5, R-PPJJJ, R-22S1P, the new product rule.
   - Tests: agent exit, then Restart and Send; the same for the chat view; switching session and tab while talking; host
     suspended (extends `voice_suspension_discards_recording`, renamed), with the notice beside the unavailable card;
     connection lost and window rebuilt, after which the recording is offered again; focus lost in a hold; a deleted
     session, whose notice has no Dismiss, then sending to the open one; a session hidden by a filter or by the list
     limit is not reported as gone; another key during a held modifier still discards; no kept recording is ever sent
     unasked; a stop before any audio keeps nothing.
   - Changelog: extends the fragment of PR 1. Ledger and queue bookkeeping. If these tests go through the real window
     and tab events, they settle the queued `voice-blur-and-tab-switch-untested.md`: remove that file and its index
     line.
3. `plan/keep-dictated-speech/03-failed-upload`: `fix(gui): keep a recording until its upload succeeds`
   - Finding: `failed-voice-upload-loses-recording.md`.
   - The holder owns the upload. A failure returns the recording to the bar. A stored host path is reused.
   - Rules: R-MC1DX, R-D30DP, R-DYVZK, R-EYM56, R-2N7QS, R-6YTCT, the new product rule.
   - Tests: in `terminal/attachments/tests.rs` and `direct_agent/tests.rs`, a refused upload, then Send again; an upload
     with unknown outcome warns of a second copy; a waiting agent leaves a recording that a later Send inserts without
     uploading again; the local files go only after the prompt is in; the attachment limit still counts it; a connection
     reset during the upload returns the recording to the bar and starts no second upload.
   - Changelog: extends the fragment. Ledger and queue bookkeeping.
4. `plan/keep-dictated-speech/04-quick-switch`: `fix(gui): deliver a sent recording after you switch away`
   - Finding: `sent-dictation-lost-on-quick-switch.md`.
   - A recording sent just before leaving uploads what was handed over, and waits at its session.
   - Rules: R-2P4J5, R-D30DP, R-27FD6, R-DYVZK.
   - Tests: Send, then switch before the recorder has finished, and during the upload, for a terminal and a chat
     session: it uploads once, types nothing anywhere, and one Send on return inserts the prompt; quitting during the
     upload offers it at the next start. Rewrite `voice_loses_auto_send_when_the_view_is_hidden`: a hidden chat view
     keeps the recording, and its draft stays untouched. `a_tab_switch_disarms_pending_voice_uploads` keeps passing.
   - Changelog: extends the fragment. Ledger and queue bookkeeping.

## Done

Every pull request listed above exists as an open draft, holds its ledger and queue bookkeeping, and has passed its
review gate, and the latest `## Decisions` entry in this file, if there is one, is satisfied. Delivering the report is
your closing step, not part of the goal. Merging is not your job.

## Spec compliance

The planning review checked this plan against the module spec tree. `plans/.agents/executing.md`, "Executing one plan",
steps 8 and 11, run the review again on the built work, and `.agents/spec-compliance-review.md`, "Repeating a review",
says when a pass has to be repeated. Each rule edit below belongs in the pull request named with it. A rule change that
needs the maintainer and is not listed here is a block. Verified local text and spec corrections do not restart ordinary
code review, scope reassessment or unaffected runtime checks.

Each pull request that settles or changes a rule below by the maintainer's decision also adds one dated entry to that
rule's `HISTORY.md` under `spec-lore/`: the rule IDs, what the maintainer decided and on which date, and the triage
outcome as the source. The date is 2026-12-24 unless this file gives another. Where the history already records a
confirmation or a choice this replaces, the entry says so (R-SMCM7, R-4DGJ9).

### Must honor

- R-6VHWT (`CONTRACT/voice-dictation.md`), R-QSGV2 (`crates/gui/farhelm-gui/src/voice/CONTRACT.md`): starting, and the
  "any other key" cancel gesture.
- R-CTAZT (`CONTRACT/voice-dictation.md`): the preamble and what an export holds.
- R-3N6VC, R-A24HN, R-49MEY, R-EDBS2, R-632BV, R-EH4TX, R-Z73JE, R-PRYFD (`CONTRACT/attachments.md`): where uploads go,
  visible failures, unknown outcomes, second copies and the 32-attachment limit.
- R-WP6AH, R-W5BYY (`CONTRACT/attachments.md`): Quit waits for no upload and interrupts it.
- R-REG31 (`CONTRACT/keyboard-focus.md`): the half-second Escape guard after cancelling dictation.
- R-GF2M4, R-1AA63, R-R6TZG (`CONTRACT/keyboard-focus.md`): the bar and the notice never take focus, and their text
  reaches assistive technology.
- R-RZCKS, R-B37QE, R-KNJ10 (`CONTRACT/session-identity.md`): a saved recording names its session by full ID, so it
  never reaches a same-numbered session on another or re-added host.
- R-YAEY1, R-CTQCG (`crates/farhelm-helm/src/ui_channel/CONTRACT.md`), R-83Z5B (`CONTRACT/session-list.md`): what proves
  that a session is gone.
- R-1S9PD (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`): uploads and chips share 32 places.
- R-PFA82, R-XC6EG (`crates/gui/farhelm-gui/src/store/CONTRACT.md`): a reset ends upload tasks and late completions;
  only the recording survives it.
- R-G9KB0 (`CONTRACT/helm-connection.md`), R-DT3YT (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`): `Send to "…"` and
  Discard act on the session and recording that were on screen when pressed.
- R-48FS7, R-M97AP (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`): the notice center posts and withdraws the notice,
  in an existing style.
- R-8MRC4, R-4K6V3, R-S6WTM (`crates/gui/INTERNALS.md`), R-TNE41, R-BEBA1 (`crates/gui/farhelm-gui/INTERNALS.md`): no
  system clock, thread or detached task in the GUI; how app-wide state is installed and read.
- R-2CQ24, R-GTD84 (`CONTRACT/security.md`), R-CC2S1 (`CONTRACT/durability-and-upgrades.md`): private files; exports
  leave recordings out.
- R-14JB5 (`CONTRACT/session-list.md`), R-N40W8 (approval keys): a kept recording is not active dictation.
- R-CZFGC, R-QHC43, R-P8XKC (direct agents): parked views, and a preamble is never run as a command.
- R-07RYQ (escaping external text): the display of session titles and device names in the bar and the notice.
- R-PHJV3 (`crates/gui/farhelm-gui/INTERNALS.md`): state is saved continuously, not left for quit.
- R-0GZCQ, R-DCCV6 (`CONTRACT/global.md`): actionable errors; no recovery machinery for a broken disk.
- R-7NVTN, R-CH45P, R-NVVVC (`INTERNALS.md`): no new sweep; user-made leftovers; quit path first.
- R-YRHPX, R-S2GM6 (`CONTRACT/install-local.md`): uninstall keeps user data.
- R-1CMFX, R-K703W (`crates/farhelm-desktop/INTERNALS.md`): native microphone code stays in the desktop crate; one
  resolved state directory.
- R-SMCM7, R-4DGJ9 (`INTERNALS.md`): reconciling a changed maintainer decision.

### Must change

- **R-PPJJJ** (`CONTRACT/voice-dictation.md`), PRs 1 and 2.
  - Current summary: "After a failed switch keep earlier segments for an explicit hands-free retry until cancellation,
    including loss of window activation. If a pause or an attempt to open a replacement lasts ten minutes, discard the
    saved audio with an error (R-2P4J5)."
  - Planned: "When a microphone fails, disconnects or can't be replaced, keep what was recorded (new rule on kept
    recordings). Choosing a microphone then continues it hands-free. An attempt to open one ends after ten minutes with
    an error and keeps earlier audio." The detail drops "Escape, losing window activation or losing the target discards
    the saved segments while paused", the pause's own limit and "A switch that times out never starts another pause".
    The detail's "show that recording is paused. Only an explicit input choice can resume that prompt hands-free."
    becomes "show it as a kept recording (new rule). Only choosing a microphone or pressing Continue resumes it,
    hands-free." Here and in R-2P4J5 and R-AM9XZ, `enforced_by` follows each test that PR 1 renames or replaces.
  - Follows from the settled decision.
- **R-2P4J5** (`CONTRACT/voice-dictation.md`), PRs 1, 2 and 4. Retitled "Stopping, keeping and discarding".
  - Current summary: "If the host suspends, discard the recording and say why. Cancel discards it too, as does plain
    Escape after keyboard capture, focus-taking layers and the half-second guard (also cancel any sidebar drag or Shift
    sweep). Losing the target, UI reset, displacement and quit discard it, as does window deactivation during a hold or
    while waiting to retry an input. After ten minutes opening any microphone (including a live switch) or paused
    waiting for a replacement, discard all segments, release the hold (R-AM9XZ) and show a persistent, actionable error
    even in an inactive window."
  - Planned: "Only Cancel, plain Escape while recording (after keyboard capture, focus-taking layers and the half-second
    guard; also cancel any sidebar drag or Shift sweep) and Discard throw speech away, with one exception, the cancel
    gesture of a held modifier (R-6VHWT). Everything else that ends a recording closes the microphone, releases the hold
    (R-AM9XZ) and keeps what was recorded: a suspended host, a lost target, a UI reset, displacement, quit, window
    deactivation during a hold, and ten minutes opening any microphone, which also shows a persistent, actionable error
    even in an inactive window." The first and last sentences stay. Each PR changes only the cases it moves. The detail
    changes with it, and adds that an interruption can lose about the last tenth of a second.
  - Follows from the settled decision.
- **New rule, in `CONTRACT/voice-dictation.md`**, PR 1, extended by PRs 2 and 3.
  - Planned summary: "A recording that was stopped but not delivered stays, across switching, quitting and crashes,
    until it is delivered (the host has the file, and it is in the agent's terminal or the session's chat draft) or the
    user discards it. Its session shows why it stopped, its length, Send, Continue and Discard. While that isn't shown,
    a window notice names it; if the session is gone, the notice offers to send it to the open session. A kept recording
    is never sent unasked; one that is recording again still sends itself at ten minutes (R-MC1DX). It is saved
    privately on this computer until then."
  - Planned detail: Escape leaves it alone; several per session, oldest first; Send needs a running agent; Continue
    counts against the same ten minutes; no expiry or total limit; quitting or a crash may lose about the last second
    and a power loss more (accepted); uninstall keeps it with other user data (R-S2GM6), and a settings export never
    includes it (R-GTD84); delivered means that the host has the file and the prompt is in the terminal or chat draft
    (during composition the file alone, R-27FD6); from then on the draft's own rules apply, so quitting can lose a draft
    (R-F8PMQ), while the file stays on the host (R-A24HN); a Send that is interrupted because the user left or the agent
    ended uploads what was recorded without another Send, but types nothing into a session the user left; if the disk
    can't take it, say that quitting loses it; dismissing the notice hides it until the next start and discards nothing;
    it can't be dismissed once the session is gone, since nothing else shows the recording; a session is gone only when
    a complete, unfiltered list lacks it (R-YAEY1, R-CTQCG).
  - Follows from the settled decision; the details the maintainer did not state are the planner's.
- **R-EF4P7** (`CONTRACT/voice-dictation.md`), PR 1.
  - Current detail: "plus Send and Cancel in hands-free mode".
  - Planned: adds "A kept recording takes the same place with its own controls (new rule), without taking focus."
  - Follows from the settled decision.
- **R-E29QB** (`CONTRACT/terminal-core.md`), PR 1.
  - Current summary: "no send button (the transient toggle-to-talk voice pill's Send control aside)".
  - Planned: "no send button (Send on the toggle-to-talk voice pill and on a kept recording aside)". The detail adds: "A
    kept recording's bar has a Send control too. It delivers the recording under the same rule."
  - Follows from the settled decision.
- **R-YC4WY** (`CONTRACT/direct-agents.md`), PR 1.
  - Current detail: "Attachments, uploads, a voice recording, marked text, a history walk and an open command menu all
    count as the editor holding something."
  - Planned: "Attachments, uploads, an open voice recording, marked text, a history walk and an open command menu all
    count as the editor holding something. A kept recording does not."
  - Follows from the settled decision.
- **R-MC1DX** (`CONTRACT/voice-dictation.md`), PR 3.
  - Current summary: "Send closes the microphone and uploads an in-memory WAV as a session attachment." Current detail:
    "The usual upload progress, failures, interruption notices and file lifetime apply (R-3N6VC, R-A24HN, R-FGZ0Q)."
  - Planned: "Send closes the microphone and uploads a WAV as a session attachment. If the upload fails, keep the
    recording with the reason, Send to retry and Discard." Detail: "The usual upload progress and file lifetime on the
    host apply (R-3N6VC, R-A24HN, R-FGZ0Q). A failed or interrupted upload keeps the recording instead of leaving a
    notice. When the outcome is unknown, say that sending again may add a second copy."
  - Follows from the settled decision.
- **R-D30DP** (`CONTRACT/voice-dictation.md`), PRs 1, 3 and 4.
  - Current summary: "Otherwise paste the preamble and shell-safe path into the original live terminal." Planned, PR 1:
    "into the live terminal it was sent to", since a kept recording can go to a restarted agent or another session.
  - Current summary: "from when Send stops capture (or automatic send hands off) through upload". Planned, PR 1: "from
    Send (or the automatic send's handoff) through upload". The detail adds that Send on a kept recording starts the
    same checks, which last until the path is inserted, also when that needs no second upload.
  - The detail on a microphone that fails after Send ("only the next Send counts, or the handoff if it reaches the
    ten-minute limit") stays.
  - Current summary: "Type nothing for a reported Waiting status at delivery or after a switch, detach or inert state.
    Show the uploaded path or report the interruption." Current detail: "type nothing and show the uploaded path in the
    attachment failure strip".
  - Planned: the first sentence stays; then "Keep the recording at its session, where a new Send inserts the uploaded
    path without uploading again." "Switching back does not restore permission to type" stays and gains "only a new Send
    does".
  - Follows from the settled decision.
- **R-27FD6** (`CONTRACT/voice-dictation.md`), PR 4.
  - Current detail: "Otherwise keep the prompt as a draft."
  - Planned: "Otherwise, while that surface is still shown, keep the prompt as a draft. If it is no longer shown when
    the upload ends, keep the recording for a new Send instead."
  - Follows from the settled decision.
- **R-DYVZK** (`CONTRACT/attachments.md`), PRs 3 and 4.
  - Current: "An upload cut off by leaving its session gets a notice that stays until dismissed, naming the file and,
    when a nonempty title is available, the session; one notice per interruption (details in detail)."
  - Planned: adds "A dictated recording is kept instead (R-MC1DX)."
  - Follows from the settled decision.
- **R-EYM56** (`CONTRACT/helm-connection.md`), PR 3.
  - Current: "A file transfer still in flight when the window resets is covered by the generic notice."
  - Planned: adds "A dictated recording is kept instead (R-MC1DX)."
  - Follows from the settled decision.
- **R-2N7QS** (`CONTRACT/helm-connection.md`), PR 3.
  - Current summary: "No action tracks its own fate across a reset, and there is no per-action report that an outcome is
    unknown." Current detail: "Beyond R-SWM7Z: the generic notice is the only report of what a break did to actions in
    flight."
  - Planned: the summary adds "One exception: a dictated recording is kept, and says when its upload may have arrived
    (R-MC1DX)." The detail adds the same exception.
  - Follows from the settled decision, which overrides the maintainer's choice of 2026-11-12 for recordings only.
- **R-6YTCT** (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`), PR 3.
  - Current: "A reset abandons the request of an upload it cut off, and nothing retries it".
  - Planned: summary and detail add "A dictated recording's upload is abandoned the same way, but its holder keeps the
    recording and no interruption notice is left (R-MC1DX)."
  - Follows from the settled decision.
- **R-TQH4R** (`CONTRACT/helm-connection.md`), PR 1.
  - Current: "A reset keeps the selected session by id if it still exists, and the app remembers the last terminal
    chosen in each session."
  - Planned: adds "Dictated recordings that were not delivered stay too (new rule)." R-KD04V stays true as written.
  - Follows from the settled decision.
- **R-AM9XZ** (`CONTRACT/environments-sandbox-sessions.md`), PR 1.
  - Current detail: "Opening the microphone, listening and waiting for a replacement input all block idle suspension."
    and "The desktop app cancels the recording after ten minutes opening a microphone (including during a live switch)
    or ten minutes paused waiting for a replacement input. This releases the hold and restarts the full idle interval
    (R-2P4J5)."
  - Planned: "Opening the microphone and listening block idle suspension. A kept recording does not." and "The desktop
    app stops the recording after ten minutes opening a microphone (including during a live switch) and keeps earlier
    audio. This releases the hold and restarts the full idle interval (R-2P4J5)."
  - Follows from the settled decision. The hold only gets shorter.
- **R-Y35VV** (`CONTRACT/keyboard-focus.md`), PR 1.
  - Current summary: "During opening, listening or a pending microphone retry, Escape cancels dictation and arms the
    half-second guard." Current detail: "While dictation is opening, listening or waiting for a replacement input
    (R-PPJJJ), plain Escape cancels dictation".
  - Planned: "During opening or listening, Escape cancels dictation and arms the half-second guard. A kept recording
    takes no keys." The detail matches.
  - Follows from the settled decision.
- **R-X7RG1** (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`), **R-B6QNX**
  (`crates/gui/farhelm-gui/src/focus/INTERNALS.md`) and **R-DBDAA**
  (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`), details, PR 1.
  - Current, in each: "(including a pending microphone retry)".
  - Planned: "(opening or listening)".
  - Follows from the settled decision and R-Y35VV.
- **R-R3P45** (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`), PR 1.
  - Current detail: "can take plain Escape while opening, listening or waiting for a replacement input (R-2P4J5)".
  - Planned: "can take plain Escape while opening or listening (R-2P4J5)".
  - Follows from the settled decision.
- **R-F8C4B** (`crates/gui/farhelm-gui/INTERNALS.md`), PR 1.
  - Planned: the owner table gains the row "Undelivered dictated recordings", `crates/gui/farhelm-gui/src/voice`.
  - Follows from the settled decision.
- **R-22S1P** (`crates/gui/farhelm-gui/src/voice/CONTRACT.md`), PRs 1 and 2.
  - Current: "Bound each opening (including live switches) and paused retry with a ten-minute `ticker::Deadline` that
    survives Send during opening. On expiry cancel, release `RecordingActivity` immediately and post a persistent,
    actionable `Notice::VoiceInputFailed` even in an inactive window. Cancellation discards all audio and prevents a
    late grant or callback from starting, reviving or affecting capture."
  - Planned: "Bound each opening (including live switches) with a ten-minute `ticker::Deadline` that survives Send
    during opening. On expiry stop, keep earlier audio, release `RecordingActivity` immediately and post a persistent,
    actionable `Notice::VoiceInputFailed` even in an inactive window. Cancellation or an interruption prevents a late
    grant, callback or chunk from starting, reviving or affecting capture; only cancellation discards the audio already
    received." The detail matches.
  - Follows from the settled decision.
- **R-EX0PX** (`crates/gui/farhelm-gui/src/voice/CONTRACT.md`), PR 1.
  - Current: "Frame mono 16 kHz signed 16-bit little-endian PCM in memory with a 44-byte WAV header." and "No local file
    is needed."
  - Planned: the first sentence stays. The second becomes "The kept copy on disk is the same samples without a header."
  - Follows from the settled decision.
- **New rule, in `crates/gui/farhelm-gui/src/voice/CONTRACT.md`**, PR 1.
  - Planned: "One app-wide holder owns undelivered recordings, their files and their uploads, and outlives views and
    connection resets. The host supplies the folder. Files are 0600 in a 0700 folder: a versioned description, written
    first and deleted last, and raw samples, appended off the main thread about every 100 ms. Quit writes nothing extra.
    Start reads them, deletes nothing and sends nothing."
  - The module's introduction and manifest summary follow. PR 1: a failed or late microphone keeps the audio. PR 2: so
    does a suspended host. PR 3: the holder owns a recording's upload and failure, and the attachment queue gives it its
    place and counts it.
  - Follows from the settled decision.
- **R-06NS4** (`crates/gui/farhelm-gui/src/voice/INTERNALS.md`), PR 1.
  - Current summary: "Quit cancels even pending opens without waiting."
  - Planned: "Quit stops even pending opens without waiting. Audio already saved is kept." In the detail, "Cancel
    capture explicitly on the quit path" becomes "Stop capture explicitly on the quit path, without discarding what was
    recorded (R-2P4J5)".
  - Follows from the settled decision.
- **New rule, in `crates/farhelm-desktop/CONTRACT.md`**, PR 1.
  - Planned: "The app keeps undelivered recordings in `voice-recordings` in its state directory and passes that folder
    to the GUI."
  - Follows from the settled decision.
- **Manifests**, in the PR that creates each edge.
  - The voice module: `implements` gains `attachments`, `implements_rules` gains R-TQH4R, R-EYM56, R-2CQ24 and R-B37QE,
    and `depends` gains `crates/farhelm-helm-client`.
  - `website/CONTRACT.md`, PR 1: the entry for `docs/how-it-works/security-model.md` gains the part `voice-dictation`.
    The page itself is not edited.
  - The new product rule's ID joins `implements_rules` of `crates/farhelm-desktop`, `crates/gui/farhelm-gui` and its
    `terminal`, `session_pane`, `direct_agent`, `layers` and `store` modules.
  - `layers` gains the voice module in `depends` if the notice uses a voice type. Neither the GUI nor the desktop crate
    depends on `crates/farhelm-common` today: add it to `Cargo.toml` and `depends` only where its file helpers are used.

### Concern answers

- R-3BX7G (wire): no. Uploads and the recording-activity message are unchanged.
- R-6D400 (running hosts): no.
- R-RDJKN (site and feedback): no.
- R-ZM4W8 (persisted state): yes. A new folder in the desktop app's state directory, with a versioned description. An
  older app ignores it; a newer one must still read it. Contracts: `CONTRACT/durability-and-upgrades.md`,
  `CONTRACT/settings-and-preferences.md`, `CONTRACT/helm-connection.md`, `crates/farhelm-desktop/CONTRACT.md`.
- R-QMPWJ (older sessions): no. A recording is delivered as an attachment, as today, to any session that can take one.
- R-C5698 (installer, updater, uninstall): no change to what they read or write. Uninstall already leaves state behind.
- What an older or newer component sees: yes, the new files; see R-ZM4W8.
- What survives a restart: yes, undelivered recordings survive a restart of the desktop app and a window reset; see
  R-ZM4W8.
- Installer, updater, bundle or release site: no.
- Commands agents are taught, or what an agent sees: no. The pasted prompt and path keep their form.
- Outbound connection, credential, trust decision or destructive action: yes. Speech is now stored on the user's
  computer until delivered, readable only by the user, and Discard deletes it. No new connection. Contracts:
  `CONTRACT/security.md`, `CONTRACT/voice-dictation.md`.
- A branch per harness or provider outside its place: no. The terminal and chat view differ as they do today.

### Routing

- `scripts/spec-for crates/gui/farhelm-gui/src/voice/controller.rs crates/gui/farhelm-gui/src/voice/mod.rs crates/gui/farhelm-gui/src/voice/overlay.rs`
- `scripts/spec-for crates/gui/farhelm-gui/src/terminal/attachments.rs crates/gui/farhelm-gui/src/terminal/attached.rs crates/gui/farhelm-gui/src/direct_agent/view.rs`
- `scripts/spec-for crates/gui/farhelm-gui/src/session_pane.rs crates/gui/farhelm-gui/src/session.rs crates/gui/farhelm-gui/src/bootstrap.rs crates/gui/farhelm-gui/src/notices.rs crates/gui/farhelm-gui/src/main_view.rs`
- `scripts/spec-for crates/farhelm-desktop/src/voice.rs crates/farhelm-desktop/src/lib.rs crates/farhelm-common/src/files.rs`
- `scripts/spec-for --part voice-dictation`
- `scripts/spec-for --part attachments`
- `scripts/spec-for --part keyboard-focus`
- `scripts/spec-for --part environments-sandbox-sessions`
- `scripts/spec-for --part notifications-notices`
- `scripts/spec-for --part direct-agents`
- `scripts/spec-for --part helm-connection`
- `scripts/spec-for --part terminal-core`
- `scripts/spec-for --part session-identity`
- `scripts/spec-for --part durability-and-upgrades`

## Release note

No release note needed.

## Decisions

### 2026-12-25: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-25 (claim e5111c).
>
> ### In short
>
> The work is finished: four draft pull requests, with passing tests and every other review done. One required step is
> left, the review of the new wording in the app. It has to run on Gemini 4 Neon through Antigravity, and Antigravity is
> signed out on the machine this plan ran on. The repository's rules allow no other model for it.
>
> ### What the plan is about
>
> When something interrupted a dictated prompt, Farhelm threw the recording away: the microphone failed, the agent
> exited, the host disconnected or was suspended, the upload failed, you switched to another session, or Farhelm quit.
> You decided during triage on 2026-12-24 that dictated speech is kept in all these cases. With this plan, the recording
> stays on the computer you dictated on. A bar in its session offers it, or a notice when that bar isn't on screen, and
> you can send it, continue it or discard it.
>
> ### The question
>
> How should the wording get its review? The options:
>
> 1. **The landing monitor runs the review on its own machine and puts the findings in the answer** (recommended). It
>    did this for earlier plans, because it is signed in there. The range is
>    `1a402be56e265c74ad0798a265ec33cce83dec99..8f3bdd0cb4d2359c11dbeee9b580f41ec62381af`. Nobody has to sign in and
>    nothing is waived. The cost is one more pass through the queue.
> 2. **Sign in to Antigravity on the machine that ran this plan, and send the plan back.** Start `agy` there without
>    arguments and follow the sign-in. Any executor can pick the plan up again, so each machine that runs one needs it.
>    Later plans that change app text then won't stop there for this reason.
> 3. **Judge the wording yourself, from the list below, and waive the review for this plan.** The risk is clumsy or
>    misleading wording around buttons that send or discard a recording. The review doesn't check whether recordings are
>    kept; the tests cover that. Name any change you want in your answer.
>
> ### The new wording
>
> "(reason)" and "(session)" are placeholders. The brackets around a time, as in "(0:42)", do appear on screen. Titles,
> times and counts vary.
>
> The bar's first line says why the recording is waiting. It is one of these, or the microphone's own error, or
> "Uploading the recording…":
>
> - "The microphone wasn't ready after 10 minutes."
> - "Recording stopped when you switched away."
> - "Recording stopped when you left Farhelm."
> - "Recording stopped because the agent ended."
> - "Recording stopped because the session disconnected."
> - "Recording stopped because the host was suspended."
> - "Farhelm closed while you were recording."
> - "Couldn't upload the recording: (reason)". When the recording may have arrived anyway, this follows: "It may have
>   arrived anyway. Sending again may add a second copy." The reason is an existing upload error, from the host or from
>   Farhelm, or one of two new ones: "Farhelm closed before it was sent." or "Farhelm disconnected before it was sent."
> - "The upload was cut off and may have arrived. Sending again may add a second copy."
> - "Not sent to the agent, because you switched away." The same sentence can end in "because it was waiting for an
>   answer", "because it ended", "because the session disconnected" or "because all attachment slots are in use".
>
> The bar's second line, for example: "Voice recording · 0:42 · Saved on this computer". With several recordings it
> starts with "1 of 2 recordings". It can say "Not saved: it will be lost if Farhelm quits" instead, and end with "· 1
> more uploading".
>
> The bar's buttons and their hover text:
>
> - "Send": "Send this recording as a voice prompt"
> - "Continue": "Record more and add it to this recording"
> - "Discard": "Discard this recording"
> - A microphone button, with the existing hover text "Choose microphone"
> - When a button can't work: "Restart the agent first" or "Wait for Farhelm to reconnect, or resume the host". On
>   Continue and the microphone button, also "Wait for the last recording to finish". In chat view, also "All 32
>   attachment slots are in use. Remove an attachment first.", which you see too when you start dictating with every
>   slot taken.
>
> The notice while the session exists:
>
> - "Voice recording for "fix login" (0:42) is saved on this computer.", followed by the bar's first line
> - "Open session", unless the agent's tab is already open: "Open the session this recording belongs to"
> - "Discard": "Discard this recording"
> - "Dismiss": "Hide this notice and keep the recording in its session"
>
> The notice once the session is gone:
>
> - "The session "fix login" is gone. Its voice recording (0:42) is still saved on this computer."
> - "Send to "(session)"": "Send to "(session)" as a voice prompt". When no session can take it, this is a disabled
>   "Send to the open session": "Open a session with a running agent first".
> - "Discard": "Discard this recording"
>
> In either notice, a recording that couldn't be saved "is not saved and will be lost if Farhelm quits."
>
> Other messages:
>
> - "The microphone wasn't ready after 10 minutes. What you had already recorded is kept in its session. Check
>   microphone access in macOS or choose another input."
> - "Farhelm couldn't delete a voice recording from this computer. It will be offered again the next time Farhelm
>   starts."
>
> ### Where the work stands
>
> - [#6180](https://github.com/scode/farhelm/pull/6180/changes): a lost microphone keeps the recording.
> - [#6187](https://github.com/scode/farhelm/pull/6187/changes): an agent that exits or a lost connection keeps it.
> - [#6217](https://github.com/scode/farhelm/pull/6217/changes): a failed upload keeps it.
> - [#6244](https://github.com/scode/farhelm/pull/6244/changes): a recording you sent still uploads after you switch
>   away, then waits in its session until you press Send again.
>
> After the review, the next executor applies its findings, updates the tests and pictures that quote the wording, and
> delivers. A draft of the report is in the plan's record (`plan/keep-dictated-speech`).

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

**The answer is the first option. The wording review is done, so nobody has to sign in for this plan, and nothing is
waived.** The landing monitor's machine is signed in to Antigravity. The monitor ran the review there as
`.agents/user-facing-text-review.md` requires: on `gemini-4-neon` at `high` effort, over the whole stack as pushed
(`1a402be5..8f3bdd0c`, #6180 to #6244). Its findings follow in full. Treat them like the findings of a review you ran
yourself: take what is right, keep the meaning, and say in the report which ones you took and who ran the review.

- Don't run the review again, unless you change user-visible wording beyond these findings. If you have to and
  Antigravity is signed out where you are, block again and name the changed sentences.
- Some findings need a little code beside the words, such as a tooltip or a count that depends on the bar's state. Take
  those where the reviewer's reading of the code is right and the change stays small. Give them the ordinary code
  review, and leave a larger one out with the reason in the report.
- Every text about an upload that may have gone through must keep saying that sending again may add a second copy. Check
  in the code that "on the host" is true of what may be duplicated before you write it.
- Where a rule, a test, a changelog draft or a reference picture quotes a sentence you change, change it too. The rules'
  meaning stays as it is.
- Then rerun the tests that quote the messages and deliver.

### Findings

1. **Location**: `crates/gui/farhelm-gui/src/voice/files.rs:109-112` — Kept voice recording bar (terminal and
   Antigravity (Farhelm)) and window notice (`Stopped::UploadUnclear`)
   - **Before**:
     `"Couldn't upload the recording: {reason} It may have arrived anyway. Sending again may add a second copy."`
   - **After**:
     `"Couldn't confirm the upload: {reason}{period_if_missing} The recording may already be on the host, so sending again may add a second copy."`
     (append `.` outside the isolated host-text span when `{reason}` does not end with `.`, `!`, or `?`)
   - **Why**: Composed-string hygiene and accuracy — most host/helm reasons (such as `HTTP 502 with no error details` or
     `Upload succeeded, but the server didn't return a file path`) omit a trailing period so they run straight into
     `It`, leading with `"Couldn't upload"` contradicts `Upload succeeded` and `"may have arrived anyway"`, and naming
     the host clarifies that only the uploaded file (not the agent prompt) may be duplicated.

2. **Location**: `crates/gui/farhelm-gui/src/voice/files.rs:113-114` — Kept voice recording bar and window notice
   (`Stopped::UploadUnknown`)
   - **Before**: `"The upload was cut off and may have arrived. Sending again may add a second copy."`
   - **After**:
     `"The upload was cut off, so the recording may already be on the host. Sending again may add a second copy."`
   - **Why**: Clarity and accuracy — an upload does not "arrive", and naming the host makes clear that only the file
     upload (not a prompt to the agent) may have gone through and be duplicated.

3. **Location**: `crates/gui/farhelm-gui/src/voice/files.rs:101-108` — Kept voice recording bar, bar tooltip/accessible
   label (`overlay.rs:456`), and window notice (`Stopped::UploadRefused`)
   - **Before**: `"Couldn't upload the recording: {reason}"` (composed directly with `" {detail}"` in `overlay.rs:456`
     and with `TransferError::NotSent`'s `"the request did not reach the helm: ..."` or `accepts_kept`'s
     `"Restart the agent first"`)
   - **After**: `"Couldn't upload the recording: {reason}{period_if_missing}"` (append `.` outside the isolated
     host-text span when `{reason}` does not end with `.`, `!`, or `?`, and avoid passing `accepts_kept` imperative
     button tooltips like `"Restart the agent first"` or `TransferError::NotSent`'s extra colon verbatim after
     `"Couldn't upload the recording: "`)
   - **Why**: Composed-string hygiene — reasons without terminal punctuation run directly into `Voice recording · …` in
     the hover tooltip and screen-reader status label, and `TransferError::NotSent` produces a double colon
     (`Couldn't upload the recording: the request did not reach the helm: …`).

4. **Location**: `crates/gui/farhelm-gui/src/voice/recordings.rs:38-40` — Kept voice recording bar and window notice for
   queued uploads interrupted before starting (`CLOSED_FIRST`, `DISCONNECTED_FIRST`)
   - **Before**: `"Farhelm closed before it was sent."` / `"Farhelm disconnected before it was sent."` (rendered as
     `"Couldn't upload the recording: Farhelm closed before it was sent."` /
     `"Couldn't upload the recording: Farhelm disconnected before it was sent."`)
   - **After**: `"Farhelm closed before the upload started."` / `"Farhelm disconnected before the upload started."`
   - **Why**: Clarity — the user already pressed Send, so `"before it was sent"` reads as contradictory and leaves
     unclear that nothing was uploaded yet (so sending again won't add a second copy).

5. **Location**: `crates/gui/farhelm-gui/src/voice/files.rs:115-127` — Kept voice recording bar and window notice
   (`Stopped::NotSent`)
   - **Before**:
     - `"Not sent to the agent, because you switched away."`
     - `"Not sent to the agent, because it was waiting for an answer."`
     - `"Not sent to the agent, because it ended."`
     - `"Not sent to the agent, because the session disconnected."`
     - `"Not sent to the agent, because all attachment slots are in use."`
   - **After**:
     - `"Not sent to the agent because you switched away."`
     - `"Not sent because the agent was waiting for an answer."`
     - `"Not sent because the agent ended."`
     - `"Not sent to the agent because the session disconnected."`
     - `"Not sent to the agent because all attachment slots are in use."`
   - **Why**: Natural phrasing and clarity — drops the stilted comma before `because` (inconsistent with
     `"Recording stopped because…"` right below) and removes the ambiguous `"it"` that follows `"Voice recording…"` in
     the window notice.

6. **Location**: `crates/gui/farhelm-gui/src/voice/overlay.rs:451-454` — Kept voice recording bar subtitle (`kept_bar`)
   - **Before**: `" · {kept.uploading} more uploading"` (shown unconditionally whenever `kept.uploading > 0`)
   - **After**: `" · {kept.uploading} more uploading"` only when `uploading` is `true` (`kept.reason.is_none()`); when
     `uploading` is `false`, `" · 1 other recording uploading"` (for `1`) or
     `" · {kept.uploading} other recordings uploading"` (for `> 1`)
   - **Why**: Surface/state accuracy — when the bar shows a waiting recording (not an uploading one),
     `"1 more uploading"` falsely implies the recording currently shown is uploading too.

7. **Location**: `crates/gui/farhelm-gui/src/voice/overlay.rs:536-542` and
   `crates/gui/farhelm-gui/src/voice/notice.rs:144` — `Discard` button tooltip on the kept voice recording bar and
   window notice
   - **Before**: `"Discard this recording"`
   - **After**: `"Delete this recording permanently"`
   - **Why**: Tooltip hygiene and data-loss clarity — avoids repeating the `Discard` button's own label and makes the
     irreversible consequence clear alongside `Dismiss` (`"Hide this notice and keep the recording in its session"`).

8. **Location**: `crates/gui/farhelm-gui/src/voice/overlay.rs:562-569` — `Send` button tooltip on the kept voice
   recording bar (`kept_bar`)
   - **Before**: `"Send this recording as a voice prompt"` (in all states, including `Stopped::UploadUnknown` and
     `Stopped::UploadUnclear`)
   - **After**: `"Send again (may add a second copy on the host)"` when `kept.reason` is
     `Some(Stopped::UploadUnknown | Stopped::UploadUnclear(_))`; keep `"Send this recording as a voice prompt"`
     otherwise
   - **Why**: Safety/clarity — in compact mode (`KEPT_TEXT_COMPACT`, 2 lines), a long `UploadUnclear` error can push the
     second-copy warning below the scroll fold, so repeating it on the `Send` button tooltip keeps the warning visible
     right where the user clicks.

9. **Location**: `crates/gui/farhelm-gui/src/voice/overlay.rs:547-550` and `608-617` — Microphone picker tooltip on the
   kept voice recording bar (`Picker::Kept`)
   - **Before**: `"Choose microphone"` (even when `kept.reason` is a microphone failure)
   - **After**: `"Choose a microphone and continue recording"` when `kept.reason` is `Some(reason)` with
     `reason.microphone()`; keep `"Choose microphone"` otherwise
   - **Why**: Action clarity — when a microphone problem stopped the recording (`R-PPJJJ`, `R-3J7J9`), picking a
     microphone immediately opens it and resumes recording hands-free, which `"Choose microphone"` does not tell the
     user.

10. **Location**: `crates/gui/farhelm-gui/src/voice/overlay.rs:497` — Disabled `Continue` and microphone picker tooltip
    on the kept voice recording bar (`kept_bar`)
    - **Before**: `"Wait for the last recording to finish"`
    - **After**: `"Wait for the previous recording to finish"`
    - **Why**: Clarity — `"the last recording"` can be misread as the final recording in a multi-recording queue rather
      than the recording that was just sent and is still draining.

11. **Location**: `crates/gui/farhelm-gui/src/voice/notice.rs:121-128` — Window notice when a recording's session is
    gone and has no title (`Place::Gone`, `self.title.is_none()`)
    - **Before**: `"The session is gone. Its voice recording ({length}) is still saved on this computer."` /
      `"The session is gone. Its voice recording ({length}) is not saved and will be lost if Farhelm quits."`
    - **After**:
      `"The session for a voice recording ({length}) is gone. The recording is still saved on this computer."` /
      `"The session for a voice recording ({length}) is gone. The recording is not saved and will be lost if Farhelm quits."`
      (keep `"The session \"{title}\" is gone. Its voice recording ({length}) …"` when `self.title` is `Some`)
    - **Why**: Clarity — without a session name, `"The session is gone."` reads as if the user's currently open session
      vanished.

12. **Location**: `crates/gui/farhelm-gui/src/voice/notice.rs:176-184` — `Send to` button label and tooltip on the
    gone-session window notice (`Place::Gone`, `send_to: Some(Destination { title, .. })`)
    - **Before**: `"Send to \"{title}\""` and `"Send to \"{title}\" as a voice prompt"` (even when `title` is empty)
    - **After**: When `title.raw().is_empty()`, use `"Send to the open session"` and
      `"Send to the open session as a voice prompt"`; keep the quoted form when `title` is nonempty
    - **Why**: Composed-string hygiene — `open_agent` does not filter out empty session titles, so an untitled open
      session renders empty quotes (`Send to ""`).
