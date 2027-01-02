# Prepare the new conversation of an Antigravity (Farhelm) `/clear` in the background

## Goal

Today `/clear` in Antigravity (Farhelm) gives up the old conversation as soon as the agent names a new one. Only then
does Farhelm set the new one's permission mode, model and effort. If that goes wrong in a Guarded session, the session
fails and takes no more prompts, and only Restart gets out of it.

Set up the new conversation beside the old one instead. Until everything is settled the session stays in the old
conversation. Then it switches in one step. If anything stops the setup, drop the new conversation and go on in the old
one. Everything happens in the one agent process that is already running.

Accepted when:

- A `/clear` shows the new conversation only after a Guarded launch's asking mode is confirmed for it and its model and
  effort are settled. The first prompt goes out after that.
- Anything that stops the setup before the switch leaves the old conversation usable. Its transcript, permission mode,
  model, effort, context reading, captured ID and undelivered messages are what they would have been without the
  `/clear`. A warning says that the conversation was not cleared and why. Reasons are a refusal, an unusable answer,
  lost output, Escape, a broken input stream, a new conversation that can't be confirmed as Guarded, and one whose
  settings are too large. After a broken input stream the agent reads nothing more, as today, but the session still
  shows the old conversation.
- With a healthy agent and a healthy Farhelm `/clear` always goes through. This is the maintainer's condition for the
  behavior above, see decision 1. Unusual but harmless behavior of the agent, such as a stray update or activity at the
  start of a conversation, never drops a clear.
- A failed setup never ends the run. The one exception is a clear that an older Farhelm had already taken past the old
  conversation (see "A clear saved by an older Farhelm").
- No prompt ever goes to a conversation that wasn't confirmed, and no prompt typed after `/clear` goes to the old one.
- Permission safety survives the switch. The new conversation starts with every warning the run already had, and a lost
  message that may have been about it still guards its first turn.
- Escape gives up on a `/clear` at any point before the switch, in a Guarded session too, also when the agent doesn't
  answer at all.
- Restart during the setup continues the old conversation.
- A supervisor that stops during the setup and comes back finishes the clear or drops it. It never ends up between the
  two conversations.
- A notification never confirms anything about the new conversation, never makes Farhelm skip a setting, and never
  decides which model and effort Restart uses.
- Codex (Farhelm) and Claude (Farhelm) behave as before.

NOTE: This is about failure, not speed. In the live check opening a second conversation took about 0.3 seconds, against
4 to 17 seconds for the first one, so the wait is short either way.

## Decisions already made

