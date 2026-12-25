# Every message in the chat view has one known fate

NOTE: This is a plan for an unattended run, not a spec. The module spec tree wins over it, except where this file
carries a rule edit as an explicit step.

You are the executing agent. This file is your goal, and you have no other context from its planning.

This plan starts only once `stop-first-then-clear.md`, `failed-restart-keeps-conversation.md` and
`keep-dictated-speech.md` are on main. The first makes `/clear` refuse and gives a stop its target, the second changes
where a restart takes the old conversation from, and the third changes how a dictated message is sent. This plan
replaces an earlier one of the same name that repaired six findings one by one and was never started.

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

Read the effort brief `efforts/direct-agent-slash-and-clear.md` before the first change: it has the diagnosis this plan
rests on. Line numbers and quotes here are from main at `230cbcdb1`. Read the code as it stands, since other plans land
in between.

## How to work

- The maintainer requires that no part of your own work goes to a weaker model or a lower effort than your own. Do not
  invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, stop it: this
  file is the maintainer's instruction to do so. Sub-agents at your own model and effort are fine where they finish the
  work sooner at the same quality. Ones that could conflict work in separate worktrees or jj workspaces, and you merge
  the results. You own the stack and every pull request. Launch a model you cannot reach natively through
  `scode-harness-shellout`.
- The reviews this file and the plans flow require are exempt from that rule: the review gate, the scope reassessment
  (at your own model and effort), and the sub-agents that `plans/AGENTS.md`, "Sub-agents this file requires", lists, the
  spec-compliance review among them.
- Build one linear stack with the `jjstack` skill, on `main@origin` or on this plan's own open pull requests when
  resuming, never on another plan's. Use the bookmarks given under "Pull requests". When a pull request turns out wrong,
  restructure it instead of stacking a correction on top. Never mark one ready, and never merge.
- Never edit anything under `plans/`. The plan's state moves only through the queue script.
- Leave the effort brief to the plan review: its `Status:`, direction, decisions, the `## Review of keep-typed-messages`
  section and any new TODO entry. In your delivery report, reassess the effort instead: what the work showed, and how
  much to take on next, or that it should stop.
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
the departure. Give it this file, the current diff, what you want to change and why, and the simpler alternative you
ruled out, with this charter:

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

Do the same when a component keeps needing corrections after repeated reviews, before another round of repairs. This
effort exists because such rounds went on for weeks: a third correction to the same piece means that its shape is wrong.

### Review gate

Before you finish a pull request, one fresh-context agent reviews its changes. The maintainer requires Opus at high
effort for it. Give the reviewer the checkout's root, the commit range, the file its findings go to, this file's goal,
acceptance criteria and design, and this charter in full. When tests or fixtures changed, include the whole text of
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

In Farhelm's own chat view, every message the user sends has one known fate, and none disappears without a word. The
host keeps the record. The app keeps its own copy of a message until the host says that it has the message, and then
settles it by its ID instead of guessing.

This replaces the way that messages are tracked, because repairing it case by case has not worked: the app infers a
message's fate from order, text and timing in about ten places, and most of the open findings in this area are one of
those inferences being wrong. The work is done when that inference is gone, not when each finding has a patch.

It delivers the `TODO.md` entry "Keep prompts an Antigravity (Farhelm) agent never got, on the host", and these outcomes
in `TRIAGE_OUTCOMES.md`: `trailing-closed-run-discards-later-in-flight-prompts.md`,
`set-aside-draft-lost-on-session-switch.md`, `trailing-bind-run-clears-retracting-on-replacement.md`,
`trailing-multiple-before-clear-in-flight-dropped.md`, `restart-unwritten-prompt-unnamed.md` and
`trailing-reattach-snapshot-before-old-link-removed.md`, and from the triage of the rest of the queue the same day
`trailing-retracting-missing-before-clear.md`, `trailing-cutoff-prompt-note-claims-not-received.md`,
`trailing-closed-run-cutoff-retraction-maybe-sent.md`, `trailing-rehydrate-failed-discards-recovery-warnings.md`,
`trailing-restart-fallback-stale-queued-warnings.md`, `trailing-reopened-runtime-lost-prompt-unwarned.md`,
`echoed-prompt-lost-at-supervisor-stop.md` and `closed-run-carry-test-never-closes.md`.

Before the first change, read what the "Executing triage outcomes" section of `review_feedback_queue/AGENTS.md` lists,
and each finding named in this file. Confirm in the code that each problem still exists. Put one that is already gone in
the report.

## Acceptance criteria

- After an agent ends, fails to start, loses its session or is restarted, Up recalls the full text of every message that
  reached the host and that the agent did not get, or may not have got. That includes a launch's first message and those
  that a `/clear` was holding. It works after switching sessions, closing the app or a supervisor restart, and when the
  agent's host went after its agent, as long as the supervisor keeps running until the Restart.
- Each such message has a warning in the conversation that says whether it may have been delivered and how many files to
  add again. When one ending or Restart reports several, one line gives the number of messages and of files.
- A message that never reached the host, or that it refused because the agent had just ended, comes back: into an empty
  editor, otherwise under Up, with one note that names the first and counts the others and their files. It survives
  switching sessions and an agent Restart, but not closing the app or a reset of its window's connection to the helm
  (R-KD04V).
- A message counts as delivered only when the agent has shown that it read it. Three messages sent to an agent that
  hangs are three messages that may not have been read, not one.
- No message is both given back as unsent and run by the agent, in any order of sending, stopping, losing a connection,
  `/clear`, Restart and supervisor restart. The one exception is a message named as possibly delivered.
- A message that was delivered, or that the user took back, does not come back by itself. Nothing is ever resent.
- A `/clear` that opens a new conversation also removes the undelivered messages of the old one.
- A message sent while a `/clear` is under way goes to the new conversation or comes back. It never goes to the old one.
  After a `/clear` that fails or is refused, the next message goes to the agent as usual.
- Escape works on a message still on its way: it is taken back, or its turn is stopped. Ctrl+C stops its turn, or the
  older one shown if the message waits.
- A set-aside draft, a draft cleared with Ctrl+C and a returned message are still under Up after switching to another
  session and back, while the app runs.
- A message that the host accepted just before an orderly stop of the supervisor is still there after it.
- A message that had only files is not under Up (R-F8PMQ). Its warning or note still counts it and its files, and does
  not offer Up for it.
- Sessions started by an older version keep running, with their waiting messages, after the update.

## Settled decisions

### The maintainer's

- 2026-12-24, on this redesign: the stream of queue bugs is the problem to solve. The maintainer asked what is
  fundamentally wrong and whether a redesign is needed "so that we don't keep whack-a-moling things", and approved this
  direction. This includes one record on the host, one place in the app, and structural pull requests in place of one
  per outcome.
- 2026-12-24: "Nothing typed or shown is lost silently": "Every message whose fate is unclear can be recalled with Up
  and is counted in the notice. Your unfinished draft survives switching sessions."
- 2026-12-23, on messages an exited agent never read: "Yes to getting the messages back. No to the limit because of the
  reasons we just discussed." The limit refused there was losing them on a session switch or when the app closes. "After
  an agent exits and restarts, Up recalls the full text of every prompt it never read, also after switching sessions or
  closing the app. Farhelm says how many it never read and whether attachments need adding again, and resends nothing by
  itself."
- 2026-12-24: a `/clear` also removes the messages the agent never read. A message that never reached the host is kept
  only while the app runs. Keeping unfinished drafts after the app closes was not chosen.
- "rare circumstances that are very high complexity burden to actually fix and that don't matter too much would be
  acceptable as exceptions." If something here turns out that way, block and bring it back.
- 2026-12-24, in the triage of the rest of the review queue: a gap in which something of the user's is lost is closed,
  and what was dropped or refused is always said. The outcomes named in this file are in `TRIAGE_OUTCOMES.md`, and each
  is assigned to this plan. Meet their completion criteria through this design. A size gate in one of them was meant for
  a fix of its own and does not apply here. `trailing-retracting-missing-before-clear.md` was accepted as it is, with
  the reason in the rule. This plan fixes it instead, since the record covers it without extra work. That a refused
  permission answer leaves its request locked was dropped as rare and harmless: do not fix it here.
- 2026-12-24, on the planning page. The choices in quotes are the ones shown there:
  - How many undelivered messages to keep: "128 messages, 1 MiB" per session. Past that the oldest go, with a warning.
  - A message sent while a `/clear` is under way: "The app holds it". It goes to the new conversation, or comes back if
    the clear fails. Closing the app in those seconds loses it.
  - Restart while a clear holds messages: "Approve". Approved text for R-BPTZ2: "a prompt the clear still holds as the
    old run closes is kept as one the agent did not get".
  - Four rare cases: "Accept all four". Output that the agent was just finishing can count as having read a message.
    After a Restart that reloads the conversation, a message that did arrive can be under Up twice. If the app's window
    has to rebuild its connection to the helm from scratch, a message that had not reached the host is lost. If the
    supervisor crashes before another agent's message was saved, that message is lost.

### Repository constraints

- Input is never resent (R-PXT0D).
- The queue's bounds, and one queue update per change, stay (R-ACCKR).
- A new conversation carries no text of the old one (R-BWGME).
- Checkpoint formats 1 to 8 are frozen, and a format is frozen once shipped. Golden files are never regenerated
  (R-AE47K). "Formats 1 to 8" in this plan means every format that `main` reads when PR 3 is built. If
  `direct-approvals-show-the-action` has landed, that includes its format 9: a request waiting in one keeps its details
  and Allow, and so does one saved in the format that PR 3 adds. Stream events in a checkpoint are its tolerant part
  (R-FTVTY).
