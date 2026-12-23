# When may Farhelm still offer Allow after a message from the agent arrived damaged?

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of lost-tool-details
- Commit: 7ecd9055408843eec7c71d66f1251de901b2397d
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-23)

## The question

Farhelm can draw the conversation with the coding agent Antigravity itself, instead of showing the agent's own terminal
screen. Before the agent runs a command or edits a file, it asks you, and Farhelm shows the request with buttons such as
Allow and Reject. Sometimes the request itself leaves out the command or the edit, because the agent already described
it in an earlier message. Farhelm then shows what that earlier message said.

If an earlier message was lost on the way, what Farhelm shows could be out of date, and you'd be allowing something
other than what you read. Farhelm now protects you from that. It cancels such a request and shows a warning, after any
of three problems: a message arrived damaged, a message was too large (over 4 MiB), or the agent had more than 256
commands and other actions going at once.

**Should this protection also work while `/clear` is running?** `/clear` starts a new conversation with the same agent,
which usually takes a moment. If it fails, you stay in the old conversation. If one of the three problems happens in
that moment, the protection doesn't start, and a later request can still show something out of date with Allow offered.
The choices were to accept that, to close the hole now, to leave it to a planned redesign of `/clear` that has no date,
or to change how `/clear` works so that the hole can't exist. Nobody is known to have run into it.

**Does anything else need to happen?** The same hole exists while a session is starting or being resumed.

## As the user

I run `/clear`, start on the next task, and later the agent asks to run something. I press Allow because of the command
I see. If that command is out of date, I have no way to notice. I'd almost never run into this, but I want what is shown
to be true, or no Allow button at all. A good request that gets cancelled now and then is only a small annoyance,
because I can tell the agent to try again.

## Decision

**While `/clear` is running (confident): close the hole now**, for all three problems. You are then protected during
`/clear` as at any other time, in whichever conversation you end up with. If the new conversation opens, problems that
belong to the old one are forgotten. Waiting for the redesign was turned down because it has no date, and changing how
`/clear` works is far too much for this alone.

**Anything else (confident): close the same hole while a session starts or is resumed**, as part of the same change and
not as separate work. The exception is the old conversation that Farhelm loads again when you resume. Damage in there
doesn't count, because it's about work that is over, and it would get in your way for nothing.

After a damaged message during `/clear` or a start, a good request can still be cancelled until the agent has finished
working on the first message you send afterwards. That can't be avoided. Farhelm can't know what an unreadable message
said, and only when the agent is done is it certain that nothing from before is still going on. Commands that Farhelm
sees the agent start after the damage can be allowed as usual. Two rare ways to get out-of-date details remain, because
Farhelm ignores the message in both: the agent sends news about a command that Farhelm never saw start, or sends news in
a form it isn't supposed to use. Farhelm could cover both. But in a long session it forgets old commands, and late news
about one of those would then cancel good requests for nothing. And no agent is known to use the wrong form. Both are
small.

## Why

What you allow has to be what you saw. That is a security boundary, so being rare doesn't excuse the hole. The fix is
small. When output from the agent is lost altogether, the same protection already starts during `/clear`, for the same
reason: the old conversation may still have commands running, and it goes on if the clear fails.

For starting and resuming, nobody could describe a realistic way to get into trouble, since the agent would have to use
a tool before you asked for anything. But the setup after `/clear`, which the first decision covers, is the same setup
that follows a normal start, and the first decision changes the check that both depend on. "Everything except an old
conversation being loaded" is also an easier rule to keep right than a list of moments. The cost is that a broken line
at startup could cancel a request in the first turn. That only concerns requests about commands Farhelm never saw start.

## Where the members differed

**While `/clear` is running.** All three agreed from the start. A noted that the maintainer had seen this gap in two
earlier reports and didn't ask for a fix, which may mean it was accepted, but no reason is recorded.

**Anything else.** At first only B wanted to include starting and resuming, and was unsure. C joined after it was
confirmed that a request can be shown at that point. A held out for two rounds, because nobody can say how a user would
get there and good requests might be cancelled right after a restart. It moved in the last round, when it couldn't
defend treating the setup after `/clear` differently from the same setup after a start. That is still the best argument
against the decision: it protects against something nobody has seen or can describe. B dropped its wish to also cover
news sent in the wrong form.

## Members' answers

### Q1: A, first answer

#### As the user

I finish one task, type `/clear`, and start the next. Later the agent asks to run something and I press `y` based on the
command shown. I would almost never hit this hole, and if I did I wouldn't notice. That is the trouble: I'd be approving
something other than what I read. I want what's shown to be true, or no Allow button.

#### Decision

Farhelm should protect me during `/clear` exactly as it does the rest of the time, for all three problems. If it may
have missed what a tool does, it cancels the request and says so.

#### Why

