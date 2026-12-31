# What can I recover when a chat goes offline?

- Outcome: tentative
- Reserved: yes, loss of unsent writing
- Asked by: landed-plan review of copy-unavailable-drafts
- Commit: 6fdfdddedc30cc4c378befce52fc265bc1a0d82c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Should offline recovery include partially answered forms, order conflicting launch reports, or let me read the
conversation?

## As the user

My host drops halfway through an answer. I can copy my prompt but can’t get at the form or scroll the last reply. If a
filter hides a newly launched session I also depend on Quit to tell me about a failed first message.

## Decision

Offline forms (confident). Leave as landed — no follow-up. Quit warns about partial answers but you can’t copy them
offline. Cancel Quit and reconnect while the question still waits. Quitting or losing the question can lose your
writing. Copying fields would help in that uncommon case.

Hidden launches (confident). Leave as landed — no follow-up. If launch reports conflict while a filter hides a new
container or sandbox session, Quit may miss an unsent first message or warn unnecessarily. Check the session before
quitting. Ordering reports could prevent this rare error.

Offline reading (tentative). Leave as landed — no follow-up. Leave reading disconnected chats in its existing feedback
review. An outage still blocks scrolling and copying even a loaded reply. Host files and delivery confirmation need a
connection. Quit can identify a hidden session only by ID if writing began after filtering.

## Why

A form needs a way to distinguish entered text from suggestions. Ordering two conflicting reports across the host and
desktop costs more than the rare warning error warrants. Reading offline needs separate decisions on selection, stale
information and which actions remain active.

## Where the members differed

All accepted the form and launch limits. B initially wanted offline reading commissioned here. All ended up leaving it
in triage and agreed a routine disconnect can still disrupt real work.

## Members' answers

### Q1: A, first answer

#### As the user

An agent asks me a form question, I'm halfway through it, and the host drops. Usually I wait: the answers are still
there when the host returns. Trouble comes only if I also want to quit before it returns. Quit warns me that I'd lose a
partial answer, but I can't copy it. If I'd written a long explanation, I'd be mildly annoyed. Most forms are a few
picks and a short line.

#### Decision

Leave it as landed. Farhelm keeps the half-finished answer while it stays open and warns before Quit discards it.

#### Why

The answer only makes sense in its form, and the agent is still waiting for it there. Copying picked options as text
helps little.

It takes an outage, a half-finished form and a need to quit before reconnecting. The loss is announced. The maintainer
called saving unsent writing through outages "going too overboard" and later left partial answers out of this step. A
copyable form would also need rules for choices, several fields and sensitive answers.

#### What the user would still run into

- Text typed into a form can't be copied while the host is offline. Nothing fundamental requires this. Removing it would
  take a Copy row for typed fields under Session unavailable. A typical user would rarely need it, because reconnecting
  restores the form.
- If the agent stops waiting during the outage, the answer has no question to return to. That is necessary.

#### Doubts

Someone with a flaky host and long write-in answers would feel this more. I found no report of that.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

An agent asks several questions about how I want a change implemented. I’m halfway through explaining an unusual
requirement when my connection drops. Quit tells me I’ll lose my answers. I cancel, open the session and find I can copy
my unfinished chat message but can’t get at my explanation.

I’d care about losing that paragraph. I’d care much less about having to pick three options again.

#### Decision

Keep unfinished answers available while the app stays open and the same question still waits. Keep the Quit warning and
leave answers off the offline card.

#### Why

The useful addition would be recovering substantial writing. It requires a structured question with a write-in answer,
an outage while answering it, and a reason to quit before reconnecting or a question that disappears meanwhile.

The desktop has the answers, but an accurate copy needs to distinguish actual entries from suggested defaults and
preserve incomplete or invalid text. The existing review of answers can omit invalid entries. Forms can also ask
consequential questions, and the checks against requests for secrets are imperfect.

The maintainer has already declined more elaborate recovery for interrupted writing. I would wait for evidence that this
particular combination causes trouble.

#### What the user would still run into

Someone forced to quit can lose a substantial answer. A withdrawn question can lose it even without quitting. Offline
copying could address the first case with explicit, individually labeled controls for entered text. Keeping withdrawn
answers would require a separate lifetime for them. The combination above makes both relatively uncommon.

#### Doubts

Frequent use of long, free-form answers would change the balance.

Option: A Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

An agent sends me a question form and I start filling it in. Before I submit, the host disconnects and the pane switches
to **Session unavailable**. If I try to quit, Farhelm warns that I have a partial answer I'll lose, so I can cancel and
wait to reconnect. Only if I have to quit while the host is still offline would I wish I could copy what I typed into
the form, the way I can copy a chat draft. Most forms are quick choices or short answers, so losing substantial writing
this way would be rare.

