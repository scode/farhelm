# Keep typed messages in the chat view

NOTE: This is a plan for an unattended run, not a spec. The module spec tree wins over it, except where this file
carries a rule edit as an explicit step.

You are the executing agent. This file is your goal, and you have no other context from its planning. It schedules
triage outcomes recorded in `TRIAGE_OUTCOMES.md`, which the maintainer decided on 2026-12-24.

This plan starts only once `chat-answers-match-the-screen.md` and `failed-restart-keeps-conversation.md` are on main:
the first changes the prompt history and its rule, and this one builds on blank entries being gone from it. The second
changes where a restart takes the old conversation from, and this one adds to what a restart carries.

## Where to run, and how to resume

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace
containing your working directory. Confirm first that one of that checkout's remotes points at the repository (SSH and
HTTPS URLs both match). If none does, stop, write nothing, and say that the goal has to be started from a checkout of
the project. Project paths in this file are relative to the checkout's root.

Then follow `plans/.agents/executing.md`, "Executing one plan". The working log is `log.md` in the directory that
`cargo xtask records path plan/keep-typed-messages` prints, once you hold the plan's claim. Invoke the
`agent-resumeable` skill with that file's path. If the log exists, read it and resume where it left off, checking it
against the version control state and the open `plan/keep-typed-messages/` pull requests. If it does not exist, this is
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

- Status file: `farhelm-plan-keep-typed-messages-watchdog.json` in the parent directory of the executing checkout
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

In Farhelm's own chat view, nothing the user typed and sent disappears without a word. When an agent exits, fails or is
restarted before reading some prompts, Up brings back the full text of each one that reached the host, also after
switching sessions or closing the app, until a `/clear` opens a fresh conversation. A prompt that never reached the host
is under Up while the app runs, unless its window has to reconnect to the helm. Farhelm says how many the agent never
read and whether files need adding again, and sends nothing again by itself. A long draft set aside while reusing an
older message is still under Up after a visit to another session.

Findings covered, by their headings in `TRIAGE_OUTCOMES.md`: `trailing-closed-run-discards-later-in-flight-prompts.md`,
`set-aside-draft-lost-on-session-switch.md`, `trailing-bind-run-clears-retracting-on-replacement.md`,
`trailing-multiple-before-clear-in-flight-dropped.md`, `restart-unwritten-prompt-unnamed.md` and
`trailing-reattach-snapshot-before-old-link-removed.md`. The first also delivers the `TODO.md` entry "Keep prompts an
Antigravity (Farhelm) agent never got, on the host".

## Acceptance criteria

- After an agent ends, fails to start or loses its session, and after a Restart, Up recalls the full text of every
  prompt that reached the host but the agent never got, one that arrived just after the agent ended and a launch's own
  first prompt included. This still works after switching sessions, closing the app or a supervisor restart, and when
  the agent's host went after its agent, as long as the supervisor keeps running until the Restart.
  (`trailing-closed-run-discards-later-in-flight-prompts.md` and the TODO entry)
- Each such prompt has a warning in the conversation that says how many files to add again, if any. When one ending or
  Restart reports several, one line gives the number of prompts and of files. (same)
- A prompt that never reached the host, because the run closed or the connection was down, goes to the prompt history as
  well, and the note counts it and its files. It survives switching sessions, but not closing the app or a reset of its
  window's connection to the helm (R-KD04V). (same)
- Prompts that were delivered, taken back, or discarded by `/clear` do not come back this way. A `/clear` that opens a
  fresh conversation also removes the undelivered prompts the old one held. One that only discards the queue, because
  the agent is busy, leaves them. Nothing is resent. (same)
- A draft set aside by a history walk, a draft cleared with Ctrl+C and a prompt handed back to the history are still
  under Up after switching to another session and back, while the app runs.
  (`set-aside-draft-lost-on-session-switch.md`)
- Pressing Escape to take back a waiting prompt just as the agent restarts leaves its text under Up, and the restart
  note counts it. (`trailing-bind-run-clears-retracting-on-replacement.md`)
- When several prompts were on their way at a `/clear` and the connection drops, every one whose fate the new snapshot
  does not show is under Up, and the note names the first and counts the others and their files.
  (`trailing-multiple-before-clear-in-flight-dropped.md`)
- Restarting before a sent prompt has been handed to the agent adds a warning that it may not have been delivered. This
  also holds when the agent's host is gone, and for a queued prompt released as the old run closes.
  (`restart-unwritten-prompt-unnamed.md`)
- A prompt sent or taken back while the same session is reattaching is either in the new snapshot or refused. It is
  never both shown as unsent and run, and a prompt taken back never vanishes.
  (`trailing-reattach-snapshot-before-old-link-removed.md`)
- A prompt that had only files has no text to recall, so it is not under Up (R-F8PMQ). Its warning or note still names
  or counts it and its files, and never offers Up for it. (all of them)

## Settled decisions

### The maintainer's decisions

- "Nothing typed or shown is lost silently" (2026-12-24): "Every message whose fate is unclear can be recalled with Up
  and is counted in the notice. Your unfinished draft survives switching sessions."
