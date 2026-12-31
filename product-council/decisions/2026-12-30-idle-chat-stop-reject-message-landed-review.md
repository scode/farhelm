# Should waiting messages start while a chat stops?

- Outcome: tentative
- Reserved: yes, unintended agent work
- Asked by: landed-plan review of idle-chat-stop-reject-message
- Commit: 6fdfdddedc30cc4c378befce52fc265bc1a0d82c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Should Stop return messages already waiting, or let them start as shutdown proceeds? Should a refused permission answer
be retried?

## As the user

I send a follow-up while the agent finishes a turn and then confirm Stop. If the turn ends during shutdown, the
follow-up might run before the agent exits. Recovering the text doesn’t tell me what changed.

## Decision

Waiting messages (tentative). Change — A waiting prompt could start during shutdown. Return all still-waiting messages
for manual resend as soon as Stop is accepted, idle or busy, even if shutdown then fails. No extra question. A refused
Stop leaves the queue untouched. Already sent messages can still have uncertain delivery.

Permission buttons (confident). Leave as landed — no follow-up. Answering during Stop followed by Stop failing can leave
permission buttons disabled. Reconnect or retry Stop. Identifying each refusal precisely would help this rare case.
Never retry an approval automatically.

## Why

Returning waiting messages avoids automatically releasing them after a failed Stop. Each integration must coordinate
that with saving and recovery. The timing has not been reproduced live. A permission refusal can’t always be matched
safely to one answer.

## Where the members differed

A and C initially favored leaving the narrow idle case. Both joined B after considering queued follow-ups on busy
sessions. All were unsure whether the recovery work is worth it. Nobody wanted automatic permission retries.

## Members' answers

### Q4: A, first answer

#### As the user

I use `/clear`, send a message while the new conversation is being prepared, then change my mind and press Stop. I
expect the session to end and my message not to run. Almost always that happens. Very occasionally the agent picks the
message up just as Stop is ending it. I'd see the session stop and my text listed as undelivered or uncertain. I sent
the message and I pressed Stop, so I wouldn't feel betrayed.

#### Decision

Leave it as landed. Stop ends the session without an extra question, and a waiting message stays recoverable.

#### Why

Pressing Stop is not enough to trigger this. Preparation must also finish in the short gap between Stop's check and the
agent shutting down. Stop records its intent and then starts ending the processes. The up-to-five-second allowance is
for processes that are slow to exit, not a normal working period.

Asking whenever a message waits would add a question to ordinary Stops to cover that coincidence. Holding the message
back is the better fix. It would mean teaching each agent integration's queue to pause, and deciding what happens if
Stop fails. The earlier fix was liked for avoiding complexity, and this one would add some.

#### What the user would still run into

- A waiting message can briefly start before Stop ends it, and might be marked uncertain. Nothing fundamental requires
  this. Removing it would take a hold on queued messages during Stop. A typical user is unlikely to notice.

#### Doubts

The brief start could in theory run a command. If the hold proved to be one small shared check, I'd favor it. The code I
read releases messages separately for each integration.

Option: A Confidence: unsure Limits: small

### Q4: A, final answer

#### As the user

If I stop an idle chat with a message waiting, I expect that message not to run. If I confirm stopping a busy agent,
I've agreed to end its current work, not to let it start my next queued request. If Farhelm refuses to stop, I expect
nothing to have changed.

#### Decision

Whenever Stop is accepted, whether the chat is idle or I confirmed stopping busy work, return waiting messages as
unsent. If Stop is refused, leave them waiting. If an accepted Stop later fails, they stay returned for me to resend.

#### Why

C is right that there is no single place to block these messages. Each integration would need a small new operation to
empty its queue. But the shared code already takes dropped messages from either integration, records them as undelivered
and tells the app. It also already asks for a save when that list changes. So the cost is two small additions plus
tests, not a new recovery system.

Returning the messages once is simpler than pausing them, because nothing needs releasing if Stop fails.

The idle case alone is rare enough to leave. The confirmed busy case tips it for me, because having follow-ups queued
then is ordinary. If the agent reports its turn finished while shutting down, Farhelm could send the next one.

#### What the user would still run into