From the TODO entry (the maintainer's words): "Set up the new conversation beside the live one, switch when it is ready,
and drop it when anything fails."

From `efforts/direct-agent-slash-and-clear.md`, settled 2026-12-24: `/clear` refuses on a busy agent and never discards
messages. Keep the one queue on the host, the serialized driver, write-ahead delivery, and the checkpoint before
publication. Keep the same process.

From the maintainer's answers to this plan's questions:

1. A Guarded session whose `/clear` can't be set up goes on in the old conversation instead of failing, in whatever mode
   that conversation is in. Escape works throughout. A dropped conversation leaves no Skip permissions mark.

   **On one condition, which is a requirement of this plan.** The maintainer's words: "Provided this option means that
   only in the event of this thing that we don't think should happen happens, do we stay in the old conversation. I want
   to make sure this does not result in a decision whereby, in practice, for some under reasonable circumstances,
   suddenly people can't use clear, and that this only triggers if there's some actual bug."

   So a clear is dropped only when the user gives it up, or when something is broken: the agent refuses or garbles an
   answer, output is lost, or the agent's input is closed. If you find a case where a healthy agent and a healthy
   Farhelm would lose a `/clear` that works today, make it work without ever sending a prompt to an unconfirmed
   conversation. If you can't, block.
2. A model or effort that the agent definitely refuses or no longer offers stays a warning and doesn't stop the
   `/clear`. This keeps the decisions confirmed on 2026-12-13 and 2026-12-19 (R-QHC43).
3. No time limit. Farhelm never gives up on a `/clear` by itself. If the agent doesn't answer, the clear waits until the
   user presses Escape, and so do messages from other agents. Don't add a deadline of any kind.
4. Until the switch the app holds what the user types, also while the settings are made. Closing the app loses it. If
   the agent doesn't answer, that lasts until Escape, which gives the messages back. The text of R-ATSYP is approved.

Planner's choices, which a reviewer may challenge:

- **Replies decide, notifications don't.** See "What the live check showed". A reply to a request names what it
  confirms. A notification can be late and can be wrong.
- **Never send `session/close`**, neither for the old conversation nor for a dropped one. Farhelm doesn't send it today.
  Background commands of the old conversation may keep running after a `/clear` (R-BWGME), and nobody has checked what
  closing does to them. Each `/clear` can leave one idle conversation in the agent process, as it does today. Restart or
  Stop ends them.
- **No change to the wire format.** The app already holds prompts and offers Escape while a clear waits for its
  conversation. The supervisor now reports that state until the switch, as it does for Codex.
- **A new checkpoint format.** The setup has state of its own that an older Farhelm can't read. Don't squeeze it into
  existing fields.
- **The ACP driver owns the candidate.** It isn't shared with Codex (see "What is shared").
- **What the candidate does before its first prompt doesn't drop it.** An agent may run hooks or start tools when a
  conversation opens. Today `/clear` works then, so it has to keep working. Requests are cancelled as today.
- **Doubt about the mode is settled by asking again.** A report that contradicts a confirmed asking mode makes Farhelm
  set that mode once more at the end. The answer decides. That costs one request, can't loop, and never trusts an
  update.
- **A candidate may take 2 MiB in the checkpoint.** Past that the clear is dropped. Real menus take a few KiB. Menus of
  about 1.4 MiB can be cleared today, and a test holds that. The cap leaves room for one copy of them. If the candidate
  also sends an update with a menu that large, the clear is dropped.

## What the live check showed

Antigravity 1.6.7 was run as `agy acp`, without `--process-per-session`, on 2027-01-01.

- Two open conversations kept their mode, model and effort apart in every reply.
- With one conversation in `plan` and one in `default` in the same process, the one in `plan` never wrote the file it
  was asked to write and the other one did. That held in both orders. So the mode really is per conversation, and isn't
  merely reported that way.
- Closing either conversation with `session/close` left the other able to take a turn.
- Opening a second conversation took about 0.3 seconds. The first took 4 to 17.
- Over 60 alternating changes no reply and no notification was wrong. In one earlier run a single `config_option_update`
  for the second conversation named the first one's model right after a correct reply. It didn't come back in the next
  three runs.

Not tested: Skip permissions, a live turn in one conversation while the other opens, background commands in one while
the other is closed, and an agent that hangs. The design doesn't rely on any of them. Also not tested: setting `auto`
again while it is active. That worked for `default` and `accept-edits`. The repeated mode request relies on it, and a
bare `{}` there would drop the clear. `/clear` needs an idle agent, nothing is closed, and Escape ends a clear that
hangs.

Don't run Antigravity again for this plan. The fake agent can play all of these cases.

## Implementation outline

"Candidate" below is the new conversation from the reply to its `session/new` until the switch or the drop. "Listing
reply" is a reply that carries `configOptions`.

### Requirement sources

- **The TODO entry and the brief:** set up beside the live conversation, switch when ready, drop on failure, same
  process, no discarded messages.
- **Binding rules:** the prompt order and holding rules in R-BWGME, R-A70GF and R-ATSYP; Guarded in R-3CZP5 and R-QJB3P;
  the guard after a lost message in R-2G0T3; warnings that last for the run in R-P951M and R-X3YRS; the checkpoint
  before publication in R-BWGME, R-K32D7 and R-05KGH; saved formats in R-AE47K, R-FTVTY and R-HADPJ; no per-harness
  branches in shared code in R-48XTJ.
- **Planner's proposals:** the choices listed above and the shape below.

### The code today

In `crates/farhelm-supervisor/src/direct_agent/`:

- `acp.rs`: `clear` sets `Phase::Clearing` and sends `session/new`. `new_conversation_opened` handles the reply. It
  replaces `session_id`, plan, calls, commands and settings at once and sets `Effects::fresh_transcript`. Only then does
  it build the steps (`guarded_step`, `pair.steps`) and run `next_startup_step`.
- What goes wrong later is handled by `clear_cut_short`, `clear_undelivered`, `clear_request_unsent`,
  `can_give_up_clear`, `guard_not_applied`, `reported_mode` and the `Clearing` branches of `on_gap` and `stop_pending`.
  `clear_has_opened` tells them which side of the switch they are on.
- `LiveModes` mixes two scopes. `observed`, `possible` and `request` belong to the run. `valid`, `lost`, `opening` and
  `changed` belong to one conversation.
- `runtime.rs`: `apply_effects` handles `fresh_transcript`. The module docs under "Publishing a cleared conversation"
  say how the switch stays hidden until the host accepts a checkpoint that holds it. That part works and stays.
- `codex/open.rs`: Codex already keeps its old root until the new one passes. Read its module docs, `start_clear`,
  `clear_reply`, `commit_clear`, `abandon_clear` and `keep_root` before you start.
- `driver.rs`: `next_deadline_ms` and `on_deadline`. The ACP driver implements neither.
- `antigravity.rs`: which modes ask and which IDs can be captured. Vendor decisions stay there.

### PR 1: let setup work on settings that aren't the run's yet

Type `refactor`, no change in behavior and none in the saved format. Goldens of format 19 and below pass untouched.

The setup steps and mode checks read and write the run's own fields: `meta`, `live_modes`, `startup`, `config_fallback`
and `session_id`. About 100 lines of `acp.rs` mention them. Introduce a plain struct for what belongs to one
conversation's settings, and make the shared code work on that struct and a conversation ID passed in. Launch and clear
both pass the run's own for now.

The struct needs the mode list and the current mode, the config options, the remaining steps, whether a fallback
happened, and the conversation's half of `LiveModes`. What belongs to the run stays with the run: the YOLO latch,
`observed`, `possible` and `request` of `LiveModes`, the saved pair, the prompt queue and its evidence, the context
reading, the setting for a prompt during a turn, the run tag, and the call and form counters.

These functions take part: `apply_opening_config`, `guarded_step`, `next_startup_step`, the handling of replies to
startup requests in `on_response`, `reported_config_options`, `reported_mode`, `current_mode_is_guarded`,
`current_mode_is_unrestricted`, `mode_is_unrestricted`, `guard_not_applied`, `unconfirmed_mode_warning`,
`setting_label`, `setting_choice_label`, `setting_not_taken`, `lose_mode_evidence`, `restore_mode`, `needs_restoration`,
`active_choice`, `send_set_config`, `send_set_mode`, `mode_changed`, `assume_unrestricted_switch`, `model_or_effort`,
`setup_finished`, `setting_kind` and `session_id()`.

NOTE: Don't nest the struct in `AcpState` in this PR. `AcpState` uses `deny_unknown_fields`, which serde doesn't support
together with `flatten`, so nesting would change the saved format or need custom serialization. Keep the run's fields
flat. Either borrow the parts for the call, or move them into the struct and back. PR 2 saves the struct, and only
inside the candidate.

### PR 2: the candidate

Type `fix`.

**State.** `AcpState` gets one optional field, the running clear. It holds:

- its ID, which is the request ID of its `session/new`. It stays the same for the whole setup and is what a stop names;
- once the reply to `session/new` is in: the candidate's ID; its settings struct from PR 1, as the replies left it;
  whether a listing reply has come; the settings from the newest update since the last listing reply, if any; the
  commands it advertised; the warnings to show after the switch, at most one per setup step, those from the repeated
  mode request, and one each for cancelled permission requests and cancelled forms; in a Guarded launch the asking mode
  a reply last confirmed, whether the mode is in doubt, and whether the repeated request is out; what it reported about
  unrestricted modes (observed, and switched to one); and the cause of the last loss that may have been about it, if
  any, in the same form as the run's guard.

What the agent controls in there (settings, kept update, commands and warnings) may take 2 MiB encoded, all together.
Measure it whenever a message leaves the candidate in place. Past the cap drop the clear. Don't shed parts of it
(R-PS4ZX).

`Phase::Clearing` stays. `session_id`, `meta`, plan, calls, transcript, saved pair and captured conversation all remain
the old conversation's. `Clearing` with no such field means a clear that an older Farhelm saved past its switch (below).

**Opening.** `session/new` goes out as today. Its reply is checked as today: readable, not empty, not the current
conversation, recordable. A bad one drops the clear. A good one makes the candidate. The pair to carry is read at this
moment from the old conversation, as today. Then come the same steps in the same order as today: Guarded's mode, model,
effort. Each request names the candidate.

If the reply has no `configOptions`, start the candidate with the old conversation's mode choices and config options
(R-3CZP5). They only serve to try the switch. Its current mode is unknown, and so are the current values of the model
and effort. Never show or save the old current values as the candidate's. An option whose value is still unknown at the
switch is left out of what viewers see until the agent reports it, and is absent from a pair saved at the switch.

The reply to `session/new` also shows that every earlier prompt on the same input stream was read. Keep that
(`read_through`), also when the clear is dropped afterwards. It is true either way.

**What confirms.** Only the reply to `session/new` and the replies to the setup requests. A listing reply replaces
everything reported about the candidate's settings before it, the kept update included. It doesn't settle a doubt about
the mode. Only the reply to the repeated request does.

- _Guarded._ Before the switch the newest listing reply has to show a listed asking mode as current, by the same test as
  today. A bare `{}` to the mode request drops the clear. So does a listing reply to it without an asking mode. An error
  reply to the mode request leaves the newest listing reply standing: the clear goes on if that reply shows an asking
  mode, and is dropped otherwise. An update can't change which of the two happens, but one that put the mode in doubt
  still leads to the repeated request. A bare `{}` or an error to a later model or effort request leaves the
  confirmation standing. A listing reply to one of those that shows no asking mode puts the mode in doubt (below).
- _Model and effort._ Judge each carried value when its turn comes, and judge whether the model changed, only against
  the candidate's settings as the replies left them. If no listing reply has come, send the value. A bare success sets
  that one value, in the kept update too. An effort behind a model that was just sent is judged as today.

**What a notification does.** A `session/update` goes by the conversation it names:

| It names                                                | What happens                                                                                                                                                                                                             |
| ------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| the old conversation                                    | Handled as in a ready session, `usage_update` included (today it counts only in `Phase::Ready`). It changes only the old conversation.                                                                                   |
| none                                                    | The same. It is never kept for the candidate. A config update can put a Guarded candidate's mode in doubt, and a tool message marks the candidate (both below).                                                          |
| the candidate, a config update                          | Kept beside what the replies said and shown after the switch. Guarded: see below.                                                                                                                                        |
| the candidate, its commands                             | Kept and shown after the switch.                                                                                                                                                                                         |
| the candidate, a tool call or update                    | Left out without a notice. It marks the candidate (below).                                                                                                                                                               |
| the candidate, text, a thought, a plan, an unknown kind | Left out without a notice. Each distinct kind is logged once per clear, as the safe identifier of R-GB1W8 and up to its 64 kinds. The driver keeps that set unsaved, apart from the list that decides the run's notices. |
| the candidate, usage or anything else known             | Ignored. It never touches the old conversation's context reading.                                                                                                                                                        |
| anything else, including a dropped candidate            | Ignored, as today. Before the `session/new` reply, this includes the candidate itself.                                                                                                                                   |

A config update goes through the same parser as today.

**A mode in doubt.** This applies to a Guarded launch, once a reply has confirmed an asking mode. The mode is in doubt
when a later listing reply to the model or effort request, or an update for the candidate or one that names no
conversation, shows a mode that doesn't ask or no usable current mode. Go on with the remaining steps. After the last
one send one more mode request, for the asking mode that was last confirmed. Its reply replaces everything reported
before it, a doubt that came while it was out included:

- It lists an asking mode as current: switch, in this same step. If that isn't the mode asked for, warn as for the first
  request. If it lists another model or effort than an earlier reply confirmed, warn and count that as a fallback, as
  for a reply to that setting (R-A6JEC). Don't set it again.
- Anything else (an error, a bare `{}`, no asking mode): drop the clear.

So there is at most one such request per clear, and no prompt goes out on an update's word or against it. Save the doubt
and the confirmed mode with the candidate, so that an adoption sends the request too. Save also whether the repeated
request is out, so that an error to the first one is never taken for an error to it. Before any reply, the opening one
included, has confirmed an asking mode an update means nothing here, since the agent may only be repeating the mode it
opened in.

This has to work because a healthy agent can cause it. In the live check one update for the second conversation listed
the first one's model. Such an update lists all settings. If the user has switched the old conversation to a mode that
doesn't ask, and runs `/clear` to get back, a stray update like that would name that mode. An update that repeats the
opening mode can also arrive after the reply that changed it.

**Accepted limit, older than this plan.** A notification that was lost or damaged doesn't put the mode in doubt,
although it may have been such an update. Farhelm can't tell what it said, it ignores it in the same way today, and the
newest listing reply still shows an asking mode. Leave it so.

**A message that was lost.** Every place that starts the lost-tool-state guard while the candidate exists (a dropped or
damaged notification, a broken JSON line, a tool message without a readable call ID that doesn't name the candidate, an
evicted running call) also marks the candidate, since in most of these cases nobody can tell which conversation it was
about. The mark keeps the cause. A readable tool message that names the candidate or no conversation marks it too, with
a cause of its own. The warning then says that there was tool activity while the new conversation was being set up. The
cost: in the first turn a call whose start arrives before its request can be asked about as usual. A request that comes
first, or names no call, is refused until the agent has answered that turn. That refusal says today "or you use /clear".
Leave that out for the new cause, since another `/clear` can bring the same activity (R-0GZCQ). A loss before the
`session/new` reply concerns only the old conversation. Lost output drops the clear, so it needs no mark.

**Permission requests and forms.** While a clear runs, a request from either conversation is answered cancelled with a
warning, as today. None of them drops the clear. The warning for one from the candidate is kept with it and shown after
the switch, once for requests and once for forms. One that names no conversation counts as the old one's. One from a
dropped candidate is refused like one from any other conversation that isn't the run's.

**The switch.** One step, after the last reply, in this order:

1. Decide whether permissions are being restored (`needs_restoration`). It reads the old conversation's mode.
2. Set `session_id` and the settings to the candidate's, with the kept update applied for display. Take the candidate's
   commands. Clear the plan, the calls and the context reading. Keep the setting for a prompt during a turn (R-S4ME6).
   Replace the lost-tool-state guard with the candidate's, cause included, or with none. Forget prompts an old
   checkpoint held only for this clear (`legacy_clear`).
3. Add the candidate's reports of unrestricted modes to the run's, as if the conversation had just opened and then
   reported them: opening in such a mode is observed and doesn't latch, and a later switch to one latches. Never remove
   what the run already had.
4. Set `fresh_transcript`, then report the new metadata.
5. Give the notices: what permissions returned to, then the kept warnings. The Guarded notice says "Restoring" today. It
   is done by now, so use Codex's words, "New conversation. Permissions returned to …", with the confirmed mode's name.
   The notice without Guarded, "New conversation. Mode: … Skip permissions stays on.", stays as it is.
6. If a fallback happened, update an existing saved pair from the settings as the replies left them, without the kept
   update. A value no reply gave is absent. Never create a pair, and never change it on a later update.
7. Go to `Ready` and send what waits in the queue.

The runtime does the rest as it does now. It asks for a checkpoint, hides the switch until the host accepts it, then
detaches the viewers. It makes the old attachments stale in the switching step.

**Dropping.** One function for every reason. Generalize `keep_conversation` for it. Remove the clear and its outstanding
requests, go to `Ready`, and give one warning in the old conversation. Build it with `clear_refused`, as Codex does, so
that it starts "The conversation was not cleared:" and ends by saying that this conversation continues. Then other
agents' waiting prompts go to the old conversation. Prompts that an old checkpoint held for the new conversation only
are listed as undelivered (`drop_legacy_clear`). Everything kept with the candidate goes with it: its warnings, its mode
reports and its mark. What the old conversation itself reported or lost meanwhile stays, its own guard included.

A late reply is ignored by its request ID. A setup request that is still on its way may reach the agent and changes only
the dropped conversation.

The reasons:

- The agent refuses `session/new`, or its answer is unusable.
- Guarded can't be confirmed: by the reply to the mode request, or by the reply to the repeated one, which has to list
  an asking mode too.
- What is stored for the candidate passes the cap under "State".
- After an adoption its saved settings or kept update can't be read or checked. Implement `next_deadline_ms` and
  `on_deadline` for this and nothing else ("Checkpoint format").
- Output is lost at any point while the clear runs, whatever had been confirmed and whether or not the agent had been
  handed the outstanding request. A gap then does to the old conversation what it does in a ready session (R-2G0T3).
  Keep the rule that a whole message right after the gap is still read. It just finds no clear to answer.
- A stop that names the clear's ID. It works at any point before the switch and for Guarded too. It waits for nothing
  from the agent, since without a restart it is the only way out when the agent hangs.
- A request of the clear can't be delivered because the agent's input is closed. As today, prompts waiting on the host
  are then listed as undelivered, since nothing can reach the agent.

A dropped or damaged line that counts as a notification isn't lost output and doesn't drop the clear. It marks the
candidate. Same test as today.

An agent that exits during a clear ends the run in the old conversation.

**A model or effort the agent refuses** is a warning and isn't a reason to drop the clear (decision 2). That covers only
definite answers: not offered when its turn comes, an error reply, or a reply that lists settings but reports another
value or omits the option or the value (R-A6JEC). A listed option without a current value that still offers the value
counts as accepted.

**What viewers see.** `PendingKind::Clear { can_give_up: true, named: false }` under the clear's ID until the switch.
The runtime refuses a viewer's prompt by that, and the app holds what the user types and sends it after the switch or
gives it back. None of that code needs to change. Nothing is pending after the switch, since no setup is left by then.
So `named` now means that the run has switched, which is what Codex and Claude already send.

`named: true` and `can_give_up: false` stay in the protocol. Claude uses both, and so does a clear from an older
checkpoint.

**Restart during the setup.** The run's conversation and capture are the old ones, so Restart goes ahead on them without
new code. Prompts that waited for the clear become undelivered. If the agent ends during the setup while its host still
runs, Restart carries the old transcript. If the host is gone, Restart resumes the old conversation without a
transcript, as it does today, and carries the prompt record and undelivered list (R-KTME5, R-BQ832). A clear that
finishes after Restart has chosen keeps today's ACP rule (R-BPTZ2).

**A supervisor that stops.**

- Before the switch: the checkpoint holds the clear. The adopter replays the journal and goes on, or drops the clear if
  output was lost.
- After the switch, before the host accepted its checkpoint: the older checkpoint still holds the clear. The adopter
  gets to the same switch from the journal, or drops the clear. Nobody was shown the new conversation.
- After that: it starts in the new conversation.

**Checkpoint format.** Write the next format, 20 as of this plan. If another change has taken that number by then, use
the next one. Refuse the new field under an older header, even when it is null, and in other drivers. Refuse the new
loss cause under an older header too, also in the run's own guard. Add goldens, and don't touch older ones:

- a clear before its conversation is named;
- one between setup steps, with a warning, a kept update, the new loss cause and a mode in doubt;
- a Guarded one with its mode confirmed and a model request out;
- one converted from an older format;
- an already switched clear from an older format, saved again by this build, which has no field at all.

On restore check that the field fits the rest: `Clearing`; no turn, permission, form or user setting outstanding;
exactly one outstanding clear request; its ID equal to the clear's before the conversation is named and higher
afterwards; and a candidate ID that is recordable and isn't the run's. `Clearing` without the field is valid under
format 20 only for an already switched clear, so refuse it with `session/new` outstanding.

The candidate's modes, options and commands are stream types, so read them, in the kept update too, as tolerantly as the
run's `meta` (R-FTVTY). If its settings or the kept update can't be read or don't pass the same checks, the checkpoint
stays readable and the candidate counts as already due. `next_deadline_ms` says so at once, and `on_deadline` drops the
clear with the real reason. The runtime calls the hook only after replay and with room for a step, and saves right
afterwards. Don't drop it in `on_restored`, which may send nothing, since a drop can release another agent's prompt.

Never treat such a candidate as confirmed. Until it is dropped ignore the reply to its setup request and keep the
request outstanding, so no replayed reply can confirm it. If a checkpoint is written before that, save it as unreadable
again. If the replay ends the clear first, nothing is left to drop.

**A clear saved by an older Farhelm** (format 19 or below). R-AE47K states this once, and other rules point there.

- `session/new` is still outstanding. The old conversation is intact. Turn it into the new state. Escape ends it, and so
  does any loss.
- The conversation was already switched. The old one's ID isn't in the checkpoint, so there is nothing to go back to.
  Its remaining steps run on the run's own settings through the shared code. Everything that interrupts them (lost
  output, sent step or not; a step that can't be delivered; a Guarded mode that isn't confirmed; a stop) goes to one
  function with two outcomes. A Guarded run fails, except that a stop is refused as today. Any other run goes to `Ready`
  in the new conversation with today's warning that the model or effort may not match.

  Two of these differ from today, both in a window that lasts one update. Lost output ends a clear that isn't Guarded
  even if its step was still unsent. And a Guarded one fails when its step can't be delivered, where today it stays idle
  with an agent that reads nothing. Say in the function's docs that only old checkpoints reach it.

