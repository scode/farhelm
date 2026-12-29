# Should Stop on an idle chat reject a racing message instead of starting and killing a turn?

- Outcome: confident
- Reserved: yes, accepting a racing message during Stop starts a turn and immediately kills it and any commands it
  launched without work-stop consent
- Asked by: triage of trailing-guarded-desktop-stop-accept-turn.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-28

## The question

With "Skip session confirmations" turned off, you have an idle built-in chat session. You send a message and immediately
click Stop, or a message already in flight reaches the host right after you click Stop. Because the session looked idle
on screen, Farhelm asks no confirmation and tells the host's supervisor to stop only if the agent is still idle.

Today, the supervisor checks that the agent is idle, then writes its stop record to disk and shuts down the agent's
processes (which can wait up to several seconds for them to exit). While that is underway, the supervisor still accepts
incoming chat messages. If your message reaches the supervisor in that window, the supervisor accepts it and starts a
turn on the agent, and the same Stop immediately kills that turn and anything it started, without asking.

The choices were:

- reject new chat messages on the supervisor as soon as Stop confirms the agent is idle (keeping the transcript
  readable, unblocking if Stop fails, and returning the refused message to the user);
- accept this window in Farhelm's written rules, clarifying that Stop checks once whether the agent is working and a
  message arriving afterward can be cut off;
- do nothing.

## As the user

I send a message to an idle chat, immediately realize I made a mistake, and click Stop while the chat still looks idle.
I want one of two clear outcomes: either the agent started work first and Farhelm asks before interrupting it, or Stop
wins and refuses my message so I know the agent never touched anything and my text stays available to copy or resend.
Starting a turn only to kill it moments later leaves me guessing what files or commands partially ran.

## Decision

Once Stop confirms a built-in chat agent is idle, reject new chat messages on the host's supervisor until Stop finishes
or fails. The chat transcript stays readable, the block lifts automatically if Stop fails before stopping the agent, and
any refused message stays available to copy or resend. If work started before Stop's check, Stop is refused as before
and Farhelm asks for confirmation.

What remains:

- If a message arrives right as Stop starts and Stop then fails (for example from a disk error), that message is refused
  and must be sent again. Holding it for automatic delivery later would avoid that, but was turned down because it risks
  sending instructions the user had just tried to stop. This limit is necessary and small.
- Typing into a terminal agent while it stops is not blocked. This is necessary because Farhelm handles raw keystrokes
  rather than structured messages there, and the user can see the terminal directly. It is small.

Accepting this window in Farhelm's written rules was turned down because starting a turn for an agent already being shut
down creates ambiguous partial side effects and the window can last seconds while processes exit, not just a single disk
write.

## Why

Accepting a message for an agent that Farhelm has already committed to stopping serves no useful purpose and leaves the
user unsure what partially ran before the agent died. Refusing the message cleanly avoids that ambiguity and returns the
text.

In `crates/farhelm-supervisor/src/direct_agent/runtime.rs`, Restart's `close_if` already checks status and closes input
under a single `self.shared.state` lock (`viewer_input_with_refusals` acquires `self.shared.state` without taking
`lifecycle_locks`). Stop (`service/handlers.rs`) skipped `close_if` only because it keeps the runtime open so the
transcript stays readable, so `status_for_stop` released `self.shared.state` before writing `Transition::StopRequested`
to SQLite and calling `reap_process_tree` (which can wait up to five seconds for processes to exit). Adding a scoped,
drop-guarded input-block flag under that same `self.shared.state` lock keeps the transcript readable, unwinds
automatically on failure, and matches Restart at modest cost (roughly 60 to 120 lines).

## Where the members differed

In Round 1, B and C chose Option A confidently while A chose Option B confidently. A's best argument against blocking
was that the user asked for the session to stop anyway, terminal agents share the same gap, and adding a temporary
unwindable state was not worth a single-disk-write window. In Round 2, after checking further and seeing that Stop can
also wait up to five seconds for processes to exit without blocking messages—and weighing Restart's existing pattern—A
switched to Option A confidently, making the final decision unanimous.

## Members' answers

### A, first answer

#### As the user

I send a message to an idle chat, change my mind, and click Stop. I want the agent stopped. If my message got in just
before it stopped, being cut off is what I asked for. If the message came from another agent or another window, I still
asked for this session to stop. I wouldn't notice the difference, and I wouldn't feel something had gone wrong.

#### Decision

Keep today's behavior and write it down: Farhelm checks once, when it handles Stop, whether the agent is working. A
message that arrives after that check can be cut off by the Stop.

#### Why