- After an accepted Stop fails, waiting messages must be resent. The alternative could start work the user tried to
  prevent. A typical user would rarely see it.
- A message already sent before Stop may be marked uncertain. That is necessary.

#### Doubts

Nobody has reproduced either case. I don't know whether agents report a finished turn while being stopped. If they
don't, leaving this alone is the better value. The save and reconnect behavior could also cost more than it appears.

#### What changed

I kept my choice. C's point about needing work in each integration is correct, and I've counted it. It doesn't show that
recovery must be built again, since that part is shared.

Option: B Confidence: unsure Limits: small

### Q4: B, first answer

#### As the user

I switch models, send a request and see that it’s waiting. I realize I chose the wrong session and press Stop. I expect
the waiting message to stay unsent. If the agent has already started working, I want the usual warning before
interrupting it.

Getting my text back is little consolation if the agent started changing files and Farhelm immediately killed it.

#### Decision

When Stop accepts an idle chat, prevent all still-waiting messages from starting work and return them as unsent for
manual resend. Don’t ask an additional question. Preserve the existing protections when work started first.

#### Why

Stop is already a clear instruction. Asking about an unsent message gives the user another decision without making the
outcome safer.

The current protection blocks incoming messages, but the agent integrations can independently release earlier queued
ones when setup or model verification finishes. The host knows whether a message is still waiting. It should make that
distinction at the same instant it accepts Stop.

The existing undelivered-message handling provides a way to keep the text and available attachments. The important work
is covering every route out of the queue, preserving take-back and ensuring a failed Stop cannot unexpectedly release
those messages.

#### What the user would still run into

If Stop fails, the user must resend even though the chat remains usable. Automatic release could save that step, but
risks starting work the user just tried to prevent. The extra step is small.

A message already dispatched before the check can still have uncertain delivery. Farhelm cannot undo work already
performed or infer receipt without evidence.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: B, final answer

#### As the user

I send a follow-up while an agent is working, then decide to stop the session. I confirm that the current work can end.
I don’t expect the waiting follow-up to start as the agent shuts down.

I’d expect the same treatment if the agent appeared idle while preparing a new conversation. If Stop failed, I’d want to
decide whether to send that message again.

#### Decision

Return waiting messages as unsent when Farhelm accepts either an idle Stop or a confirmed Stop of a busy agent. Keep
them returned if shutdown subsequently fails. A refused Stop leaves the queue untouched.

#### Why

Confirmation authorizes interrupting existing work. It gives Farhelm no useful reason to start another task during
shutdown.

The two reported idle cases require unusually close timing. A confirmed Stop with follow-ups waiting is a more ordinary
starting point, although the running turn would still need to finish during shutdown for the problem to occur.

Both integrations already remove queued messages and report them as undelivered. They share the queue representation and
recovery handling. Reusing those paths requires an explicit operation in each integration, coordinated with Stop
admission and checkpointing. Suppressing outgoing writes afterward would be too late.

Returning the messages immediately avoids maintaining a paused queue or deciding when to resume it.

#### What the user would still run into

A failed Stop can require manual resending. Automatic release would save that effort at the risk of starting unwanted
work. An already-dispatched message can still have genuinely uncertain delivery.

#### Doubts

The frequency of actual work starting during shutdown remains unknown. Checkpoint and reconnection handling could make
the fix disproportionately expensive.

#### What changed

C correctly identifies the cost of coordinating both integrations. A’s confirmed-busy example strengthens the reason to
bear it. I retain B while remaining unsure about the balance.

Option: B Confidence: unsure Limits: small

### Q4: C, first answer

#### As the user

I run `/clear` in Antigravity—or switch Codex's model and finish a turn—and immediately send my next message while
Farhelm is still finishing that transition. Before it finishes, I change my mind and click **Stop**. Because the chat
still looks idle, Stop doesn't ask for confirmation; if the transition finishes while Stop is shutting the agent down,
Farhelm can hand my waiting message to the agent and kill it right away, leaving me unsure whether anything ran. Still,
I'd have to trigger `/clear` or a model switch, send a prompt before it finishes, and hit Stop within a second or two.

#### Decision

Leave Stop's handling of already-waiting messages as landed for now, rather than adding new driver queue-draining or
extra Stop confirmations before this occurs in real use.