**Three traps in the shared code.**

- `reported_mode` and `guard_not_applied` look at the outstanding startup requests. While a clear runs those are the
  candidate's, so never judge an update for the old conversation by them.
- `next_startup_step` checks `conversation_fits()`. For a candidate check the candidate's ID. Otherwise `/clear` no
  longer gets you out of a conversation whose ID is too long to send, which is what R-A6JEC offers it for.
- A config update for the old conversation must not change what is known about the candidate's options or which of its
  steps remain.

### What goes away

`clear_request_unsent` and `clear_undelivered` go. `can_give_up_clear`, the "opened" half of `clear_cut_short` and the
clear wording in `guard_not_applied` become the one function for already switched clears. After this plan the ACP driver
asks "has it opened?" only there.

The brief expected more to go: the runtime's `unsaved_opening`, `before_clear`, `unsaved_queue_change` and
`repeat_recovery_warnings`. They stay. They cover the time between the switch and the host's receipt for it, or lost
messages and take-backs. All three protocols need that however the new conversation was prepared. Say so in the report.
`opening_discards`, also on that list, is already gone.

### What is shared

With Codex: the runtime's handling of the switch, the refusal wording (`clear_refused`, `ClearObstacle`), the deadline
hook (here only for an unreadable candidate), and the vocabulary. Use the same names for the same things
(`abandon_clear`, `commit_clear`).

Don't build a common candidate type. Codex sends every setting in one request and checks one reply. ACP opens with the
agent's defaults and then changes one setting at a time. A shared type would hold little more than an ID.

### Comments, history and queued feedback

All in PR 2.