- On 2026-12-23, on prompts an exited agent never read: "Yes to getting the messages back. No to the limit because of
  the reasons we just discussed." The text is kept by the supervisor on the host, not in the open view.
- "After an agent exits and restarts, Up recalls the full text of every prompt it never read, also after switching
  sessions or closing the app. Farhelm says how many it never read and whether attachments need adding again, and
  resends nothing by itself."
- For the smaller findings: "Keep this history per session while the app runs"; "Put it in the history and mention it";
  "Keep and count every one"; "Warn that it may not have been delivered"; "Close the old connection before taking
  stock".
- Keeping unfinished drafts after the app closes was not chosen.
- 2026-12-24, on the planning page: a `/clear` also removes the messages the agent never read.
- 2026-12-24, on the planning page: a message that never reached the host is kept only while the app runs.
- "rare circumstances that are very high complexity burden to actually fix and that don't matter too much would be
  acceptable as exceptions." If a finding turns out that way, block and bring it back.

### Repository constraints

- Input is never resent (R-PXT0D, R-A70GF).
- The host's queue bounds, one queue update per change, and a warning per dropped prompt stay (R-ACCKR in
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`).
- A fresh conversation carries no old conversation text (R-BWGME, same file).
- Running agents saved by older versions stay adoptable, and golden files are never regenerated (R-AE47K). Stream events
  inside a checkpoint are its tolerant part (R-FTVTY).
- A new kind of stream message needs a protocol bump once the current version has shipped (R-GHG95, R-BHMV9). A bump is
  not a reason to choose another design (R-Y8JWQ).
- Never compare particular agents in shared code (`AGENTS.md`, "Code rules").

### The planner's choices

- The host keeps an undelivered prompt as an entry in the conversation's own saved transcript, not in a second store.
  The transcript is already checkpointed, sent to every viewer, carried by Restart and bounded, and it puts the prompt
  in its right place in time under Up.
- The entry is a new event, not an optional field on the ordinary notice. Every place that handles events then has to
  decide what to do with it, and the many existing notices stay as they are.
- A `/clear` that opens a fresh conversation takes the undelivered prompts the old one held with it. A recovery warning
  repeated in the fresh conversation keeps its words but no prompt text.
- A prompt that never reached the host is kept only while the app runs and its window's connection to the helm is not
  reset (R-KD04V). Accepted gap: closing the app or such a reset loses it.
- The app's per-session history has no entry limit, as the view's has none today. A limit would drop typed text without
  a word. It goes with the UI session, like the drafts.
- When the conversation is replayed by the agent after a Restart, undelivered prompts of earlier runs are put back too,
  since the replay cannot contain them. One whose text was sent again later is left out, judged by the conversation as
  it was before the replay.
- Host and app each count what they kept. When both have some, the user sees the host's line in the conversation and the
  app's note by the editor. Merging them would need the app to report its count to the host.
- "Handed to the agent" keeps its present meaning: the host has written the prompt to the agent's input (R-650Q4). A
  small prompt sitting unread in that pipe still counts as delivered.
- A very long conversation that drops its oldest part drops the entries in it, and a host that ended while no supervisor
  was reading it, as in a reboot, takes its entries along. So does a host that is already gone when the supervisor
  holding its entries for the next Restart stops (R-VVYHG, R-8D35C).

Agreed fallbacks:

- If an undelivered prompt's row was already trimmed, or its text does not fit one event, give the warning without text.
  The app then keeps its own copy, if it has one.
- If `direct-agent-codex.md` landed first, its queue and mid-turn additions use the same event, and the protocol version
  is bumped from whatever `main` has.

## Implementation outline

**Reattach.** `handle_attach` in `crates/farhelm-supervisor/src/service/handlers.rs` takes the snapshot before it holds
the `attachments` lock, while the old attachment can still deliver. Move `handle.attach()` under that lock: after the
entry is checked again and the non-displacing check, and before anyone is displaced. `route_input` delivers under the
same lock, so nothing can arrive between snapshot and takeover. A refused attach still leaves the current viewer
attached. The lock order, attachments then runtime state, already exists in `route_input` and `close_if`.

**History per session.** Move `DirectAgentView::cleared` into `drafts::PromptDrafts`
(`crates/gui/farhelm-gui/src/drafts.rs`), by session key, next to `sent`, reset with the UI session like the rest.
`history_entries`, `end_history_walk` and the hand-back paths read and write it there, with no copy in the view. The
notes themselves stay in the view, so parking works as now.

**Take-back and `/clear` cut-offs.** In `view.rs`, `bind_run` puts a pending retraction the new snapshot does not
account for in the history and the note, as it already does for in-flight prompts. `settle_cut_off` does the same for
every unaccounted prompt from before a `/clear`; `uncertain_before_clear` names the first and counts the rest.

**The undelivered-prompt event.** Add `DirectAgentOutput::PromptUndelivered` in
`crates/farhelm-proto/src/direct_agent.rs`, with the supervisor's sentence, the prompt's ID when it has one, and its
whole text when it fits (`fit_event` leaves the text out otherwise). In the supervisor it takes the place of today's
warning for a prompt in:

- `drop_queued` in `acp.rs`;
- `fail` and `on_end` in `acp.rs`, for a launch's first prompt not sent yet;
- `end_driver`, `lost` and `warn_about_lost_input` in `runtime.rs`;
- `on_input` in `runtime.rs`, for a viewer's prompt that arrives after the run ended, failed or lost its session, unless
  it is refused for its old attachment. The event takes the place of the refusal and is saved at once. Another agent's
  prompt is still refused to its sender;
- `restart_carry` in `service/core/direct_agents.rs`.

A message already released to the agent is known only by its kind, so its text comes from its `UserPrompt` row. Pair
before anything is removed: walk all prompt messages in the record, newest first, against those rows, newest first, and
give each lost message its own row's text, files and ID. `lost` takes the paired prompt, not only the kind.
`warn_about_lost_input` pairs against the replaced core's record and transcript, and `queued_prompts_missing_from`
returns the prompts rather than their number. `repeat_recovery_warnings` keeps plain sentences, as now, so nothing of an
old prompt reaches a fresh conversation.

One runtime function writes the summary, an ordinary warning, from the events it is given when there are several: in
`end_driver` after both the queue and the unwritten messages, for a step that fails a start or a clear, and for the list
`restart_carry` appends. The driver never counts. Prompts the host discards one by one, and one that arrives after the
end, get no summary.

**One list for Restart.** `CarriedRun::queued`, `KnownRun::queued` and `SharedState::dropped_queue` become one list of
undelivered-prompt events, built by one `Core` helper from the queue. `retire`, which drops the transcript, and
`known_run` first add the undelivered-prompt events already in it, one set aside during a replay included.
`restart_carry` appends the list after the separator and skips an entry whose event the carried transcript already
holds. This covers an agent that exited, reported its prompts, and then lost its host.

**Replay.** `Rehydrate::Done` gives back the current run's warnings, now with these events among them, and the earlier
runs' undelivered prompts from the set-aside transcript. `retire` leaves out resent prompts by the same filter. The
discard by `/clear` does not use this event.

**The app.** `Transcript` draws the event as a warning, `prompts()` yields its text unless a `UserPrompt` row of the
same ID is there (or, without an ID, one of the same text before it), and `has_prompt` matches its ID. An app-side
history entry for a prompt keeps the prompt's ID. When the transcript shows that ID as undelivered with its text, remove
the entry from the per-session history rather than hiding it at each draw, so that each prompt is listed once and a
later `/clear` or trim does not bring it back. When the event has no text, the app keeps its own copy, and one still on
its way goes to the history. `drop_unsendable` no longer discards: in-flight prompts, one waiting to be put back and a
pending take-back go to the per-session history. `Unsent::Dropped` and its "were lost" wording give way to a note that
holds those prompts and joins the count of the note before it. A prompt leaves the note for good once the transcript
shows it as undelivered, and the note goes when none are left. On a closed surface the notes count the files but still
offer neither Up nor adding them (R-A70GF); after the Restart the count and Up are there.

**Prompts not handed over at Restart.** The same `Core` helper also puts the prompts not known to be written in the
list, ahead of the queue, as "may not have been delivered". `carried_run` reads it after the close, together with the
transcript, so a prompt released into the closing run is included.

New persistent state: one event kind in the saved transcript, needed because the decision wants the text to outlive the
app. No new checkpoint format, as the transcript's events are tolerant parts.

Out of scope: drafts after the app closes, a failed Restart keeping the old conversation (its own plan), and the missing
warning when a session reopened after a failed Delete or Restart adopts its host again.

## Pull requests

1. **`plan/keep-typed-messages/01-snapshot-after-takeover`**:
   `fix(supervisor): take the chat snapshot after stopping the old link`
   - Finding: `trailing-reattach-snapshot-before-old-link-removed.md`.
   - Rules: R-ZE9PQ.
   - Tests: with a second attach held at the takeover, a prompt and a retraction sent on the old attachment are either
     in the snapshot the new one gets or refused. A refused attach leaves the old viewer attached and able to send.
2. **`plan/keep-typed-messages/02-history-per-session`**: `fix(gui): keep the prompt history when switching sessions`
   - Finding: `set-aside-draft-lost-on-session-switch.md`.
   - Rules: R-F8PMQ and R-CZFGC.
   - Tests: a draft set aside by sending a recalled message is under Up after the view is dropped and made again, with
     its command record. The same for a Ctrl+C-cleared draft. Another session does not see it, a new UI session finds
     nothing, and nothing is dropped however many or long the entries are.
3. **`plan/keep-typed-messages/03-take-back-during-restart`**:
   `fix(gui): keep a taken-back prompt when the agent restarts`
   - Finding: `trailing-bind-run-clears-retracting-on-replacement.md`.
   - Rules: R-A70GF and R-DBDAA.
   - Tests: Escape, then a snapshot of another run showing the prompt nowhere: it is under Up and in the note, with its
     file count. A snapshot that shows its ID adds nothing.
4. **`plan/keep-typed-messages/04-keep-prompts-around-clear`**:
   `fix(gui): keep every prompt whose fate a /clear left open`
   - Finding: `trailing-multiple-before-clear-in-flight-dropped.md`.
   - Rules: R-A70GF, R-ATSYP and R-QHC43.
   - Tests: three prompts on their way, `/clear`, a reconnect whose snapshot shows one of them: the other two are under
     Up, the note names the first and counts one more and its files, and the editor stays empty. Update
     `clear_leaves_a_missing_send_out_of_an_empty_editor` and
     `an_uncertain_send_stays_visible_beside_an_upload_failure`.
5. **`plan/keep-typed-messages/05-host-keeps-unread-prompts`**: `fix: bring back prompts an agent never read`
   - Finding: `trailing-closed-run-discards-later-in-flight-prompts.md`. Removes the "Keep prompts an Antigravity
     (Farhelm) agent never got, on the host" entry from `TODO.md`. Also removes the queued finding
     `trailing-closed-run-cutoff-retraction-maybe-sent.md` if its case is gone once closed runs keep such prompts, and
     narrows it otherwise.
   - The event, the pairing, the summary, the one list with the queue and the reported prompts, and the app's side.
   - Rules: R-A70GF, R-F20D9, R-DBDAA, R-CZFGC, R-ACCKR, R-HCKBW, R-650Q4, R-BQ832, R-KTME5, R-QEZRK, R-MG4R6, R-6A50T,
     R-ATSYP and R-TK73X. Bumps `PROTOCOL_VERSION`. A test cited in a rule and renamed here changes in that citation
     too, R-0HQSX's among them.
   - Tests, supervisor: three held prompts and one released but unwritten when the agent exits give four events with
     whole texts and one summary with the file count. They survive a checkpoint and a re-adoption, a Restart, a Restart
     after the host went too, and a Restart whose conversation the agent replays, where one sent again later is left
     out. With two unwritten prompts and the first discarded while the second is outstanding, each event has its own
     text. A viewer's prompt that arrives after the exit gives one event with its whole text and no refusal. A failed
     start gives its launch's first prompt. A `/clear` discard and a retraction give none, and a `/clear` that finishes
     after a lost connection repeats the warning without any prompt text. An older checkpoint is adopted as before.
   - Tests, app: Up lists the texts from a fresh view on a fresh snapshot, once each. In-flight prompts at a close are
     under Up after a session switch and are counted; an event that then names one of them takes it out of the note and
     leaves it once under Up, and a `/clear` that opens a fresh conversation then leaves it nowhere under Up. An event
     without text leaves the app's copy there. The tests that pin the old loss change with the rule, among them
     `the_agent_ending_drops_the_queue_and_counts_the_lost_prompts`,
     `the_count_of_lost_prompts_leaves_out_one_in_the_prompt_history`,
     `a_failed_setup_replaces_the_editor_and_drops_the_waiting_prompts`,
     `a_new_dropped_prompt_warning_takes_precedence_over_the_history_count` and
     `a_lost_connection_drops_a_prompt_on_its_way_instead_of_handing_it_back`.
   - Test, end to end: kill an agent with prompts waiting, restart the session and find each text in a new viewer's
     snapshot.
6. **`plan/keep-typed-messages/06-warn-unwritten-at-restart`**:
   `fix(supervisor): warn of prompts a restart may have cut off`
   - Finding: `restart-unwritten-prompt-unnamed.md`. Also removes the queued finding
     `prompt-released-as-restart-closes-shown-sent.md`, which this covers.
   - Adds the unwritten prompts to the list.
   - Rules: R-ACCKR, R-BQ832, R-KTME5, R-TK73X and R-ATSYP.
   - Tests: a prompt whose bytes the host has not reported written is warned about after Restart, once under Up. One
     known to be written is not. The same with the host gone, where the text comes from the event. A queued prompt
     released after the close is warned about. An exit that already warned is not repeated by the Restart.

All six are `fix` and each carries its own changelog fragment. PR 5's says that closing the app keeps what the host had,
not a message that never reached it.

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

- R-PXT0D, `crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`: input is never resent.
- R-CQ5K5: one viewer client per session, taken over atomically.
- R-PS4ZX, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`: transcript and event bounds.
- R-BWGME, same file: what `/clear` discards, and that a fresh conversation carries no old conversation text.
- R-D4659, same file: another agent's prompt to an ended run is refused to its sender.
- R-AE47K, same file, R-FTVTY and R-05KGH, `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`: old checkpoints
  stay readable, events in them are tolerant parts, and viewers stay consistent.