What I approve must be what I saw. That is a security boundary, so rarity alone doesn't excuse the hole.

The fix is small. Lost output already starts this protection during a clear, and the code gives the reason: the old
conversation may have tools running and may continue if the clear fails. The same reasoning covers these three problems.
It means widening two existing checks, plus tests and rule wording. If the new conversation opens, Farhelm already
forgets losses from the old one, so a normal `/clear` rarely costs anything extra.

The redesign has no date, and its own notes list this as a fix that can land first. D is far too large for this reason
alone.

#### What the user would still run into

After a damaged message during `/clear`, a harmless request might be cancelled in the next turn. This is necessary:
Farhelm can't know what an unreadable message said.

#### Doubts

The maintainer approved two earlier reports that recommended this without asking for it. That may mean the gap was
accepted, but no reason is recorded.

Option: B Confidence: confident Limits: necessary

### Q1: B, first answer

#### As the user

I finish one task, type `/clear`, and ask the agent to make a different change. It asks permission to edit a file. I
read the proposed edit and click Allow. I'd be alarmed to learn that Farhelm had already lost an update to that edit and
showed me an older version.

If the clear failed and I carried on in the old conversation, I'd expect exactly the same protection.

#### Decision

Cover all three causes of lost details during `/clear` now. Keep the protection in whichever conversation survives, and
forget losses belonging to a conversation that was successfully replaced.

#### Why

I have no way to recognize an outdated command that looks perfectly reasonable. An unnecessary cancellation costs me a
retry. An incorrect approval could cost me my work.

Farhelm already distinguishes the point at which the new conversation replaces the old one. It already handles lost
output correctly on either side of that point. The other three causes can share the same rule about which conversation's
details still matter, without changing how `/clear` works.

The larger redesign has worthwhile goals, but even keeping the old conversation until setup finishes wouldn't establish
what a damaged message said.

#### What the user would still run into

A legitimate request can be cancelled because an unreadable message concerned something else. Farhelm cannot establish
that from the missing information. A fresh, complete report from the agent lets the tool proceed again.

#### Doubts

I couldn't establish how often this happens. The consequences and modest cost justify covering it anyway.

Option: B Confidence: confident Limits: necessary

### Q1: C, first answer

#### As the user

I'm in an Antigravity (Farhelm) session and run `/clear` while the agent is idle to start a fresh conversation. That
takes a brief moment while Farhelm opens the new conversation and restores my mode, model, and effort—or fails and
leaves me in the old one. If a damaged or oversized message arrives during that moment, I still expect Farhelm to
protect me from approving a command or edit whose real details were lost. I shouldn't have to worry about a brief
unguarded window around `/clear`.

#### Decision

Fix this now for all three causes (damaged messages, messages over 4 MiB, and more than 256 running tools) so a loss
while `/clear` is running protects later permission requests just like a loss in an active conversation.

#### Why

Approving commands and file edits is a safety boundary, so rarity doesn't excuse leaving a known gap when closing it is
trivial. Lost output (`on_gap`) already guards `Phase::Clearing`; the other three causes skip it only because
`lose_kept_actions` and `remember_call` in `direct_agent/acp.rs` check `phase == Phase::Ready`.

The downside is smaller than it sounds. When `/clear` succeeds, `new_conversation_opened` clears `tool_state_lost`, so a
pre-switch problem never affects the new conversation. Only a problem arriving during post-switch setup carries over,
and even then normal tool calls announced in the next turn still work—only unannounced calls are cancelled. Option C
defers a two-line fix behind an undated redesign, and Option D is a major rewrite relying on unverified Antigravity
multi-conversation behavior.

#### What the user would still run into

An unrelated broken line arriving during post-switch setup leaves the guard active until the first turn finishes or
another `/clear`; this is fundamental because Farhelm cannot parse a broken line to know what it was. Initial startup's
brief mode/model/effort setup (`Phase::Configuring`) stays unguarded too; nothing fundamental requires that, and
including it in the same phase check would remove it, though a user would rarely hit it since no prompt has been sent
yet.

#### Doubts

Nobody has measured whether Antigravity emits stray broken JSON lines during `/clear` setup; if it did routinely, fresh
conversations would start with unannounced tool requests blocked until the first turn ends.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

The agent is working, and a warning says it asked for permission about a tool whose details may have been in a damaged
message, so the request was cancelled. I'm mildly annoyed. I tell the agent to try again and carry on. I might wish for
an "allow anyway" button, but nobody could tell me what I'd be allowing.

#### Decision

Nothing more is needed beyond closing the `/clear` hole from Q1.

#### Why

The protection tells me what happened and ends by itself. Tools the agent starts afterwards can be approved normally,
even in the same turn, and the rest clears when the agent finishes a turn. I'm not stuck.

I looked at the report's other gaps:

- **Damaged messages during startup:** the agent would have to use a tool before I'd asked for anything. Counting old
  replayed messages could cancel good requests after every Restart.