- **Comments that describe the old switch.** In `runtime.rs` the module docs ("A `/clear` ends when the agent names the
  new conversation, and the core switches to it in that step"), the docs of `unsaved_opening`, and the phase docs ("it
  fails only after the agent named the new conversation"). In `driver.rs` those of `OutboundKind::ClearSetup`,
  `DriverPhase::Ready` and `on_gap`, which says that a gap fails a Guarded clear. `next_deadline_ms` now also covers an
  unreadable candidate. In `acp.rs` those of `ToolStateLoss`. In `checkpoint.rs` the module docs need a paragraph on
  format 20, and the heading "Formats 1 to 19" and the docs that call 19 the written format need the new number. In
  `crates/farhelm-proto/src/direct_agent.rs` those of `PendingKind::Clear` with its `named`, and of
  `ClearObstacle::SettingUp`. In `crates/gui/farhelm-gui/src/direct_agent/view.rs` those of `give_up`, `opening` and
  `follow_unanswered`. In `outbox.rs` beside it those of `clearing` and the comment on a hold "still awaiting a name".
  In the tests beside them, the docs of `a_clear_that_cannot_be_given_up_names_the_way_out` (`tests/stopping.rs`) and of
  `clear` (`tests/clear_hold.rs`). The first state is now only Claude's and that of a Guarded clear an older Farhelm had
  already switched. In the second, `named` says whether the run has switched. Describe the local mechanism and cite
  R-BWGME for the guarantee.
- **History.** Two entries, under "Spec compliance".
- **Queued feedback.** Read `review_feedback_queue/AGENTS.md` first. Check each of these files there against the
  finished code, then remove or narrow it together with its line in `INDEX.md`. If the code doesn't settle one, leave it
  and say so in the report.
  - `trailing-clear-refused-model-display.md`: remove. The unknown values under "Opening" settle it.
  - `trailing-adoption-damaged-reply-blocks-clear.md`: remove the ACP case. Any loss now drops the clear, also a
    converted one.
  - `trailing-interleaved-stderr-aborts-clear.md`: remove the ACP case. Ending the clear is now the specified result.
  - `guarded-failure-recommends-yolo-misleadingly.md`: narrow its `/clear` half to already switched clears from older
    checkpoints. The launch half stays.
  - `failed-clear-sends-waiting-prompt.md`: check it. The app holds what the user types until the switch and gives it
    back if the clear is dropped, so the case it describes should be gone. Prompts from other agents still go to
    whichever conversation remains (R-D4659).
  - `trailing-gap-recovery-strands-clear.md`: leave it alone. Its damaged reply is still skipped without a word, and the
    clear then waits until Escape.

### Tests

Apply `.agents/test-authoring.md`. Most are in `acp/tests.rs`, `acp/tests/stops.rs` and `runtime/tests.rs`.

**One table for the drops.** Each row runs a clear, stops it, and checks the same things: the run is ready in the old
conversation with its old settings, saved pair, context reading, capture, undelivered list and permission warnings. The
next prompt goes there. Nothing of the candidate is in the transcript or a snapshot. In the row marked * the update also
concerns the old conversation, which then shows the mode it reported, with its warning. In the lost-output rows it also
loses what any gap costs a ready session: its context reading and the current evidence for its permission mode are gone
until the agent reports them again, and the lost-tool-state guard is on (R-3VV6W, R-QJB3P, R-2G0T3). Its saved pair,
capture and undelivered list stay. In the closed-input row no later prompt reaches the agent, and prompts held for the
clear are listed as undelivered (R-BWGME). In the last row another agent's prompt waits on the host. Nothing is sent
before the replay ends, and then the prompt goes to the old conversation once.

| What ends the clear                                                                                                 | When                                       | Guarded |
| ------------------------------------------------------------------------------------------------------------------- | ------------------------------------------ | ------- |
| refused `session/new`; unusable answer                                                                              | opening                                    | no      |
| lost output                                                                                                         | opening, mode, model, effort; sent, unsent | yes     |
| lost output                                                                                                         | model                                      | no      |
| a stop, with the agent never answering                                                                              | opening, mode, model                       | yes     |
| closed input                                                                                                        | model                                      | yes     |
| a mode reply: an error after a non-asking opening, `{}`, or no asking mode                                          | mode                                       | yes     |
| an error to the mode request after an update claimed an asking mode                                                 | mode                                       | yes     |
| a mode in doubt from an update for the candidate, then an error to the repeated request, live and after an adoption | repeated mode                              | yes     |
| a mode in doubt from an update that names no conversation *, then `{}` to the repeated request                      | repeated mode                              | yes     |
| a mode in doubt from a model reply, then a reply to the repeated request that shows no asking mode                  | repeated mode                              | yes     |
| what is stored for the candidate passes 2 MiB                                                                       | mode                                       | no      |
| settings that can't be read on adoption                                                                             | model                                      | yes     |

**A healthy `/clear` goes through.** This holds the maintainer's condition (decision 1), so say that in the test's docs.
One table. Each row runs a complete clear, Guarded and with Skip permissions, and checks that the run switched, that the
carried model and effort arrived, that the first prompt went to the new conversation after the last reply and not
before, and in a Guarded run that the last listing reply shows an asking mode.

| What happens during the setup                                                                                                                                                             |
| ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| nothing unusual, with the old conversation in an asking mode, in `accept-edits`, and in a mode that skips permissions                                                                     |
| the new conversation opens in `accept-edits`                                                                                                                                              |
| an update for the candidate lists the old conversation's model and its `accept-edits` mode: before the mode reply, after it, after the model reply, and while the repeated request is out |
| the same update without a conversation ID                                                                                                                                                 |
| an update repeats the opening mode after the mode reply                                                                                                                                   |
| an update for the candidate leaves the mode out                                                                                                                                           |
| the model reply shows the opening mode again, and the repeated request restores the asking one                                                                                            |
| opens in `default`, an update shows `accept-edits` while `auto` is out, `auto` is refused, and the repeated `default` is confirmed: live, and with an adoption before the refusal         |
| a mode in doubt, and the repeated request for `auto` answered with `default`: a warning names it                                                                                          |
| a mode in doubt, and a repeated request whose reply shows another model than its own reply confirmed: a warning, and the viewers and the saved pair show what the agent kept              |
| the old conversation reports tool output, usage and a config change, and asks for permission, each under its own ID                                                                       |
| the candidate sends a tool call and its end, text, its commands, a permission request and a form before its first prompt                                                                  |
| a notification of more than 4 MiB                                                                                                                                                         |
| menus of about 1.4 MiB                                                                                                                                                                    |
| each reply comes an hour late                                                                                                                                                             |
| a supervisor is replaced before the naming, between steps, and while the repeated request is out                                                                                          |

In the row about another model that is the one exception to the carried model. A doubt leads to exactly one repeated
request, also when a model reply lists an asking mode again in between.

After the row with the candidate's own activity a tool call that starts in the first turn can be allowed as usual. A
permission request ahead of its call's start is cancelled in the first turn and shown in the second. The warning doesn't
recommend `/clear`.

**Permission cases that end in a switch**, one test each:

- An update repeats a non-asking opening mode before Guarded's request is answered. The clear goes on.
- The candidate opens in `default` and refuses `auto`. The clear goes on in `default`.
- The opening reply has no `configOptions`, and the mode reply confirms. The clear goes on.
- A permission request that names no conversation is cancelled. The clear goes on.
- A message was lost before the naming: a permission request in the new conversation is shown. One was lost after it:
  the request is cancelled. After a drop it is cancelled in the old conversation in both cases. Extend
  `a_loss_while_a_clear_runs_guards_only_the_old_conversation` and
  `a_loss_while_a_conversation_opens_or_is_set_up_guards_its_first_turn`. Check that the warning names the right cause,
  also for a tool message during the setup.
- The run had an observed and a possible-bypass warning before the clear. Both survive the switch.
- The candidate opens in an unrestricted mode, and in a second case switches to one. The run has the matching warning
  after the switch and none after a drop, with Skip permissions and with Guarded. Check the latch, the observed warning
  and the possible-bypass warning each time.
- The user had switched the old conversation to a mode that doesn't ask. After a dropped clear the mode, the warning and
  the offer to restore are still there.

**The rest:**

- An update names the wanted model before the model's turn. The model is still sent. An update with a shorter menu
  doesn't make an effort "not offered".
- A refused model after an opening reply without settings: the old model is neither shown nor saved.
- A refused model whose reply names B, then an update that names the refused model A. The saved pair holds B.
- The context reading is gone after the switch and untouched after a drop that lost no output, also when the candidate
  changed its model or reported usage. A new reading for the old conversation during the setup shows after a drop. Keep
  `context_survives_turns_and_failed_clears_but_not_a_gap_or_switch` passing.
- One late reply after a drop changes nothing.
- A damaged settings update after the mode was confirmed, then a bare `{}` to the model request: the run switches and
  sends no repeated request (the accepted limit above).
- A candidate streams many text chunks and repeats an unknown kind. Each kind is logged once. The run's own notice for
  that kind still appears after the switch.
- A `/clear` out of a conversation whose ID is too long to send works.
- Adoption once before the naming, once between steps, and once after the switch with the older checkpoint. Old goldens:
  a converted clear that finishes; an already switched one that finishes, one that is interrupted with Guarded and one
  without; and adopt, save, adopt again. A format 20 checkpoint with an unknown field inside the candidate's settings
  goes on.
- Restart during the setup with a prompt held on the host; the agent ending during the setup and then Restart; the host
  ending during the setup and then Restart, which names the old conversation and carries the prompt record and
  undelivered list but no transcript; a plain Restart while a candidate with a confirmed mode still waits for its model
  reply, which resumes the old conversation; and a clear that finishes after Restart chose.
- A candidate just under the cap adds no more than 2 MiB to an encoded checkpoint. If the run's own state can exceed the
  limits of R-PS4ZX by itself, that defect exists today. Report it and don't fix it here.
  `a_clear_carries_a_model_the_live_cut_leaves_out` in `runtime/tests.rs` uses menus of about 1.4 MiB. It keeps them.
- End to end over the fake agent (`crates/farhelm-fixtures/src/fake_acp.rs`): a Guarded `/clear` whose mode is refused.
  The user can still prompt the old conversation, and a second `/clear` works. Give the fake a way to keep settings per
  conversation and to refuse one setup request if it lacks them.

**Tests that assert the old behavior.** Find them by name (`clear`) and by the `enforced_by` lists of the changed rules.
Rename each to what it now checks, or run it from an old golden, and update `enforced_by`. In `acp/tests.rs` and
`acp/tests/stops.rs`: `a_guarded_clear_that_cannot_be_guarded_fails_the_run`,
`a_guarded_clear_being_set_up_cannot_be_given_up`,
`a_guarded_clear_cut_short_by_lost_output_fails_whatever_mode_was_reported`,
`output_lost_before_a_clear_is_sent_keeps_it_waiting_guarded_or_not`,
`giving_up_on_a_clear_being_set_up_goes_on_in_the_new_conversation`,
`a_guarded_clear_that_turns_unrestricted_during_setup_fails_the_run`,
`a_restored_clear_cannot_forget_a_saved_loss_of_guarded`, `a_clear_over_a_guarded_one_being_set_up_names_the_way_out`,
`output_lost_while_clearing_never_leaves_it_half_done` and
`a_gap_before_a_clear_is_sent_guards_only_the_old_conversation`. In `runtime/tests.rs`:
`an_adopted_clear_setup_unwritten_through_a_gap_keeps_waiting`,
`a_gap_before_the_clear_reaches_the_agent_keeps_the_clear`, `a_gap_during_the_clear_handoff_keeps_the_clear`,
`an_adopted_guarded_clear_fails_on_a_gap_before_its_setup_is_written`, `a_clear_stays_ready_unless_it_fails_the_run`,
`a_damaged_answer_to_a_clear_ends_the_clear_only_once_it_was_sent`, `an_overlong_answer_to_a_clears_setup_ends_the_wait`
and `a_named_clear_keeps_its_name_through_setup`.

## Scope reassessment

Before PR 2, and before any substantial departure from this outline, have a fresh-context agent at your own model and
effort review the plan with exactly this charter. Give it the request, the decisions, this outline, the current diff and
the proposed departure, if any.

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

## How to run this

- **Checkout.** Work in the checkout the executing session runs in. First confirm that one of its remotes is
  `scode/farhelm`. If not, stop and create nothing. All repository paths here are relative to its root.
- **Log and resume.** The log is the plan's record, `plan/antigravity-background-clear`. After claiming the plan, find
  its `log.md` with `cargo xtask records path plan/antigravity-background-clear` and run `agent-resumeable` on it. If it
  has entries, resume from them per `plans/.agents/executing.md`, "Executing one plan", step 7. Log every consequential
  choice as `DECISION`.
- **Who does the work.** No-workhorse mode. Give no part of your own work to a weaker model or a lower effort. Don't
  load or follow `scode-galaxy-brain` or `scode-model-routing`, and stop galaxy-brain if it is running. Sub-agents on
  your own model and effort are fine where they save time. Separate writers need separate worktrees or jj workspaces.
  The sub-agents that `plans/AGENTS.md`, "Sub-agents this file requires", names are exempt from this and always run: the
  resume check, the cold reads of a Blocked question and of the report, and the spec-compliance review. So is the
  user-facing text review, which is fixed to `gemini-4-neon` at high effort via Antigravity.
- **PRs.** A linear `jjstack` stack on `main@origin`, or on the plan's own open PRs on a resume. Bookmarks are
  `plan/antigravity-background-clear/<nn>-<short-name>`. Keep PRs as drafts. Never mark one ready and never merge. Fix a
  PR by restructuring it, not with another commit on top. Don't rebase onto `main` during the run. Never edit `plans/`.
  Don't edit `website/src/content/docs/`. PR 2 leaves a note in `website/docs-notes.d/`. Follow `AGENTS.md`,
  "Conventional Commits", "Changelog fragments" and "Tests and validation". PR 2 adds a `fixed` fragment.
- **The TODO entry.** PR 2 removes "Prepare the new conversation of an Antigravity (Farhelm) `/clear` in the background"
  from `TODO.md`.
- **Overlap.** `replace-agent-in-supervisor` changes `runtime.rs`, `service/core/direct_agents.rs` and the direct-agent
  specs, but not `acp.rs`. Neither plan needs the other first. The landing monitor's rebase handles it.
- **Review of each PR.** Before you finish a PR, have a fresh-context agent review it (Opus at high effort, the
  maintainer's pick), natively or through `scode-harness-shellout`. Its charter: review the PR for general correctness
  (bugs, unhandled cases, broken invariants, behavior that doesn't match this goal's acceptance criteria), design
  (whether the shape fits the codebase and the goal, and whether a simpler one would), and idiomatic code for the
  languages involved. Write the findings to a named file in the scratch directory, most severe first, each with the
  file, the quoted code, what is wrong and the smallest fix. Edit nothing and touch no VCS state. For PR 2 ask it also
  to look for any way that a prompt could reach a conversation that wasn't confirmed as Guarded, and for any permission
  warning or lost message that the switch forgets. Settle the findings before you move on.
- **Watchdog.** Start the `scode-build-goal` skill's `scripts/watchdog` every 60 seconds with its default alerts. It
  watches the executing checkout, the home directory, `/tmp`, your scratch directory and the directory of its status
  file. The status file is `farhelm-plan-antigravity-background-clear-watchdog.json` in the parent directory of the
  executing checkout, never in the record. Verify it once on a throwaway status file. In Claude Code start a Monitor
  observer and then the sampler. In Codex use `skillette-codex-wake-on-exit`. Otherwise run the sampler in the
  background and its `check` before each long launch.
- **Unattended.** Never ask the maintainer anything in conversation, not even an optional question or an offer. Decide a
  fork and log it, or block per `plans/.agents/executing.md`, "Executing one plan", step 10. A change to what Guarded
  guarantees that isn't under "Spec compliance" is always a block. Things to know and possible follow-ups go into the
  report.
- **The effort.** This is an ordinary code plan. Leave the brief named under "Effort" alone. Its `Status:`, direction,
  decisions, `## Review of antigravity-background-clear` and any new TODOs belong to plan review. In the report,
  reassess the effort: what you learned, and how much to take on next or whether to stop. Answer the brief's two
  questions: do new findings in this area still come from guessing or are they ordinary bugs, and is R-51AQN still as
  short as promised? As far as this plan can tell, it is the last planned work of the effort.
- **Done** when both PRs exist, each passed its review, and the latest `## Decisions` entry, if there is one, is
  satisfied. Delivering the report is your closing step.

## Effort

`efforts/direct-agent-slash-and-clear.md`

## Spec compliance

Planning review: four rounds, the last on 2027-01-02 with five blind reviewers against `main` at 39030c24f. It found no
order of events in which a prompt reaches an unconfirmed conversation, and no healthy `/clear` that works today and
would be lost. Its repairs were closed locally, since each follows the reviewers' texts. Main then moved to 7477373a6,
which took checkpoint format 19 for Claude's effort report. This plan's format became 20 and the quotes of R-AE47K were
brought up to date. The maintainer approved the passages that changed after the first approval on 2027-01-02.

The execution-time review runs once for the whole stack (`plans/.agents/executing.md`, "Executing one plan", step 11).
`.agents/spec-compliance-review.md`, "Repeating a review", says when it runs again. A rule change that isn't listed here
and needs the maintainer is a block. Verified local corrections of text or specs don't restart code review, the scope
reassessment or tests they don't affect.

All spec edits are in PR 2. PR 1 changes no rule.

### Must honor

In `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` and its `INTERNALS.md`:

- R-BWGME: refusal while busy, no discarded prompts, the old conversation kept on refusal, no publication before the
  host accepted the checkpoint.
- R-3CZP5: which modes ask, and that only a reply confirms one. An opening without settings lends its choices but never
  the old current mode. Warnings about unrestricted use last for the run.
- R-2G0T3: never offer Allow on a request whose details may have been lost, in either conversation.
- R-A6JEC: match carried settings by choice ID, effort after the model, never create a saved pair, and save only what a
  reply said.
- R-650Q4: every request is saved before it is sent. A clear lost with its host is a warning. Giving up asks for a
  checkpoint at once.
- R-AE47K, R-FTVTY, R-HADPJ: old formats stay readable, frozen fields are strict, stream types are read tolerantly, an
  unreadable checkpoint is left alone.
- R-K32D7, R-05KGH, R-QNCX4, R-BQ832: capture, viewers and Restart wait for the accepted checkpoint.
- R-PS4ZX: a step needs room before it runs.
- R-GB1W8: ACP shows one notice per run for unknown updates, and the candidate's never use it up. Logging stays bounded
  to distinct safe kinds. Usage counts only for the run's conversation.
- R-FW5K0: a form during a clear is cancelled, and its text stays out of warnings and logs.
- R-S4ME6: whether the agent takes a prompt during a turn survives the switch.
- R-D4659: another agent's prompt goes to whichever conversation remains.
- R-HCKBW: a stop ends only what it names.

Elsewhere:

- R-48XTJ: no comparison of harnesses in shared code. R-K9N6P: only documented agent interfaces. Everything used here is
  ACP. R-Y8JWQ: raise the format, don't dodge it.
- R-5B6V2, R-6A50T, R-7KWMV, R-MG4R6, R-119V8 (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`): call IDs are never
  used again after a clear, one advance of the conversation number per switch, the queue bounds, the stream's shape.
- R-QJB3P, R-SGT28, R-9K96Q, R-P951M: what Guarded promises, what the YOLO mark means, and that it lasts.
- R-FFRWB, R-30RW7: the latch and the warnings survive an adoption.
- R-X38P6: a mode change never removes `--dangerously-skip-permissions`.
- R-3VV6W: a new conversation starts without a context reading. A dropped clear leaves the old one's alone.
- R-7SXR6: a prompt sent during a turn works the same in the new conversation (`CONTRACT/harness-antigravity.md`).
- R-JE2Q9, R-C30Z4: the launch prompt isn't sent again, and the `session/new` of a clear carries Farhelm's instructions.
- R-CGZ9J: when the session reads Waiting. A request that is cancelled during a clear never makes it Waiting.
- R-A70GF, R-51AQN, R-DBDAA, R-F20D9, R-P8XKC: prompts typed during a clear, what Escape does, and what is refused.
- R-KTME5 (`crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md`): a host that is gone leaves no
  transcript to carry.
- R-BPTZ2, R-3XDE5, R-75ND8, R-TK73X, R-KZ016: Restart beside a clear keeps the old conversation and its transcript.
- R-S249S, R-H4XZZ: only a conversation the run has switched to is captured.
- R-27FD6: a clear that opens nothing leaves an open recording alone. R-0GZCQ: every drop says why.
- R-F64VS, R-SMCM7, R-4DGJ9: name and record the decisions this replaces.

### Must change, approved by the maintainer

All four belong to question 1, where the maintainer chose to stay in the old conversation (answer 1 above). To meet the
maintainer's condition three of the approved texts changed afterwards: the paragraph on a clear in R-3CZP5's detail,
R-BWGME's summary and its first ACP paragraph, and the tool message and its cause in R-2G0T3. The maintainer approved
the changed texts on 2027-01-02.

**R-3CZP5**, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`.

Summary, current:

> Switching to an unrestricted mode latches YOLO for the run (kept across `/clear`); a Guarded launch that cannot be
> guarded, or a Guarded clear that loses output after its new conversation opened and before its setup finished, fails
> before the first turn or cleared conversation's first (detail).

New:

> Switching to an unrestricted mode latches YOLO for the run (kept across `/clear`, except that an ACP candidate dropped
> before the switch latches nothing); a Guarded launch that cannot be guarded fails before the first turn. On ACP a
> Guarded `/clear` switches only to a conversation confirmed in an asking mode and otherwise keeps the old one, except
> that a clear an earlier supervisor had already switched fails the run (detail).

Detail, current:

> Subsequent configuration updates and `session/set_config_option` replies carrying `configOptions` replace the mode
> list, even when the change was to another setting.

New:

> Subsequent configuration updates and `session/set_config_option` replies carrying `configOptions` replace the mode
> list, even when the change was to another setting. For a `/clear` candidate only replies do until the switch (below).

Detail, current:

> After an RPC error, setup can continue only if the agent is already in a listed asking mode. If output is lost from a
> Guarded clear after the new conversation opened, the run fails unconditionally (R-BWGME), even if an asking mode was
> reported before the loss or the setup step it waited for had not reached the agent.

New:

> After an RPC error, setup can continue only if the agent is already in a listed asking mode, which on a `/clear` only
> a reply can show. Output lost before a `/clear` has switched drops its candidate (R-BWGME), even if an asking mode was
> confirmed before the loss or the setup step it waited for had not reached the agent.

Detail, current: "If Guarded cannot be established, the run fails before its first turn (R-N0Z5E)." New: "If Guarded
cannot be established at launch, the run fails before its first turn (R-N0Z5E)."

Detail, current:

> A conversation clear (R-BWGME) of a Guarded launch applies the asking mode to the new conversation before anything
> else is sent to it. When that fails the same way, the run fails the same way: nothing more reaches the agent, and the
> error names the mode the new conversation runs in. So does a Guarded clear whose new conversation the agent reports
> switched to a mode that does not ask while its model or effort were being set: no prompt held for it is sent. A
> Guarded clear that loses output during its setup after opening (whether during Guarded's switch or while carried model
> or effort are being set, on the terms above) also fails the run with no held prompt sent, with an error stating that
> output was lost while Guarded setup was unconfirmed. A setup step already queued for the agent may still reach it, and
> its answer changes nothing. The latch is the run's: a clear neither sets nor clears it, and a report that repeats the
> mode already recorded is no switch and latches nothing.

New:

> A conversation clear (R-BWGME) of a Guarded launch applies the asking mode to the candidate before anything else is
> sent to it. The candidate may open in another mode. The run switches to it only if the newest of its replies that
> lists settings shows a listed asking mode as current. Drop the candidate if that cannot be confirmed. Once such a
> reply confirmed an asking mode, a later reply to another setting, or a `config_option_update` for the candidate or for
> no named conversation, may show a mode that does not count as asking or no usable current mode. That alone drops
> nothing: set the last confirmed mode again after the other settings, and switch only if the reply to that lists an
> asking mode as current. An update never confirms a candidate. No prompt reaches a dropped candidate, and the run goes
> on in the old conversation with that conversation's own mode. A setup step already queued for the agent may still
> reach it, and its answer changes nothing.
>
> The latch and the warnings are the run's, and a clear never removes one. A report that repeats the mode already
> recorded is no switch and latches nothing. Keep what a candidate reports about unrestricted modes with the candidate,
> in a Guarded run or not. At the switch it counts for the run as if the new conversation had just opened and then
> reported it. Nothing a dropped candidate reported latches YOLO or leaves an observed or possible-bypass warning, since
> it never took a prompt.
>
> A clear that an earlier supervisor saved after its switch has no old conversation to keep (R-AE47K).

**R-BWGME**, same file.

Summary, current:

> Until the agent names the new conversation, refuse a viewer's prompt by ID.

New:

> On ACP prepare the new conversation beside the old one and switch only once it is set up. Drop it, and keep the old
> one, if opening or Guarded fails, if it grows too large (R-PS4ZX), or on lost output, a broken stdin or a stop. A
> refused model or effort is only a warning (this and clears an earlier supervisor had already switched in detail).
> Until the run switches, refuse a viewer's prompt by ID.

Refusal paragraph, current: "except a Guarded clear whose new conversation is being set up,". New: "except a Guarded
clear that an earlier supervisor had already switched (R-AE47K),".

Detail under "All three protocols", current:

> While the clear waits for the agent to name the new conversation, the runtime refuses a viewer's prompt by its ID. […]
> Once the agent names the new conversation, a viewer's prompt waits for its settings.

New:

> Until the run switches to the new conversation, the runtime refuses a viewer's prompt by its ID. […] If setup goes on
> after the switch, as on Claude, a viewer's prompt waits for it.

In the same part, current: "Once the agent names the new conversation, the transcript starts". New: "Once the run
switches, the transcript starts".

Detail under "ACP", first paragraph, current:

> A Guarded launch's asking mode, then the model and effort, are applied to it (R-A6JEC). Guarded failing fails the run
> (R-3CZP5), and a model or effort the new conversation does not offer or take is a warning, leaving the agent's own.

New:

> The agent's answer to `session/new` names a candidate. A Guarded launch's asking mode, then the model and effort, are
> applied to it (R-A6JEC) while the old conversation, with its transcript, settings, capture and undelivered list, stays
> the run's. Only replies settle the candidate's settings. Keep its newest settings update beside them and show it from
> the switch on. Its updates never reach the old conversation. Leave out its text, thoughts, plan and unknown updates
> without using up a notice of the run's, logging each distinct kind once (R-GB1W8). When the last step is answered the
> run switches in one step. If Guarded cannot be confirmed (R-3CZP5), drop the candidate. A model or effort the
> candidate does not offer or take (R-A6JEC) is a warning in the new conversation, leaving the agent's own. Activity of
> the candidate before the switch does not drop it: leave out its tool messages too, which engage the lost-tool-state
> guard there (R-2G0T3), and answer its permission requests and forms cancelled, with a warning shown from the switch
> on. An update or request that names no conversation counts as the old one's, except as R-3CZP5 and R-2G0T3 say, and is
> never kept for the candidate. Bound what is saved for the candidate (R-PS4ZX). Farhelm closes neither the old
> conversation nor a dropped one.

In the same paragraph, current: "the user has left that conversation, or does not have the new one yet". New: "the user
may be about to leave that conversation, or may never see the new one".

Second paragraph, current:

> A stop that names the clear ends it the same way while the agent has not named the new conversation.

New:

> A stop that names the clear drops the candidate at any point before the switch, in a Guarded run too.

Same paragraph, current: "List it as undelivered if the clear opens nothing, including on a stop or lost output." New:
"List it as undelivered if the clear is dropped."

Same paragraph, current:

> Once the agent has named the new conversation, a stop ends the clear in that conversation, with a warning about model
> and effort, unless the run is Guarded. Then the stop does nothing, and the user is told to use Restart if the setup
> doesn't finish, or Stop where Restart isn't offered (R-3XDE5), after taking back any waiting message.

Remove it. R-AE47K has what is left of it. "There is no further viewer replacement for a clear that was refused or given
up." stays.

Third paragraph, current:

> Output lost while a clear runs (R-2G0T3) ends it where it stood: before the agent named a conversation, the old one
> goes on, with a warning; after, a Guarded launch fails the run unconditionally (R-3CZP5) and sends no held prompt,
> while a non-Guarded launch goes on with a warning that its model or effort may not be the old ones. If the request the
> clear waits for had not yet been handed to the agent, the lost output cannot have held its answer, and the clear keeps
> waiting for it. A Guarded launch whose new conversation has opened fails even then, since the lost output may have
> said that the agent left its asking mode. When the clear keeps waiting, the answer it waits for is still read as the
> first whole line after lost output (R-2G0T3). A clear request or setup step lost to a broken stdin (R-650Q4) ends the
> clear the same way, without failing the run, since nothing can reach the agent any more, and lists the prompts held
> for it as undelivered (R-ACCKR).

New:

> Output lost before the switch (R-2G0T3) drops the candidate, whether or not the agent had been handed the request the
> clear waited for. So does a clear request or setup step lost to a broken stdin (R-650Q4). Neither fails the run. After
> a broken stdin nothing can reach the agent any more, so list the prompts held for the clear as undelivered (R-ACCKR).
>
> For a clear that an earlier supervisor saved after its switch, see R-AE47K.

Under "Publication", current: "which the step naming it asks for at once". New: "which the step that switches asks for
at once".

**R-X3YRS**, `CONTRACT/session-status-row.md`.

Detail, current:

> For legacy inference a directly integrated agent has no status line to read: its protocol reports the mode, and a
> switch to an unrestricted mode during the run latches the same evidence for the rest of that run, as does a switch to
> one the user asked for that was still unanswered when output was lost (R-2G0T3) or when the user stopped waiting for
> it (R-HCKBW).

New: after that paragraph, a paragraph of its own. It also covers the observed warning, which the rule's first paragraph
sets:

> In Antigravity (Farhelm) a new conversation that a `/clear` dropped before switching to it never was the root. Nothing
> it reported leaves any of these warnings, since it never took a prompt (R-3CZP5).

**R-2G0T3**, same file as R-3CZP5.

Summary, current:

> until the agent answers the then-open turn or `/clear` opens a fresh conversation;

New:

> until the agent answers the then-open turn or a `/clear` switches to a conversation without such a loss of its own
> (detail);

Detail, current:

> It clears only when the agent answers the prompt of the turn that is open here when the answer arrives, or when
> `/clear` opens a fresh conversation (R-BWGME).

> A loss before the first turn therefore lasts until the agent answers a turn or a `/clear` opens a new conversation.
> One before a clear's new conversation opens is forgotten when it opens, and stays on when the old conversation goes
> on; one during the new conversation's setup lasts until the agent answers a turn there. A whole message that is the
> first line after lost output is still read, whatever it is (an answer a conversation clear waits for, R-BWGME,
> included), so it is not lost with the partial line before it.

> (naming whether an output gap, a message that Farhelm had to ignore, or an evicted running call caused the loss)

New:

> It clears only when the agent answers the prompt of the turn that is open here when the answer arrives, or when a
> `/clear` switches, as below (R-BWGME).

> A loss before the first turn therefore lasts until the agent answers a turn or a `/clear` switches. A loss while a
> clear runs stays on in the old conversation if the clear is dropped. If the run switches, a loss from before the agent
> named the new conversation is forgotten, and a later one lasts until the agent answers a turn there. A tool message
> during an ACP clear's setup that names the candidate or no conversation counts as such a later loss. Lost output
> always drops a clear that has not switched (R-BWGME). A whole message that is the first line after lost output is
> still read, whatever it is, so it is not lost with the partial line before it.

> (naming whether an output gap, a message that Farhelm had to ignore, an evicted running call, or tool activity during
> an ACP clear's setup caused the loss)

"A clear's setup steps follow R-BWGME instead." stays. It is true of every case.

### Must change, following directly

Wording that follows from the new moment of the switch and from question 1. None of it waits for an answer of its own.
The maintainer approved the text of R-ATSYP.

`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`:

- **R-AE47K.** Summary, current: "Write format 19. It adds Claude adapter version 4". New: "Format 19 adds Claude
  adapter version 4", and after that format's fields "Write format 20. It keeps a running ACP clear apart from the
  conversation it would replace. A clear saved after its switch by an earlier format finishes in the new conversation
  (detail)." Detail, current: "This build writes format 19. It admits Claude adapter version 4". New: "Format 19 admits
  Claude adapter version 4". Add to the detail:

  > This build writes format 20. It keeps a running ACP clear apart from the conversation it would replace (R-BWGME):
  > the clear's ID, and once the agent named it, the candidate's ID, settings, the newest update beside them, remaining
  > steps, commands, warnings, in a Guarded run the last confirmed mode, whether it is in doubt and whether the repeated
  > request is out (R-3CZP5), reports of unrestricted modes and the cause of any loss that could concern it (R-2G0T3).
  > Read the candidate's settings, commands and kept update as tolerantly as the run's own (R-FTVTY). If its settings or
  > kept update can't be read, drop the clear once the journal is replayed. Never treat such a candidate as confirmed.
  > Refuse the field under an older header, even null, and in other drivers. Refuse the loss cause for tool activity
  > during a clear's setup under an older header too. Adopt an older checkpoint whose clear still waits for
  > `session/new` as such a clear. Under format 20 an ACP run in `Clearing` without the field is a clear saved after its
  > switch (next paragraph), so refuse it with `session/new` outstanding.
  >
  > **A clear saved after its switch.** Before format 20 an ACP run left the old conversation as soon as the agent named
  > the new one, so such a clear cannot return. Its remaining setup runs in the new conversation, against the settings
  > the run last had reported. In a Guarded run the run fails and sends no held prompt if Guarded cannot be confirmed as
  > at launch (R-3CZP5), or if lost output or a broken stdin interrupts the setup. A stop does nothing, and the user is
  > told to use Restart if the setup doesn't finish, or Stop where Restart isn't offered (R-3XDE5), after taking back
  > any waiting message. In any other run lost output, a broken stdin or a stop ends the setup in the new conversation,
  > with a warning that the model or effort may not be the old ones. Lost output ends it whether or not the agent had
  > been handed the step it waited for. Any loss during this setup keeps the lost-tool-state guard on until the agent
  > answers a turn there.

  Add the goldens and their `.view.json` files to the manifest as the earlier formats' are.
- **R-A6JEC.** Summary, current: "apply mode, model and effort before the first turn and after `/clear`". New: "apply
  mode, model and effort before the first turn and, on `/clear`, before switching to the new conversation". Detail,
  current: "each judged against the configuration the agent reports when its turn comes,". New: "each judged when its
  turn comes against the settings in the newest of the new conversation's replies that lists any, never against an
  update,". Current: "only while the agent has not yet reported the new conversation's options,". New: "only while no
  reply has listed the new conversation's options,". Add after that sentence: "Until one has, the old conversation's
  choices serve only to try the switch. Never show or save their current values as the new conversation's. A clear saved
  after its switch follows R-AE47K." Current: "update an existing pair to what the agent kept once setup finishes
  normally, even if neither option remains." New: the same, followed by "On an ACP `/clear` set up before its switch,
  that pair holds only what the new conversation's replies said. A reply to a repeated mode request (R-3CZP5) that shows
  another model or effort than an earlier reply confirmed is such a fallback, with the same warning. A value none of
  them gave is absent, and a later update never changes the pair." Current: "A failed Guarded setup or setup cut short
  by lost output, broken stdin or a stop that gave up the clear (R-HCKBW) never makes that update." New: "A failed
  Guarded setup, a setup cut short by lost output, broken stdin or a stop (R-HCKBW), or a dropped clear (R-BWGME) never
  makes that update."
- **R-PS4ZX.** Current: "The saved questions, the agent's own property names and option values included, take at most
  128 KiB together." New: the same, followed by "Hold what is saved of an ACP `/clear` candidate's settings, the newest
  update beside them, its commands and its warnings (R-BWGME) to 2 MiB encoded together, and drop the clear past that.
  It comes on top of the run's own, which are kept whole."
- **R-GB1W8.** Current: "Take `usage_update` only from a ready conversation's `session/update` with its exact
  `sessionId`, outside load replay." New: "Take `usage_update` only from a `session/update` with the exact `sessionId`
  of a ready conversation, the old one included until an ACP `/clear` switches, outside load replay." Current: "After
  that, log a new kind only if it needs its own first notice." New: the same, followed by "The text, thoughts, plan,
  tool messages and unknown updates of an ACP `/clear` candidate leave no notice and stay out of this record. Log each
  distinct kind of them, other than tool messages, once per clear, as the same identifier and within the same limit
  (R-BWGME)."
- **R-HCKBW.** Current: "in the step that takes the agent's answer, even before the checkpoint". New: "in the step that
  switches to it, even before the checkpoint".
- **R-650Q4.** Current: "A clear whose request, or setup step, is lost to a broken stdin, seen live or by an adoption,
  ends there (R-BWGME)." New: the same, ending "ends there or is dropped, as R-BWGME says."
- **R-ZE9PQ.** Current: "It is shown under the highest ID among the requests it stands for." New: "Setting changes are
  shown under the highest ID among the requests they stand for. An ACP clear keeps the ID of its `session/new` until the
  switch, so a stop names the same clear at every step." Current: "A pending clear says whether the agent has named the
  new conversation." New: "A pending clear says whether the run has switched to the new conversation." Current: "An ACP
  clear that fails the run (R-3CZP5) reads failed: it fails only once the agent named the new conversation, whose
  transcript is the only one its viewers then hold, and that conversation never took a prompt." New: "An ACP clear can
  fail the run only if an earlier supervisor saved it after its switch (R-AE47K). It then reads failed: its viewers hold
  only the new conversation's transcript, and that conversation never took a prompt." The sentence on later setup steps
  with `named` still true stays, for those clears and for Claude.
- **R-N0Z5E.** Current: "An ACP clear whose new conversation cannot be guarded fails the run (R-3CZP5): the session is
  Error". New: "An ACP clear whose new conversation cannot be guarded leaves the run as it was (R-BWGME). Only one that
  an earlier supervisor saved after its switch fails the run (R-AE47K): the session is Error". The rest of the sentence
  stays.
- **R-S4ME6.** Current: "A viewer's prompt is refused while a clear waits for its new conversation. One that arrives
  after that waits until the new conversation is ready." New: "A viewer's prompt is refused until a clear switches to
  its new conversation (R-BWGME). If setup goes on after the switch, a later one waits for it."
- **R-ACCKR.** Current: "(a viewer's only once the new conversation is named, R-BWGME)". New: "(a viewer's only once the
  run has switched, R-BWGME)". Current: "a clear's Guarded setup failing the run (R-3CZP5)". New: "a clear's Guarded
  setup failing the run (R-3CZP5, R-AE47K)". Current: "older prompts held for a clear that opens nothing (R-BWGME)".
  New: "older prompts held for a clear that is dropped (R-BWGME)". "Naming a new conversation for a clear covers the
  prompts written before that request." stays. It holds also when the clear is dropped later.
- **R-D4659.** Current: "even before the new conversation is named (R-BWGME)". New: "even before the run switches to the
  new conversation (R-BWGME)".

`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`:

- **R-CR9TC.** After "Expiry of a Codex clear abandons the candidate." add: "An ACP clear has no time limit. It waits
  for the agent's answer, lost output, a broken stdin or a stop (R-BWGME). Only a candidate whose saved settings cannot
  be read is due, as soon as replay is done (R-AE47K)."
- **R-05KGH.** Current: "in the step that takes the agent's answer naming the new conversation". New: "in the step that
  switches to the new conversation". Current: "until that answer and on a refusal". New: "until that step and on a
  refusal".
- **R-K32D7.** Current: "A runtime whose agent just named a cleared conversation reports none either". New: "A runtime
  that just switched to a cleared conversation reports none either".
- **R-BQ832.** Current: "A pending Codex clear alone leaves Restart available on the old root." New: "A pending Codex
  clear, or a pending ACP clear that has not switched, alone leaves Restart available on the old conversation." Current:
  "Once the candidate passes validation the old ID cannot satisfy a new Restart". New: "Once the run switches to the
  candidate the old ID cannot satisfy a new Restart (R-K32D7)". For Codex that means the same. ACP's exception for a
  Restart that had already chosen stays. Current: "A runtime whose agent named a cleared conversation that no checkpoint
  the host accepted holds yet when its host went carries no transcript and no conversation". New: "A runtime that had
  switched to a cleared conversation that no checkpoint the host accepted holds yet when its host went carries no
  transcript and no conversation".
- **R-QNCX4**, summary. Current: "a named cleared conversation". New: "a switch to a cleared conversation".

`crates/farhelm-supervisor/src/service/status/CONTRACT.md`:

- **R-BDDCN.** Current: "its new conversation unguarded (`crates/farhelm-supervisor/src/direct_agent`, R-BWGME), had
  opened its session". New: "its new conversation unguarded (`crates/farhelm-supervisor/src/direct_agent`, R-3CZP5; on
  ACP only a clear that an earlier supervisor had already switched, R-AE47K), had opened its session".

Product and protocol specs:

- **R-ATSYP** (approved by the maintainer), `CONTRACT/direct-agents.md`. Current: "Once the agent names the new
  conversation, messages can wait on the host for its settings." New: "Antigravity (Farhelm) opens the new conversation
  only once its model and effort are settled and, in a Guarded session, its permission mode is confirmed. In Claude
  (Farhelm) messages can wait on the host while setup goes on after the switch."
- **R-QHC43**, same file. Current: "Escape shows how to stop the session instead during a Claude (Farhelm) clear or when
  Antigravity (Farhelm) is setting up a new Guarded conversation." New: "Escape shows how to stop the session instead
  during a Claude (Farhelm) clear." Current: "Only once it names a valid new one does Farhelm clear the transcript".
  New: "Only once it names a valid new one, which Antigravity (Farhelm) must also have finished setting up, does Farhelm
  clear the transcript". Current: "In Codex (Farhelm) only the committed switch counts as opening a new conversation
  (R-FWH6F)." New: "In Codex (Farhelm, R-FWH6F) and Antigravity (Farhelm) only the committed switch counts as opening a
  new conversation." A Guarded clear caught in the middle of an update is the one case where Escape still shows how to
  stop the session. R-765KA allows leaving that out here.
- **R-0STE1**, same file. Current: "A `/clear` that opens a fresh conversation (R-BWGME) but fails the run during setup
  (R-3CZP5) reads as failed in the same words, which say that the setup failed rather than naming startup." New: "In
  Antigravity (Farhelm), a Guarded `/clear` that had already left the old conversation when Farhelm was updated can
  still fail the run during setup (R-AE47K). It reads as failed in the same words, which say that the setup failed
  rather than naming startup." For Claude (Farhelm) the next sentence, on a lost connection, already holds.
- **R-A70GF** (follows from R-ATSYP), `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`. Current: "while the
  supervisor reports a clear waiting for the agent to name the new conversation." New: "while the supervisor reports a
  clear that has not switched to its new conversation yet (`named` is false, R-6A50T)." "even during setup", further
  down, stays true for Claude.
- **R-6A50T**, `crates/farhelm-proto/src/direct_agent/CONTRACT.md`. Summary, current: "(including whether a clear named
  its conversation)". New: "(including whether a clear has switched to its new conversation)". Detail, current: "A
  pending clear says whether the agent has named the new conversation (`named`)." New: "A pending clear says whether the
  run has switched to the new conversation (`named`)." The wire field keeps its name.

**History.** Date both with the maintainer's answers, as R-SMCM7 asks.

- `spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`, under "Conversation clear": what question 1
  decided, with the maintainer's condition in their words and how the repeated mode request meets it, and that it
  replaces three confirmed decisions. On 2026-12-22 lost output always failed a Guarded clear. On 2026-12-24 it did so
  even before the setup step had reached the agent, and such a clear couldn't be given up ("Accept: Restart ends it").
  All three followed from having no old conversation to go back to. The guard of 2026-12-23 for a loss during setup
  stays and is now saved with the candidate. Note the two outcomes for already switched clears and where they differ
  from before. Record too that the maintainer chose no time limit for a `/clear` on ACP, unlike in Codex: an unanswered
  one waits for Escape. Head the entry with R-3CZP5, R-BWGME, R-2G0T3, R-AE47K and R-CR9TC.
- `spec-lore/HISTORY.md`:

  > (R-ATSYP, R-QHC43, R-0STE1, R-X3YRS): The maintainer decided that Antigravity (Farhelm) opens the new conversation
  > of a `/clear` only once it is set up, as Codex (Farhelm) does. A Guarded `/clear` that fails goes on in the old
  > conversation, and Escape can give up on it. The condition was that this happens only if something is actually
  > broken, and never under reasonable circumstances. The conversation it dropped leaves no Skip permissions mark, since
  > it never took a prompt. Codex (Farhelm) does mark the session then. The maintainer also accepted that the app holds
  > messages during the setup too, so that closing the app loses them, and that without a time limit this can last until
  > Escape. On 2026-12-24 that was accepted only until the agent named the new conversation. For the setup this replaces
  > the 2026-12-13 decision to send them to the host at once. See plan `antigravity-background-clear`.

**User docs.** The Antigravity page says that without a confirmed asking mode on `/clear` the session stops. That then
holds for a launch only. Leave a short note in `website/docs-notes.d/`.

### Planning checklist

- **Helm and supervisor wire (R-3BX7G):** no change of format. `PendingKind::Clear` keeps its fields. What changes is
  when ACP sets `named`: at the switch, as Codex and Claude do. An older app already handles the values sent here,
  because they are what Codex sends.
- **Agent and terminal host protocols (R-6D400):** no change. The agent host stores the checkpoint without reading it.
  Opened `crates/agent-host/CONTRACT.md` and `crates/terminal-host/SPEC.md`.
- **Saved state (R-ZM4W8) and running sessions (R-QMPWJ):** yes. A new checkpoint format, and old ones adopted in the
  middle of a clear. An older Farhelm refuses the new format and leaves the session alone, as with every format before.
  Opened `SHARED/running-sessions.md`, R-AE47K and R-HADPJ.
- **Release site (R-RDJKN), installer and bundle (R-C5698):** no.
- **New connections, credentials, trust or destructive actions:** none. What a Guarded session does on a failed `/clear`
  changes. That is question 1.
- **Command line that agents are taught:** no.
- **Per-harness branches:** none in shared code. The choice sits in the ACP driver and its Antigravity adapter.
- **Short UI operations:** `/clear` stays one. The app holds new prompts, and the host refuses a second `/clear` and
  setting changes until it ends. Escape ends it at any point.

## Release note

No release note needed.