#### Why

Unlike PR #7273—which closed a general idle-chat race with one in-memory `stopping` flag under `SharedState`'s lock—this
case requires three tightly timed actions on a brief transition (`Phase::Clearing` in `acp.rs`, or `SwitchRead` /
`clearing` / `recovery` in `codex/input.rs`) and has not been reproduced. Message text is not lost; it returns as
undelivered. Fixing it cleanly is not trivial: requiring confirmation alone does not stop a confirmed Stop (or Skip
confirmations) from dispatching a waiting prompt during the 5-second process sweep and surprises users on an idle row,
while holding back and returning waiting prompts unsent requires changes across `DirectAgentDriver`, both `acp.rs` and
`codex.rs`, prompt-record settlement, and checkpoint/failure behavior. Leaving an unreproduced leftover alone fits our
bias against speculative complexity.

#### What the user would still run into

A prompt queued during `/clear` or a brief Codex model-switch check can still start a turn and be killed without
confirmation if Stop runs right then, returning the text marked delivery uncertain. Nothing fundamental requires
this—draining and returning queued prompts unsent when Stop reserves input would remove it—and while the triple-step
timing makes it small, it mirrors the exact start-and-kill risk PR #7273 just closed.

#### Doubts

A sensible person could reasonably choose Option B (hold back and return waiting prompts unsent—not confirmation)
because letting the supervisor's own event loop dispatch a queued prompt into an agent it is actively killing is
jarring, stays inside the supervisor with no protocol bump, and would also protect queued follow-ups when a running turn
finishes during a confirmed Stop's sweep.

Option: A Confidence: unsure Limits: small

### Q4: C, final answer

#### As the user

I send a message while Antigravity is finishing `/clear` or Codex is checking a model switch, or I queue a follow-up
while an agent is busy, and then I press **Stop**. I expect Stop to end the session without starting any waiting
message, and to return my waiting text unsent without asking an extra question. If Stop refuses to run, my waiting
message should stay queued as before. If Stop starts and then fails, I'd rather resend manually than see the agent start
on a message I just tried to stop.

#### Decision

Whenever Stop is accepted—whether on an idle chat or after confirming Stop on a busy chat—return all still-waiting
messages unsent for manual resend without adding another question. Leave the queue untouched when Stop is refused, and
keep returned messages unsent if Stop later fails.

#### Why

Distinguishing the three cases clarifies the value:

- **Refusal** (consent needed, failed-run mismatch, unreadable host): `begin_stop` never reserves input, so the queue
  stays untouched.
- **Accepted idle Stop:** prevents a prompt queued during `/clear` (`acp.rs`) or Codex's `SwitchRead` / `clearing` /
  `recovery` (`codex/input.rs`) from starting a turn without consent.
- **Confirmed busy Stop:** this is ordinary—if a running turn finishes during Stop's intent write or up-to-5-second
  sweep, `end_turn` / `turn_completed` currently dispatches the next queued follow-up into the dying agent.

Because `state.stopping` already blocks new arrivals, draining the queue immediately when `begin_stop` commits—via a
small `DirectAgentDriver` hook reusing `acp.rs` and `codex.rs`'s existing `PromptQueue` and `Core::apply`'s
`refused_prompts` / `dropped_prompts` handling—avoids any reversible pause state or failed-Stop resume logic. Still,
coordinating `unsaved_queue_change` checkpointing and reconnection behavior under `begin_stop` is non-trivial compared
to PR #7273's single flag.

#### What the user would still run into

- If Stop fails before killing the agent, previously queued messages must be resent manually. Avoiding that by
  auto-releasing them risks running instructions the user just tried to stop (avoidable, small).
- A message already dispatched before Stop's check can still have uncertain delivery (necessary).

#### Doubts

None of these races have been reproduced live, and the per-driver drain plus checkpointing/disconnection edge cases
during `begin_stop` could turn out heavier than the real-world risk justifies.

#### What changed

Changed from Option A to Option B (`unsure`, `small`). Member A and Member B convinced me that draining immediately on
accepted Stop avoids any pause/resume state machine, and covering confirmed busy Stops with queued follow-ups addresses
a much more ordinary scenario than idle `/clear` alone. I remain `unsure` because the checkpointing and recovery cost is
still real for an unreproduced race.