#### Decision

Leave unfinished offline forms as landed: Quit keeps warning about them so you can cancel and reconnect, and **Session
unavailable** does not add a copyable representation for partial form answers.

#### Why

Quit already prevents silent loss, and reconnecting restores the form if the question is still open. Unlike plain
message drafts, `Form` in `direct_agent/question.rs` holds structured multi-field state (choices, multi-choices,
numbers, defaults, write-ins, and optional forms behind blocking ones). Turning that into a synthetic plain-text copy
format—with escaping for agent-supplied labels, untyped defaults excluded, and layout clutter on **Session
unavailable**—adds real UI and formatting maintenance for an uncommon intersection (non-trivial typed form answer + host
drop + quitting before reconnect). Note that `QuestionFieldKind` currently has no dedicated secret-field type, though
free-text answers can still contain sensitive input. Wait for real user reports before building form serialization.

#### What the user would still run into

If the host stays offline and you must quit, you cannot copy a half-written form answer and will lose it on confirmed
quit. Nothing fundamental requires this—serializing entered field values into read-only rows on **Session unavailable**
would remove it—but it is avoidable and small because Quit still warns and hitting substantial text loss requires
several uncommon conditions together.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I start a session in a new sandbox with a first message, switch to a filter that hides it, and quit soon after. I might
get a needless warning, or none when my message never reached the agent. The second would annoy me, because I'd have to
retype it. But I normally watch a new launch, and I'd have to filter it out and quit while its result was still
unsettled.

#### Decision

Leave it as landed. Farhelm keeps warning from the best information it has, without new machinery to order launch
reports.

#### Why

The miss needs a new environment, a first message, a filter that hides the session, two reports that disagree, and a
quit before that settles. The loss is one recently typed message.

The code confirms that the two reports share no revision. It prefers a pushed status received during the lookup, which
is a reasonable guess. Certainty needs a protocol change across host and app. A version bump alone is no reason to
refuse, but the added ordering states are real complexity for a rare case. The maintainer already left conflicting
launch reports out and dropped a similar quit-timing loss as "just not worth fixing".

#### What the user would still run into

- Quit can occasionally miss a first message or warn needlessly for a hidden new session. Nothing fundamental requires
  it. Removing it would take ordered launch reports from host to app. A typical user is unlikely to hit it.

#### Doubts

I read the code but didn't reproduce the conflict, so I can't say how long the disagreement lasts.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I start a session in a new container with a carefully written first message, then continue working on another host. The
new session disappears from my filtered list. When I quit, I expect Farhelm to warn me if that message never made it to
the agent. I wouldn’t think to clear my filter first.

A warning after a successful launch would also be confusing. I might send the same instructions twice.

#### Decision

Keep the current behavior. I wouldn’t add launch ordering across Farhelm for this case.

#### Why

A filter alone doesn’t cause this problem. Farhelm already remembers a failed launch reported only by the separate
lookup, follows intervening session updates and recognizes a confirmed deletion. An ordinary listed session takes
precedence.

The remaining problem requires conflicting reports during the lookup, the session becoming hidden, and quitting before
better evidence settles the question. Losing writing further requires that the failure was real and the desktop copy
mattered.

Always believing the failure would trade missed warnings for misleading ones, sometimes directing people to a copy they
can’t find. Reliable ordering would require coordinating the two sources of session information. The maintainer has
declined comparable recovery work for narrow races around quitting.

#### What the user would still run into

The warning can be wrong in either direction. A lengthy first message could be lost without warning. Checking the
session before quitting can help, but users have no reason to know when to do so. Shared ordering would remove this
ambiguity. The combination of timing and filtering makes it unlikely to affect ordinary launches.

#### Doubts

Evidence that the two reports routinely disagree during environment startup would warrant reconsideration.

Option: A Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I launch a new session with a first message into a new environment, and I happen to have a sidebar filter active that
hides that brand-new session. Right as the environment finishes starting, I quit Farhelm without clearing the filter. In
a narrow timing clash, Farhelm could either warn about my first message even though the agent already started, or quit
without warning even though the launch failed. Normally I clear the filter or look at the session I just launched, so
I'd rarely hit this.

#### Decision

Leave filtered new-environment launch reporting as landed, accepting that a hidden session's first-message Quit warning
can occasionally disagree until the filter is cleared.

#### Why

