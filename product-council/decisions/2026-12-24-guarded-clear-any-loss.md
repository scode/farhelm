# What is left to do after tightening Guarded /clear output loss?

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of guarded-clear-any-loss
- Commit: 90e39036849b454319f1f45a09af1f333d07e955
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Once `/clear` opens a new conversation in a Guarded Antigravity (Farhelm) session, any lost agent output while Farhelm
is finishing setup of that new conversation now stops the session with an error and drops waiting prompts, even if
Farhelm had not yet sent the next setting change to the agent. Three questions came out of reviewing what landed:

1. **Two remaining ways a Guarded session could miss a mode change.** While a session is being set up, a single
   unreadable message or a very large agent update (too large for Farhelm to keep) only shows a warning instead of
   stopping, and once a Guarded session is open, lost output, an unreadable message, or a very large update lets the
   session continue. Leave both alone, close setup only, or close both?
2. **Rare service-restart overlap.** If Farhelm's background service on the host restarts mid-`/clear` setup while a
   setting change is still waiting to be sent, output is lost, and the agent has already exited or stopped accepting
   input, the session now stops with the lost-output error instead of showing a warning that the agent stopped listening
   or an ordinary exit. Keep what landed, or restore the old result?
3. **Anything else in the report.** Does anything else in this plan's report or landing notes need action?

## As the user

1. I run Guarded so the agent asks before risky actions, and I also rely on my session surviving normal large file edits
   and reconnects. Failing or halting healthy sessions over an agent behavior nobody has seen would disrupt everyday
   work.
2. If the host service restarts during `/clear`, output is lost, and the agent also stops listening or exits, the
   session cannot continue either way and I have to restart it; seeing the lost-output guarded-mode error is clear.
3. I run `/clear` and immediately type a long instruction for the fresh conversation. If Guarded setup fails, I want the
   already-requested prompt-recovery work to bring back what I typed in full after I restart.

## Decision

1. **Remaining Guarded mode-loss cases (tentative — recommend leaving both alone):** two members conclude both should
   stay as-is unless a real agent is ever observed leaving guarded mode on its own (or the upcoming `/clear` redesign
   revisits very large updates). Today, once a session is open, even a clear report that the agent switched out of
   guarded mode changes the session's indicator to YOLO rather than halting work—so stopping or blocking prompts over
   unreadable output or huge file diffs would disrupt everyday sessions for an unobserved problem. The third member
   (`unsure`) favors planning narrower setup-only protection after a conversation opens while leaving open sessions
   alone. Missing an unsolicited mode change hidden inside an unreadable, oversized, or lost message is avoidable (small
   while no agent is known to switch modes on its own).
2. **Rare service-restart overlap (confident): keep the landed behavior** (stop with the lost-output guarded-mode
   error). No prompt can reach the agent either way, the next step is Restart either way, and keeping one simple rule
   avoids a special case for three rare events coinciding. The error does not additionally mention that the agent
   stopped listening or exited (avoidable, small).