The result is what the user asked for: the session stops. The question about working agents protects work that was under
way without the user knowing. It isn't meant for a turn that began moments after they clicked.

Terminal agents have the same gap. Stop checks them once too, and what the user types into the terminal isn't blocked
afterwards. Closing the gap only for built-in chats would make similar sessions behave differently for a reason nobody
could guess.

Blocking messages means a new temporary state that must be undone when a Stop fails, while the chat stays readable. That
is a subtle addition for a window lasting about one disk write.

#### What the user would still run into

A message sent at that moment may start and be cut off, so they'd send it again after restarting. This is avoidable by
refusing messages during Stop. A typical user wouldn't be bothered, because they had just stopped the session.

#### Doubts

The length of the window hasn't been measured. If a slow disk stretched it to seconds, an agent could do real work in
it, and blocking messages would be worth reconsidering.

Option: B Confidence: confident Limits: small

### A, final answer

#### As the user

I click Stop on an idle chat and it says "Stopping…". The prompt box still works, and a message I sent just before, or
send while it is stopping, gets accepted. Then the agent dies. My message looks delivered, but I can't tell whether
anything was done with it. I'd rather get it back with a clear "this session is stopping".

#### Decision

Once Farhelm commits to stopping a chat, refuse new messages for it until the Stop finishes or fails. The refused
message stays available to copy or resend, and the conversation stays readable. If work started before that point, Stop
is refused as it is today.

#### Why

Accepting a message for an agent that is being shut down helps nobody. Restart already avoids this by checking and
closing input in one step. Stop can't close everything, because the conversation must stay readable, so it needs a
smaller block on input that lifts by itself if Stop fails.

It should apply to every Stop of a built-in chat, not only an idle one, because the reason is the same. That is also
simpler than a special case.

#### What the user would still run into

- If Stop fails, a message refused meanwhile must be sent again. This is necessary: holding it for later could send
  something they no longer want sent.
- Typing into a terminal agent while it stops isn't blocked. This is necessary, because Farhelm can't tell a message
  from other keystrokes there. The user can also see the terminal.

#### Doubts

The block must lift on every way a Stop can fail, or a working chat would refuse messages. That needs a test.

#### What changed

I changed from B. I had called the gap about one disk write. Checking further, Stop also waits up to five seconds for
the agent's processes to exit, and nothing I found blocks messages during that wait. So an ordinary user can hit this
without split-second timing. B and C's point about Restart also shows that the fix follows an existing pattern. My
comparison with terminal agents doesn't justify accepting messages that Farhelm could cleanly refuse.

Option: A Confidence: confident Limits: necessary

### B, first answer

#### As the user

I send a message, immediately realize something is wrong and click Stop while the chat still looks idle. I want to know
whether the agent received my instructions. If it started work, I expect Farhelm's usual warning before interrupting it.
If it didn't, I want my message back.

The worst outcome is having to investigate whether an instruction partially ran before the agent disappeared.

#### Decision

If the message starts work first, refuse the unconfirmed Stop. If Stop wins, refuse the message, explain what happened
and keep it available to copy or resend.

#### Why

Both outcomes are understandable. Accepting a message and immediately killing its work creates uncertainty about what
the agent changed, even if the text is recoverable.

The supervisor already checks work accepted by the chat before its status reaches the screen. However, the check
releases the lock that protects incoming messages before Stop records its decision and ends the processes. Restart
already makes its corresponding decision together with closing input.

Stop needs a temporary restriction on new input because the transcript must remain readable. Release that restriction on
failure if the agent can still accept input. Apply it to messages from other agents too.

#### What the user would still run into

A message can be refused even if Stop subsequently fails. Avoiding that would require holding messages for possible
later delivery, which risks sending something the user no longer wants sent. Keep the existing recovery behavior,
including preserving newer writing and putting the refused message in history when necessary.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### B, final answer

#### As the user

I send a message, realize I've made a mistake and immediately click Stop. If the agent hasn't received my instructions
yet, I'd much prefer it never receives them. If it's already working, I expect the usual warning before Farhelm
interrupts it.

I care about the difference because the agent might have started changing files before it stopped. Getting my message
back wouldn't tell me which changes it made.

#### Decision

If the message starts work first, refuse the unconfirmed Stop. If Stop wins, refuse the message, explain what happened
and keep it recoverable.

#### Why

Starting a new turn after deciding to stop an idle agent serves no useful purpose. Even someone deliberately trying to
interrupt their own message benefits from knowing it never started.

The supervisor already has a single place where it accepts chat messages and checks for work. Temporarily refusing input
there makes the decision consistent. Keep the transcript readable and release the restriction if Stop fails.

