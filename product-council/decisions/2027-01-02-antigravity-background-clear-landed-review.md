# Leftovers from preparing Antigravity's /clear in the background

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of antigravity-background-clear
- Commit: 6420e3380dc5e332cb38dd032173d9ab965b3683
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

When you run Antigravity as a chat in Farhelm, `/clear` now sets up the new conversation beside the old one and switches
when it is ready. A `/clear` that fails leaves you in the old conversation.

1. **Long model lists.** Farhelm looks only at the first 64 models the agent offers. If the model you chose is further
   down, Restart warns you and goes on with the agent's own choice. Should Restart look at the whole list?
2. **Very large chats.** Farhelm saves each chat so that it can recover it. If the saved copy is too big even after
   dropping the oldest history, the chat stops with an error. The copy includes the agent's settings menus, such as its
   list of models. By estimate it takes menus of several megabytes on top of a huge half-finished reply and many
   undelivered messages. Should somebody find out whether it can happen?
3. **Anything else.** Does anything else about this `/clear` need to happen?

## As the user

1. You pick a model, work for a while and click Restart. You expect the same model. To lose it, the agent would have to
   offer more than 64 models, and yours would have to move past the 64th after you picked it, since the chat's menu
   shows only the first 64. Farhelm suggests three Antigravity models.
2. You have a long chat with a lot of output and expect it to survive an update of Farhelm. It does: long chats are
   trimmed well before the limit, and real menus are a few kilobytes.
3. You type `/clear` and start on the next task. Normally the new conversation is ready in well under a second. If it
   can't be set up, you stay where you were and are told why. If it hangs, Escape gets you out.

## Decision

1. **Confident. Leave as landed, no follow-up.**
   - _Limits:_ With more than 64 models, later ones are missing from the menu, can't be chosen when you start a session
     and may not survive a Restart. Avoidable by searching and showing the whole list, and small because no such list is
     known. The user is warned and can pick one of the first 64.
2. **Confident. Leave as landed, no follow-up.**
   - _Limits:_ An agent with enormous menus could make Farhelm drop older history from the saved copy or stop the chat,
     and Restart then refuses too. Avoidable by capping the size of the menus, and small because no real agent comes
     near it. The members knew that the chat stops but weren't told about Restart, which the chair found after the
     debate.
3. **Confident. Leave as landed, no follow-up.**
   - _Limits:_ An agent that never answers keeps `/clear` waiting until Escape, and quitting the app in that moment
     loses what you typed meanwhile. The maintainer accepted both. They are small because the wait is normally short.

## Why

1. The fix would add cases to launch and Restart for a list nobody has. If an agent ever offers that many models, the
   menu that hides them is the first thing to fix.
2. An existing test already fills the other large parts together, and that fits. Only invented menus could go over the
   limit, and a test with those wouldn't say whether a real agent ever does.
3. A healthy `/clear` succeeds and a broken one costs nothing. The remaining known problems already wait for triage.

## Where the members differed

1. All three agreed from the start.
2. B first wanted a narrow investigation, because a chat that stops is serious. In the debate B agreed with the others
   that the size set aside for the new conversation also takes unusually large menus to fill. The brief had said only
   that recovery might fail. Before the debate it was corrected: past the hard limit the running chat stops. That didn't
   change anybody's view of how likely it is.
3. All three agreed from the start.

## Members' answers

### Q1: A, first answer

#### As the user

I pick a model in the chat's model menu, work for a while, then click Restart. I expect the same model back. If Farhelm
switched me to another one, I'd be annoyed, though it tells me and I can pick again.

I can't think of a realistic way to get here. The menu itself shows only the first 64 models, so I can't pick the 65th.
My model would have to move past that point between picking it and restarting. The other way in is typing such a model's
name in the launcher, where I'd get a warning at once.

#### Decision

Leave it, with no follow-up. Restart keeps your model as long as it's among the first 64 the agent lists.

#### Why

The brief makes this sound more reachable than it is. The chat refuses any choice outside the same 64 kept entries, so
"picked, then lost" needs a list of more than 64 that also grew or changed order. Farhelm suggests three Antigravity
models, and nobody has seen a list near 64.

The failure is announced, loses no work and takes one pick to undo.

Option B isn't expensive, since `/clear` already has the code to look further. It still adds cases to launch and Restart
for a list nobody has. Option C makes every saved and sent menu larger for the same absent case. If an agent ever lists
that many models, the menu is the first thing to fix, because users would miss models there every day.