Whenever the session is visible in the list, Quit reads the live session row directly and has no conflict. Hitting this
requires four things together: launching a new environment with a first message, keeping a filter that hides the new
session, a status transition landing right between `GET /api/sessions?host=<host>` (`launcher/launch.rs`) and a
UI-channel push (`drafts::observe_launch`), and quitting before clearing the filter. Because those two paths share no
ordering revision, fixing it requires adding cross-component revision tracking across the helm API, push stream, and
desktop store. That protocol and store complexity is disproportionate for an unreproduced multi-condition race,
consistent with leaving out conflicting launch reports in the 2026-12-28 review.

#### What the user would still run into

While a filter hides a newly launched environment session, Quit can occasionally give a false first-message warning or
miss a needed one. Nothing fundamental requires this—carrying a shared state revision across the host lookup and session
stream would remove it—but it is avoidable and small given how many conditions must coincide.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

My host drops while I'm writing. I open the session, see my unsent text, copy it and carry on elsewhere. If I quit, the
warning names the affected sessions. That covers what I need. What I'd miss next is being able to scroll and copy the
agent's last answer, which is a separate matter.

#### Decision

No other work for this change. Being able to read a chat while its host is offline should stay a separate item.

#### Why

The change does what was asked. Landing also fixed the one serious bug found, where a message you had taken back could
reappear as undelivered.

Two related reports are already in the review feedback queue: reading a disconnected chat, and Quit sometimes showing
only an ID. Neither needs a second follow-up from here. The reading problem is the more valuable one because an ordinary
network drop triggers it, and it deserves its own decision.

#### What the user would still run into

- The two limits from Q1 and Q2. Both are avoidable in principle, but a typical user would rarely meet them.
- Quit can show only the session's ID if a draft was started after a filter hid its row. This is already queued, and the
  message is still protected.
- Copies disappear after Quit or a crash. The maintainer chose this over saving drafts on disk.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

My network drops while I'm following an agent's instructions. I can rescue my own unsent text, but the answer I was
reading is under a card. My selection is gone and I can't scroll or copy. Knowing it's on a list somewhere doesn't help
me. With remote hosts, I'd expect to meet this eventually and be annoyed.

#### Decision

This change needs no more work. Leave offline reading in triage as its own item, and make clear to the maintainer that
it's a material limit worth deciding early.

#### Why

The change set out to rescue unfinished messages, and it does. Offline reading is a separate product decision. It covers
what stays usable, how plainly the chat looks disconnected, and whether terminals behave the same way. The existing item
already describes the problem and suggests high priority, so commissioning it here would duplicate it and skip triage.

Tracking settles who decides and when. It doesn't make the limit smaller for the user.

#### What the user would still run into

- An outage stops them reading and copying a chat already on screen. Nothing fundamental requires it. Removing it would
  take keeping the loaded chat readable with sending disabled. A typical user with remote hosts would plausibly run into
  this and be bothered.
- Host-only files and proof of delivery need a connection. That is necessary.
- Quit can show only an ID for a draft started after a filter hid its row. This is small and already queued.

#### Doubts

Someone could fairly say this limit belongs only to the other item. I'd rather the maintainer saw it than have it
recorded here as small.

#### What changed

Nothing in my decision. B calls the limit "avoidable and potentially bothersome" and C calls it much more common than
the other leftovers, yet both rate it small. By our definition, that description means avoidable.

Option: A Confidence: confident Limits: avoidable

### Q3: B, first answer

#### As the user

I’m reading an agent’s explanation and selecting a command to use elsewhere when the host disconnects. The unavailable
card covers the conversation and my selection disappears. I can rescue my draft, but I can’t finish reading the answer
that was already on screen.

That would interrupt my work even if I had nothing to send.

#### Decision

Keep the landed message recovery. Pursue the existing separate feedback about letting people read, select and copy an
already-loaded conversation while disconnected, with a conspicuous offline indication and sending disabled.

#### Why

Losing access to an answer requires only a dropped connection during reading. That’s a much more ordinary situation than
the conflicting launch reports. The answer may contain exactly what I need to troubleshoot the outage.

The current card disables the entire underlying view and clears its selection. Separating reading from actions requires
care around keyboard focus, links, approvals and reconnection. That deserves its own change. The existing feedback
already identifies it.

The landing correction also addressed an important duplication risk. Taking back a first message and editing it now
leaves the edited draft as the recoverable copy. There’s no reason to revive the original after an agent exits.

#### What the user would still run into

Until that separate change, an outage can interrupt reading and copying. That’s avoidable and bothersome. Even
afterward, Farhelm cannot display replies it never received, retrieve host-only files or settle uncertain delivery
without reconnecting. Keeping additional conversations across app restarts would require storage beyond this proposal.

#### Doubts

None.

Option: C Confidence: confident Limits: avoidable

### Q3: B, final answer

#### As the user