Option: B Confidence: unsure Limits: small

### Q5: A, first answer

#### As the user

I press Stop on an idle chat just as a message goes out. Farhelm tells me the session is stopping and nothing was sent,
and my text is still there. That's what I want. If Stop itself failed while I was answering a permission request, the
buttons might stay disabled. I'd be puzzled, but I could press Stop again or reconnect.

#### Decision

No other work beyond the waiting-message question in Q4.

#### Why

The change closes the case it was meant to close, and new messages work again if Stop fails.

The stuck permission buttons need an answer sent during Stop and then a failed Stop. The code's documentation records
this as an accepted gap, and there is already an item for it in the review feedback queue. Another follow-up would
duplicate it. Simply re-enabling the buttons after any refusal could let someone answer twice, so the obvious quick fix
isn't safe.

#### What the user would still run into

- Permission buttons can stay disabled after a failed Stop. Nothing fundamental requires this. Removing it would take
  linking each refusal to the answer it refused. It is rare, and reconnecting, retrying Stop or pressing Escape gets you
  out.
- The waiting-message case in Q4, which is also small.

#### Doubts

The question mentions a later decision on stuck permission answers. I didn't find it in this copy, so I relied on the
report, the documented gap and the queued item.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I press Stop and then answer an outstanding permission request before the chat finishes closing. Stop fails. My answer
was refused, but the agent is still waiting and the buttons are disabled.

I’d want to answer again. I’d particularly dislike discovering that an earlier Allow had been sent automatically after
all.

#### Decision

Apart from protecting waiting messages in Q4, keep the landed behavior and the accepted permission-answer limitation.
Never retry an approval automatically.

#### Why

The later changes explaining refused permissions and settings haven’t given this refusal a reliable identity. Farhelm
still cannot safely conclude that a general refusal belongs to the particular permission answer awaiting a result.
Unlocking the buttons on an unrelated refusal could invite a second answer.

The later decision to accept this gap is persuasive. It takes an answer during Stop followed by a failed Stop that
leaves the agent waiting. The user had also just asked to end the session. Reconnecting, retrying Stop or stopping the
turn provides a way forward.

Ordinary messages have their own refusal handling, and an unsuccessful Stop releases the block on new input. A separate
change to permission responses would have little additional benefit here.

#### What the user would still run into

The permission buttons can remain disabled until the chat reconnects. Giving each permission submission an identifiable
refusal would allow immediate retry. That would require changes to the host and app, but no fundamental limitation
prevents it.

The double failure and available recovery make this a small inconvenience. A refused message also needs explicit
resending, which is the safer behavior.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

If I send a message just as an idle chat stops, Farhelm refuses it clearly and keeps my text recoverable while letting
me read the transcript and take back waiting messages. If Stop fails while the agent is still alive, I can send messages
again. Only if I click Allow or Reject on a permission request during Stop and that Stop then fails do the permission
buttons stay disabled until I reconnect, retry Stop, or press Escape.

#### Decision

No other work is needed for `idle-chat-stop-reject-message` beyond Q4.

#### Why

PR #7273 cleanly serializes Stop's work check and input reservation under `DirectAgentHandle::begin_stop`, releases
`StopInputGuard` before awaiting any error reply on failure paths, commits it after a confirmed reap, and keeps viewer
streams and queue-only retractions working. The stuck permission buttons on a failed Stop were already reviewed and
accepted on 2026-12-29 following the maintainer's 2026-12-24 ruling on the identical symptom
(`refused-permission-answer-locks-ask-bar.md`): identifying which permission attempt failed requires a wire protocol
bump and host updates for a rare two-fault edge case with an easy recovery path. The untested late-sweep failure arm
drops the same `StopInputGuard` already exercised on earlier failure paths.

#### What the user would still run into

If you click Allow or Reject while Stop is running and Stop then fails before killing the agent, those permission
buttons stay disabled until the chat reconnects (or you retry Stop or press Escape). Nothing fundamental requires
this—tagging permission refusals by attempt ID in the protocol would remove it—but it is avoidable and small given how
rarely both events coincide and that nothing is lost.

#### Doubts

None.

Option: A Confidence: confident Limits: small