#### What the user would still run into

With more than 64 models, later ones are missing from the menu, can't be named at launch, and may not survive Restart.
Nothing fundamental requires this. Removing it means searching the whole list and showing more of it. A typical user
wouldn't meet it.

#### Doubts

I found no recorded count of the models Antigravity actually lists. A provider that resells many models could pass 64.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I picked Pro for a difficult task. After restarting the session, I see a warning that Pro isn't available and find
myself using Flash. I would be annoyed if Pro were still available, especially since the model menu might also leave it
out. I can't identify a current Antigravity setup where the list is that long.

#### Decision

Leave Restart and launch alone for now. Don't schedule a follow-up or enlarge the model menu.

#### Why

The bug is real. Farhelm promises to keep an accepted choice while the agent still offers it. Restart can miss a choice
beyond the cutoff, and the fallback can replace the saved preference. A launch with an initial prompt can even start
work on the wrong model.

But the launcher suggests three models, and there's no evidence of Antigravity offering anything approaching 65. Custom
slash commands can accumulate independently, so the report about those commands doesn't establish that models have the
same practical problem.

The fix for `/clear` preserves specific choices while keeping the list bounded. Reusing it for launch would also require
handling typed labels, exact saved IDs and effort choices that change with the model. That merits some care.

#### What the user would still run into

A sufficiently long list could still cause the wrong fallback. The user might be unable to select the missing model
again from chat. Both limits are avoidable through full-list matching and a menu that can reach omitted choices. Neither
looks likely in ordinary use today.

#### Doubts

Evidence of a substantially larger live catalog would change my decision.

Option: A Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I cannot picture hitting this in Antigravity. Antigravity offers a handful of models—nowhere near 64—and Farhelm's own
in-chat model menu stops at 64 entries anyway, so I would never pick a 65th model there in the first place. Only if a
future agent offered more than 64 models and I launched with one past that mark (or the agent reordered a huge list)
would Restart fail to match it, show a warning, fall back to the agent's default, and make me pick again.

#### Decision

Leave Restart and launch as they are, with no follow-up.

#### Why

No supported agent using this path comes close to 64 models (Farhelm suggests three for Antigravity). Even if a user
ever did hit a 65th model, Farhelm warns them visibly rather than failing silently.

Fixing only Restart and launch (Option B) by wiring `MenuTargets` into `apply_opening_config` in `acp.rs` would still
leave models past 64 invisible in the `/model` menu. Raising `MAX_KEPT_LIST` across the board (Option C) would expand
the exact checkpoint and snapshot budget envelope questioned in Q2, because `config_options` is bounded by
`MAX_KEPT_LIST` squared. If an agent with more than 64 models or commands ever matters in practice, that should be
solved for the menus as a whole (as already tracked for slash commands in `agent-commands-past-sixty-four-missing.md`).

#### What the user would still run into

If an agent ever lists more than 64 models, anything past the 64th is hidden from the model menu and missed on launch or
Restart. Nothing fundamental requires 64—matching against the full list before truncating, or giving model choices their
own cap, would remove it—but typical users will not hit it with Antigravity.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I have a long chat open and Farhelm updates or restarts in the background. I expect the chat to come back complete.
Losing it would be serious, and I'd have had no warning that it was at risk.

I can't describe an ordinary day that leads here, though. Long chats don't cause it, because old history is trimmed well
before that. It would take an agent whose settings menus run to megabytes, at the same moment as a huge half-received
message and a large pile of undelivered messages.

#### Decision

Leave it, with no follow-up. Ordinary chats, including very long ones, stay well within what Farhelm can save.

#### Why

Possible loss of a chat deserves scrutiny, so I checked the sizes. An existing test already fills the other big parts
together: a 4 MiB half-finished message, the maximum unsent messages, a full queue and 1 MiB of undelivered messages.
With the history dropped, that fits the 12 MiB target.

Only enormous menus are left to push it over. The plan puts real menus at a few KiB. Going past 12 MiB isn't a failure
either: Farhelm drops old history from the saved copy and still saves. Actual refusal starts at 16 MiB, so the menus
would have to add several more MiB.

A test with invented menus would probably show that it can happen on paper. We'd then be adding limits for an agent that
doesn't exist.

#### What the user would still run into

With a badly misbehaving agent, a restart could bring back a chat with less history, or possibly fail to recover it.
Nothing fundamental requires this. Removing it means capping the total size of an agent's menus. A typical user wouldn't
meet it.

#### Doubts