- Changing a message needs a new protocol version once the current one has shipped (R-GHG95, R-BHMV9), and a bump is no
  reason to choose another design (R-Y8JWQ).
- Never compare particular agents in shared code (`AGENTS.md`, "Code rules").

### The planner's choices

- The host tells the app when a message is saved, instead of hiding it from viewers until then. Hiding it would also
  hold back the agent's output and new attaches, for as long as newer changes keep coming.
- The record holds every message that is still open, and the 64 settled ones that were accepted last. Only then can the
  app conclude that an unlisted message never arrived.
- The record holds IDs and states. The text of a waiting message is in the queue. The text of one that the agent did not
  get is in a list of its own, and not in the conversation's transcript: the transcript drops its oldest rows and a
  snapshot sends only what fits of it, so a long answer would push such a message out. The list also spares a replay and
  a Restart any search of old rows.
- That list has a bound, since a checkpoint has one: 128 messages and 1 MiB of text. One ending can leave at most 81
  messages (64 sent, 16 waiting and a launch's first). Past the bound the oldest go, with a warning.
- What counts as proof that the agent read a message is the driver's to say, since each protocol shows it differently.
- While a `/clear` waits for the agent, the app keeps the user's messages instead of sending them. The alternative is an
  ID for each conversation on every message and clear, and rules for messages whose conversation never opens. One number
  in the snapshot is enough here.
- Take-backs stay hidden from viewers until saved, as today (R-650Q4). Otherwise a supervisor that dies in between would
  send a message whose text is already back in the editor.
- A message that arrives after the agent ended is refused, and not kept on the host. The app gives it back, usually
  under Up, since a closed surface has no editor. Closing the app before the user has sent it again loses it, as with
  any message that never reached the host.
- The host and the app each count what they kept. Merging the two notices would need the app to report its count.

Agreed fallbacks:

- If one message's text is too long for the list, keep its entry without text. The app then keeps its own copy, if it
  has one.
- If the design turns out not to meet an outcome of that later triage, do what the outcome's own completion criteria
  say, in the pull request named for it. If that needs a mechanism of its own, block.

## Design

Paths: `S` is `crates/farhelm-supervisor/src`, `D` is `S/direct_agent`, `V` is
`crates/gui/farhelm-gui/src/direct_agent`.

### On the host: one record

New module `D/prompts.rs`, protocol-neutral, since the Codex driver will use it too:

- `PromptQueue`: the waiting prompts, moved out of `acp.rs` with its bounds, measures, listing, enqueue, dequeue, take
  back by ID and drop all. It stays serialized as `AcpState::queued`, where formats 1 to 8 have it. The driver still
  decides when to release one, inside its own step.
- `PromptRecord`, in `Core`: `ledger` (a random ID), `accepted: u64`, and one entry for each prompt that is still open
  and for the 64 settled ones that were accepted last (not the 64 settled last), in order of acceptance. An entry has
  the prompt's ID, its state, whether the agent is known to have read it, and whether an accepted checkpoint holds it.
  An entry is open while its state is `Waiting`, or `Sent` and not known to be read. That can be 80 at once, since
  waiting prompts can still go out at the limit, so the record holds up to 144. With 64 sent and unread, a further
  prompt is refused, saying that the agent is not reading. The host's list of waiting prompts keeps its encoding, and so
  the measure that the app shares (R-7KWMV).
- `UndeliveredList`, in `Core`: the prompts that the agent did not get or may not have got, with their whole text,
  attachments, which of the two it is, and its place under Up: after the `UserPrompt` row that was last when it was
  settled, by ID, after the last row without an ID (replayed or old ones have none), or first. Bounds as above, measured
  as encoded. They are not part of the transcript's budget, and the largest checkpoint must still fit its own.

| State         | Meaning                              |
| ------------- | ------------------------------------ |
| `Waiting`     | taken, not handed over               |
| `Sent`        | in the write-ahead record or written |
| `TakenBack`   | a viewer took it back                |
| `Undelivered` | the agent cannot have got it         |
| `Uncertain`   | nobody can tell                      |

Every prompt has an ID. An app sends its own. The supervisor makes one for a launch's first prompt and for another
agent's. A prompt restored from an older checkpoint without one gets an ID derived from the run's identity and its
place, and the ledger is derived the same way (`serve` sets `run_id` only after `restore_driver` today, so pass it in),
so that adopting the same checkpoint twice gives the same values. A send whose ID the record already holds is refused.

`Intent` for a prompt carries its prompt ID. `Turn` in `acp.rs` keeps the ID of the prompt that started it, now in the
checkpoint too.

**What shows that the agent read a prompt.** The driver reports it, by prompt ID. For ACP, any of:

- the agent answered that prompt's own `session/prompt` request, with any result. `end_turn` forgets the request of a
  turn that a newer prompt split, so keep the pair of request and prompt ID. These pairs are a list of their own, never
  hold back `/clear`, and go once the prompt is known to be read or a clear opens;
- the agent answered the request of the turn that this prompt split, after the host reported this prompt written. An
  agent that takes prompts mid-turn does that when it reads the new one (`antigravity.rs`);
- whatever shows that it read a prompt shows the same of every prompt written before it, since it reads one stream in
  order;
- the agent answered a `/clear` by naming the new conversation: it has read every prompt written before that request;
- the agent sent something for this conversation that only work on a prompt makes (a message, a thought, a tool call or
  its update, a plan, a permission request, a form; not news about commands, settings, modes or usage, nor stray output
  or another conversation's) after the host reported the prompt written, and when it was written no earlier request was
  unanswered and no earlier command still ran. Otherwise the output can belong to earlier work.

The driver has no word today that a prompt was written. Add `DirectAgentDriver::on_prompt_written`, called for a live
acknowledgement and for one found at adoption, and keep in the checkpoint, per prompt, that it was written and whether
earlier work was still open then. At adoption, `reconcile` learns that a prompt was written before the output tail is
read again, and part of that tail can be older than the write. For a prompt whose write is found only there, output up
to `replay_end` counts only if it answers the prompt's own request.

"Its turn is over" proves nothing: Farhelm ends a split turn by itself. A small gap is accepted: output that the agent
had already produced when the prompt was written counts as proof under the last rule.

**Handing over.** `flush` in `runtime.rs` takes the bytes with `next_unsent` in one hold of the state lock and marks
them sent in another, after `send_input`, and never looks at `closed`. Take the bytes, mark them handed over and check
`closed` in one hold. A Restart then finds each message either still unsent or handed over. A send that the host client
refuses before sending (`ClientError::InvalidRequest`) is then found by its start and marked not handed over again, so
that `refused_input` works as today. Its prompt becomes `Undelivered`. Today that lookup and the check for an output gap
(`unsent_through`) tell sent from unsent by the delivery state alone, so give "handed over, no answer yet" a state of
its own. Every `InvalidRequest` ends it, also one that is not about size, or the queue stands still for good.

`on_event` must ignore what arrives once the runtime is `closed`, and return `Some(Ended::Closed)`, so that `serve`
stops too. When what it ignores is output or a gap, it sets `SharedState::unread` in the same hold of the lock: a marked
Replace must go on refusing a session whose output was not all read (R-M429Y). Today it can still release a waiting
prompt into the transcript that a Restart is about to carry.

**When a run ends**, by exit, failure, lost session or Restart, one `Core` helper settles every open prompt:

| The prompt is                                                                   | It becomes    |
| ------------------------------------------------------------------------------- | ------------- |
| waiting, or a launch's first prompt not sent yet                                | `Undelivered` |
| in the write-ahead record and never handed over, or discarded by the agent host | `Undelivered` |
| handed over and not reported written                                            | `Uncertain`   |
| written, and not known to be read                                               | `Uncertain`   |

A live discard by the agent host on a run that goes on is `Undelivered` too. The helper adds each to the list, taking
the text from the queue, from the first prompt or from the `UserPrompt` row with that ID, and gives the conversation the
warnings: one for each, quoting its start as today, and one summary when there are several. They are ordinary notices.
This takes the place of today's warnings in `drop_queued`, `fail` and `on_end` in `acp.rs`, and in `end_driver` and
`lost` in `runtime.rs`.

A prompt that arrives after the run ended, failed or lost its session is refused by its ID, as today, and the app gives
it back.

**A lost connection to the agent host** rebuilds `Core` from its last checkpoint. Bytes go out only after an accepted
checkpoint, so a prompt that the old core had taken and the restored record lacks was never sent. `serve` in
`runtime.rs` still holds the old core then: the new one takes such a prompt into its record and its list as
`Undelivered`, whoever sent it. A runtime that was reopened after a failed Delete or Restart compares with the closed
runtime's record in `KnownRun` the same way. `queued_prompts_missing_from` and the prompt part of
`warn_about_lost_input` go. The other inputs keep their warnings, and `KnownRun` also carries the kinds of the closed
runtime's unsaved other messages, so that a reopened runtime gives the same ones. A take-back that was not saved is
undone: the prompt waits again, and viewers see it.

**Restart.** `CarriedRun`, `KnownRun` and `SharedState::dropped_queue` carry the record and the list in place of
prompts, as they are after the helper ran on the close. When both the host that was read and the closed runtime have
them, the host's count, plus the closed runtime's prompts that they lack, by ID. `read_host_run` in `runtime.rs` reads
such a host without a runtime and without a close. It settles what is still open when the read ends with the same
helper, in the copy only: it still sends nothing and stores no checkpoint. A prompt that the read itself settles, at an
exit in the output it replays or at its end, counts as settled by this Restart, so its warning follows the separator,
where a `session/load` replay can't drop it. This takes the place of `held_at_exit`. The new run goes on with the same
ledger, count and list, and the old run's warnings follow the separator as today. `retire` drops the transcript and
keeps both, so an agent that ended and then lost its host loses none. The fallback to the copy made when the Restart was
decided (`restart_carry` in `S/service/core/direct_agents.rs`) is for the transcript alone: the record and the list are
always those at the close, or, when Restart read an old host, that host's as read, with what the closed runtime held
added. `CarriedHost::has_history` is true also when that host's record has an open prompt or its list is not empty, so
that a failed start leaves the only copy where the next Restart finds it. Carrying copies and does not change the old
run, so a Restart that fails and reopens it goes on as it was (`failed-restart-keeps-conversation`).

`clear_holds_refusal`, `clear_holds_restart`, `clear_holds_prompts` and their reading go: messages held by a clear are
now kept like any other.

A `session/load` replay replaces the transcript and touches neither the record nor the list. A replay that fails puts
the old transcript back, with its warnings, and drops those given since the replay began (`Rehydrate::Failed`). Take
these from the transcript being dropped and add them after the restored one. `read_host_run` puts a set-aside transcript
back the same way, when a Restart ends a load that had not finished. Both use one helper. A replayed row has no prompt
ID, so a message that may have been delivered, and was, is under Up twice after a replay. That is accepted.

**An orderly stop of the supervisor** (R-4TAK1) saves once more. `serve` looks for a close before it flushes, so input
that was accepted and shown a moment earlier is dropped today. When the stop closes a runtime that holds input no
accepted checkpoint has, publish one checkpoint before letting go of the host, within the stop's deadline, and send the
agent nothing after the close. Every way `serve` ends on that close goes through this save, the `Ended::Closed` from
`on_event` and `Feed` included, and output that arrives meanwhile is ignored. The task has to be told that the close is
a stop's: `close_direct_agents` calls the plain `close()` today. A close for a Restart or Delete doesn't need it, since
what that run held is carried or goes with the session. What a crash cuts off is lost, unless the app that sent it still
runs.

**A message sent during a `/clear`** never goes to the old conversation:

- While a clear waits for the agent to name the new conversation, the host refuses a viewer's prompt by its ID. It no
  longer queues one there.
- The snapshot carries `conversation: u64`, how many clears have opened a conversation in this run. It is in the
  checkpoint.
- The app holds the user's own messages in the outbox for that time, shown as on their way, each with the run and the
  number it was typed under. It knows the time from `PendingChanged` (`stop-first-then-clear`), whose `Clear` gains
  `named: bool`, true once the agent has named the new conversation. It holds messages only while a pending clear is not
  named, and for its own `/clear` from the send until `PendingChanged`, `ClearRefused` or another snapshot.
- They go out in order at a snapshot of the same run with a higher number, whether or not the clear is still pending,
  and then wait at the host. They stay held at one with the same number while an unnamed clear is pending. In every
  other case they are given back, also when an unnamed clear ends without a new snapshot. A message typed while a named
  clear is pending is sent at once. Any that the queue has no room for are given back too. Escape takes one back without
  asking the host.
- Input written for the old conversation must not reach the new one either, so `SharedState::install` (`CoreInstall`),
  which `chat-answers-match-the-screen` checks before it takes input, also goes up when a clear opens a conversation, in
  the hold of the state lock in which the core took that step. `Core` can't reach it, so every caller that feeds the
  core does this. The refusal's words (`SENT_BEFORE_READOPTION`) must be true of both cases: "The session changed before
  your view updated, so nothing was sent. Check what the session shows now and try again." Viewers are detached only
  once a checkpoint holds the opening, and until then a mode change or a second viewer's prompt would get through.
- Once the agent has named the new conversation, prompts wait at the host while its settings are made, as today.
- Another agent's prompt waits at the host and goes to whichever conversation the clear leaves, as today.
- A prompt restored from an older checkpoint in which a clear was opening becomes `Undelivered` if that clear fails.
- A clear that succeeds keeps the record and empties the list. The checkpoint that first holds the new conversation is
  written with an empty list. The live runtime keeps its copy until the host accepts that checkpoint, and drops it in
  the same step, before a viewer attaches again: a host that goes before that takes the clear with it, and a Restart
  then goes on in the old one with its list.

**The checkpoint** takes the next free format number for the record, the list, the conversation number, the intent's
prompt ID, the turn's prompt ID and the unanswered requests of split turns. All of it arrives in PR 3, since the format
is frozen once shipped. Older formats restore with derived values and an empty list. A prompt that an older format holds
as written counts as read, and one still unwritten is settled as any other. A checkpoint of an older format that holds
any of the new parts is refused, and so is a record or list past its bounds or with a repeated ID. New golden files
cover the new format.

### On the wire

- `Stop` (from `stop-first-then-clear`) gains `Queued(id)`, which takes a waiting prompt back and never cancels a turn.
  The `if_waiting` of `Prompt` gains `TakeBack`, which Escape now sends. Ctrl+C keeps what it sends, since it never
  takes messages back. `RetractQueued` goes.
- What sends the agent nothing is taken also while the agent is not reading (R-PS4ZX) and after the run ended: `Queued`,
  and `Prompt` when the prompt waits. From an attachment older than a rebuild, `Queued` does nothing silently, as the
  retraction does since `chat-answers-match-the-screen`, and every other target is refused.
- `QueuedPrompt::id` goes, `prompt_id` is required there and on `UserPrompt`, except in replayed history and rows saved
  before every prompt had one, and `QueueUpdated::retracted` names a prompt ID.
- `PromptsSaved { prompt_ids, accepted }`, live only, sent when an accepted checkpoint first holds those prompts, and
  again when it first holds their entries in the list.
- `Prompts { ledger, accepted, record, undelivered, last }`, sent right after a snapshot, before `ReplayComplete` and
  any live event, in as many messages as it takes (each within 1 MiB, all within what one attachment may have under
  way), and later for additions to the list. It is not a part of the snapshot: a snapshot must fit half of 1 MiB beside
  448 KiB of requests, queue and forms that never give way, and a full list would not. The app settles nothing until the
  last of them has arrived. `DirectAgentHandle::attach` returns snapshot, these messages and the live receiver from one
  hold of the state lock. The app counts itself live only once the one marked `last` is in, and treats a live event or
  `ReplayComplete` before it as a fault, as it does for a missing snapshot. On a slow link the stream can end the
  catch-up as quiet (`ReplayIdle`, 5 s without a whole message) before the last of them is in, since one of 1 MiB takes
  about 10 s. That is no fault and does not make the app live: it goes live when the last one arrives. Test it. A later
  one carries only what was added, and is marked `last` too.
- `Clear` in `PendingChanged` and in the snapshot gains `named`. No live message shows it as true: nothing goes out
  until a checkpoint holds the opening, and then viewers attach again.
- When a viewer's refusal backlog is full, the attachment is detached so that the app attaches again and settles from
  the snapshot. The detach code is `other`, which the app treats as a routine reattach, and never `stalled`, which waits
  for the user.

`crates/farhelm-helm/src/attention.rs` classifies inputs by tag. `Stop` with any target counts as user input, as both
messages it replaces do (R-KAMR0, R-8XZ82).

### In the app: one outbox

One outbox per session in `drafts::PromptDrafts` (`crates/gui/farhelm-gui/src/drafts.rs`), beside the per-session prompt
history that PR 2 moves there. Both go with the UI session. A pure type with no GPUI in it, so that the generated test
can drive it. An entry holds the prompt's ID, text, attachments with the names shown, recordings, the `ledger` and
`accepted` last seen when it was sent, and whether the user asked to take it back.

While attached, an entry ends when the host says one of: saved, refused, taken back. Its echo, its place in the queue or
in the undelivered list only changes how it is drawn. The check for a full queue before the editor is emptied stays
(`takes_prompt_now`, which `InFlight::queued` feeds today): it counts the queue shown and the entries sent on this
attachment. One that the user asked to take back does not end by being saved: it ends when it is taken back, or when the
host shows it sent. A snapshot with its record settles every entry:

| The record shows                                                 | The app                                                                                      |
| ---------------------------------------------------------------- | -------------------------------------------------------------------------------------------- |
| `Waiting` or `Sent`, saved                                       | drops its copy. If the user asked to take it back, the message is simply shown as what it is |
| any state, not saved                                             | keeps its copy and waits. Up shows a text once, by ID                                        |
| `TakenBack`, saved                                               | gives it back if this app asked for that, otherwise drops it                                 |
| `Undelivered` or `Uncertain`, saved, with its text in the list   | drops its copy, since Up lists the host's                                                    |
| the same, listed without text                                    | keeps its own copy under Up                                                                  |
| the same, not in the list                                        | drops it: a `/clear` removed it, or the list was full and a warning said so                  |
| not listed, same `ledger`, at most 64 accepted since it was sent | it never arrived: gives it back                                                              |
| not listed otherwise                                             | puts it under Up as possibly delivered                                                       |
| nothing, since no host will answer any more                      | puts it under Up as possibly delivered, and settles it by ID after a Restart                 |

A rebuilt host can report a smaller `accepted` than the app saw at the send. That counts as none accepted since.

"Gives it back" means into the editor when that is empty and the surface open, with its files and recordings, and
otherwise into the prompt history. Several at once: the oldest goes to the editor, the others to the history. One note,
computed from the entries and not stored beside them, names the first and counts the others and the files to add again.
On a closed surface it offers neither Up nor adding files. The note goes by the rules R-A70GF has today for a put-back
note and for a count.

A take-back makes an entry too, from the queue listing when this app no longer has one, so its text is not lost when the
connection goes. Further presses skip prompts already asked for on this attachment. After a reconnect, one that still
waits can be asked for again: the first press may never have arrived.

Escape and Ctrl+C keep the order that `stop-first-then-clear` gave them. A prompt shown as queued is now `Queued(id)`.
One shown as on its way stays `Prompt`, and a launch's first prompt has an ID now, so it is one of these too. One input
per press.

`prompts()` lists the undelivered entries between the conversation's prompts, each after the row that was last when it
was settled, or first if that row is gone. For one placed after rows without an ID, that is the last such row there is.
An ID that has a `UserPrompt` row too is listed once.

**What must be gone at the end** (search for each): `InFlight::{stale, before_clear, queued}`, `Retracting`, `Restore`,
`More`, `uncertain_before_clear`, `turn_pending`, `cancel_on_start`, `EscTarget::Sending`, `settle_stale`,
`settle_cut_off`, `drop_unsendable`, the settling in `bind_run`, the rule that an answer to a later prompt proves an
earlier one refused, `Unsent::Dropped` and the variants that only said where a prompt's only copy was,
`DirectAgentView::cleared`. A replacement that keeps one of these under another name misses the goal of this plan.

What stays: the frame checks, connection counters and guards that `chat-answers-match-the-screen`, `held-keys-stay-put`,
`questions-need-a-fresh-click` and `stop-first-then-clear` added, and what `keep-dictated-speech` built on the send
path. Read those plans' work on `main` first.

### Not in this plan

The slash menu and what a recalled `/name` means (`slash-menu-keeps-the-pick`), drafts after the app closes, and a clear
in the background.

## The generated test

`one_prompt_has_one_fate`: seeded random sequences of steps, over the real `Core` and ACP driver with a scripted agent
and agent host, and the real outbox. No processes, no sleeps, a fixed set of seeds in the ordinary run, and a failure
prints its seed and steps. It belongs where both sides can be reached without a new dependency between product crates.
If no crate sees both, put the test in the existing end-to-end crate, or give the outbox's rules a home that both tests
can use, and log the choice.

Steps: send, send while a clear opens, take back, stop, `/clear`, a clear that fails and another one, release, save a
checkpoint, lose its reply, write to the agent, agent reads, agent answers, output of earlier work, turn ends, 65
prompts taken and taken back while one waits, a gap that swallows one answer, lose the viewer's connection, lose the
agent host's connection, agent exits, Restart, Restart fails, supervisor restarts, another viewer sends, another agent
sends.

The scripted agent keeps its own list, by ID, of what it read. That list is the judge, not the texts at the end:
comparing texts would pass with the wrong message recovered. After every step: the agent got no prompt ID twice, and no
message sent after a `/clear` in the old conversation. After settling everything: each prompt was read, taken back,
removed by a clear, or is in the editor, under Up or in the undelivered list. A prompt given back or shown as
`Undelivered` was never read. A prompt that was never read is not counted as delivered. The app's and the host's states
agree.

PR 3 adds it for the host alone. PRs 5 and 6 add the app and the rest of the steps. Prove that it can fail: break one
row of a table in a scratch copy, and see it fail.

## Pull requests

One pull request per triage outcome does not fit here, since one mechanism settles several. The maintainer approved the
structure on 2026-12-24. Each outcome's ledger entry is closed in the pull request named with it, as
`review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", describes.

1. **`plan/keep-typed-messages/01-snapshot-after-takeover`**:
   `fix(supervisor): take the chat snapshot after stopping the old link`
   - `handle_attach` in `S/service/handlers.rs` takes the snapshot before it holds the `attachments` lock. Move
     `handle.attach()` under that lock: after the entry is checked again and the non-displacing check, and before anyone
     is displaced. A refused attach still leaves the current viewer attached. The lock order, attachments then runtime
     state, already exists in `route_input` and `close_if`.
   - Outcome: `trailing-reattach-snapshot-before-old-link-removed.md`.
   - Tests: with a second attach held at the takeover, a prompt and a take-back sent on the old attachment are each in
     the new snapshot or refused. A refused attach leaves the old viewer attached and able to send.
2. **`plan/keep-typed-messages/02-history-per-session`**: `fix(gui): keep the prompt history when switching sessions`
   - Move `DirectAgentView::cleared` into `PromptDrafts`, by session key, next to `sent`. No copy stays in the view, and
     no entry limit is added.
   - Outcome: `set-aside-draft-lost-on-session-switch.md`.
   - Tests: a draft set aside by sending a recalled message, and one cleared with Ctrl+C, are under Up after the view is
     dropped and made again, with their command record. Another session does not see them. A new UI session has none.
3. **`plan/keep-typed-messages/03-host-prompt-record`**: `refactor(supervisor): keep one record of every prompt's fate`
   - `D/prompts.rs`, prompt IDs everywhere, the states, what shows that a prompt was read, `flush` in one lock hold, the
     new checkpoint format with everything the later pull requests need in it, and the generated test for the host. The
     wire and what the user sees stay the same, except that a launch's first prompt now carries an ID (a field that
     exists, so no protocol bump) and that a prompt past 64 unread ones is refused, for which it carries a changelog
     fragment.
   - The lock change and `on_event` ignoring a closed runtime together fix what
     `prompt-released-as-restart-closes-shown-sent.md` describes. Its record is already in `TRIAGE_OUTCOMES_ARCHIVE.md`,
     as covered by this plan.
   - Tests: the state of a prompt at each end of a run, for each row of the table. Two and three prompts to a silent
     agent that takes prompts mid-turn: all are `Uncertain`. Output of an earlier command does not make a later prompt
     read. The answer to a split turn's request does. An answer lost in a gap, after which the next prompt is answered:
     both are read, and `/clear` is not held back. One prompt waits while 65 more are taken and taken back, and stays in
     the record. An old batch that settles after a newer prompt did does not push that one out. Formats 1 to 8 adopt as
     before, twice with the same IDs. The largest record, list, queue and write-ahead record still fit a checkpoint. A
     Restart between taking and sending bytes. Output that arrives after the close, followed by the host's end: the
     reading says unread. An adoption whose output tail has a late update from before the prompt was written: it stays
     unread. News about commands proves nothing. A prompt whose answer was lost in a gap, then `/clear`, then an exit:
     nothing is listed. An input that the host client refuses before sending. `launch_and_replayed_prompts_carry_no_id`
     changes with R-QEZRK, and `restored_prompts_take_fresh_ids_from_the_shared_counter` goes in PR 4 with the numeric
     ID.
4. **`plan/keep-typed-messages/04-stop-by-prompt-id`**: `fix: let escape take back a message still on its way`
   - `Stop::Queued`, `Prompt` taking back, the numeric ID's removal, `attention.rs` and the protocol version. Escape on
     a message still on its way takes it back if it waits by then. Nothing else that the user sees changes.
   - Tests: each `Stop` target against a prompt that waits, was just released, runs and has ended, with an agent that is
     not reading, and from an old attachment. Ctrl+C on a message that waits by then leaves it waiting. An older
     checkpoint's prompts can be taken back.
5. **`plan/keep-typed-messages/05-outbox`**: `fix: settle each sent message by its id`
   - `PromptsSaved`, `Prompts` with the record, the outbox and its table, messages during a `/clear`, the deletions, and
     the detach on a full backlog. Until PR 6, an unsaved prompt whose run ended is kept by the app under Up, and the
     host's warnings stay as they are.
   - Outcomes: `trailing-bind-run-clears-retracting-on-replacement.md`,
     `trailing-multiple-before-clear-in-flight-dropped.md`, `trailing-cutoff-prompt-note-claims-not-received.md`,
     `trailing-retracting-missing-before-clear.md` and `trailing-closed-run-cutoff-retraction-maybe-sent.md`.
   - Tests: one per row of the outbox table, by ID, on an open and a closed surface. Two identical texts with different
     files. A lost checkpoint reply. A smaller `accepted` after a rebuild. A take-back asked for before the send was
     saved. The largest record goes out beside a full snapshot. A message sent right after `/clear` reaches the new
     conversation. After a clear that failed, was refused, was cut short or was given up, it comes back, and the next
     message reaches the agent in the old conversation, from this viewer and from another. A reconnect in the middle of
     a clear: with a higher number it goes out, with the same one and the clear pending it stays held, and otherwise it
     comes back, also after a rebuild from an older checkpoint and in another run. A mode change sent on the old
     attachment does not reach the new conversation. Seventeen refusals at once end with the app attached again and
     every entry settled.
   - This is still the largest pull request. Do not split the outbox from its deletions: old and new side by side would
     keep the problem alive.
6. **`plan/keep-typed-messages/06-keep-undelivered`**: `fix: bring back messages an agent never got`
   - The list on both sides, the warnings, what Restart, `retire` and a rebuilt runtime carry, a failed clear, the last
     save at an orderly stop, and the removal of `clear_holds_refusal`. Removes the `TODO.md` entry.
   - Outcomes: `trailing-closed-run-discards-later-in-flight-prompts.md`, `restart-unwritten-prompt-unnamed.md`,
     `echoed-prompt-lost-at-supervisor-stop.md`, `trailing-rehydrate-failed-discards-recovery-warnings.md`,
     `trailing-restart-fallback-stale-queued-warnings.md`, `trailing-reopened-runtime-lost-prompt-unwarned.md` and
     `closed-run-carry-test-never-closes.md`.
   - Tests, host: three waiting prompts and one unwritten at an exit give four entries with whole texts, four warnings
     and one summary. They survive a checkpoint, a re-adoption, a Restart, a Restart after the host went too, a second
     Restart, a replay, and a new run that writes more than a transcript holds. A failed Restart changes nothing in the
     old run. Another agent's prompt that no checkpoint held is in the list after the host's connection is lost, and so
     after a reopened runtime. A run that fails while a new conversation's settings are made keeps the prompts that
     waited for it. A take-back gives no entry. The 129th entry drops the oldest and says so. 64 unread and 16 waiting
     prompts at one exit are all kept. A host that goes after a clear opened but before a checkpoint held it leaves the
     list to the Restart. A supervisor that restarts right after that checkpoint was accepted finds an empty list. An
     orderly stop right after a message was accepted and before it was saved, while the agent is printing, keeps it,
     whoever sent it, and the agent gets it once from the next supervisor. A host that doesn't answer doesn't hold the
     stop past its deadline. The test of what a Restart carries closes the old run for real. When a `/clear` ends
     between the decision to restart and the close, the transcript carried is the decision's, and the record and list
     are the close's. A replay that fails brings back the old transcript with the warnings given since it began, also
     when a Restart reads an old host in the middle of one. A Restart that reads an old host whose agent exited after
     its last checkpoint: each waiting prompt is listed once with its whole text and warned about below the separator,
     also after a replay. A failed start keeps such a host when it holds nothing but an open or undelivered prompt. A
     runtime reopened after a failed Delete warns of an unsaved permission answer and setting change too.
   - Tests, app: Up lists each text once and in place from a fresh view, also after replayed rows without IDs. A
     `/clear` leaves none.
   - Test, end to end: kill an agent with prompts waiting, restart the session, and find each text in a new viewer.

Other outcomes of that triage change the same functions and are not part of this plan, among them
`restart-during-load-drops-set-aside-history.md`, `trailing-adoption-discards-pin-child-info.md`,
`trailing-direct-agent-clear-allows-voice-autosubmit.md` and `overtaken-prompt-shows-turn-complete.md`. Read what has
landed for them and keep it. `trailing-clear-repeats-false-lost-input-warnings.md` and
`trailing-lost-refusals-count-toward-queue-limit.md` have a `discard` outcome: this work happens to remove both, and
their records stay as they are.

The `enforced_by` list of a rule cites some of the tests that go. Update it in the same pull request. The tests that pin
the old behavior change with the rules. Search `V/tests.rs` for tests of the deleted names, and move what a test guards
that is still promised. The planning review listed, among others:
`a_refused_prompt_comes_back_once_a_later_one_settles`, `a_dropped_refusal_holds_escape_back_but_not_ctrl_c`,
`escape_over_a_prompt_still_on_its_way_does_nothing`, `a_ready_relay_is_interruptible_without_a_local_send`,
`a_send_before_clear_that_a_reconnect_finds_held_is_settled`, `clear_leaves_a_missing_send_out_of_an_empty_editor`,
`the_agent_ending_drops_the_queue_and_counts_the_lost_prompts`,
`the_count_of_lost_prompts_leaves_out_one_in_the_prompt_history`,
`a_failed_setup_replaces_the_editor_and_drops_the_waiting_prompts`,
`a_lost_connection_drops_a_prompt_on_its_way_instead_of_handing_it_back`,
`a_connection_lost_before_the_next_draw_drops_the_prompt_waiting_to_be_put_back`,
`a_new_dropped_prompt_warning_takes_precedence_over_the_history_count` and the four `a_replacement_run_…` tests. On the
host: `a_clear_the_agent_does_not_complete_keeps_the_conversation`,
`a_clear_to_a_conversation_farhelm_cannot_record_keeps_the_old_one`,
`output_lost_while_clearing_never_leaves_it_half_done` and `a_restart_names_each_prompt_its_run_still_held`.

Every pull request carries its own changelog fragment. PR 6's says that closing the app keeps what the host had, not a
message that never reached it.

At the end of the plan, run the user-facing text review (`.agents/user-facing-text-review.md`).

## Done

Every pull request listed above exists as an open draft, holds its ledger and queue bookkeeping, and has passed its
review gate, and the latest `## Decisions` entry in this file, if there is one, is satisfied. Delivering the report is
your closing step, not part of the goal. Merging is not your job.

## Effort

`efforts/direct-agent-slash-and-clear.md`

## Spec compliance

The planning review checked this plan against the module spec tree. `plans/.agents/executing.md`, "Executing one plan",
steps 8 and 11, run the review again on the built work, and `.agents/spec-compliance-review.md`, "Repeating a review",
says when a pass has to be repeated. Each rule edit below belongs in the pull request named with it. A rule change that
needs the maintainer and is not listed here is a block. Verified local text and spec corrections do not restart ordinary
code review, scope reassessment or unaffected runtime checks.

Each pull request that changes a rule below by the maintainer's decision also adds one dated entry to that rule's
`HISTORY.md` under `spec-lore/`: the rule IDs, what was decided, the date (2026-12-24 unless this file gives another),
and the triage outcome if there is one. Where the history already records a choice this replaces, the entry says so
(R-SMCM7, R-4DGJ9). Also replaced: that a refusal past the backlog is dropped (2026-12-22, R-HCKBW and R-1RGP7), that
Restart drops held prompts (2026-12-14, R-ACCKR), and, for messages during a `/clear`, the text of 2026-12-13 that
prompts go to the host "at once". Two more: that a lost message's text goes "neither to the editor nor to the prompt
history", and that the view keeps no copy of it (R-A70GF, 2026-12-23), by the later answer that a message which never
reached the host is kept while the app runs; and the refusal of Restart while a clear holds messages (2026-12-13,
`trailing-clear-restart-held-prompts`), which existed because those messages were lost.

### Must honor

- R-PXT0D, `crates/farhelm-supervisor/src/hosts/terminal/CONTRACT.md`: input is never resent.
- R-PSX9S and R-NVPBC, R-7VNHE and R-QT6HH: detach codes and what the app does with them. R-4DZA6, R-9Z1BY and R-G31KT:
  frame and attachment limits. R-QNCX4: input is saved at once. R-2AHS7 and R-ZHVGQ: what Restart asks. R-AM9XZ and
  R-X79PX: activity. R-R6TZG: new notes and counts reach assistive technology.
- R-CQ5K5: one viewer client per session, taken over atomically.
- R-D4659, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`: another agent's prompt to an ended run is refused
  to its sender. R-W79B6: nothing is lost in silence.
- R-FTVTY, `INTERNALS.md` beside it. R-HADPJ: an unreadable checkpoint is refused, never guessed at.
- R-BXCXR, `crates/farhelm-proto/src/direct_agent/INTERNALS.md`: one sample per message.
- R-GHG95, R-BHMV9 and R-62WE3, `crates/farhelm-proto/CONTRACT.md`: protocol versions. R-M429Y, same file: a marked
  Replace refuses a run with unread output.
- R-KAMR0, `CONTRACT/session-status-row.md`, and R-8XZ82, `CONTRACT/notifications-alerts.md`: a stop is user input.
- R-8D35C, `CONTRACT/durability-and-upgrades.md`: what a reboot loses. R-VVYHG and R-0HQSX, `CONTRACT/direct-agents.md`.
- R-KD04V, `CONTRACT/helm-connection.md`, and R-PFA82 and R-J76YW, `crates/gui/farhelm-gui/src/store/CONTRACT.md`: what
  goes with the UI session.
- R-P62NG, `CONTRACT/session-creation.md`: a Restart never sends a launch's first prompt again.
- R-1S9PD and R-51AQN, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, and R-P8XKC and R-67S0N, `CONTRACT.md`
  beside it: the history keeps text, a returned prompt stays a prompt even if it reads `/clear`, and host words are
  drawn as host text.
- R-2N7QS, R-B403W and R-97RYH: the outbox settles on the direct-agent stream alone and ends with the UI session.
  R-H800G, R-X7RG1 and R-MQKCY.
- R-27FD6, `CONTRACT/voice-dictation.md`: the voice preamble. R-Q6JN1: recordings come back with their prompt.

### Must change

Every edit follows from the decisions and choices above. The current texts are from before `stop-first-then-clear`,
`chat-answers-match-the-screen`, `failed-restart-keeps-conversation` and `keep-dictated-speech`. Read them again, keep
what those plans added, and delete the discard clauses only if they are still there.

**`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`**

- **R-ZE9PQ** (PR 1). After "The snapshot and the live events after it are taken together, so nothing falls between
  them." add: "The snapshot is taken in the same hold of the attachments lock that ends the attachment it replaces
  (R-HCKBW), so input sent on that attachment is either in the snapshot or never reaches the agent."
- **R-ZE9PQ** (PR 5). "a viewer starts from the snapshot's list, with each prompt's id," becomes "a viewer starts from
  the snapshot's list, with each prompt's ID,". Add: "So is the record of prompts (R-ACCKR), which lets a viewer settle
  every prompt it sent, and (PR 6) the list of undelivered ones. Both follow the snapshot in messages of their own,
  before any live event." `PromptsSaved` joins what is live only, and the reasons for a detach gain "whose refusals fill
  their backlog", in summary and detail.
- **R-ACCKR**, summary (PR 3 for the record and its bound, PR 4 for the IDs, PR 6 for the list).
  - Current: "(up to 16 prompts and 128 KiB, refusing past either), each with an id unique in the supervisor process and
    fresh after every rebuild from a checkpoint; every change reaches live viewers as one whole-queue update, and
    prompts the run can never send are dropped with a warning each (detail)."
  - Planned: "(up to 16 prompts and 128 KiB, and 64 sent but not known to be read, refusing past any); every change
    reaches live viewers as one whole-queue update. The runtime records the fate of every open prompt and of the 64
    settled ones it took last, by the prompt's ID and in the order it took them, and says when a checkpoint holds each.
    A prompt the agent did not get, or may not have got, is kept with its whole text in a list beside the transcript
    (detail)."
- **R-ACCKR**, detail. The paragraph "Each prompt gets an id when it joins the queue …" is replaced (PR 4; its sentences
  on the record and on a repeated ID come in PR 3) by: "Every prompt has one ID for its whole life (R-QEZRK), kept in
  checkpoints. One from a checkpoint older than IDs gets an ID derived from the run and its place, the same at every
  adoption. The runtime refuses a prompt whose ID its record holds. The record says of each prompt whether it waits, was
  sent, was taken back, was not delivered or may not have been, and whether an accepted checkpoint holds it. It carries
  the number of prompts taken and an ID of its own, both of which a Restart carries on, so a viewer that finds its
  prompt missing, with at most 64 taken since it sent it, knows that the prompt never arrived."
- **R-ACCKR**, detail. The paragraph "Prompts the run can never send are dropped …" is replaced (PR 6) by: "When the run
  ends, fails or loses its session, or a Restart closes it, each prompt that is still open is settled. One that was
  never handed to the agent's host, or that the host discarded, was not delivered. One that was handed over and that the
  agent is not known to have read may not have been. The agent is known to have read a prompt when it answered the
  prompt's own request or that of the turn the prompt split, when it is known to have read a later one, when it named a
  new conversation for a `/clear` asked for after the prompt was written, or when it sent something for this
  conversation that only work on a prompt makes, and not news about commands, settings, modes or usage, after the prompt
  was written while nothing earlier was unanswered or running. For a prompt whose write is found only when the host is
  adopted, output from before the adoption counts only if it answers the prompt's own request. That Farhelm ended the
  prompt's turn shows nothing. Each such prompt goes into the list of undelivered prompts with its whole text and files,
  and gets a warning, and one more gives the counts when there are several. So does a launch's first prompt that was
  never sent, one the host discards on a run that goes on, one that was held for the new conversation of a clear whose
  setup failed the run or lost the agent's input, one from a checkpoint older than this rule that waited for a clear
  that opened nothing, and one that a lost connection to the agent's host left out of the last checkpoint, whoever sent
  it. The list is not part of the transcript, so neither its bounds nor a `session/load` replay touch it. It outlives
  viewers, the app and the supervisor, and a Restart carries it, also when the host is gone (`INTERNALS.md`, R-BQ832).
  It holds 128 prompts and 1 MiB of text. Past that the oldest go, with a warning. A prompt the user took back is not in
  it. A `/clear` empties it: the checkpoint that first holds the new conversation holds an empty list, and the runtime
  drops its own copy once that checkpoint is accepted (R-BWGME). Accepted gaps: output that the agent had already
  produced when a prompt was written counts as having read it, so such a prompt can be lost unnamed; a prompt that an
  older version had written before the update is not listed; one taken after the last accepted checkpoint is lost with a
  supervisor that crashes (an orderly stop saves it, R-4TAK1), unless the app that sent it still runs; it goes with a
  host that ended while no supervisor was reading it (R-8D35C), and with a host that is gone once the supervisor holding
  it for the next Restart stops (R-VVYHG). A prompt whose text is too long for the list, or whose row was already
  dropped, is listed without it, and a recording comes back as its file only (R-Q6JN1)." Keep the sentences on the one
  queue update after the warnings, on where a Restart's warnings go, and on giving each warning again after a replay.
  Keep the sentences on when a run can never send (a failed start, a Guarded setup, a closed stream, a broken stdin
  during a clear, an unusable conversation ID), and the last sentence on a ready run whose stdin breaks, which now ends
  "is listed as undelivered, with a warning". The first sentence's "while a conversation clear runs (R-BWGME)" gains "(a
  viewer's only once the new conversation is named)" (PR 5), and the bounds gain "With 64 prompts sent that the agent is
  not known to have read, a further one is refused, saying that it is not reading." (PR 3).
- **R-650Q4** (PR 6). Current: "may be gone: each lost message or queued prompt gets a warning, one each." Planned: "may
  be gone: each lost message other than a prompt gets a warning. A prompt that the replaced runtime had taken and the
  restored record lacks was never sent. The new runtime lists it as undelivered (R-ACCKR), whoever sent it." And "A
  message lost to a broken stdin is shown as a notice" gains "and a prompt is listed too".
- **R-650Q4** (PR 5). In the detail's second paragraph, "Its replacement warns that prompts discarded or taken back may
  still go and to check the current queue, since nothing else would tell the user." becomes "Its replacement shows them
  waiting again, and the user can take them back again." The summary's last clause, "and uncheckpointed live-core
  retractions", goes, and "an accepted checkpoint is announced for the prompts it first holds" is added.
- **R-650Q4** (PR 3). Add: "Taking a message's bytes for the host and marking it handed over are one step under the
  runtime's lock, which a close also takes. So a Restart finds each message either never handed over or handed over."
- **R-HCKBW** (PR 4). In the summary, the retraction clauses go and the targets gain a queued prompt. "its queue update
  names the id" becomes "names the prompt's ID". Input from an attachment older than a rebuild
  (`chat-answers-match-the-screen`): "A stop aimed at a queued prompt from such an attachment does nothing, silently.
  Any other stop from one is refused." (PR 5) "A clear that opens a conversation makes an attachment old in the same
  way." In the summary, "(a retraction from one does nothing, silently)" becomes "(a stop aimed at a queued prompt from
  one does nothing, silently)" (PR 4), and "last rebuilt its state from a checkpoint" gains "or a clear last opened a
  conversation" (PR 5). "A retraction (`RetractQueued`, …) names a waiting prompt by the id the viewer was shown
  (R-ACCKR)" becomes "A stop aimed at a queued prompt names it by its ID". "restored under a fresh id" goes. Add: "A
  stop aimed at a prompt the viewer saw only as sent cancels the turn it started, if that is still open. If it waits,
  the stop says whether to take it back, to cancel the older turn the viewer saw, or to do nothing, in one step. A stop
  aimed at a prompt shown waiting never cancels a turn." (PR 5) The sentence that begins "The desktop app reads a prompt
  still unanswered when a later one of its own is echoed or queued as refused" goes.
- **R-HCKBW**. Add: (PR 5) "A viewer that does not take its refusals is detached, to attach again."
- **R-BWGME** (PR 6). Added: "It keeps the record of prompts and empties the undelivered list (R-ACCKR)." The summary's
  "While the clear's setup holds prompts for the new conversation and the agent runs, Restart and Restart with refuse
  before detaching viewers, to retry after delivery." goes, and so does its counterpart in the detail. Add in both (PR
  5): "While a clear waits for the agent to name the new conversation, a viewer's prompt is refused by its ID; the app
  holds the user's messages until then, and gives them back if the clear ends without a new conversation (R-A70GF)." In
  the detail:
  - (PR 5) "waits and goes to whichever conversation the clear leaves" becomes "a viewer's is refused until the agent
    has named the new conversation, and after that waits for its settings; another agent's waits and goes to whichever
    conversation the clear leaves".
  - (PR 6) for a clear that was refused, failed, was cut short by lost output or was ended by a stop: "prompts held for
    it go to the conversation that stays; one restored from an older checkpoint is listed as undelivered".
  - (PR 6) "drops the prompts held for it, each with a warning", for a broken stdin, becomes "lists the prompts held for
    it as undelivered (R-ACCKR)".
  - (PR 6) "so Restart and Restart with refuse …" goes, through "to give it up".
  - (PR 5) "The snapshot numbers the conversations that clears have opened in the run, so that a viewer knows whether it
    is looking at a new one."
- **R-AE47K** (PR 3), with R-HADPJ and R-FTVTY: its list of formats gains the new one. "It holds the record and list of
  prompts, the number of conversations opened, the ID of the prompt that started the turn, and the open requests of
  split turns, all frozen types that refuse unknown fields. An older format that holds any of them is refused, and so is
  a record or list past its bounds or with a repeated ID. Older formats restore with IDs derived from the run, an empty
  list, and a written prompt taken as read."
- **R-D4659** (PR 4): its mentions of the queue ID, if any are left.
- **R-PS4ZX** (PR 4). Summary, "refusing new input (except a retraction, which sends nothing, R-HCKBW)", and detail, "a
  viewer's retraction, which sends the agent nothing, is still taken" and "Viewer input other than a retraction is
  refused while the output waits": "a retraction" becomes "a stop that takes back a waiting prompt". Add: "A stop that
  would cancel something is refused then." (PR 3) The bounds gain those of the record and the list, and "so this bound
  is what limits a flood of them" becomes "so this bound and R-ACCKR's on unread prompts limit a flood of them".
- **R-A6JEC** (PR 6). "each prompt held while the session started is dropped with a warning that quotes its start, …"
  and, for a restored run, "each prompt it holds is dropped with such a warning when it is restored": both become "is
  listed as undelivered (R-ACCKR)". Later prompts are still refused.
- **R-S4ME6** (PR 5). "those that arrive while a conversation clear runs wait for the conversation it leaves, then go
  the same way (R-BWGME)" becomes "a viewer's prompt is refused while a clear waits for its new conversation, and one
  that arrives after that waits until the new conversation is ready; another agent's waits and goes to whichever
  conversation the clear leaves (R-BWGME)".

**`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`**

- **R-BQ832**, summary and detail (PR 6). The refusal "while a clear holds prompts" goes. "only the prompts its dropped
  core still held, or, when it was reopened after a failed Delete or Restart and never adopted the host, those the
  closed runtime held, which the Restart names" becomes "only its record and list of prompts (R-ACCKR), or, when it was
  reopened after a failed Delete or Restart and never adopted the host, those of the closed runtime". Every other "a
  warning for each prompt it still held" becomes "a warning and a place in the list for each prompt the agent did not
  get or may not have got". The detail's paragraph "A run whose conversation clear still holds prompts for the
  conversation it is setting up …" and its later clause on a prompt that a clear still holds go. What
  `failed-restart-keeps-conversation` added, "It carries that transcript, and names the prompts waiting there besides
  any the runtime still held.", becomes "It carries that transcript with its record and list of prompts, settles what is
  still open there as when a run ends (R-ACCKR), and adds what the closed runtime held and those lack, by ID." Add:
  "What a Restart carries is a copy. The old run is not changed by it. The list goes along whichever conversation the
  Restart resumes, and it and the record are always those at the close, also when a clear finished in between and the
  transcript carried is the one from the decision, or, when an older host was read, that host's with what the closed
  runtime held added. Replace and Delete drop it with the session." And "except the host read above when it held a
  transcript or waiting prompts:" becomes "except the host read above when it held a transcript, or prompts that were
  still open or undelivered:".
- **R-4TAK1** (PR 6, `echoed-prompt-lost-at-supervisor-stop.md`). Summary: "and takes no final checkpoint" becomes "and
  saves once more only what it accepted from users and other agents and no checkpoint holds". Detail: the sentence "An
  input change missing from that checkpoint, … (`CONTRACT.md`, R-650Q4)." becomes "Input that the runtime accepted and
  no accepted checkpoint holds yet is saved once more before the runtime lets go of its host, within the stop's
  deadline, and nothing is sent to the agent after the close. What the host does not accept in time, and what a crash
  cuts off, can be lost. An app that sent it and still runs gives it back (the interface's R-A70GF). Another agent's
  prompt is lost." The sentence in `CONTRACT.md` beside it, "Even an orderly stop takes no final checkpoint (R-4TAK1),
  so observations since the last checkpoint can disappear on adoption.", becomes "An orderly stop saves only unsaved
  input (R-4TAK1), so observations since the last checkpoint can disappear on adoption." The module docs of
  `S/service/core/direct_agents.rs`, "Orderly stop", say that nothing needs saving first: correct them too.
- **R-05KGH** (PR 6). "What a later read still needs is kept: the queued prompts," becomes "the prompts' record and
  list,". Keep the sentence that `failed-restart-keeps-conversation` edits.

**`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`**

- **R-KTME5** (PR 6). "only a warning for each prompt a runtime here still held when the host went" becomes "only its
  record and list of prompts and a warning for each that did not reach the agent, or may not have, when the host went".

**`crates/farhelm-supervisor/src/service/core/CONTRACT.md`**

- **R-E4NJS** (PR 3). "no receipt store or idempotency key" stays true for other agents. Add to the detail: "The
  runtime's record of what became of a prompt (R-ACCKR) is for viewers. Each delivery here gets a new ID, so a retry is
  still a new prompt."

**`crates/farhelm-proto/CONTRACT.md`**

- **R-1RGP7** (PR 5). "refusals past that are dropped, whatever their reason; the viewer already has refusals waiting. A
  dropped refusal of a prompt is settled later (R-A70GF). A dropped question-response refusal settles when the question
  resolves or the viewer reconnects." becomes "a viewer that lets them fill up is detached, and settles everything from
  the snapshot when it attaches again (R-A70GF)." Its summary likewise, and what `stop-first-then-clear` added on a
  dropped refusal of a clear goes.
- **R-7KWMV** and **R-77XBE**, `crates/farhelm-proto/src/direct_agent/CONTRACT.md` (PR 5, the list in PR 6): the bounds
  of the record, the list and one `Prompts` message live here too, since a viewer concludes from the record's 64 settled
  prompts that a missing one never arrived. The encoding of a waiting prompt, and so its measure, stays.

**`crates/farhelm-helm-client/CONTRACT.md`**

- **R-GTBE3** (PR 4). "prompts and retractions" becomes "prompts and stops". It cites R-A70GF for a prompt being sent
  once, stamped for its attachment: keep that statement there.

**`crates/farhelm-helm/src/session_list/INTERNALS.md`**

- **R-QFDQ8** (PR 4). `retract_queued` leaves its list of tags.

**`crates/farhelm-proto/src/direct_agent/CONTRACT.md`**

- **R-QEZRK** (PR 3 for the first prompt and a repeated ID, PR 4 for the rest).
  - Summary, planned: "Every prompt has an ID that is unique across apps and sends, made by the app that sends it, or by
    the supervisor for a launch's first prompt and another agent's. It names the prompt everywhere: in the queue, on its
    `UserPrompt`, in a refusal, a stop, a saved notice, the undelivered list and the record. The agent never gets it.
    The supervisor refuses an ID its record holds."
  - Detail: "It is absent on `session/load` history and on a transcript row saved before every prompt had one." The
    sentences on the held prompt's own `id` and on repeats go.
- **R-6A50T** (PR 5; the queue ID in PR 4, the list in PR 6). Summary: "held prompts with the supervisor's ids and the
  app's prompt IDs" becomes "held prompts with their prompt IDs, and the record and list of prompts follow it". The
  paragraph "Each held prompt carries a queue id the supervisor gave it …" keeps its second half and loses the ID that
  changes. The passage from "A viewer whose prompt's fate a reconnect cut off therefore looks for that ID" to "its fate
  stays uncertain (R-A70GF)." becomes: "Beside the snapshot goes the record of the open and the last 64 settled prompts,
  how many were taken in all, the record's own ID and the list of undelivered prompts (R-ACCKR), in messages that
  directly follow it. A viewer settles each prompt it sent from that record alone (R-A70GF), never from the prompt's
  text or its place." "Attach sends one snapshot then live events" gains the record and list, before `ReplayComplete`,
  and so does R-ZE9PQ's "Attach serves one snapshot, `ReplayComplete`, then live events". The snapshot gains the
  conversation number, and its pending clear says whether the agent has named the new conversation. The list of
  live-only messages, which a transcript refuses, gains `PromptsSaved` and `Prompts`.
- **R-MG4R6** (PRs 4 to 6): the stop also takes back a queued prompt, in place of the retraction; and the live messages
  gain the saved notice and the prompts' record and list. Summary: "prompt retraction and refusal" becomes "stops,
  refusals, saved notices and undelivered prompts".

**`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`**

- **R-A70GF** (PR 5, with the sentences on the list in PR 6). The rule is rewritten. Its summary: "Beyond R-PXT0D,
  nothing is resent. The app keeps its own copy of every prompt it sends until the supervisor says that the prompt is
  saved, refused, taken back or listed with its text; one being taken back waits for that answer. While a `/clear` waits
  for its new conversation, it holds what the user sends and gives it back if none opens. After a reconnect the
  snapshot's record settles each one by its ID (table in detail). A prompt that never arrived goes back into an empty
  editor of an open surface, and otherwise to the prompt history. One whose fate nobody knows goes to the history and is
  called possibly delivered. One note names the first and counts the others and the files to add again." Then the
  present sentences on when a put-back note goes, on settings, on the order of count and quote, and the last one: "No
  note says that a prompt that had only files is in the history or that Up recalls it." The kept paragraphs that name
  the old notes, "one named as uncertain at `/clear`, and the note about prompts dropped or replaced all stay" and "A
  Restart's note adds the count to its own.", are rewritten for the one note. Its detail: the outbox table and what
  "gives it back" means, from this file, in place of the paragraphs up to "The note saying a prompt is back in the
  editor". These promises in the replaced paragraphs stay: chips alone are a draft that is never overwritten, chips come
  back under the names they showed, the count stands before the quote, and the sentence on files alone that
  `chat-answers-match-the-screen` added. The paragraphs after that stay, without "A warning naming a prompt dropped
  because its run closed still takes precedence over that count." and the summary's "unless a closed run's
  dropped-prompt warning takes precedence". The accepted gaps that this work removes go: the refusal dropped past the
  backlog, the trimmed row read as unsent, a `/clear` from another viewer during a reconnect, a prompt saved without an
  ID, and a Restart that leaves no row. New: "Accepted gap: after a `session/load` replay, a prompt that was delivered
  after all is under Up twice." And: "Accepted gap: closing the app, or a reset of its window's connection to the helm
  (R-KD04V), loses a prompt that the host has not saved."
- **R-CZFGC** (PR 2; the outbox in PR 5, where "a prompt on its way, a retraction not yet answered, an answer to a form
  on its way (R-YC4WY), a prompt waiting to be put back" becomes "an outbox entry that this attachment can still settle,
  an answer to a form on its way (R-YC4WY)"). In the summary, "a note naming prompts only it holds" becomes "a note
  about prompts the user has yet to deal with". The detail's "or a note naming a prompt whose only copy it holds: one it
  dropped, could not vouch for, or handed back to its own prompt history rather than the editor" becomes "or a note
  naming or counting a prompt the user has yet to deal with. The history and the outbox outlive the surface (R-F8PMQ,
  R-A70GF); the note is worked out from them again".
- **R-F20D9** (PR 5). "until its echo, the queue update that lists it, its refusal, or a new snapshot settles it" goes
  by the outbox, and the detail's `Sending` paragraph, from "Go by the queue the supervisor last reported" to "so
  `Sending` returns with it.", becomes "It goes by the outbox: an entry sent on this attachment and neither queued,
  refused nor settled." (PR 6) "The warning for an undelivered prompt quotes its start, says whether the agent may have
  got it, and counts its files."
- **R-48NJ4** (PR 5). "each attachment starts with its one snapshot" becomes "each attachment starts with its one
  snapshot, followed by its prompts' record and list, before any live event". Added to the detail: "A catch-up that goes
  quiet after the snapshot but before the last of these is not a fault. The attachment goes live when the last one
  comes." If `direct-history-survives-restart` has landed, this goes after its "the surface does not wait for the
  marker."

**`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`**

- **R-F8PMQ** (PR 2). "to the view's prompt history (detail)" becomes "to the session's prompt history, which is kept
  for the UI session too (detail)", and the detail's "the view's in-memory prompt history (not `drafts::PromptDrafts`,
  matching a draft cleared with Ctrl+C)" becomes "the session's prompt history, which `drafts::PromptDrafts` keeps for
  the UI session with drafts cleared with Ctrl+C and prompts handed back". (PR 5) The outbox is named beside them.
  (PR 6) In the order under Up, an undelivered prompt stands after the prompt that was the last one when it was settled.
- **R-DBDAA** (PR 4 for the keys, PR 5 for settling). Escape on a prompt still on its way takes it back if it waits by
  then. A launch's first prompt has an ID now, so no press waits for a turn's start. The paragraphs on settling a
  take-back that a reattach cut off point to R-A70GF. These go: "one still on its way to the host's queue (which has no
  queue id yet)", "A reconnect cuts the wait off …" to "an accepted gap", "A prompt can still show as sending after a
  dropped refusal (R-A70GF)", and "Should the refusal of a prompt on its way to the host's queue have been dropped …".

**`CONTRACT`**

- **R-ATSYP**, `direct-agents.md`. (PR 5) "If a send predating the command appears neither sent nor held on reattach,
  the app names it as uncertain without putting it back in the editor." becomes "A message sent while a `/clear` is
  under way goes to the new conversation or comes back, and never goes to the old one." (PR 4) "If that prompt waits by
  then, the press does nothing, and the next one takes it back." becomes "Escape takes it back if it waits by then, and
  either key stops its turn if it runs." (PR 5) "the desktop app keeps none" and "Enter sends a prompt to the host at
  once, whatever the agent is doing short of waiting on a form" gain: "While a `/clear` waits for the new conversation,
  the app holds what the user sends, shown as `sending…`, and closing the app loses it." The summary's "go straight to
  the host's single prompt queue" gains "(held in the app while a `/clear` opens a new conversation)". (PR 3) Beside the
  queue's bounds: "So is a prompt when the agent has not read the last 64." (PR 6) "Restart starts the new run with an
  empty queue and names each prompt the old run still held in a warning (one a reboot ended goes unnamed, R-8D35C). A
  prompt still on its way from the app when another run replaces the old one never goes to the new run; the app drops it
  with a note (R-A70GF)." becomes "Restart starts the new run with an empty queue. Every message the old run held, or
  had not handed to the agent for certain, is named in a warning, and Up brings back its text, as it does for every
  message an ended agent did not get, until a `/clear` opens a new conversation or 128 newer ones or 1 MiB of text take
  its place, which a warning says (R-ACCKR; one a reboot ended goes unnamed, R-8D35C). A message still on its way from
  the app when another run replaces the old one never goes to the new run; the app gives it back or keeps it under Up
  with a note (R-A70GF)."
- **R-P2FZ3**, same file (PR 5). "(lost agent output can end it early, R-F20D9)" goes, and so does the test
  `only_lost_output_ends_sending_for_an_unsettled_prompt`.
- **R-QHC43**, same file (PR 6). Added: "A `/clear` that opens a new conversation also removes from under Up the
  messages that the old one's agent did not get or may not have got. One that is refused or fails removes nothing."
- **R-QHC43** (PR 5). Added: "If a reconnect leaves a message's fate unknown, the app says so and keeps it under Up
  (R-A70GF)."
- **R-TK73X**, `sessions-restart.md` (PR 6). "but had prompts waiting carries only those warnings" becomes "but had
  messages that did not reach the agent, or may not have, carries only those and their warnings". Its example of prompts
  the previous run "still had waiting" changes to match.
- **R-BPTZ2**, same file (PR 6). "while the agent runs and the clear still holds a prompt for its new conversation as
  the old run closes, Restart refuses, to try again once it has been sent (the supervisor's direct-agent rules);"
  becomes "a prompt the clear still holds as the old run closes is kept as one the agent did not get (R-ACCKR);". The
  next clause stays.

### Concern answers

- R-3BX7G (supervisor wire): yes. PRs 4 to 6 change the direct-agent stream. Bump `PROTOCOL_VERSION` in each unless the
  current one has not shipped. Contracts: R-GHG95, R-BHMV9, R-62WE3, R-MG4R6, R-6A50T, R-QEZRK.
- R-6D400 (terminal and agent host wire): yes, for the checkpoint's content only. The agent host stores it as opaque
  bytes, and no host frame changes. Contracts: R-AE47K, R-FTVTY, R-HADPJ, `crates/agent-host/CONTRACT.md`,
  `crates/terminal-host/SPEC.md`, `SHARED/running-sessions.md`.
- R-RDJKN (release site and web), R-C5698 (installer and updater layout): no.
- R-ZM4W8 (persisted state): yes, the agent host's checkpoint only. Contracts: R-AE47K, R-HADPJ, R-FTVTY. The helm's and
  supervisor's stores do not change.
- R-QMPWJ (running sessions): yes. Agents started by an older version are adopted from formats 1 to 8. Contracts:
  R-AE47K, R-FTVTY.
- What an older or newer component sees: a peer of another protocol version is refused at the hello. An older supervisor
  refuses the new checkpoint format and leaves the host untouched (R-HADPJ), as with every format before.
- What survives a restart: undelivered messages and the record survive app and supervisor restarts with the checkpoint,
  and an agent Restart by being carried. The app's outbox and history last for the UI session.
- The CLI surface agents are taught, or what an agent sees in its terminal: no.
- Destructive action: yes. Restart is no longer refused while a `/clear` holds messages, since those are now kept. A
  `/clear` also removes the undelivered messages of the old conversation. Contracts: R-BQ832, R-BPTZ2, R-ZHVGQ, R-2AHS7.
- An outbound connection, credential flow or trust decision: no. Message text is kept on the session's host, where the
  transcript already holds the messages that were sent.
- A per-harness or per-provider branch outside the allowed places: no.

### Routing

```
python3 -B scripts/spec-for crates/gui/farhelm-gui/src/direct_agent/view.rs crates/gui/farhelm-gui/src/direct_agent/transcript.rs crates/gui/farhelm-gui/src/drafts.rs
python3 -B scripts/spec-for crates/farhelm-supervisor/src/direct_agent/runtime.rs crates/farhelm-supervisor/src/direct_agent/acp.rs crates/farhelm-supervisor/src/direct_agent/checkpoint.rs crates/farhelm-supervisor/src/direct_agent/transcript.rs crates/farhelm-supervisor/src/service/handlers.rs crates/farhelm-supervisor/src/service/direct_stream.rs crates/farhelm-supervisor/src/service/core/direct_agents.rs crates/farhelm-proto/src/direct_agent.rs crates/farhelm-helm/src/attention.rs crates/farhelm-helm/src/session_list/INTERNALS.md
python3 -B scripts/spec-for --part direct-agents
python3 -B scripts/spec-for --part sessions-restart
python3 -B scripts/spec-for --part helm-connection
python3 -B scripts/spec-for --part durability-and-upgrades
python3 -B scripts/spec-for --part session-creation
python3 -B scripts/spec-for --part session-status-row
python3 -B scripts/spec-for --part notifications-alerts
python3 -B scripts/spec-for --part voice-dictation
```

## Release note

No release note needed.