- **Updates about a tool Farhelm never saw start:** this needs an agent that skips announcing its tools. The maintainer
  already accepted it.
- **Updates sent in the form of a request:** this breaks the protocol, and no known agent does it.

None has a realistic situation behind it today.

#### What the user would still run into

- A good request is sometimes cancelled. This is necessary, because the missing details can't be recovered.
- The warning doesn't say that asking the agent to try again usually works. Nothing fundamental requires that, and one
  more sentence would fix it. Most people would try it anyway, so I wouldn't start work just for this.

#### Doubts

Nobody has measured how often Antigravity sends damaged messages. If it turned out to be common, the cancellations would
become a real annoyance. I also couldn't check how Antigravity reacts to a cancelled request.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I restart a session and it comes back ready. I type a prompt, and the agent asks to run something. I expect the command
shown to be the real one, just as I would after `/clear`. I still can't describe a realistic way for this to go wrong.
But if it did, I could never guess why Farhelm protected me after `/clear` and not after a restart.

#### Decision

When Farhelm makes the Q1 change, it should also cover live work while a session starts or resumes. Replayed history
stays exempt. Do this only as part of Q1, not as separate work, and do nothing about updates that carry a request
number.

#### Why

What I approve must be what I saw, and here that costs almost nothing extra. Q1 already changes this check, and
"everything except replayed history" is an easier rule to state and keep right than a list of phases.

The false alarms I worried about are narrower than I made them sound. Tools that Farhelm sees start can still be
approved in the first turn. Only requests about tools it never saw start are cancelled, with a warning, until that turn
ends.

#### What the user would still run into

- A damaged startup message that had nothing to do with tools could get a good request cancelled in the first turn. This
  is necessary, because Farhelm can't tell what an unreadable message said.
- Updates about tools Farhelm never saw start, and updates sent as requests, still don't count. Both could be covered
  with extra checks, but the first risks cancelling good requests and the second has no known cause. A typical user
  wouldn't meet either.

#### Doubts

Nobody knows what Antigravity prints while starting. If it often prints broken lines starting with `{` and also asks
before announcing its tools, first turns would suffer. That would show up quickly as warnings, and the startup part
could then be taken out again.

#### What changed

I changed my mind. I had accepted the protection for the setup after `/clear`, where the new conversation hasn't had a
prompt either, and rejected it for the same setup after a normal start. I can't defend that difference. The chair's fact
about the first turn also shrinks the cost I was relying on. I'm fairly sure, mainly because being wrong costs little
either way.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I restart a session to continue yesterday's work. If the agent asks permission while it's getting ready, I expect the
command or edit to be as trustworthy as one it shows me five minutes later. I wouldn't expect an unreadable message in
yesterday's conversation to prevent me from getting started today.

#### Decision

Extend the same protection to live work while a session starts or resumes. Keep replayed conversation history exempt,
and leave requests already shown intact.

#### Why

The report treats startup as though nothing the agent says then could matter to a subsequent approval. Farhelm actually
accepts permission requests during a resume, and can retain tool details from startup. There's even a test for a request
waiting before the agent finishes resuming.

The useful distinction is whether these details can contribute to a live approval. Farhelm already identifies history
replay separately, refuses requests during it and forgets the replayed tools afterward.

I'd use that distinction for all three causes in Q1. I'd leave the accepted exception for updates to unknown tools
alone. I also wouldn't attempt to reconstruct damaged messages from arbitrary log text.

#### What the user would still run into

An update incorrectly sent as a numbered request can still leave stale details. Farhelm could recognize a tool update in
that form and invalidate its saved details while still refusing the unsupported request. I'd include that narrow check
too. A message too damaged to recognize as agent output remains indistinguishable from ordinary noise.

#### Doubts

I found evidence that Farhelm permits live requests during startup, but none establishing that Antigravity actually
makes them or sends numbered updates. The extra protection could refuse legitimate early requests.

Option: B Confidence: unsure Limits: necessary

### Q2: B, final answer

#### As the user

I restart a session and ask the agent to continue yesterday’s work. If it asks permission to edit a file, I expect to
see the current edit regardless of when the agent first described it. I don't want damaged messages from yesterday's
conversation interfering with today's work.

I can't say whether Antigravity actually starts tools before receiving my first prompt.

#### Decision

Extend Q1's protection against all three causes of lost details to live work during startup and resume. Exclude replayed
history. Leave updates that wrongly carry a request number alone.

#### Why

The setup of a new conversation after `/clear` does the same work as ordinary startup. Farhelm can retain tool details
and offer approvals during ordinary startup too. Whether those details can contribute to a live approval is a sensible
rule for deciding when the protection applies.