I added up the limits from the code and that test, and ran nothing. A custom or faulty agent could send far larger menus
than Antigravity does.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I have a long chat open, the agent is printing a big change, and Farhelm updates. I expect to carry on afterwards. If
the chat instead stopped with "Farhelm couldn't save this session's conversation", I'd be stuck in the middle of my
work, and that is serious.

I still can't describe a session that gets there. A long chat, huge output and a pile of undelivered messages all fit
together. It also needs an agent whose settings menus run to megabytes, when real ones are about a thousandth of that.

#### Decision

Leave it, with no follow-up. Ordinary chats, including very long ones with very large output, stay within what Farhelm
can save.

#### Why

The harm is worse than I said before, so it deserves a real look. That look is mostly done:

- The other large parts are capped, and an existing test shows most of them fitting the target together.
- A `/clear` being set up can add 2 MiB. By C's sum and that figure, everything except the old menus comes to about 11.5
  MiB.
- The save is refused only above 16 MiB. The menus would have to fill more than 4 MiB at that same moment.

B's investigation would mostly confirm what the sizes already say: an invented agent can probably do it, and a real one
isn't known to come near. Under B's plan, that result commits us to a fix for a state nobody has seen.

It also wouldn't fail silently. The chat names the cause, and Farhelm logs an error once a save passes 12 MiB. A real
report would point straight at this.

#### What the user would still run into

An agent with enormous menus, in the middle of very large output, could lose older history from the saved copy or have
its chat stopped. Nothing fundamental requires this. Removing it means capping the total size of the menus. A typical
user wouldn't meet it.

#### Doubts

I read the code and added up the limits, but ran nothing. A custom agent with menus of several megabytes would change my
answer. The fix would then be a cap on the menus, not a new way of saving.

#### What changed

I accept the correction that passing 16 MiB stops the running chat. I had only said recovery might fail. It doesn't
change my decision, because it makes the case worse without making it more likely.

B's best argument is that a focused test is cheap and settles something serious. But the open question isn't whether the
limit can be passed on paper. It's whether any real agent comes near it, and a test with invented menus can't answer
that.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I'm working through a large change. The agent is printing a substantial diff, and I have messages waiting to be
delivered. Farhelm updates the supervisor. I expect to return to the same working chat and know which messages still
need sending. Losing recent history would be frustrating. Being unable to continue would be much worse.

#### Decision

Plan a narrow follow-up to establish whether a valid chat can exhaust the space available for recovery. Fix it if it
can.

#### Why

A long conversation alone doesn't cause this problem. Farhelm already trims older history. The question is whether
everything it must retain can fit together.

A partial 4 MiB agent message takes about 5.3 MiB when saved. Undelivered prompts can take another 1 MiB, and the new
conversation being prepared can add 2 MiB. That leaves under 4 MiB of the 12 MiB target for the old conversation's
settings and everything else.

The encoder returns an oversized copy once it runs out of transcript to shed. Crossing 12 MiB doesn't establish a failed
save. Crossing 16 MiB would prevent acceptance and could stall delivery even before a restart.

Existing tests cover several large combinations separately. A focused test using states the running agent can actually
reach would settle a consequential question without committing to a recovery redesign.

#### What the user would still run into

Older transcript entries would still disappear at the history limit. That's a deliberate resource tradeoff. Keeping more
would require additional memory or storage. The follow-up should preserve delivery information and the working
conversation.

#### Doubts

The largest inputs may never coexist in practice. I would stop if the investigation demonstrates that they cannot.

Option: B Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

I expect a busy chat to survive a Farhelm update, even when the agent is printing a large diff and some messages haven't
gone through. Having the chat stop because Farhelm couldn't save it would be serious. But I can't identify an ordinary
Antigravity session where the agent's settings menus would grow to several megabytes.

#### Decision

Leave this without a scheduled follow-up or TODO.

#### Why

The existing test already combines a maximum-length partial output line, a full backlog of unwritten input, a full queue
and a full undelivered list. Even with an older, larger prompt record, that fits the 12 MiB target after trimming
history.

The extra 2 MiB allowed during `/clear` is itself mostly for another unusually large collection of settings and
commands. Real menus reportedly take a few KiB. Reaching the 16 MiB refusal limit would require extraordinarily large
menus alongside substantial pressure from other parts of the chat.

A synthetic test could establish a violation of the size target. I don't think the evidence warrants scheduling work to
accommodate that combination.

#### What the user would still run into