- R-7KWMV, `crates/farhelm-proto/src/direct_agent/CONTRACT.md`: size bounds. R-BXCXR,
  `crates/farhelm-proto/src/direct_agent/INTERNALS.md`: one sample per message variant.
- R-GHG95, R-BHMV9 and R-62WE3, `crates/farhelm-proto/CONTRACT.md`: when the protocol version changes.
- R-8D35C, `CONTRACT/durability-and-upgrades.md`: what a reboot loses. R-VVYHG and R-0HQSX, `CONTRACT/direct-agents.md`:
  the transcript goes with its host, and what an ended session shows.
- R-KD04V, `CONTRACT/helm-connection.md`, and R-PFA82, `crates/gui/farhelm-gui/src/store/CONTRACT.md`: what goes with
  the UI session. R-J76YW, same `store` CONTRACT: drafts do not survive a reset, and the history moves in beside them.
- R-P62NG, `CONTRACT/session-creation.md`: a Restart never sends a launch's first prompt again.
- R-1S9PD, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`: the history keeps text only, and the note counts the
  files.
- R-51AQN and R-P8XKC, same module: a recalled undelivered prompt is a submitted prompt, so one reading `/clear` goes to
  the agent and never runs Farhelm's. A set-aside or cleared draft keeps its own command record in `drafts.rs`.
- R-67S0N, same module: the event's words are drawn as host text.

### Must change

Every edit follows from the settled decisions and choices above. The current texts are from before
`chat-answers-match-the-screen.md` and `failed-restart-keeps-conversation.md`, which change other sentences of R-F8PMQ,
R-A70GF, R-QHC43, R-HCKBW, R-BQ832 and R-KTME5: read them again and keep what those plans added.

- **R-ZE9PQ**, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (PR 1).
  - Current: "The snapshot and the live events after it are taken together, so nothing falls between them."
  - Planned, added after it: "The snapshot is taken in the same hold of the attachments lock that ends the attachment it
    replaces (R-HCKBW), so input sent on that attachment is either in the snapshot or never reaches the agent. The
    desktop app relies on this to tell which prompts were not sent
    (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, R-A70GF)."
- **R-F8PMQ**, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (PR 2).
  - Current: "leaving a walk without restoring it saves a non-empty set-aside draft to the view's prompt history
    (detail)."
  - Planned, in the summary: "leaving a walk without restoring it saves a non-empty set-aside draft to the session's
    prompt history, which is kept for the UI session too (detail)."
  - Current: "appends a non-empty set-aside draft to the view's in-memory prompt history (not `drafts::PromptDrafts`,
    matching a draft cleared with Ctrl+C)"
  - Planned: "appends a non-empty set-aside draft to the session's prompt history, which `drafts::PromptDrafts` keeps
    for the UI session with drafts cleared with Ctrl+C and prompts handed back,"
- **R-CZFGC**, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (PR 2; PR 5 removes "dropped, ").
  - Current: "parking the set while submitted work or a note naming prompts only it holds remains (a closed run's note
    until the user returns)."
  - Planned, in the summary: "parking the set while submitted work or a note naming or counting prompts the user has yet
    to deal with remains (a closed run's note until the user returns)."
  - Current: "or a note naming a prompt whose only copy it holds: one it dropped, could not vouch for, or handed back to
    its own prompt history rather than the editor (R-A70GF, R-ATSYP)."
  - Planned: "or a note naming or counting a prompt the user has yet to deal with: one it dropped, could not vouch for,
    or put in the session's prompt history rather than the editor (R-A70GF, R-ATSYP). The history outlives the surface
    (R-F8PMQ); the note does not."
- **R-A70GF**, same file (PR 3).
  - Current: "The note says that the agent restarted before confirming it, names the first such prompt and counts the
    others, and all of them go to the prompt history."
  - Planned, added after it: "A prompt whose take-back that reattach cut off is one of them, unless the replacement's
    snapshot shows it."
- **R-DBDAA**, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (PR 3).
  - Current: "and only then does it come back into the editor."
  - Planned: "and only then does it come back into the editor. If another run has replaced the one it was sent to, it
    goes to the prompt history instead (R-A70GF)."
- **R-A70GF**, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (PR 4).
  - Current: "When neither sent nor held in the snapshot, name it in the uncertainty note even for an empty editor and
    leave the draft alone."
  - Planned: "Each one neither sent nor held in the snapshot goes to the prompt history. The uncertainty note names the
    first and counts the others and the files to add again, even for an empty editor, and the draft is left alone."
- **R-A70GF**, same file (PR 5), its summary.
  - Current: "only an answer or row naming it shows that it arrived."
  - Planned: "only an answer or row naming it settles it (an undelivered-prompt row means the host keeps it, R-ACCKR)."
  - Current: "new runs and closed sessions drop it with a note naming the first and counting the rest."
  - Planned: "new runs and closed sessions send it to the prompt history with a note naming the first and counting the
    rest."
  - Current: "omitting Up while closed, unless a closed run's dropped-prompt warning takes precedence)."
  - Planned: "omitting Up while closed; a closed run's note takes that count into its own)."
- **R-A70GF**, same file (PR 5), its detail.
  - Current: "or a refusal naming it (it was not taken)."
  - Planned: "a refusal naming it (it was not taken), or an undelivered-prompt event naming it (the run had already
    ended, and the host keeps it, R-ACCKR)."
  - Current: "held if the snapshot's queue does; the rest are unsent,"
  - Planned: "held if the snapshot's queue does, and undelivered but kept by the host if the transcript has an
    undelivered-prompt event with its ID (R-ACCKR), which the app neither puts back in the editor nor counts; the rest
    are unsent,"
  - Current: "except that a note quoting a prompt leaves that out on a closed surface, which takes no files (R-1S9PD)."
  - Planned: "and on a closed surface, which takes no files (R-1S9PD), it gives that number without asking to add them
    again."
  - Current: "Any other is named, or, when the run is closed, named as dropped."
  - Planned: "Any other is named and kept in the prompt history, whether or not the run is closed."
  - Current: "which accounts for each that is only in the prompt history, except when their own run closes, where the
    note speaks only for the prompts lost with it (below)."
  - Planned: "which accounts for each that is only in the prompt history."
  - Current: "so its cut-off take-back is always named, or named as dropped on a closed run, even if the queue still
    lists it."
  - Planned: "so its cut-off take-back is always named, even if the queue still lists it."
  - Current: "Prompts on their way when the agent ends, fails to set up or loses its protocol session are likewise
    dropped, and so is one handed back that is not in the editor yet. The note names that one, or else the first on its
    way. When others on their way are dropped too, it counts them before the quote and says that all were lost. Their
    text goes neither to the editor nor to the prompt history. Prompts already back in the editor or the prompt history
    stay there, and this note leaves them out. A prompt cut off by a reattach is first settled against the snapshot, so
    one the snapshot shows delivered is neither named nor counted, and one it does not is dropped, not handed back."
  - Planned: "Prompts on their way when the agent ends, fails to set up or loses its protocol session go to the prompt
    history, and so do one handed back that is not in the editor yet and one whose take-back was cut off. The note names
    the first and counts the others and all their files. The app keeps them for the UI session (R-F8PMQ). Accepted gap:
    closing the app, or a reset of its window's connection to the helm (R-KD04V), loses a sent prompt that never reached
    the host. What reached the host the host keeps itself (R-ACCKR): when the transcript shows a prompt's ID as
    undelivered, the app stops counting it, and if the event has the text, that copy is the one Up lists and the app
    drops its own for good, even if it had already put it in the history. If the event has no text, the app keeps its
    own copy in the history. Prompts already back in the editor stay there. The note adds those already in the prompt
    history to its count. A prompt cut off by a reattach is first settled against the snapshot, so one the snapshot
    shows delivered or undelivered is neither named nor counted, and any other goes to the prompt history, not the
    editor."
  - Current: "What the supervisor held is its to drop, each with a warning of its own
    (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, R-ACCKR), and Restart names those the old run held in the
    new run's transcript, again after a `session/load` replay."
  - Planned: "What the supervisor held, it keeps the same way, each as an undelivered-prompt event
    (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, R-ACCKR), and Restart carries those into the new run's
    transcript, again after a `session/load` replay."
  - Current: "A warning naming a prompt dropped because its run closed still takes precedence over that count."
  - Planned: "A closed run's note takes that count into its own."
  - Current: "and the note about prompts dropped or replaced all stay"
  - Planned: "and the note about prompts a closed or replaced run left all stay"
  - Current: "and only an answer or a row naming that ID shows that it arrived."
  - Planned: "and only an answer or a row naming that ID settles it. An undelivered-prompt row says that it did not
    arrive, or may not have."
  - Current: "or, on a closed run, dropped and named as unsent or counted as lost."
  - Planned: "or, on a closed run, kept in the prompt history and named or counted as unsent."
- **R-F20D9**, same file (PR 5).
  - Current: "until its echo, the queue update that lists it, its refusal, or a new snapshot settles it (R-A70GF)"
  - Planned: "until its echo, the queue update that lists it, its refusal, an undelivered-prompt event that names it, or
    a new snapshot settles it (R-A70GF)"
- **R-DBDAA**, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (PR 5).
  - Current: "In the transcript, it went to the agent and nothing comes back."
  - Planned: "In the transcript as a prompt, it went to the agent and nothing comes back. There as an undelivered
    prompt, the host keeps it (R-ACCKR) and the editor gets nothing; Up lists it."
  - Current: "never put back, since Enter could run it twice; a closed run names it as dropped."
  - Planned: "never put back, since Enter could run it twice. On a closed run, which has no editor, one that never went
    goes there too (R-A70GF)."
- **R-ACCKR**, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (PR 5).
  - Current: "and prompts the run can never send are dropped with a warning each (detail)."
  - Planned, in the summary: "and prompts the run can never send leave it, each kept with its whole text in the
    transcript as an undelivered-prompt event (detail)."
  - Current: "a prompt past either is refused with the reason, and so is one to a run that failed."
  - Planned: "a prompt past either is refused with the reason. One to a run that ended, failed or lost its session never
    joins it (below)."
  - Current: "Prompts the run can never send are dropped, each with a warning naming it, and then one queue update"
  - Planned: "Prompts the run can never send leave the queue, each with an undelivered-prompt event that holds its whole
    text, and then one queue update"
  - New text at the end of that paragraph: "The event is part of the transcript, so the text outlives viewers, the app
    and the supervisor, and a viewer lists it in its prompt history. A viewer's prompt that reaches a run already ended,
    failed or lost gets one too (R-HCKBW), and so does a launch's first prompt that was never sent. It says how many
    files to attach again, and when one ending or Restart reports several, one warning gives the counts. After a
    `session/load` replay the new run also gives back earlier runs' undelivered prompts, except one whose text was sent
    later. A runtime whose host went keeps them for the next Restart. A prompt `/clear` discarded or the user took back
    gets none. Accepted gaps: the event goes with the transcript when a `/clear` opens a fresh conversation, when the
    transcript drops its oldest events, with a host that ended while no supervisor was reading it (R-8D35C), and with a
    host that is gone once the supervisor that kept them for the next Restart stops (R-VVYHG); a prompt already released
    whose own row the transcript had dropped, or one too long for one event (R-PS4ZX), gets the warning without its
    text; and a viewer does not list one that its snapshot had no room for."
- **R-ACCKR**, same file (PR 6).
  - Current: "Restart drops what the run still holds too, a run whose core went with its host (gone, or refused for
    good) included, and names each in a warning that opens the new run"
  - Planned: "Restart drops what the run still holds too, a run whose core went with its host (gone, or refused for
    good) included, and names each the same way as the new run opens. A prompt already released whose bytes the host has
    not reported written is named as well, as one that may not have been delivered"
- **R-HCKBW**, same file (PR 5).
  - Current: "naming the prompt or the question and attempt when it was one (bounded backlog, R-1RGP7),"
  - Planned, in the summary: "naming the prompt or the question and attempt when it was one (bounded backlog, R-1RGP7),
    except that a viewer's prompt to a run that ended, failed or lost its session is kept as an undelivered-prompt event
    instead (R-ACCKR),"
  - Current: "A refused input causes no event; its refusal,"
  - Planned: "Unless it is refused for its old attachment (above), a viewer's prompt that arrives after the run ended,
    failed or lost its session is not taken, but is kept as an undelivered-prompt event (R-ACCKR), which takes the place
    of a refusal. Any other refused input causes no event; its refusal,"
- **R-650Q4**, same file (PR 5).
  - Current: "each lost message or queued prompt gets a warning, one each."
  - Planned: "each lost message or queued prompt gets a warning, one each, a prompt's as the undelivered-prompt event,
    with its text where the host still has it (R-ACCKR)."
  - Current: "the new conversation's transcript carries those warnings too (R-BWGME)"
  - Planned: "the new conversation's transcript carries those warnings too, without any prompt's text (R-BWGME)"
- **R-BQ832**, `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` (PR 5; "or had not finished handing over" comes
  with PR 6).
  - Current: "only the prompts its dropped core still held, or, when it was reopened after a failed Delete or Restart
    and never adopted the host, those the closed runtime held, which the Restart names"
  - Planned: "only the prompts its dropped core still held, had not finished handing over or had already reported
    undelivered, or, when it was reopened after a failed Delete or Restart and never adopted the host, those of the
    closed runtime, which the Restart names"
  - Current: "the close reads no conversation, and nothing is carried but a warning for each prompt it still held
    (`CONTRACT.md`, R-ACCKR)."
  - Planned: "the close reads no conversation, and nothing is carried but an undelivered-prompt event for each prompt it
    still held, had not finished handing over or had already reported undelivered (`CONTRACT.md`, R-ACCKR)."
- **R-KTME5**, `crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md` (PR 5; "or had not finished handing
  over" comes with PR 6).
  - Current: "only a warning for each prompt a runtime here still held when the host went"
  - Planned: "only an undelivered-prompt event for each prompt a runtime here still held, had not finished handing over
    or had already reported undelivered when the host went"
- **R-QEZRK**, `crates/farhelm-proto/src/direct_agent/CONTRACT.md`, summary (PR 5).
  - Current: "on the held prompt, the `UserPrompt` and a refusal,"
  - Planned: "on the held prompt, the `UserPrompt`, a refusal and an undelivered-prompt event,"
- **R-MG4R6**, same file (PR 5).
  - Current: "the refusal of a prompt a viewer sent,"
  - Planned: "the refusal of a prompt a viewer sent, a prompt that did not reach the agent or may not have (kept in the
    transcript, with its whole text where that fits one event),"
- **R-6A50T**, same file (PR 5).
  - Current: "It never treats the prompt as unsent when the ID is in either, nor as delivered when it is in neither
    (R-PXT0D)."
  - Planned: "It never treats the prompt as unsent when a held prompt or a `UserPrompt` has that ID, nor as delivered
    when nothing has it (R-PXT0D). An undelivered-prompt event with that ID also settles it: the agent did not get it,
    or may not have, and the transcript holds it."
- **R-ATSYP**, `CONTRACT/direct-agents.md` (PR 4).
  - Current: "If a send predating the command appears neither sent nor held on reattach, the app names it as uncertain
    without putting it back in the editor."
  - Planned: "Each send predating the command that appears neither sent nor held on reattach goes to the prompt history,
    and the app names the first as uncertain and counts the others without putting any in the editor."
- **R-ATSYP**, same file (PRs 5 and 6).
  - Current: "Restart starts the new run with an empty queue and names each prompt the old run still held in a warning
    (one a reboot ended goes unnamed, R-8D35C). A prompt still on its way from the app when another run replaces the old
    one never goes to the new run; the app drops it with a note (R-A70GF)."
  - Planned, PR 5: "Restart starts the new run with an empty queue and names each prompt the old run still held in a
    warning, and Up brings back its text, as it does for every prompt an ended agent never got, until a `/clear` opens a
    fresh conversation (one a reboot ended goes unnamed, R-8D35C). A prompt still on its way from the app when another
    run replaces the old one never goes to the new run; the app keeps it in the prompt history with a note (R-A70GF)."
  - Planned, PR 6: after "names each prompt the old run still held", add "or had not finished handing to the agent".
- **R-QHC43**, same file (PR 4).
  - Current: "if a reconnect leaves it unaccounted for, the app names it as uncertain and leaves it out of the editor."
  - Planned: "if a reconnect leaves it unaccounted for, the app names or counts it as uncertain, keeps it in the prompt
    history and leaves it out of the editor."
- **R-TK73X**, `CONTRACT/sessions-restart.md` (PR 5; "or may not have" comes with PR 6).
  - Current: "or replaces it with the agent's own replay of the conversation followed by the new run's own warnings."
  - Planned, in the summary: "or replaces it with the agent's own replay of the conversation followed by the new run's
    own warnings and earlier runs' prompts that did not reach the agent (exception in detail)."
  - Current: "show again after the replay, ahead of anything the new run then sends."
  - Planned: "show again after the replay, ahead of anything the new run then sends, and so do earlier runs' prompts
    that did not reach the agent or may not have, except one whose text was sent again later."
  - Current: "A previous run that left no transcript but had prompts waiting carries only those warnings"
  - Planned: "A previous run that left no transcript but had prompts that did not reach the agent or may not have
    carries only those warnings"

### Concern answers

- R-3BX7G (supervisor wire): yes. PR 5 adds a message kind to the direct-agent stream and bumps `PROTOCOL_VERSION`.
  Contracts: R-GHG95, R-BHMV9, R-62WE3, R-MG4R6, R-6A50T.
- R-6D400 (terminal and agent host wire): yes, for the checkpoint's content only. PR 5 adds an event kind that other
  builds may read. The agent host stores the checkpoint as opaque bytes, and no host frame changes. Contracts: R-AE47K,
  R-FTVTY, R-HADPJ, `crates/agent-host/CONTRACT.md`, `crates/terminal-host/SPEC.md`, `SHARED/running-sessions.md`.
- R-RDJKN (release site and web): no.
- R-ZM4W8 (persisted state): no for the helm's and supervisor's stores. The checkpoint an agent host holds gains an
  event kind; see the next answer.
- R-QMPWJ (running sessions): yes. Agents started by an older version keep running and are adopted; their transcripts
  lack the new event. Contracts: R-AE47K, R-FTVTY.
- R-C5698 (installer and updater layout): no.
- What an older or newer component sees: yes. A peer of another protocol version is refused at the hello, as after any
  bump. The checkpoint format number stays, since stream events are tolerant parts (R-FTVTY); an older supervisor that
  met the new event would show one notice in its place (R-HADPJ).
- What survives a restart, or what a running session needs after an update: yes. Undelivered prompts survive app and
  supervisor restarts with the host's checkpoint, and an agent Restart by being carried (R-ACCKR, R-650Q4). The app's
  own history lasts only for the UI session: closing the app or a reset of its window's connection to the helm drops it
  (R-F8PMQ, R-KD04V).
- Installer or updater layout, Mac bundle, release site: no.
- The CLI surface agents are taught, or what an agent sees in its terminal: no.
- An outbound connection, credential flow, trust decision or destructive action: no. Prompt text is kept on the
  session's host, where the transcript already holds the prompts that were sent.
- A per-harness or per-provider branch outside the allowed places: no. The event and the pairing are the same for every
  agent.

### Routing

```
python3 -B scripts/spec-for crates/gui/farhelm-gui/src/direct_agent/view.rs crates/gui/farhelm-gui/src/direct_agent/transcript.rs crates/gui/farhelm-gui/src/drafts.rs
python3 -B scripts/spec-for crates/farhelm-supervisor/src/direct_agent/runtime.rs crates/farhelm-supervisor/src/direct_agent/acp.rs crates/farhelm-supervisor/src/direct_agent/checkpoint.rs crates/farhelm-supervisor/src/direct_agent/transcript.rs crates/farhelm-supervisor/src/service/handlers.rs crates/farhelm-supervisor/src/service/core/direct_agents.rs crates/farhelm-proto/src/direct_agent.rs
python3 -B scripts/spec-for --part direct-agents
python3 -B scripts/spec-for --part sessions-restart
python3 -B scripts/spec-for --part helm-connection
python3 -B scripts/spec-for --part durability-and-upgrades
python3 -B scripts/spec-for expand R-ZE9PQ R-A70GF R-F8PMQ R-F20D9 R-CZFGC R-DBDAA R-ACCKR R-HCKBW R-650Q4 R-BWGME R-AE47K R-FTVTY R-QEZRK R-MG4R6 R-6A50T R-ATSYP R-QHC43 R-TK73X R-BQ832 R-KTME5 R-GHG95 R-BHMV9
```

## Release note

No release note needed.