Terminal sessions are different in a way users can understand. Farhelm handles individual keystrokes there. In built-in
chats it receives a complete message that it can explicitly refuse and give back.

#### What the user would still run into

If Stop subsequently fails, the refused message needs resending. Holding it for possible automatic delivery would avoid
that inconvenience but could send instructions the user had just tried to retract. I'd keep the explicit refusal.

#### Doubts

None.

#### What changed

The chair established that only the desktop user's own message can currently trigger this. That makes the problem
narrower. A's argument that the user wanted the agent stopped is persuasive, but it also strengthens the case for
preventing that message from starting work unnecessarily.

Option: A Confidence: confident Limits: small

### C, first answer

#### As the user

With confirmations turned on, I have an idle built-in chat session. I click **Stop**—expecting it to stop only if
nothing is running—just as a message I sent a moment earlier (or from another window) reaches the host. Instead of
either refusing Stop or refusing the message, Farhelm accepts the message, starts an agent turn, and immediately kills
that turn and anything it launched, leaving me unsure what ran. If Stop wins, I want the racing message refused and kept
recoverable, never started and killed.

#### Decision

As soon as Stop confirms a chat agent is idle, reject new chat messages on that host (keeping the transcript readable,
and unblocking if Stop fails) so a racing message stays recoverable rather than starting a turn that is immediately
killed.

#### Why

Stop on an idle session promises not to kill active work without asking. Accepting a turn during the disk write only to
reap it milliseconds later breaks that promise and can leave half-run side effects.

Restart already solves this exact race in `DirectAgentRuntime::close_if` by checking status and blocking further
`input()` under one lock hold on `self.shared.state` (`input()` never takes `lifecycle_locks`). Stop only skipped
`close_if` because it leaves the runtime alive to serve the final transcript. Adding a matching input-block flag under
that same lock (cleared on drop if Stop fails) is small (~60–120 lines), fixes the pattern at its source, and keeps
rejected messages in the GUI's outbox (copyable if Stop succeeds, returned to the prompt box if Stop fails).

#### What the user would still run into

If you send a message right as Stop begins and Stop then fails (for example due to a disk error), that message is
refused and must be sent again. This is necessary because the host must block new turns before attempting the stop
write.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

### C, final answer

#### As the user

With confirmations turned on, I have an idle built-in chat session. I send a message and immediately realize it was a
mistake—or a message I just sent is still in flight—and click **Stop** while the chat still looks idle. I expect one of
two clean outcomes: either the agent started work first and Farhelm asks before interrupting it, or Stop wins and
refuses my message cleanly so I know the agent never touched anything and my text stays recoverable. Starting a turn
only to kill it moments later leaves me guessing what commands or edits partially ran.

#### Decision

As soon as Stop confirms a chat agent is idle, reject new chat messages on that host (keeping the transcript readable,
and unblocking if Stop fails) so a racing message stays recoverable instead of starting a turn that is immediately
killed.

#### Why

Even if the user clicked Stop right after sending, silently starting a turn and killing it milliseconds later creates
real ambiguity about half-run side effects, whereas refusing the message gives a clear, safe outcome.

Terminal agents do not block keystrokes after Stop's check, but that difference is fundamental—raw terminal input has no
structured turn boundary or message recovery—and Restart already shares that exact asymmetry. In `DirectAgentRuntime`,
Restart's `close_if` already checks status and blocks `input()` under one `self.shared.state` lock. Adding a scoped
input-block flag under that same lock for Stop (cleared on drop if Stop fails before reaping) keeps the transcript
readable and matches Restart at modest cost (~60–120 lines).

#### What the user would still run into

If a message arrives right as Stop starts and Stop then fails (for example due to a disk error), that message is refused
and must be sent again. This is necessary because the host must block new turns before writing the stop record, and
silently holding and delivering the prompt after a Stop attempt would be unsafe.

#### Doubts

None.

#### What changed

Held Option A (`confident`, `necessary`). Member A's strongest points—the narrow disk-write window, parity with terminal
agents, and unwinding a temporary state on failure—did not persuade me: starting-and-killing creates ambiguous side
effects, the terminal asymmetry is inherent and already exists for Restart's `close_if`, and a drop-guarded flag under
the existing `self.shared.state` lock is small and clean.

Option: A Confidence: confident Limits: necessary

## Maintainer review

The maintainer agreed on 2026-12-28: "I like it because it seems to be taking the simplifying route of avoiding the
complexity arising to begin with." In triage they chose "Reject new chat messages once Stop passes its idle check".
Member A's extra suggestion to apply the input block to every Stop of a built-in chat (not only idle ones) was not
explicitly part of the chosen option.