An agent producing exceptionally large menus could cause additional history trimming or, at the hard limit, stop the
live chat with a save error. A total byte limit on retained settings could prevent this. A typical user is unlikely to
encounter it given the observed menu sizes.

#### Doubts

A real agent approaching these sizes, or evidence that ordinary output can produce comparable saved state, would change
my recommendation.

#### What changed

I originally counted the new conversation's entire allowance as an independent source of pressure. The others correctly
pointed out that filling it also requires exceptional menus. The existing combined test makes the remaining
investigation less valuable than I first judged.

Option: A Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I use a long-running Antigravity chat with lots of history, occasional big outputs, or messages that could not be
delivered. When Farhelm restarts, I expect the session to keep working and recover cleanly. I cannot come up with a
realistic Antigravity session where the settings menus alone take megabytes of space at the exact moment several large
failure buffers are also full.

#### Decision

Leave it, with no follow-up.

#### Why

In real use, Antigravity's menus take a few kilobytes. Even if every other non-transcript buffer hit its ceiling at
once—a 4 MiB partial output line (~5.33 MiB base64 in ACP, which does not replay partial stdout like Codex and Claude),
2 MiB of stuck unwritten input (~2.67 MiB base64), 1 MiB of undelivered prompts, and full pending permissions, forms,
and queue (~0.5 MiB)—the state stays around ~9.5 MiB, well under the 12 MiB target and 16 MiB host limit.

Crossing 12 MiB (which makes `checkpoint::encode` drop the whole saved transcript) or 16 MiB (which is worse than the
brief notes: `publish_checkpoint` stops the live session with `Stopped::SaveFailed`) requires a pathological agent
sending a multi-megabyte settings menu simultaneously with those maxed-out buffers. Incoming JSON lines are already
capped at 4 MiB, and control-character escapes do not expand further on re-encoding (only omitted choice names can
roughly double a line). Adding a byte cap on `meta` or changing ACP partial-line replay is not worth the churn until
something real approaches it.

#### What the user would still run into

A pathological agent sending multi-megabyte menus while large output and input buffers are simultaneously full could
force Farhelm to shed the saved transcript or stop the session with a save error. This is avoidable by byte-capping
`meta` or replaying partial stdout on ACP, but typical users will not encounter it.

#### Doubts

Because exceeding 16 MiB kills the live session rather than merely trimming recovery data, a strict reading of the
checkpoint-budget invariant could favor adding a quick test and cap on `meta`.

Option: A Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I have a long-running Antigravity chat open, perhaps with a large diff coming in or messages waiting to be delivered,
and Farhelm saves its state or restarts in the background. Losing my chat or having it stop with a save error would be
serious. Still, I cannot picture an ordinary session reaching that point: long chats already trim older history, and a
real agent's settings menus are tiny, nowhere near the megabytes needed to overflow what Farhelm can save.

#### Decision

Leave it, with no follow-up.

#### Why

Member B's strongest point is that exceeding 16 MiB halts a live session with `Stopped::SaveFailed`, and a small test
would settle whether reachable states can hit it.

We already know both halves of that answer without scheduling a plan. On paper, `meta` has no byte cap while
`stdout_partial` (~5.3 MiB base64 in ACP), `intents` (~2.7 MiB base64), `undelivered` (1 MiB), and a `/clear`
`candidate` (2 MiB) leave roughly 4–5 MiB under 16 MiB—so an invented multi-megabyte menu would indeed reproduce an
overflow. In real use, menus take a few kilobytes (so `candidate` does too), keeping even the simultaneous worst case of
every other buffer around ~10 MiB—below both the 12 MiB target and the 16 MiB host limit. Scheduling Option B would
prove the synthetic case and then invite capping machinery for an agent that does not exist.

#### What the user would still run into

A pathological agent sending multi-megabyte menus while large output and input buffers are simultaneously full could
force Farhelm to shed saved history or stop the session with a save error. This is avoidable by byte-capping `meta` or
replaying partial stdout on ACP, but typical users will not hit it.

#### Doubts

If a future ACP agent ever ships multi-megabyte configuration menus, this becomes real and would need a byte cap on
`meta`.

#### What changed

Nothing changed; I hold Option A. Member B's case for a narrow test did not persuade me because static analysis already
shows a synthetic multi-megabyte menu can overflow while real menus leave several megabytes of headroom, so
investigating only leads toward building defenses for a nonexistent agent.