3. **Anything else (tentative — recommend clarifying the planned prompt-recovery work):** two members recommend
   explicitly noting in the already-planned work to recover lost prompts on the host that prompts written after `/clear`
   and dropped when `/clear` setup fails should come back after Restart (so "don't bring back prompts discarded by
   `/clear`" is not misread to exclude them), while leaving a rare hang when the host service restarts right before an
   enormous `/clear` reply in the review backlog (one member also wants prompts typed when `/clear` fails before opening
   a new conversation returned rather than sent to the old conversation). The third member concludes nothing extra is
   needed because the existing planned prompt-recovery work and `/clear` redesign notes already cover both. Leaving that
   rare restart hang in the backlog is avoidable (small).

## Why

- On Q1, in an open session (`Phase::Ready`), `reported_config_options` in `direct_agent/acp.rs` only latches YOLO and
  does not halt prompts even on a confirmed mode switch, so halting on an ambiguous gap or >4 MiB diff would be stricter
  than the response to a confirmed change without a reliable mid-turn way to reconfirm Guarded.
- On Q2, the overlap requires an adopted run with an unassigned `ClearSetup` intent, a replayed output gap before flush,
  and simultaneous closed stdin or exit; the approved rule (`R-BWGME`, `R-3CZP5`) intentionally fails unconditionally on
  any post-open output loss during Guarded setup.
- On Q3, `TODO.md`'s host-side prompt-recovery entry says not to restore prompts "discarded by `/clear`", which refers
  to the old queue cleared intentionally rather than new prompts written after `/clear` that fail during Guarded setup;
  clarifying that sentence costs almost nothing while `trailing-dropped-line-info-end-off-by-one.md` requires a
  mid-`/clear` restart immediately followed by a >4 MiB `/clear` reply.

## Where the members differed

- **Q5 (supervisor-restart overlap):** All three members agreed from the start to keep the landed behavior.
- **Q4 (remaining mode-loss cases):** Members A and C held Option A (`confident`) throughout. Member B first proposed
  `other` (`unsure`) to also hold prompts in open sessions, then narrowed in round 2 to Option B (`unsure`) for setup
  only after A and C noted Farhelm doesn't halt open sessions even on a confirmed mode change.
- **Q6 (anything else):** In round 1, A and C chose Option A while B chose Option B (covering both failed-`/clear`
  prompt recovery and the queued oversized-reply hang). In round 2, B dropped the hang and A joined B on clarifying the
  existing prompt-recovery TODO entry, while C held Option A because failed-session recovery is already covered by that
  TODO entry.

## Members' answers

### Q4: A, first answer

#### As the user

I run Guarded because I want the agent to ask before risky actions. I'd be upset if it quietly stopped asking. But I
can't describe how I'd get there: the agent would have to leave guarded mode by itself, and that one short report would
have to be the message that got damaged. What I would notice is a session that refuses to start, or stops mid-work,
because the agent printed one stray line.

#### Decision

Leave both cases alone. Look again if an agent is ever seen leaving guarded mode by itself, or when the `/clear`
redesign takes up oversized messages.

#### Why

Guarded is the default, so a stricter rule would affect ordinary sessions. Any stray line that isn't a proper message
counts as unreadable. Today that gives a warning. Under B, it would fail a launch or a `/clear`. An oversized message is
an even less likely hiding place, since a mode report is tiny.

C is worse. In an open session, Farhelm doesn't stop even when it clearly reads that the agent changed mode. It only
marks the session as YOLO. Stopping because such a report might have been lost would be stricter than the response to
the report itself, and would interrupt real work.

This differs from the earlier decision to cancel approvals after a damaged message. There, the user could approve
something other than what they read, and a false alarm cost one cancelled request. Here, a false alarm costs the
session.

#### What the user would still run into

If such a report were lost, the session could look guarded when it isn't, until the agent next reports its mode. Farhelm
can't know what an unreadable message said, but it could stop anyway, so this is a choice. No agent is known to do it,
so a typical user wouldn't meet it. Removing it means failing sessions over stray output.

#### Doubts

This concerns a safety setting, and an agent update could change the facts.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I chose Guarded so that the agent checks before risky actions. I also leave it working on large edits and expect to find
it still going. If Farhelm held back my next messages each time a very large edit went by, I'd be stuck over a danger
that nobody has seen.

#### Decision

Leave both cases alone. Look again if an agent is ever seen leaving guarded mode by itself, or when the `/clear`
redesign takes up oversized messages.

#### Why

Member B's proposal is gentler than ending the session, but it has two problems.

- **It is stricter about a guess than about a fact.** In an open session, when the agent plainly reports that it changed
  mode, Farhelm marks the session as YOLO and keeps sending prompts. Holding prompts because such a report might have
  been lost makes little sense unless that changes too.
- **There may be no way out.** B couldn't establish that the agent can confirm its mode again during a turn. If it
  can't, the user has to restart, and very large edits are real while this mode change is hypothetical.

During setup, failing would close the gap for a few seconds and leave the same gap open right after.

#### What the user would still run into

If such a report were lost, the session could look guarded when it isn't, until the agent next reports its mode. Farhelm
could stop or hold prompts instead, so this is a choice. No agent is known to do this, so a typical user wouldn't meet
it. Removing it means interrupting healthy sessions.

#### Doubts

An agent update could change the facts. This is a safety setting, so an observed case should reopen the question at
once.

#### What changed

My decision didn't change, but one of my arguments was too strong. I said any stray line would fail a launch. Farhelm
could tell a stray banner from a broken message, so failing setup would cost less than I claimed. B is also right that
lost output can release prompts that were waiting behind a permission request. But those are prompts the user meant to
send, and their release says nothing about the agent's mode.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I chose Guarded because I want the agent's safety checks in place. I send another instruction while it's working and
switch sessions. A warning about missing output wouldn't tell me that my instruction might now run without those checks.

I also wouldn't want a large file edit to end a productive session or make the conversation impossible to reopen.

#### Decision

Plan protection in both situations. Fail Guarded setup if a lost message could invalidate its confirmation. In an open
conversation, withhold further prompts until Guarded is confirmed again, keeping unsent work recoverable and explaining
how to resume.

#### Why

A gap in an open conversation can actually release prompts that were waiting behind a permission request. The risk
extends beyond somebody reading a warning and choosing to continue.

But ending every affected run has a substantial cost. A legitimate large diff can exceed the message limit, and
restarting can replay that same diff indefinitely. Historical replay before the opening reply establishes the current
mode should remain exempt.

The supervisor should own the uncertainty across reconnects. Respect deliberate permission changes and distinguish
messages known to be unrelated to permission mode. This is more involved than extending the setup failure rule, but
avoids making an ordinary large edit fatal.

#### What the user would still run into

An ambiguous message can interrupt further work even when the agent stayed guarded. Farhelm cannot know what the missing
message said. It also cannot recall work already delivered or guarantee that an agent obeys its reported mode.

#### Doubts

I couldn't establish whether Antigravity reliably supports fresh confirmation during an active turn. Restart may
sometimes be the only workable recovery. The cost of handling that well warrants a maintainer decision.

Option: other Confidence: unsure Limits: necessary

### Q4: B, final answer

#### As the user

I choose Guarded and send a prompt while the conversation starts. I expect Farhelm to establish the safety setting
before sending it.

Later, while reviewing a large file edit, I'd be frustrated if an unusually large update stopped the session or
prevented me from sending another instruction. I'd still want to know if the agent had actually changed its permission
mode.

#### Decision

Plan the narrower setup protection after a conversation opens, covering launch, restart and `/clear`. Leave already-open
sessions alone for now.

#### Why

Farhelm makes a specific commitment during setup. Losing an established asking mode before setup finishes already fails
the session, even if the agent subsequently switches back. An unreadable protocol message can conceal precisely that
event.

Exclude ordinary startup chatter and historical conversation replay. The opening reply establishes the starting mode, so
earlier historical updates cannot invalidate it. Large file edits are also much less likely during the short
configuration period before the first prompt.

An open session has a different contract. Even a confirmed switch to unrestricted mode ordinarily changes the displayed
warning and lets work continue. My earlier proposal introduced a new interruption and recovery mechanism for uncertain
changes without establishing how it would work reliably during an active turn.

#### What the user would still run into

An ambiguous setup message could cause an unnecessary restart. Farhelm cannot know its contents. An unsolicited mode
change lost during ordinary work could remain unnoticed. Closing that avoidable gap would require suspending prompt
delivery or ending sessions over potentially unrelated output. No agent is known to make that change spontaneously.

#### Doubts

The practical benefit during setup depends on how often damaged configuration reports occur. Leaving both cases alone is
defensible.

#### What changed

A and C persuaded me that my open-session proposal imposed a stronger response to suspected changes than Farhelm applies
to confirmed ones. Their objection carries less weight during setup, where confirmation is already a prerequisite.

Option: B Confidence: unsure Limits: small

### Q4: C, first answer

#### As the user

I run my Antigravity session in Guarded mode because I want Farhelm to confirm the agent asks before acting, and I also
rely on the session not dying in the middle of my work. During a normal session, an agent can produce a huge file diff
(over 4 MiB), a diff containing a malformed character that makes one message unreadable, or a burst of output that
overflows the buffer during a reconnect. If Farhelm killed my Guarded session and dropped my queued prompts whenever
that happened, Guarded mode would break ordinary work. Meanwhile, no real agent is known to switch itself out of guarded
mode without being asked.

#### Decision

Leave both remaining cases alone unless a real agent is ever observed switching itself out of guarded mode (or the
slash/`/clear` effort revisits oversized updates).

#### Why

Guarded mode already confirms an asking mode at launch and `/clear`, fails on output gaps during setup, and handles
user-requested mode switches safely across gaps. The remaining cases only matter if an agent spontaneously leaves
guarded mode on its own and that tiny mode-change notice is somehow corrupted or over 4 MiB.

Failing closed in open sessions (Option C) would actively break healthy Guarded sessions on real multi-megabyte file
diffs, lone-surrogate characters in diffs, or reconnect gaps, where `R-2G0T3` already recovers safely by cancelling
unannounced tool approvals without killing the session. Failing closed during setup only (Option B) adds new failure
triggers in `on_line` and `on_dropped` (risking false session failures on stray startup output or late updates) while
leaving the exact same theoretical gap open moments later once the session is ready.

#### What the user would still run into

If an agent ever leaves guarded mode unsolicited and that specific message is unreadable, over 4 MiB, or lost in an
open-session gap, Farhelm could miss the mode change and keep sending prompts. Nothing fundamental prevents failing
closed on unreadable lines, over-4 MiB updates, or open-session gaps; doing so would require killing the Guarded session
on those events, which would disrupt ordinary sessions for an unobserved agent behavior.

#### Doubts

If a future agent is observed switching out of guarded mode on its own, or if `/clear` is redesigned so setup runs on a
candidate conversation where aborting is harmless, this tradeoff could shift toward Option B.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I run Antigravity in Guarded mode because I want the agent confirmed in asking mode before it starts working, and I also
rely on my session staying alive during normal coding turns. Real turns routinely produce large (>4 MiB) file diffs,
malformed characters in diffs that make a single message unreadable, or brief reconnect output gaps. Having Farhelm kill
my session or stall my prompts whenever that happens would disrupt everyday work, especially when no real agent is known
to switch itself out of guarded mode without being asked.

#### Decision

Leave both remaining cases alone unless a real agent is observed switching itself out of guarded mode on its own (or the
slash/`/clear` effort revisits oversized updates).

#### Why

Guarded setup already requires explicit mode confirmation and fails on output gaps. In an already-open session
(`Phase::Ready`), `reported_config_options` in `direct_agent/acp.rs` does not stop the session or withhold prompts even
when the agent _explicitly_ reports leaving guarded mode—it only latches the YOLO indicator. Withholding prompts on an
ambiguous >4 MiB diff, broken JSON line, or reconnect gap (Member B's proposal) would therefore be stricter than
Farhelm's response to a confirmed mode change, and would stall real work with no reliable mid-turn way to re-confirm
Guarded.

Failing setup on any unreadable line or >4 MiB notification has poor tradeoffs too: stray non-protocol stdout lines are
ordinary enough that `noise()` warns instead of failing, a mode update is tiny rather than >4 MiB, and closing only the
brief setup window leaves the same theoretical gap open moments later in the live session.

#### What the user would still run into

If an agent ever leaves guarded mode unsolicited and that specific message is unreadable, over 4 MiB, or lost in an
open-session gap, Farhelm could miss it until the next mode report. Nothing fundamental prevents failing or halting
prompts on those events, but doing so would disrupt ordinary Guarded sessions over an unobserved agent behavior.

#### Doubts

If a real agent is ever observed switching out of guarded mode on its own, this should be revisited.

#### What changed

Held Option A (`confident`). Member B's strongest point is that an open-session gap can release queued prompts behind a
withdrawn permission, and withholding prompts avoids killing the session outright. That didn't change my mind because
Farhelm doesn't withhold prompts in an open session even on a _confirmed_ mode switch (only latches YOLO), and halting
work on real >4 MiB diffs or stray malformed lines with no verified mid-turn re-confirmation path would hurt everyday
Guarded reliability for a theoretical bug.

Option: A Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

I can't come up with a realistic situation. Farhelm's service on the host would have to restart in the second or so that
`/clear` takes, output would have to be lost, and the agent would have to have quit or stopped listening. If it did
happen, I'd have a session that no longer works and would restart it. Which of two messages told me so would hardly
matter.

#### Decision

Keep what landed. The session stops, says that some output was lost and that it couldn't confirm guarded mode, and tells
me that no prompts will be sent.

#### Why

The agent is unreachable either way, so stopping costs me nothing I still had. The message is true, and each waiting
prompt is dropped with a warning, so nothing disappears silently.

The landed behavior also follows the simple rule the maintainer approved: any output lost while a Guarded `/clear` is
being set up stops the session. An exception would add a special case to code that already has too many, for an overlap
of several unlikely events.

#### What the user would still run into

The error names the lost output and not that the agent had also quit or closed its input. Nothing fundamental requires
that, but the next step is the same: restart the session. A typical user will never see it. Removing it would mean
changing how a restarted service treats messages it had not yet sent.

#### Doubts

No test covers this overlap. The behavior was established by reading the code.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I try to start a fresh conversation, the host's service restarts, and the agent stops responding. Farhelm tells me that
some output was lost and it couldn't confirm Guarded mode. I'd restart the session.

An ordinary exit would also make sense, but a session that stays open while warning that the agent no longer reads
anything is less useful.

#### Decision

Keep the lost-output error when these failures coincide. Keep the ordinary closed-input and exit behavior when there was
no such loss during Guarded setup.

#### Why

The error tells me something true and important about the conversation I just tried to start. Farhelm couldn't establish
its safety settings, and no further prompt can go through.

The approved rule explicitly covers output loss before the next setup step reaches the agent. Giving the other failure
priority would make the result depend on when the supervisor discovered that input had closed, without recovering any
work or making the agent usable.

The discrepancy with the plan's acceptance sentence is real. I'd settle it in favor of the approved rule.

#### What the user would still run into

The principal error can obscure the fact that the agent also exited or stopped reading. Farhelm could combine the
diagnostics, but that would matter only when a restart, an unsent setup step, output loss and closed input coincide. The
recovery action is the same.

The separate problem of recovering waiting prompts is covered in Q6.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

I run `/clear` in a Guarded session right as Farhelm's background service restarts, some output is lost, and the agent
also closes its input or exits. Either way, the `/clear` cannot succeed, my waiting prompts cannot be sent, and I have
to Restart the session. Seeing an error that output was lost while setting up guarded mode tells me plainly that the
session stopped and nothing was sent, and I restart it.

#### Decision

Keep the landed behavior: stop the session with the lost-output guarded-mode error in that overlap.

#### Why

For the user, the outcome is identical or slightly clearer: no prompt can reach an agent that closed its input or
exited, and stopping with a clear error is actually less confusing than leaving a dead-stdin session sitting open with a
warning.

In `direct_agent/runtime.rs`, this overlap only happens when an adopted run has an unassigned `ClearSetup` intent, a
replayed output gap arrives before `flush` or the exit record, and the agent closed stdin or exited in the same instant.
Restoring the old behavior would mean special-casing `reconcile` and replay ordering across unsent intents for a
three-way restart race, contradicting the simpler rule just approved in `R-BWGME` and `R-3CZP5` that any output loss
during Guarded `/clear` setup fails the run unconditionally.

#### What the user would still run into

If the agent had already exited in that exact three-way restart overlap, the session shows the lost-output guarded-mode
error rather than an ordinary exit. Nothing fundamental requires it—checking for a recorded exit or closed stdin before
failing on the replayed gap would restore the old wording—but the three-way overlap is extremely rare and requires the
same Restart either way.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

I use `/clear` in a Guarded session, and it either works or tells me clearly that it stopped. Nothing else in this
report describes something I would notice in ordinary use.

#### Decision

Nothing else needs to happen beyond Q4 and Q5.

#### Why

I looked at the three remaining points:

- **A `/clear` that can hang.** After a service restart, `/clear` can wait forever if the agent's very next message is
  over 4 MiB. That needs two unlikely things at once, and the report says it is an older fault already in the review
  queue. This change turned part of it into a clear error.
- **The planning brief for slash commands and `/clear`.** It still lists the case fixed here as open. No user sees that,
  and the brief is due to be reassessed before more work starts from it. Correcting it then is enough.
- **Tests that ran without a neighboring change.** The landing ran the supervisor's tests with both changes in place,
  and they passed.

The changelog wording is slightly broad, but its second paragraph gives the limits, and release notes are edited again
before a release.

#### What the user would still run into

The rare hang in `/clear`. Nothing fundamental requires it, but a typical user is very unlikely to meet it, because it
needs a restart at the wrong moment and an enormous message right after. Removing it means fixing the queued finding.

#### Doubts

I relied on the report for the hang and did not trace it in the code.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I type `/clear` and at once write a long instruction for the new conversation. Setup fails, and the session stops with
an error. The warning quotes only the start of what I wrote. I restart, press Up, and expect the whole text. I typed it,
and the agent never got it.

#### Decision

Make sure the prompt recovery the maintainer already asked for covers this case. Prompts written after `/clear` that are
dropped because its setup failed come back in full with Up after a restart. State this in the existing TODO entry now,
so its plan includes it. Nothing else needs action.

#### Why

The recovery entry covers prompts lost when an agent "ends, fails or loses its session", which seems to include this.
But it also says not to bring back prompts "discarded by `/clear`". That means prompts the user cleared on purpose, yet
a planner could easily read it as covering these too. The guarded stop that just landed adds another way to lose such
prompts, so the entry should be explicit. This adds a sentence, not a project.

The hang after a service restart can stay in the review queue. It needs a restart in the middle of `/clear` and then a
reply over 4 MiB, which isn't realistic.

#### What the user would still run into

If the new conversation never opens, waiting prompts go to the old one, with a warning. Nothing is lost, and this is the
documented behavior. The `/clear` redesign already proposes handing them back instead. It isn't fundamental, but it
needs a failed `/clear`, so a typical user would rarely meet it. The hang also remains, and is rarer still.

#### Doubts

If the maintainer already reads the entry as covering this, the clarification changes nothing and costs nothing.

#### What changed

Member B's point about lost prompts changed my answer from A. I had noted that each prompt is dropped with a warning and
treated that as enough. The maintainer has already rejected that reasoning for typed messages. I don't share B's wish to
schedule the hang, or to change here where prompts go when `/clear` never opens a conversation.

Option: B Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I type `/clear` and immediately write a detailed instruction for the fresh conversation. If opening it fails, I don't
want that instruction sent into the old conversation. If setup fails later, I want the instruction back in full, even if
I closed Farhelm meanwhile.

I also need to know when trying again is necessary instead of watching a growing list of queued messages indefinitely.

#### Decision

Plan to return prompts written during an unsuccessful `/clear` for deliberate resubmission, using the host-side recovery
work already requested. Also take up the queued oversized-reply hang as a separate, narrow fix.

#### Why

The report describes two different outcomes. Before the new conversation opens, lost output can send waiting prompts to
the old conversation. After it opens, a Guarded failure discards them with warnings quoting only the first 60
characters. Neither outcome respects the intent behind those new messages. This is distinct from deliberately discarding
messages already queued when issuing `/clear`.

The restart hang has a concrete cause. The first byte produced after the supervisor checks the agent's progress is
counted as though it preceded that check. Correct that boundary and cover the related queued finding about oversized
replies immediately following lost output.

Refresh the stale effort brief at its next reassessment. The combined landing checks resolved the concern about
overlapping permission changes.

#### What the user would still run into

A failed clear can still require restarting or resubmitting a prompt. Farhelm cannot reconstruct an answer it never
received, and automatic resubmission could send work to the wrong conversation.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q6: B, final answer

#### As the user

I ask for a fresh conversation and immediately write a detailed instruction for it. If the new conversation never opens,
I don't want that instruction going to the old one. If it opens but setup fails, I don't want to reconstruct the
instruction from the first few words of a warning.

I'd expect to get the message back and decide where to send it.

#### Decision

Ensure the planned host-side recovery of unsent prompts includes prompts written during unsuccessful `/clear` attempts.
Leave the oversized-reply hang in its existing review queue.

#### Why

The report describes a consequential distinction the other answers overlook. A failure before the agent names the new
conversation can release waiting prompts into the old one. A later Guarded setup failure discards them with warnings
quoting at most 60 characters.

These are messages written after requesting a fresh conversation, distinct from the existing queue the user deliberately
discarded with `/clear`.

The maintainer already rejected recovery that disappears when the user switches sessions or closes the app. The planned
host-side work is the natural place to cover both outcomes. Returning a message intended for a fresh conversation
requires a deliberate change to current behavior.

The obsolete effort brief can wait for reassessment, and the landing resolved the overlapping test concern.

#### What the user would still run into

The oversized-reply hang remains possible. Correcting the output-position comparison would remove it, but it requires
both a precisely timed service restart and an exceptionally large setup reply. Ordinary users are unlikely to encounter
that combination.

#### Doubts

None.

#### What changed

A and C persuaded me that the hang needn't jump the queue. Neither addressed the wrong-conversation delivery or the lost
text. Those are sufficient reasons for a follow-up independently of the hang.

Option: B Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

I've been using `/clear` in Guarded sessions and want to know whether any other loose ends from this fix could bite me.
The remaining items in the report are an outdated internal design note, a slightly broad draft changelog sentence that
will be edited at release time, and a bug that only happens if Farhelm's background service restarts mid-`/clear` at the
exact same moment the agent sends a reply to `/clear` that is larger than 4 MiB. I can't picture a real `/clear` reply
being over 4 MiB, so none of these affects ordinary use.

#### Decision

Nothing else needs to happen beyond Q4–Q5.

#### Why

Every remaining item in the report and landing notes is already in the right place:

- The `#6068` rebase gap from execution was already closed by landing's full test run and review.
- The slightly broad "at any point" wording in `releasing/changelog.d/acp-guarded-clear-lost-output.md` is explained in
  its second paragraph and will be curated at release.
- The stale open item in `efforts/direct-agent-slash-and-clear.md` is internal and can wait for that effort's next
  reassessment.
- The queued off-by-one in `Core::dropped_line` (`review_feedback_queue/trailing-dropped-line-info-end-off-by-one.md`),
  which can hang a non-Guarded `/clear` (or an unopened Guarded `/clear`) after adoption if the very next byte starts
  a >4 MiB reply, needs both a mid-`/clear` supervisor restart and a >4 MiB reply to `/clear` (`session/new` or
  `set_config_option`), which is not realistic enough to jump the feedback queue.

#### What the user would still run into

In that combined supervisor-restart plus >4 MiB `/clear`-reply scenario (for a non-Guarded clear, or before
`session/new` answers), `/clear` would stay stuck until Restart. Nothing fundamental requires it—passing
`start.saturating_add(1)` to `unsent_through` in `runtime.rs` fixes it—but hitting it requires two unlikely events
together, so a typical user will not run into it.

#### Doubts

Because the off-by-one fix in `Core::dropped_line` is literally one line, someone could reasonably argue for fixing it
right away instead of leaving it in the feedback queue, though its real-world likelihood is near zero.

Option: A Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

I use `/clear` in Guarded sessions and want to know whether any other loose ends from this change need action now.
Prompts lost when a session fails are already slated to be kept for recall after restarting. The remaining report items
are an internal design note that hasn't been refreshed, a draft changelog sentence that will be edited before release,
and a rare hang that would need Farhelm's background service to restart mid-`/clear` right before the agent sends a
reply to `/clear` larger than 4 MiB. None of these affects ordinary use.

#### Decision

Nothing else needs to happen beyond Q4 and Q5.

#### Why

Every remaining point is already accounted for where it belongs:

- **Recovering prompts dropped on a failed Guarded `/clear`:** `fail()` already drops held prompts through
  `drop_queued()`, which falls directly under the existing `TODO.md` Immediate entry to keep undelivered prompts on the
  host whenever an agent ends, fails, or loses its session (`2026-12-23-unsent-messages-when-agent-exits.md`). Whether
  prompts typed during an aborted `/clear` should avoid the old conversation is already an open design item in
  `efforts/direct-agent-slash-and-clear.md`.
- **The queued oversized-reply hangs:** Both `trailing-dropped-line-info-end-off-by-one.md` and
  `trailing-post-gap-overlong-stdout-silently-dropped.md` require the agent to answer `/clear` (`session/new` or
  `set_config_option`) with a single JSON reply over 4 MiB immediately after a supervisor restart or journal gap. Real
  `/clear` replies are small, so leaving both in the review queue fits Principle 8.
- **Rebase, brief, and changelog:** Landing already tested with `#6068`; the internal effort brief updates at its next
  reassessment; the changelog draft is curated at release.

#### What the user would still run into

If a supervisor restart or journal gap occurs right before an agent sends a >4 MiB reply to `/clear`, a non-Guarded
`/clear` (or unopened Guarded `/clear`) can hang until Restart. Nothing fundamental requires it—fixing the
`unsent_through` boundary in `Core::dropped_line` and post-gap overflow handling in `Lines::feed` would remove it—but
hitting it requires two unlikely events together, so a typical user will not see it.

#### Doubts

None.

#### What changed

Held Option A (`confident`). Member B's best point is recovering prompts written during an unsuccessful `/clear` and
fixing the one-line `Core::dropped_line` boundary bug. Neither justifies a new follow-up from this report:
failed-session prompt recovery is already in `TODO.md`'s host-side recovery item, pre-open `/clear` routing is already
tracked in the slash/`/clear` effort brief, and the >4 MiB `/clear`-reply hangs require an unrealistic multi-megabyte
reply to `/clear` right after a restart or gap.

Option: A Confidence: confident Limits: small