I’m reading an agent’s explanation of a deployment failure when my connection drops. I lose my selection and can’t
scroll back to the command I was about to copy. The answer was already on screen, and I could have continued working
without the host.

I’d find that frustrating even if I had no unfinished message to recover.

#### Decision

Leave draft recovery as landed. Keep offline reading in the existing high-priority feedback queue for a separate
decision.

#### Why

Recovering unfinished writing and continuing to read a conversation are distinct needs. The landed change addresses the
first.

The second deserves attention because an ordinary network interruption is enough to trigger it. Allowing reading while
disconnected requires deciding how to present stale content, preserve selection and keyboard navigation, and prevent
accidental interaction with approvals and other live controls.

The existing feedback already describes that work. Commissioning it again here would duplicate the request.

#### What the user would still run into

An outage can prevent reading and copying material already received. Nothing fundamental requires that restriction.
Separating read-only interaction from actions requiring a connection would remove it. Ordinary remote-host users could
plausibly encounter it and be bothered.

Host-only files and missing delivery evidence necessarily require reconnecting. The separate case where Quit identifies
a newly edited filtered session only by ID is smaller and already queued.

#### Doubts

None.

#### What changed

I changed the limit from small to avoidable. My previous classification understated the reading problem by treating its
separate ownership as a reason to discount its impact. Tracking it elsewhere avoids duplicate work without making the
experience any better for the user.

Option: A Confidence: confident Limits: avoidable

### Q3: C, first answer

#### As the user

When a host goes offline, I can open **Session unavailable**, see my unsent draft and any interrupted or unconfirmed
messages with clear delivery status, and copy their text without resending anything. If I try to quit while a filter
hides sessions with unfinished writing, Quit names them by their last known title and host alongside the ID so I know
what is at risk.

#### Decision

No other work is needed for `copy-unavailable-drafts` beyond the separate Q1 and Q2 questions.

#### Why

The landed change (#7178) covers unsent drafts, returned drafts, failed first messages, outbox entries, and interrupted
queues without mounting an editor or adding storage, and landing already fixed the taken-back first-message duplication
bug (`LastQueue::initial_taken_back`). Subsequent changes (like **Try now** and **Open Hosts**) integrate cleanly with
`session_pane/unavailable.rs`. The separate complaint that **Session unavailable** prevents scrolling or copying the
chat transcript itself is already tracked in `review_feedback_queue/unreachable-host-blocks-reading-chat.md` and belongs
to its own decision rather than this message-only plan.

#### What the user would still run into

You still need a connection to retrieve attached files held on the host or to confirm whether an uncertain message
arrived. Both are necessary: the desktop app does not hold host-side files or proof of what the remote agent received
before the outage. (Offline transcript reading is tracked separately.)

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

### Q3: C, final answer

#### As the user

When a host goes offline while I'm writing, **Session unavailable** lets me copy my unsent drafts and unfinished
messages with honest delivery status, and Quit names filtered sessions clearly. What still interrupts ordinary
remote-host work is that an outage covers an already-loaded conversation, clears my selection, and blocks scrolling or
copying the agent's last answer until the host comes back.

#### Decision

No other work for `copy-unavailable-drafts`. Leave offline transcript reading in triage as its own separate item rather
than commissioning it from this review, while flagging it as a real remaining gap for users.

#### Why

PR #7178 delivered its message-recovery scope cleanly. Offline transcript reading is a distinct design decision—touching
`R-WHJ9X` (inert view beneath the covering card), banner vs. card presentation, keyboard focus, links, approvals, and
whether terminals get the same behavior—and already lives at `high` priority in
`review_feedback_queue/unreachable-host-blocks-reading-chat.md`. Commissioning it here would duplicate ownership and
bypass normal triage. However, tracking an issue in the feedback queue does not remove the friction for users: an
ordinary network drop on a remote host hits this regularly, so it remains a material avoidable limit worth putting in
front of the maintainer.

#### What the user would still run into

- A network outage blocks scrolling, selecting, and copying an already-loaded chat until the host reconnects. Nothing
  fundamental requires this—replacing or piercing the inert overlay while keeping input disabled would remove it—and
  typical remote-host users will plausibly hit it and be bothered.
- Host-only files and proof of uncertain delivery still require a connection (necessary).
- Starting a new draft after a filter hides its row can leave Quit showing only the session ID (avoidable, already
  queued in `quit-filtered-draft-label.md`; small).

#### Doubts

None.

#### What changed

Held Option A (`confident`), and raised `Limits` from `small` to `avoidable` in agreement with Member A: leaving offline
transcript reading in triage is the right ownership boundary, but its absence is still a material avoidable limit for
ordinary remote-host users even while tracked.

Option: A Confidence: confident Limits: avoidable
