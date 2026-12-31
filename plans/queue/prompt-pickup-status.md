# Show whether the agent has picked up a message

When I send a message to an agent that is busy, I can't tell whether it has the message or is still waiting for a tool
call or the turn. Say so under the message, quietly, until it is settled. For Claude also stop adding a warning to the
conversation when it hasn't started after a minute, and say why a prompt went nowhere when one of its hooks blocked it.

This plan covers the Farhelm interface for Codex, Claude and Antigravity. It runs after `context-after-compact.md`,
which rewrites several of the rules and files below, adds checkpoint format 17 and moves the Claude adapter to version
2. The current rule texts quoted here are that plan's delivered ones. If landing reworded one, keep its meaning and make
the same change to the new wording.

## The mock is part of done

The maintainer approved [Prompt pickup](https://snippets.scode.org/s/farhelm-prompt-pickup/) and asked that its look be
part of the definition of done, so that the result doesn't look different from what was agreed. The approved source is
`scode/snippets` commit `80a0645da9cfaf3de55138e1fcc2ee305bc4adfe`:

- `snippets/farhelm-prompt-pickup/index.html`, SHA-256
  `44515471d91507912b83f6d6fc9b86e7362872f405c595d896a829f223093739`
- `snippets/farhelm-prompt-pickup/demo.js`, SHA-256 `e59ba7adb81b36a7a73ab4c0391205cc27708b58a4356fbb68ae3bdf7c4f8125`
- it links `snippets/stylepacks/default1/style.css` from the same commit

Use exactly that revision even if the live page has changed since. Get it before writing any interface code, check the
two hashes and keep the source and reference frames with the plan's evidence. If it can't be had, block the visual
sign-off under execution step 10. Never redraw the target to fit the implementation.

A link such as `#codex@24` opens one paused frame. These are the acceptance frames. Reproduce each one in the real
desktop app with a deterministic fixture and compare it with the mock.

| Frame        | What the app must show                                                                                                                                                                                  |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `codex@5`    | An ordinary prompt Codex took within a second. No line under it.                                                                                                                                        |
| `codex@14`   | A message sent while a command runs, one second ago. It is the last row, dim, with the `◌` mark and no `queued`. No line under it yet.                                                                  |
| `codex@24`   | The same row with `Waiting for the current step · 11s` on a second line, just as dim, aligned with the message's text. The activity line still shows the command. Nothing in the strip says `1 queued`. |
| `codex@36.5` | The dim row is gone. The message is an ordinary tinted prompt row at its place in the conversation.                                                                                                     |
| `codex@56`   | The finished turn. No trace of the wait.                                                                                                                                                                |
| `turn@14`    | A message sent during a Claude turn. The dim `◌` row says `queued`, and the strip says `1 queued`. No line under it yet.                                                                                |
| `turn@24`    | The same row with `Waiting for the turn to end · 11s` under it.                                                                                                                                         |
| `turn@38`    | The command is done but the turn isn't. The row still waits and its time goes on.                                                                                                                       |
| `turn@43`    | The turn ended. The message is a tinted prompt row with nothing under it, and the activity line says `Waiting for Claude (2s)`.                                                                         |
| `idle@5`     | A prompt to an idle Claude. Nothing under the row. The activity line says `Waiting for Claude (3s)`.                                                                                                    |
| `idle@14`    | `Not picked up yet · 12s` under the tinted row, outside the tint, dim, aligned with the prompt's text. The activity line says `Waiting for Claude (12s)`.                                               |
| `idle@82.5`  | `Not picked up yet · 1m 20s` and `Waiting for Claude (1m 20s)`. No warning in the conversation.                                                                                                         |
| `idle@88`    | Claude answered. The line under the prompt is gone without a trace, and the activity line says `Working`.                                                                                               |
| `hook@2.6`   | The prompt was just sent. `Waiting for Claude (0s)`.                                                                                                                                                    |
| `hook@5`     | An amber line with a `·` mark right under the prompt says `Blocked by a Claude hook:` and the reason. No activity line, no `Turn complete`, no copy of the prompt.                                      |
| `hook@12`    | A long reason on one wrapped paragraph, cut with `…`. The earlier blocked prompt keeps its own line.                                                                                                    |
| `agy@14`     | A message sent during an Antigravity turn is an ordinary tinted prompt row at once. No line under it yet.                                                                                               |
| `agy@24`     | `Sent, can't confirm pickup` under that row, dim, without a time.                                                                                                                                       |
| `agy@40`     | An answer that proves the read. The line is gone.                                                                                                                                                       |

The mock's remaining frames (`turn@5`, `turn@58`, `idle@97`, `agy@5`, `agy@54`) show ordinary turns before and after. No
pickup line may show in them.

Match the words, the row a line belongs to, its place directly under the message, alignment, mark, color, how dim it is,
the delays and what each line turns into. The mock decides these. Take from the app, not the mock: exact font metrics
and spacing, wrapping at a given width, the spinner's drawing, the strip, and time units past an hour. The player, its
captions and buttons, playback speed, the fixture's words and the scripted moment at which an agent answers are
illustrative. The strip in the mock leaves out the `Experimental` notice and Codex's Queue button. Keep both. Write
`can't` with the app's plain apostrophe.

Capture every frame above from the real app at 1050 by 920 and at 390 by 980 pixels, next to the mock's pane at the
matching width, both dark. Put each pair side by side, look at them, write down every difference and either fix it or
name the item in the paragraph above that covers it. An unexplained difference blocks delivery. Give both captures of
every pair to each PR reviewer whose PR draws any of this, and require an explicit verdict on the look, separate from
the one on the code. Do the comparison again on the final stack. Put the pairs and verdicts in the plan's evidence, and
the outcome per frame in the delivery report.

Add desktop goldens for the states a later change could break unnoticed: the Codex wait, the Claude queued wait,
`Not picked up yet` with `Waiting for Claude`, both hook lines and the Antigravity line, in the narrow and an ordinary
width. Use the real rendered text. Everything is driven by synthetic events. No vendor turns.

## What each line means

**Codex, message sent during a turn.** Codex accepts a message long before the model sees it. It holds the message and
adds it to the conversation before the next model step. Released 0.180.0 announces that with a root `userMessage` item
carrying the message's `clientId`. Today Farhelm puts the message in the conversation at acceptance, which looks as if
Codex had read it. From now on acceptance keeps it as the dim last row, and only that item puts it in the conversation,
at that place. Accept the item before or after the reply to the request. It is as good a proof live as it already is
during recovery. Codex announces it as started and as completed. The second changes nothing. After lost output look for
every accepted message in the recovered history, not only the one still without a reply, and put each at its place
there. One that history doesn't show keeps waiting while its turn runs and never fails the recovery. While it waits,
`Waiting for the current step` shows from 3 seconds.

An accepted message can't be taken back. Escape and Ctrl+C treat it as they do today, and it doesn't count as queued. It
survives switching sessions, reconnecting and a supervisor restart, and every viewer sees it. If the turn ends or the
run is lost before Codex adds it, nothing shows that Codex read it, and Codex 0.180.0 in fact drops it on an interrupt.
Use the existing warning that the agent may not have got it, with the text under Up. Today such a message wrongly stays
in the conversation as sent. A hook on the Codex side that blocks the message looks the same and is handled the same.

**Waiting for a turn to end.** Claude's messages during a turn, and Codex's sent with Queue, already say
`Waiting for the turn to end`. The words now start at 3 seconds and get a time. For Codex say it for each message that
waits for a new turn, instead of today's `Messages for the next turn wait for this one to end`, since the host knows.
Keep `queued`, the strip's count and taking it back. While the main agent waits for a permission answer, a queued
message and a Codex message already accepted both say so in today's words, at once and without a time.

**Claude has the prompt but hasn't started.** Remove the warning after a minute and its deadline. From 10 seconds after
the hand-over show `Not picked up yet` with the time under the prompt. It goes on the first evidence of a read, as
defined today (a root stream event, assistant message or result naming the prompt's UUID). Don't widen or narrow that
evidence. It never gives up, resends or declares a failure, and later messages wait as they do now. Until the same
evidence the activity line says `Waiting for Claude` where it would say `Working` for that turn, from its start. The
turn's time stays. Anything that comes before `Working` on that line today still does.

**Antigravity, message sent during a turn.** Antigravity never says when it reads one, and Farhelm only learns it from
the evidence in R-ACCKR. From 3 seconds without that evidence show `Sent, can't confirm pickup` without a time. Each
such message has its own line until it is known to be read. A prompt sent while Antigravity was idle never gets one.

**A Claude hook blocks the prompt.** The [Agent SDK](https://code.claude.com/docs/en/agent-sdk/typescript) and
[hooks](https://code.claude.com/docs/en/hooks) pages document what a `UserPromptSubmit` hook leaves behind when it
blocks a prompt that would have started a turn: a success result with `num_turns` 0, no error and no `terminal_reason`,
naming the prompt's UUID, with the hook's message in `result`. A hook that stops the prompt with `continue: false`
leaves the same result with its stop message and gets the same line. Today that turn just ends. Only for exactly that
shape, and only for the open turn's own prompt, add a warning line to the conversation right after the prompt:
`Blocked by a Claude hook: <reason>`, or `Blocked by a Claude hook.` without a usable reason. It stays there. The turn
ends without `Turn complete`. Alerts and status treat it like any finished turn. A result that also names a local
command, or lacks any of this, is handled as today.

Claude adds to the hook's words. These results came from Claude Code 2.1.358 with a hook set up for the purpose, before
any model request. Use them as fixtures.

```text
"UserPromptSubmit operation blocked by hook:\nThis prompt looks wrong.\nTry another.\n\nOriginal prompt: Hello there"
"UserPromptSubmit operation blocked by hook:\nNo copy please."
"UserPromptSubmit operation blocked by hook:\nBlocked by hook\n\nOriginal prompt: Hello there"
"Operation stopped by hook: Stopped by policy."
```

The second hook set `suppressOriginalPrompt`. The third gave no reason. The prompt's copy is documented and the headings
aren't. Drop a heading only when the message starts with exactly one of these, else show the message as it came. Leave
out everything from the first line that starts with `Original prompt:`, as the mock does, without comparing it with the
prompt or keeping the prompt for this. Nothing left, or just `Blocked by hook`, is no usable reason. Turn line breaks
and runs of white space into single spaces. Past 300 characters cut at a word and add `…`. There is no way to see the
rest, which the maintainer accepted. The reason is untrusted text from the host. A hook that drops a message in the
middle of a turn leaves no result, so nothing can be said about it. Farhelm never sends Claude one then.

## Implementation outline

Extend what exists. No polling, no new requests to any agent, no new timers outside the view's shared clock, no new
history, no retry.

1. **On the wire.** Each entry in the queue listing says what it waits for and since when, if known: the turn to end,
   the agent's current step, or neither. The current step means that Codex accepted the message. One Farhelm still holds
   for the running turn, for whatever reason, says neither, shows `queued` as today and can be taken back. An accepted
   message stays in the listing until it is read. A second small list, replaced whole live and in the snapshot like the
   queue, names prompts that have a row and still need a line: every one given to Claude, and for Antigravity only one
   that split an open turn, until the evidence of a read. Each has its ID, the time its wait counts from (step 4) and
   whether the agent reports reads at all. At most 80 fit (the 64 unread at which new prompts are refused and the 16 the
   queue can still release). Add an ended-turn reason for a blocked prompt. Bump the protocol. Decide the exact shape in
   the code, keeping these as the only new facts on the wire.
2. **Limits.** A Codex message sent during a turn counts toward the listing's 16 messages and 128 KiB from the moment
   the host takes it, even when it goes out at once, until Codex adds it. Today one sent at once never counts. So the
   seventeenth message during one long step is refused with today's full-queue words. The app checks this before it
   empties the editor for a message to the running turn too, which today it does only for one it expects to wait.
3. **In the drivers.** Each driver says what a prompt waits for (R-48XTJ). Use the prompt record's evidence of a read
   instead of tracking it again. Keep accepted Codex messages, with their client IDs, beside the Codex queue and not in
   it, so taking back and releasing never see them. For Antigravity the condition is an unread `PromptRpc` that was sent
   into an open turn. `split` alone doesn't say so, since the earlier turn's answer clears it even when that proves no
   read. Save that fact beside it and leave `split` and the read evidence as they are. For an older checkpoint use
   whether `split` is set. The runtime can settle a prompt as uncertain only when the run ends. `dropped_prompts` and
   `refused_prompts` both claim it never arrived. Add one effect for a prompt the agent accepted and then left unread,
   with its text and files, settled through `publish_losses` as uncertain before the turn's end, without a queue reason.
   The desktop and shared runtime never ask which harness it is. Take the name in `Waiting for Claude` from where the
   strip gets it.
4. **Checkpoints.** Write a new format after 17 for the accepted Codex messages, the times and Antigravity's
   sent-into-an-open-turn fact. Keep the time the host took a prompt once, as an optional field on the shared prompt
   record (`PromptEntry`), and let the runtime add it to what it sends. Don't put it on the saved queue entry, whose
   size is the queue budget that the desktop computes too. `Not picked up yet` uses the open turn's own start, so it
   always agrees with the activity line. Keep all earlier formats readable, their goldens untouched, and add goldens for
   the new one with their ownership entry. A queued message from an older checkpoint has no time. Show its words without
   one, at once. A Claude turn open in an older checkpoint counts from its start, and its saved deadline is read and
   ignored. A message Codex accepted under an older supervisor stays as it was recorded. One that an older supervisor
   had already sent can put the total one over the limit. Keep it, and refuse new messages until there is room.
5. **The Claude adapter.** Forward the block's message as one bounded field, only for the shape above, in a new adapter
   version 3 under its own file name. Versions 1 and 2 keep their bytes and names whether or not a release has shipped
   them, since a host that has the old bytes refuses a changed file. Version 3 does everything version 2 does,
   compaction included. Its node tests go beside version 2's, also where `.agents/validation.md` and
   `.agents/run-all-tests.md` name those. A running session keeps the adapter it started with. A session on an adapter
   that doesn't report the reason ends a blocked turn as today.
6. **On the desktop.** Reuse `waiting_status`, the outbox's ID matching and the shared clock. Times use the activity
   line's units (R-3WY57). Draw the line for a prompt that has a row with that row, so it scrolls and disappears with
   it. Like the app's other status and time labels it is never selected or copied. `Waiting for Claude` keeps the moving
   spinner that `Working` has. An accepted Codex message is not a queued one. Keep `Transcript::held()` for messages
   that can be taken back and give accepted ones their own accessor. Escape, the strip's count, the checks before
   `/clear` and dictation's automatic send behave as if the accepted message had left the queue, as today. Only its row,
   the size check, Up and the copy kept for a host reboot use both. Acceptance ends a take-back under way and keeps
   `Stopping` for a stop that named the message, as its echo does today. No line shows while disconnected, before the
   agent is ready, during a blocking form or while `/clear` waits, as with today's explanations. A line coming, ticking
   or going moves no focus, isn't announced, doesn't count as new output and keeps the reader's place. Screen readers
   can read it on demand.

A likely split is three drafts: the blocked prompt from adapter to conversation, then the state on the host and wire
with its contracts, then the desktop lines with the captures. Another split is fine if each PR is complete and passes
its checks.

## Tests

- **Codex:** the item before and after the reply. Several accepted messages, read in one step and in different steps. An
  item in another thread, another turn or with another ID, which proves nothing. Interrupt, normal end, failure and lost
  connection with one accepted and unread. Two accepted messages with one of them read during lost output. Adoption with
  one waiting, then the item. Escape and Ctrl+C with only an accepted message, which stop the turn on the first press,
  and with one accepted and one queued. Escape on a message on its way that Codex then accepts, and a take-back that
  loses to the acceptance. Dictation's automatic send with one accepted. A second viewer. A refusal after the write, as
  today. The seventeenth message, sent and queued, with the draft kept.
- **Claude:** evidence just before and after 10 seconds, no transcript entry at any time, a queued message that is
  handed over and not picked up, stop while not picked up, adoption of old and new checkpoints in that state.
- **Hook:** the documented shape, then each part of it missing or different, another UUID, an autonomous turn, the four
  results above, a message with neither heading, a blank one, a prompt with files or with its own `Original prompt:`
  line, 300 and 301 characters, one long word, line breaks, direction and invisible characters, and a session on an
  older adapter.
- **Antigravity:** two messages during one turn, evidence that settles one or both, the earlier turn's answer arriving
  before the write is reported with a command still running, a message held behind a permission request, a prompt to an
  idle session, and commands carried over from the earlier turn.
- **Desktop:** 2,999 and 3,000 ms, 9,999 and 10,000 ms, a missing time, a time in the future, which shows no line yet, a
  permission request arriving and going while a line shows, a line that appears under a prompt out of view, copying a
  prompt while its line shows, Quit after reattaching with an accepted message, reattachment with the wait already long,
  reduced motion, large text, 320 pixels, scrolling back while a line ticks, and one shared clock.

## Running this plan

First confirm the nearest Git worktree (including a .git file) or jj workspace containing the session belongs to
`scode/farhelm`. All project paths start there. On mismatch stop without writing even a log or trying an outer checkout.
The goal must start inside the project. Resolve the absolute path to log.md in the directory printed by
`cargo xtask records path plan/prompt-pickup-status` and immediately invoke `agent-resumeable` on it. Start fresh only
if absent. Otherwise read it all, reconcile with the claim, open PRs, checkout and latest decisions and resume where
work stopped. Follow `plans/.agents/executing.md`, "Executing one plan", including the independent resume check.

### Resources

Immediately after resume and before delegating, start your own resource monitors. Resolve the scode-build-goal skill's
scripts/watchdog with realpath. Put farhelm-plan-prompt-pickup-status-watchdog.json in the executing checkout's parent
directory outside the record. Sample every 60 seconds with a --path each for checkout, home, system temporary directory,
status directory and session scratch. Restart with added worktrees and build paths on other filesystems. Use default
alerts for free disk below 5 GiB (a quarter on volumes below 20 GiB) or below both 10% and 20 GiB, and available memory
including cgroups below both 10% and 4 GiB. Expect another alert per further quarter lost and one on recovery.

- **Claude Code.** Run `watchdog observe --status <file>` under the Monitor tool, and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor, both at the maximum timeout (30 minutes).
  Every line either prints is a notification, and a quiet sample prints nothing. The observer reports `STALE` once the
  status file is two sample intervals old, which catches a sampler that hangs without exiting. Keep the two in step:
  whenever either is re-armed or restarted, stop the other and arm both again, observer first, then run `check`. An
  expiry notice is routine, not an exit; a monitor exit is a monitoring failure.
- **Codex.** Arm the observer, `watchdog observe --status <file> --exit-on-event`, and then the sampler, with the same
  arguments as in Claude Code, as two separate runs through the `skillette-codex-wake-on-exit` mechanism (load the
  `skillette` skill and follow that entry), then run `check` and keep working on the goal. The observer goes first
  because it relays only events recorded after it started. The sampler keeps sampling and never exits on purpose, so its
  run wakes the session only if it dies. The observer exits with status 10, printing the event, on the first event the
  sampler records after the observer started or on a heartbeat going stale (one already stale when it starts does not
  count). On that callback, acknowledge it and arm a fresh observer; after a `STALE`, also stop the hung sampler with
  `wake-on-exit stop` (which queues no wake-up), act on any alert in that run's `stdout.log` (it may have been unable to
  write the status file), and arm a new one; then run `check` and act. Stop this session's own runs only through their
  handles. The wake-up arrives when the current turn ends, and only an interactive session with a connected client
  receives it; a `codex exec` session uses the fallback below.
- **Acting on it.** A shortage (an `ALERT` or `WORSE` line, or `check` reporting a resource short) is an instruction to
  act, not to note: stop launching new delegates, remove gated worktrees and build caches the run owns, wait for or kill
  the delegate most likely responsible, and resume launches only once `check` passes again. When nothing the run owns
  can free enough, record the shortage in the log as a blocker; launches stay paused. A monitoring failure (a `STALE` or
  `ERROR` line, a monitor exit, or `check` failing on heartbeat age or an unreadable source) pauses new launches until
  monitoring is restored and `check` passes: restart a dead or hung sampler, after stopping a hung one (its Monitor, its
  wake-on-exit run, or the `pid` in the status file) so two never write the same status file. A sampler that dies again
  before writing a sample, or a source that stays unreadable after a restart, is logged as a blocker and not retried
  before the next natural boundary; launches stay paused. A `RECOVERED` or `FRESH` line needs nothing beyond that
  `check`. Run `watchdog check --status <file>` before every new workload launch, batched with other required
  observations, and at natural boundaries (a delegate returning, a PR finished, a handoff).
- **Verification.** In each session, before starting the real monitors, prove the mechanism on new throwaway status
  files in the scratch directory with `--interval 5`, run the same way as the real ones: a sampler run with
  `--synthetic-alert` delivers an `ALERT`; a sampler killed through the `pid` in its status file is reported as an exit;
  and a sampler run with `--stall-after 2`, watched by its own observer armed first, produces `STALE` within two sample
  intervals of the sample it missed. In Codex these callbacks, like the real ones, arrive at turn ends. Stop the
  throwaway runs afterwards.
- **Fallback.** When the harness has neither mechanism, or the mechanism fails verification, say so in the log, run the
  sampler as a plain background process, and rely on `check` before launches and at boundaries. Do not poll the status
  file on a timer, do not lengthen the sampling interval to save model turns, and do not count a process-exit
  notification as delivering intermediate alerts from a sampler that is still running. Without `deno` there is no
  watchdog at all, which is a dead monitor: launches pause until it is installed.
- **Lifecycle.** Record the monitor handles (Monitor task ids, or wake-on-exit run ids and directories), the status and
  watched paths, and the delivery mechanism in the log, and carry the watchdog's running state in every handoff note so
  a resumed session reconciles the existing monitors or restarts them. When the status file's heartbeat is still fresh
  at the start of a session, an earlier session's monitors are still running: stop them through the handles the log
  records where that works (a resumed Codex thread can still use its own), and otherwise kill the `pid` the status file
  names, before starting this session's own. Ignore callbacks from runs this session did not arm. A resumed session runs
  `check` before its first launch, because the sampler does not repeat an alert it already delivered. Stop the owned
  monitors (`TaskStop`, or `wake-on-exit stop`) when the goal is done.

### Scope and review

Work directly in no-workhorse mode. Never activate, load or follow scode-galaxy-brain or scode-model-routing. Stop any
active routing under the required planning override. No lower model or effort for implementation. Same-model,
same-effort helpers are fine where useful, with separate workspaces for concurrent writers. The resume, blocked question
and report readers, spec and wording reviews required by `plans/AGENTS.md`, "Sub-agents this file requires", and the
designated PR reviewer are exempt. Use scode-harness-shellout for unavailable native models.

Before a substantial departure or repeated repairs, have a fresh reader at your own model and effort reassess the need.
Give them the request, decisions, outline, diff, proposed change, motivation, simpler alternative ruled out and a
private findings path. Apply this charter.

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

Keep delegates within the outline. Return unapproved dependencies unimplemented with checks and gaps at handoff. Log
consequential choices and alternatives as DECISION. Remove unnecessary machinery while meeting the goal. Never ask in
conversation, even for optional work. Decide routine forks and log them. For expanded scope, weakened guarantees,
missing required evidence without an agreed fallback or a required authorization, continue independent work then block
under step 10. Reviews and log entries grant no permission. Put context and follow-ups in the report.

Use jjstack for a linear stack of small drafts on main@origin or this plan's own resumed PRs per step 6. Use
`plan/prompt-pickup-status/<nn>-<short-name>`. Keep that base through delivery. Correct the owning PR even on resume.
Follow step 9 before each push. Never edit plans, website docs or screenshot scenarios, mark ready or merge. Apply root
AGENTS.md "Tests and validation", "Conventional Commits" and "Changelog fragments".

Before finishing each PR, require one fresh Opus High reviewer. Give the checkout root, range, acceptance criteria, this
plan's mock section, private findings file and verbatim test-authoring checklist where applicable. Review correctness,
missed cases, invariants, design fit, simplicity and idiomatic code. For a PR that draws any of the lines also give the
capture pairs and require the separate verdict on the look. Report in descending severity with file, quoted code,
problem and smallest fix. Change nothing else or VCS state. Resolve findings before moving on.

Finish when all drafts together satisfy this plan, the final captures match the approved mock as "The mock is part of
done" says, the latest Decisions are met and every PR passed review. Then follow step 11 for the whole stack and
delivery. Remove this plan's TODO entry in the last code PR.

Leave the effort brief to plan review, including Status, direction, prior decisions, Review of prompt-pickup-status and
new TODOs. Reassess the effort in the delivery report with a recommendation to proceed, narrow or stop. Say whether the
delays felt right in the captures and whether Codex's released behavior still matches the description above.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

### Must honor

- R-48XTJ Keep harness decisions in the drivers. Shared code and the desktop see only what a prompt waits for.
- R-K9N6P Use only the providers' documented fields, for what they are documented to mean.
- R-PXT0D, R-A70GF Never resend. The outbox still settles by ID. It keeps its copy of a Codex message until it is
  accepted and saved, read, refused, or listed as undelivered or uncertain.
- R-2G0T3 Recovery reads the same history within the same bounds. It still fails when a submission has neither an answer
  nor a receipt. An accepted steer has its answer.
- R-WP6AH A saved, accepted message is not unfinished input when quitting.
- R-NZ6AQ, R-Z6HX9, R-85GG7 The wait is a status label. Selecting and copying a prompt leaves it out.
- R-650Q4 Checkpoint before sending, and replay only what the host never accepted. Nothing here moves either.
- R-HADPJ, R-6TQQR, R-02TNB, R-FTVTY Old checkpoints stay readable, the host's copy stays opaque, frozen types strict.
- R-PS4ZX, R-ZE9PQ Bound what is saved and shown. Snapshot, live update and prompt record come from one instant.
- R-JS9B1, R-AF6SM, R-BHMV9, R-GHG95, R-62WE3, R-Y8JWQ Bump the protocol for the wire change and refuse a mismatch as
  today.
- R-W3HK1, R-77XBE, R-4DZA6, R-BXCXR The new facts travel in ordinary messages of at most 1 MiB, with bounded and
  distinct IDs, and each new message has its test sample.
- R-QDBET The adapter only forwards. The supervisor decides what a blocked prompt is.
- R-QEZRK One ID for a prompt's whole life.
- R-N0Z5E A wait changes no session status. A blocked prompt's turn ends into Idle like any other.
- R-BWGME, R-QHC43 and the compaction rules that the earlier plan adds: `/clear` and Compact keep refusing or holding
  prompts as they do.
- R-569FE, R-BN9KY, R-07RYQ, R-TVR0D, R-67S0N, R-7KPFS, R-BHA03, R-N9C6S, R-95RYK The hook's reason is untrusted host
  text. Escape and isolate it through the app's own host-text path, in accessible names too.
- R-CZFGC Park a session only for what the outbox can still settle, never for an accepted and saved message.
- R-P8XKC, R-27FD6 Keep the draft on a refusal. An accepted message alone doesn't stop dictation's automatic send.
- R-R6TZG, R-AMCX3 Waits are readable on demand and never announced as they tick.
- R-3WY57, R-S3PJN, R-6JJR1, R-43P5B, R-SCPF4 Share the one clock, and never date a wait by when it was displayed.
- R-SAMRN, R-VE9DD Rows keep their identity, and layout tests use real text.
- R-NFHM0 A line that moves rows drops a link press under way, as other height changes do.
- R-MQKCY A recording keeps its one-line row while it waits.
- R-XNP4W, R-4WW0S Motion rules on the activity line stay.
- R-SMCM7 Record as the maintainer's decisions only these, in `spec-lore/HISTORY.md` and the histories of the modules
  whose rules change: the words under a message and when each goes away, 3 and 10 seconds, no transcript warning for a
  slow Claude, the hook line with its 300 characters and no way to see the rest, a Codex message staying dim at the
  bottom until Codex adds it, and `Waiting for Claude`. Everything else here is this plan's choice.

### Must change

All of these follow from behavior the maintainer settled with the mock. None needs a further decision. Add the test
citations with the implementation and put each edit in the PR whose code makes the old text false.

- `CONTRACT/direct-agents.md`, R-ATSYP. In the summary and, in the same words, in the detail, replace “Explain when
  queued messages await an answer to the main agent's permission request or the end of a turn asked to stop, including
  after reconnect.” with “Say under a message what it waits for: an answer to the main agent's permission request, the
  end of the turn, the agent's current step, or a sign that the agent picked it up, including after reconnect
  (R-P2FZ3).” In the detail after “The queue keeps the order prompts came in and holds at most 16 prompts and 128 KiB.”
  add “A message sent to Codex during a turn counts toward both until Codex adds it to the conversation, even while it
  doesn't show as queued.” Replace “It joins that turn or comes back, even if it had to wait (R-H7VBZ).” with “It joins
  that turn or comes back, even if it had to wait, unless Codex accepted it and never added it (below) (R-H7VBZ).”
  Replace “When the agent's protocol rejects a message, or the turn it was waiting to join ends first, return the
  message to the app that sent it as a refusal by ID (R-A70GF).” with “When the agent's protocol rejects a message, or
  the turn it was meant for ends before the agent accepts it, return the message to the app that sent it as a refusal by
  ID (R-A70GF).” After “Losing the answer alone leaves delivery uncertain.” add “So does a turn that ends with a message
  Codex accepted but never added to the conversation.”
- `CONTRACT/direct-agents.md`, R-P2FZ3. In the summary after “A steer closes the work group and leaves the turn open.”
  add “Say quietly under a message what it still waits for, and until Claude picks a prompt up say so in place of
  `Working` (detail).” In the same summary replace “(labeled `turn` while waiting)” with “(labeled `turn` while a
  request or a form waits)” and “The activity line's spinner moves while the agent works or is stopping, or a prompt is
  on its way to an idle agent,” with “The activity line's spinner moves while the agent works, hasn't picked a prompt up
  yet or is stopping, or a prompt is on its way to an idle agent,”. Before “Cancelled, refused, limited or failed turns”
  add “A prompt that a Claude hook blocked says so with the hook's reason and leaves no completion row.” In the detail,
  after the paragraph ending “each say so in their own words.” add these paragraphs:

  > A message that the agent hasn't taken says why on a dim line right under it. A message sent to Codex during a turn
  > stays dim at the end of the conversation until Codex adds it to the conversation, with
  > `Waiting for the current step · 12s`. One that waits for a new turn shows as queued with
  > `Waiting for the turn to end · 12s`. Both lines start after 3 seconds. A prompt that Claude was given but shows no
  > sign of reading says `Not picked up yet · 1m 20s` after 10 seconds. A message sent to Antigravity during a turn says
  > `Sent, can't confirm pickup` after 3 seconds, without a time, since Antigravity doesn't report reads. Each goes when
  > its wait ends and leaves nothing in the conversation. Farhelm never concludes from the wait alone that a prompt was
  > lost, and never adds a warning about it to the conversation.
  >
  > When a Claude hook blocks a prompt, a line right under it says `Blocked by a Claude hook:` with the hook's reason,
  > without the copy of the prompt that Claude adds, on one paragraph cut after 300 characters. It stays. If Claude
  > gives no reason, only the first words show. Claude reports nothing when a hook drops a message in the middle of a
  > turn.

  In “With an open turn the line then shows what the harness reports: the latest known unfinished tool action, then
  thinking if that is the current activity, and otherwise `Working` alone.” add after it “Until Claude shows a sign of
  reading the prompt, `Waiting for Claude` stands in for `Working`.” Replace “The line never times sending, thinking,
  working or silence. The last three have no reliable start to measure from.” with “The line never times sending,
  thinking, working or silence. The last three have no reliable start to measure from. The time beside
  `Waiting for Claude` is the turn's.”
- `CONTRACT/direct-agents.md`, R-3WY57. In the summary after “and its tool call time, which shows from 6 seconds,” add
  “and for a message's wait,”. In the detail after “A waiting form shows no wait of its own, only the turn's time.” add
  “A message's wait counts from when the host took it, or for a prompt given to Claude from the start of its turn. Leave
  the time out when it is unknown.” Replace “where a future tool start stays below the five-second threshold and omits
  its time” with “where a future tool start stays below the five-second threshold and omits its time, and a message's
  wait that starts in the future counts as `0s` and so shows no line yet”.
- `CONTRACT/harness-codex.md`, R-H7VBZ. Replace “Show the message in the turn once Codex accepts it.” with “Show the
  message in the turn once Codex adds it to the conversation. Until then it waits at the end (R-P2FZ3).”
- `CONTRACT/harness-antigravity.md`, R-7SXR6. In the detail after “This adds no question.” add “Antigravity doesn't
  report when it reads such a prompt, so the prompt says that Farhelm can't confirm it until later output does (R-P2FZ3,
  R-ACCKR).”
- `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, R-S4ME6. In the summary replace “Keep waiting through a
  pickup timeout, an outstanding interrupt or reported queued work.” with “Keep waiting however long pickup takes, and
  through an outstanding interrupt or reported queued work.” In the detail replace “Never send mid-turn. Warn if pickup
  remains unconfirmed after a minute. Neither a timeout nor an idle notification proves a prompt finished.” with “Never
  send mid-turn. Until pickup is confirmed report the prompt as handed over and unread, with its time, and never warn
  about the wait. Neither a long wait nor an idle notification proves a prompt finished. End a turn as blocked, with the
  reason as a warning before its end, only on a success result naming its prompt with `num_turns` 0, no error, no
  `terminal_reason` and no local command. Drop Claude's own heading and everything from the first line starting with
  `Original prompt:`, join lines and cut the reason after 300 characters. An adapter that doesn't report this ends the
  turn normally.” Replace “An accepted steer adds its `UserPrompt` inside the turn.” with “An accepted steer stays in
  the listing until a root `userMessage` with its `clientId` in that turn adds its `UserPrompt` there (R-ACCKR).” At the
  end of the paragraph that starts “**ACP (Wait or Split).**” add “Report each prompt that split a turn as sent, without
  a way to confirm, until R-ACCKR's evidence of a read.”
- `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, R-ACCKR. In the summary replace “(steers go first during
  their turn, up to 16 prompts and 128 KiB, refusing past either)” with “(steers go first during their turn, up to 16
  prompts and 128 KiB, refusing past either and counting each steer from intake until Codex adds it to the
  conversation)”. In the detail replace “A steer needs its own accepted reply naming the expected turn. During recovery
  only, a root `userMessage` with that exact `clientId` in the expected turn can also settle the outstanding steer
  (R-2G0T3). A live echo alone cannot.” with “A steer needs a root `userMessage` with its exact `clientId` in the
  expected turn, live or during recovery (R-2G0T3), before or after its reply. An accepted reply alone proves only that
  Codex holds it.” After “No longer retractable, it can still be refused.” add “An accepted steer can't be. Keep it in
  the listing until that item arrives, marked as waiting for the agent's current step. If its turn or the run ends
  first, list it as uncertain, also on a continuing run.” After “a prompt past either is refused with the reason, and so
  is one to a run that failed.” add “A steer counts toward both from intake until Codex adds it to the conversation,
  even when it goes out at once.” After “Every change to the queue (a prompt joining it, leaving it for the agent, taken
  back, or dropped)” add “, and a steer's acceptance and read,”. Replace “Codex starts the turn first and echoes only
  accepted prompts (R-6A50T).” with “Codex starts the turn first, echoes a start once accepted and a steer once read
  (R-6A50T).”
- `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, R-HCKBW. In the detail replace “A steer's `UserPrompt` comes
  from the later acceptance step (R-S4ME6).” with “A steer's `UserPrompt` comes from the later step in which Codex adds
  it (R-S4ME6).” After “it causes no event, warning or checkpoint.” add “A steer Codex accepted can't be taken back.”
- `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, R-AE47K. 18 stands for the next free number. In the summary
  replace “Write format 17 for manual compaction (R-650Q4).” with “Format 17 adds manual compaction (R-650Q4). Write
  format 18. It adds steers Codex accepted but hasn't added to the conversation, when the host took each prompt, and
  whether an ACP prompt was sent into an open turn. Refuse these under earlier headers.” In the detail replace “This
  build writes format 17. Only this format admits manual compaction state, a compaction write and estimate sources.”
  with

  > This build writes format 18. It keeps each steer that Codex accepted but hasn't added to the conversation, with its
  > text, files, recordings, client ID and target turn, when the host took each prompt in the record, and whether each
  > unread ACP prompt was sent into an open turn. Refuse these fields under earlier headers. Read and ignore the pickup
  > deadline that formats 15 through 17 saved for Claude. A prompt from an older checkpoint has no time unless its turn
  > has one. A steer an older supervisor recorded as read stays read.
  >
  > Only formats 17 and later admit manual compaction state, a compaction write and estimate sources.

  Replace “only formats 11 through 17 can name” with “only formats 11 and later can name”.
- The same file, the rule on manual compaction that the earlier plan adds after R-S4ME6. In its summary replace “On
  Claude adapter v2 use only” with “From Claude adapter v2 on use only”. In its detail replace “Require format 17 for
  version 2 and its context state.” with “Require format 17 or later for version 2 and its context state, and format 18
  or later for version 3.” and “For version 2 require” with “From version 2 on require”.
- `crates/farhelm-supervisor/src/agent_kind/CONTRACT.md`, R-TA0BV. In the detail replace “Use claude-v2.mjs for new
  launches and preserve claude-v1.mjs for running sessions.” with “Use claude-v3.mjs for new launches and preserve
  claude-v1.mjs and claude-v2.mjs for running sessions.”
- `crates/farhelm-supervisor/INTERNALS.md`, R-A9FF3. In the summary replace “Retain both Claude adapter versions.” with
  “Retain every Claude adapter version.” In the detail name `claude-v3.mjs` beside the other two in the same directory.
- `SHARED/running-sessions.md`, R-A2BX8. In the summary replace “Keep both Claude adapter protocols.” with “Keep every
  Claude adapter protocol.” In the detail after what it says about version 2 add “Version 3 keeps both with `v: 3` and
  adds the message when a hook blocks a prompt (R-S4ME6).”
- `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, R-ZE9PQ. In the summary replace “Phase, queue,
  pending-change and turn uncertainty changes are live only. The snapshot supplies all four,” with “Phase, queue, unread
  prompt, pending-change and turn uncertainty changes are live only. The snapshot supplies all five,”. In the detail
  after “Held prompts never give way.” add “Neither does the unread list, at most 80 prompts (R-7KWMV).”
- `crates/farhelm-proto/src/direct_agent/CONTRACT.md`, R-6A50T. In the summary replace “held prompts with their prompt
  IDs,” with “held prompts with their prompt IDs and what each waits for, sent prompts still to be shown as unread,” and
  “Codex echoes starts and steers only on acceptance, inside the turn.” with “Codex echoes a start on acceptance and a
  steer once Codex adds it to the conversation, inside the turn.” In the summary also replace “No nested snapshot,
  replayed phase, queue, pending or uncertainty change,” with “No nested snapshot, replayed phase, queue, unread list,
  pending or uncertainty change,”. In the detail replace “A steer gets a `UserPrompt` on its accepted reply or, during
  recovery only, on a root `userMessage` with the exact `clientId` of the steer in the expected turn (R-ACCKR).” with “A
  steer gets a `UserPrompt` on a root `userMessage` with its exact `clientId` in the expected turn (R-ACCKR). Between
  its accepted reply and that item the listing holds it, marked as waiting for the current step.” After the paragraph on
  queue updates add “Each listed prompt says what it waits for and since when, if known. The unread list names prompts
  that have a row but no sign of a read: every one given to an agent that reports reads, and otherwise only one that
  split an open turn. Each has the time its wait counts from, if known (R-3WY57), and whether the agent reports reads at
  all. It is replaced whole and is live only, like the queue. Refuse it in a transcript.” In the detail's list of what a
  transcript may not contain name it right after `QueueUpdated`, and replace “The first six live messages” with “The
  first seven live messages”.
- `crates/farhelm-proto/src/direct_agent/CONTRACT.md`, R-MG4R6. In the detail replace “turns with a stop reason
  (including `superseded` when a newer prompt overtakes an open turn),” with “turns with a stop reason (including
  `superseded` when a newer prompt overtakes an open turn and `blocked` when the agent's own hook refused or stopped the
  prompt),”.
- `crates/farhelm-proto/src/direct_agent/CONTRACT.md`, R-7KWMV. In the summary replace “The prompt queue (including
  intent and steer target), record, undelivered list and all pending questions have shared bounds (detail).” with “The
  prompt queue (including intent and steer target), record, unread list, undelivered list and all pending questions have
  shared bounds (detail).” In the detail after “while the supervisor's refusal stays the authority.” add “A listed steer
  that Codex accepted counts like any other. The unread list names at most 80 prompts (the 64 unread at which new ones
  are refused and the 16 the queue can still release), so it fits whole in one message.” Validate its entries under
  R-77XBE: distinct bounded IDs.
- `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`, R-F20D9. In the summary replace “Show the turn or
  permission-request wait with queued prompts, including on reattach while the wait continues. Only the ready main
  agent's request counts, even between turns. Omit both explanations during a blocking form or `/clear`.” with “Say
  under a message what it waits for (the main agent's permission request, the turn, the current step or pickup),
  including on reattach (words and delays in detail). Only the ready main agent's request counts, even between turns.
  Omit these during a blocking form or `/clear`.” In the detail replace “Show the turn or permission-request wait with
  queued prompts, including on reattach while the wait continues. Show neither explanation until the agent is live and
  ready, or while a blocking form or `/clear` waits.” with:

  > Say under a message what it waits for, on a second dim line aligned with its text, including on reattach. A queued
  > one says `Waiting for the turn to end · 12s` from 3 seconds after the host took it. One the agent accepted for its
  > current step keeps the `◌` row at the end without `queued`, isn't counted on the strip and offers no take-back, and
  > says `Waiting for the current step · 12s` from 3 seconds. A sent prompt without a sign of a read has the line under
  > its own row, outside the tint: `Not picked up yet · 1m 20s` from 10 seconds after its turn started if the agent
  > reports reads, else `Sent, can't confirm pickup` from 3 seconds without a time. Leave out an unknown time and then
  > show the words at once. The words come from what the host says a prompt waits for, never from the harness. Show none
  > of them until the agent is live and ready, or while a blocking form or `/clear` waits. They aren't announced, count
  > as no new line and keep the reader's place.

  Replace “When the main agent awaits permission, during or between turns, say below each queued prompt that it is
  waiting for the user's answer to the permission request.” with “When the main agent awaits permission, during or
  between turns, say below each queued prompt and each one accepted for the current step, at once and without a time,
  that it is waiting for the user's answer to the permission request.” In the detail's operation list replace “With only
  the open turn known, show `Working` alone.” with “With only the open turn known, show `Working` alone. While the open
  turn's prompt has no sign of a read from an agent that reports reads, `Waiting for` and the agent's name on the strip
  stand in for `Working`.” Replace “its unpadded units for both times on the activity line, and” with “its unpadded
  units for both times on the activity line and for a message's wait, and”. Replace “shows work (including background
  work), shows `Sending`,” with “shows work (including background work), waits for the agent to pick a prompt up, shows
  `Sending`,”. In the list of what to give up, add to step 1 “`Waiting for Claude` becomes `Waiting`.” In “A normal end
  leaves a row of its own only when the turn has neither work nor a reply to show” leave the text, and after “An
  overtaken (`Superseded`) turn leaves no completion row.” add “Nor does a blocked one, whose warning says why.” In the
  clock paragraph replace “while showing any running count (a listening dictation's included, R-EF4P7)” with “while
  showing any running count (a listening dictation's and a message's wait included, R-EF4P7), while a wait is still to
  show,”.

- The same file, R-A70GF. In the detail replace “An echo ends the request.” with “An echo ends the request, and so does
  a listing that says the agent accepted the prompt.” Replace “Keep it until its echo, refusal, confirmed take-back or
  listing as undelivered or uncertain.” with “Keep it until its echo, a listing that says the agent accepted it, its
  refusal, a confirmed take-back or a listing as undelivered or uncertain. An accepted steer can't be refused any more.
  Drop its copy once it is saved. It no longer counts as unfinished input (R-WP6AH).” In the table replace “`Steer`
  policy, saved waiting or unread send” with “`Steer` policy, saved waiting or unread send, not accepted”.
- `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, R-DBDAA. In the detail replace “The held prompts Escape reads
  are the snapshot's `queued_prompts`, replaced whole by each live queue update,” with “The held prompts Escape reads
  are the snapshot's `queued_prompts` without the steers the agent has accepted, replaced whole by each live queue
  update,”. At the end of that paragraph add “A steer the agent accepted can't be taken back (R-HCKBW). Escape passes it
  by, and a stop that named it goes on as a stop of the turn it joined.”
- The same file, R-Q76YA. In the summary replace “the pane's width, the text size or a table's columns changed,” with
  “the pane's width, the text size, a table's columns or a wait line under a prompt changed,”. In the detail do the same
  after “because”. A wait line is no new output.
- The same file, R-9AFFA. In the detail replace “or the number of characters in the time beside it.” with “the number of
  characters in the time beside it, or whether a wait line stands under it (R-P2FZ3) and how many characters its time
  has.” Replace “Which times are about to get another number of characters is kept by when they will” with “Which times
  are about to get another number of characters, and which wait lines are about to show, is kept by when they will”.

Follow execution step 11 for whole-stack review and `.agents/spec-compliance-review.md`, "Repeating a review". Block on
any unlisted change that needs the maintainer. Verified local text and spec repairs do not restart ordinary review,
scope reassessment or unaffected runtime checks. The user-facing text review may not change the words the mock settled.

### Concerns

- R-3BX7G yes. The wire changes in one protocol version (R-JS9B1).
- R-6D400, R-ZM4W8, R-QMPWJ yes, for a new checkpoint format read across upgrades and rollbacks. A supervisor older than
  the format refuses it and leaves the host alone (R-HADPJ). Only the supervisor reads it. The terminal host, agent host
  and helm store don't change.
- Running sessions: a session keeps its adapter version and its saved state (R-AE47K, R-TA0BV, R-A2BX8).
- Shared harness branches: none. Drivers supply every distinction (R-48XTJ).
- R-RDJKN, R-C5698 no. No fetch, install, updater or bundle change beyond the embedded adapter.
- No new CLI, credential, connection, permission, destructive action or trust decision. Hooks still run, and block, as
  Claude decides. Short UI operations: not applicable, no line starts work.

## Release note

No release note needed.