The strongest objection is unnecessary cancellations. But ordinary startup banners don't trigger the protection, and
even a broken message leaves subsequent tools available for approval when Farhelm sees them start. The small existing
Antigravity sample had all three requests follow their tool starts.

Q1 already changes both checks involved. I'd use that opportunity to establish one rule.

#### What the user would still run into

A damaged startup message could cause a legitimate first-turn request to be cancelled if the agent asks before reporting
the tool. Farhelm cannot establish what the missing message contained.

A numbered tool update could still leave stale details. Recognizing that particular protocol mistake would remove the
gap, but no known agent makes it.

#### Doubts

Neither startup tool activity nor startup message damage has been measured.

#### What changed

I retain B with greater confidence. The chair's clarification narrows the circumstances in which legitimate first-turn
requests would be cancelled, and confirms that the two kinds of conversation setup are equivalent.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

A damaged or oversized message arrives from the agent during a turn. When the agent next asks permission for a tool
whose details may have been in that message, Farhelm cancels the request and shows a warning explaining why. Tools the
agent starts normally afterwards still ask for permission as usual, and finishing the turn or running `/clear` clears
the protection. I know what happened, I wasn't tricked into approving an unseen command, and I'm not stuck.

#### Decision

Nothing further needs to change beyond fixing `/clear` in Q1.

#### Why

The remaining gaps in the report don't justify more work or would make ordinary use worse:

- **Reopened session replay:** Ignoring damaged or oversized messages while replaying an older conversation on restart
  is right; old history must not block permissions in the new run, and replayed tool calls are discarded once loading
  finishes.
- **Updates for unseen tools:** Already an accepted gap (`R-2G0T3`). Engaging the guard here would cause false
  cancellations in long sessions when late updates arrive for older ended tools evicted past 256.
- **Tool updates sent as requests:** Violates the protocol and no known agent does it.
- **Warnings and notices:** The cancelled-request warning explains the cause directly, even after the three-notice cap
  on raw ignored lines.

#### What the user would still run into

A broken line missing its opening `{` won't trigger the guard—fundamental, since otherwise ordinary banners and log
lines would trigger it. An update for a tool Farhelm never saw start, or a tool update sent with a request ID, won't
trigger it either; removing the first would hurt long sessions, and removing the second would guard against a
hypothetical protocol bug, so neither should bother a typical user. A cancelled request for an already-running tool says
earlier details weren't kept rather than naming the damaged message, which is minor.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I restart or resume an Antigravity (Farhelm) session to pick up where I left off. I don't want an unreadable line from
yesterday's replayed history to interfere with my new session. But once replay is over—or when resuming without a
replay—if the agent sends a damaged or oversized message while Farhelm finishes setting up the session, and then asks
permission to run a command, I expect that approval to be just as trustworthy as one five minutes later.

#### Decision

Extend Q1's protection (for all three causes) to live work while a session resumes without replay and during the brief
post-open setup of mode, model, and effort. Keep replayed conversation history exempt, and make no other changes.

#### Why

Member A's strongest argument is that nobody has seen an agent use a tool before receiving a prompt, and that guarding
startup risks false cancellations on the first turn. Two checked facts make that tradeoff clearly favor extending the
guard:

1. The second half of `/clear` (which Q1 already covers) does the exact same mode/model/effort setup on a fresh
   conversation as `Phase::Configuring` after a normal start, and non-replay `session/resume` already accepts live
   permission requests and retains tool details.
2. Ordinary startup banners and log lines do not trigger the guard (only broken lines starting with `{` do), and even if
   the guard is engaged when the first turn begins, requests for tools Farhelm sees start are still shown normally—only
   unannounced tools are cancelled, and the guard clears when the first turn ends.

Since Q1 already rewrites the `phase == Phase::Ready` gate in `lose_kept_actions` and `remember_call`, replacing it with
one rule ("live conversation outside `session/load` replay") is cleaner than leaving an arbitrary startup exception, at
virtually zero extra cost.

#### What the user would still run into

A broken line missing its opening `{` stays ignored (necessary, or banners and logs would trigger false cancellations).
Updates for unseen tools stay ignored (accepted to avoid false cancellations from evicted ended tools in long sessions),
and request-numbered tool updates stay ignored (hypothetical protocol bug); neither should bother a typical user.

#### Doubts

Nobody has measured what Antigravity prints or does during startup, so the real-world difference over Q1 alone may be
small.

#### What changed

Held B and stayed confident. Member A's concern about first-turn false alarms is largely answered by the facts that
banners don't start with `{` and announced tools still work normally, while Q1 already covers the identical post-open
setup phase of `/clear`.

Option: B Confidence: confident Limits: small

## Maintainer review

Agreed:

> From a user experience perspective, this is a very obscure, weird situation that can be extremely surprising and
> potentially dangerous. Assuming that the council's assessment that the fix is pretty simple is true, there's
> absolutely no reason not to plug the hole.