Option: A Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I finish a task, type `/clear` and start typing the next one. Normally the new conversation is ready in well under a
second. If it can't be set up, I'm still in the old conversation and I'm told why. If it hangs, Escape gets me out and
returns what I typed. That's what I'd want.

#### Decision

Nothing else. Keep `/clear` as it landed.

#### Why

It does what the maintainer asked for: a healthy `/clear` succeeds, a broken one costs nothing, and Escape always works.
The live check measured about 0.3 seconds to open a second conversation, so the in-between state is short.

The remaining oddities need something else to go wrong, such as a damaged reply, a closed app or two reconnects during
that short wait. The three reports named in the question already wait for triage, and none is made urgent by this
change. Something that has just landed should be left alone unless people would plausibly hit the problem.

#### What the user would still run into

- If the agent never answers, `/clear` waits until Escape. Farhelm can't know whether an answer is still coming, and the
  maintainer chose no time limit.
- Quitting the app during the wait loses what was typed meanwhile. This is avoidable by saving held messages, but the
  wait is normally a fraction of a second, and the maintainer accepted it.
- After two reconnects during one `/clear`, a warning about another agent's lost message can disappear. This is
  avoidable by saving the warning with the chat. It's very unlikely and already reported.

A typical user wouldn't be bothered by these.

#### Doubts

The 0.3 seconds covers opening the conversation, not setting the model, effort and permissions. A slow or loaded host
could make the wait longer.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I've finished one task and want a clean conversation in the same checkout. I type `/clear` and start writing the next
instruction. If the new conversation can't start safely, I want my old chat intact and my new instruction back. I don't
want that instruction interpreted against the old conversation.

#### Decision

Accept the landed behavior. Beyond the separate size investigation and existing review reports, I would commission no
further work on this plan.

#### Why

The change addresses the failure that mattered. Farhelm waits for confirmation of Guarded permissions before switching
and separates the new conversation's settings from the old one's. It can abandon setup without sacrificing a usable
chat.

The recorded live check found that Antigravity kept the two conversations' permissions separate and opened the second in
about 0.3 seconds. The maintainer explicitly chose to let the user cancel a longer wait rather than impose a deadline.

Closing unused conversations automatically would risk interrupting background commands. There's no evidence yet that
leaving them open causes a practical problem.

#### What the user would still run into

An unanswered or damaged reply can leave the clear waiting. Escape takes back held messages first, then can cancel the
clear. Restart during setup can resume the old chat. A refused model or effort can still cause a warned fallback.

Quitting despite the unfinished-input warning loses locally held messages. Saving them across quit would require durable
storage for a normally brief wait. I wouldn't add that. An exceptionally large settings list can abort the clear. If the
agent itself stops accepting input, retaining the old chat cannot make it responsive.

#### Doubts

Repeated clears causing measurable resource growth would warrant another look.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

When I type `/clear` in Antigravity, my current conversation stays intact while Farhelm sets up the new one in the
background. If I press Escape—even in a Guarded session or if the agent hangs—or if setup fails, I stay in my old
conversation with a clear warning and any messages I typed while waiting come back to me.

#### Decision

Nothing else needs to happen for this landed change.

#### Why

The landed stack met every requirement and passed broad unit, end-to-end, GUI, and fresh spec-compliance checks, and
already left the documentation note in `website/docs-notes.d/antigravity-background-clear.md` for the next docs refresh.

Every known rough edge around it is either an explicit maintainer decision in the plan (no automatic timeout, holding
typed messages in the app only while it stays open, leaving old and dropped conversations open in the agent process so
background commands are not interrupted) or a narrow pre-existing issue already queued for triage
(`trailing-second-adoption-during-clear-erase.md`, `guarded-failure-recommends-yolo-misleadingly.md`,
`trailing-unreported-model-shown-active.md`, and `trailing-gap-recovery-strands-clear.md`). Running another manual
live-agent pass would go against relying on automated tests.

#### What the user would still run into

- Messages typed while `/clear` sets up are lost if the user quits the app before the switch, and a hung agent waits
  until Escape (both deliberate tradeoffs, avoidable but small because setup normally takes under a second).
- A damaged first reply right after an output gap can still strand `/clear` until Escape, and a second supervisor
  reconnect mid-clear can drop a repeated relay-loss warning (avoidable, small, and already tracked in the review
  queue).
- Re-sending `auto` when `auto` is already active was not checked against live Antigravity (only `default` and
  `accept-edits` were), so a bare `{}` reply there would drop a clear after a contradictory update (small).

#### Doubts

None.

Option: A Confidence: confident Limits: small
