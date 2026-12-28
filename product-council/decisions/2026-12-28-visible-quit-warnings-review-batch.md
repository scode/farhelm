# How should Quit protect messages when a filter hides the session or its host goes offline?

- Outcome: tentative
- Reserved: yes, a missed warning can lose unsent writing
- Asked by: landed-plan review of visible-quit-warnings
- Commit: 8f7cccd6c04df585b25d59d866ff18f6f9befc27
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

How should Quit protect messages when a filter hides the session or its host goes offline?

## As the user

A new session disappears from Running when startup fails. Quit can miss the failure and discard your first message. Even
if warned, you may see only a session ID and find your draft hidden behind Session unavailable.

## Decision

**Change — keep checking hidden sessions (tentative).** Today filters can hide a later failure. Follow sessions whose
locally held messages depend on their status, even while hidden. Quit shouldn’t wait. An offline host can’t confirm
delivery and very large lists may still need a precautionary warning.

**Change — protect conflicting launch reports (tentative).** Today a list update can override a failed startup report.
Keep the message copyable and warn if either reports failure until fresh evidence settles it, unless delivery or
deletion is known. That may warn briefly after success. Ordering reports alone would miss later failures.

**Change — identify hidden sessions at Quit (confident).** Today a filter can leave only an ID in the warning. Include
the last known title and host alongside it. A rename may leave an old title, and an unknown title still means relying on
the ID.

**Change — let you copy offline drafts and messages (confident).** Today Session unavailable can hide local drafts and
interrupted or unconfirmed messages. Offer read-only Copy there with delivery status. Files held only on the host and
proof of delivery still need a connection. History alone stays excluded.

**Change — include unfinished answers offline (tentative).** Today Session unavailable can hide a typed answer. Show it
with its question for copying too. This won’t submit anything or restore a withdrawn question. Choices without text may
need reselecting.

## Why

Cancel only helps if you can find and copy your writing. Following relevant sessions together costs coordinated helm and
desktop work. The number of retained messages is unmeasured.

## Where the members differed

A emphasized ongoing observation, B conflicts and offline access, C a local safeguard. The three ‘other’ votes agree on
both checks but question the cost. A and C joined B on broader offline access, with less certainty about partial
answers. Only B explicitly wanted selections too.

## Members' answers

### Q3: A, first answer

#### As the user

I keep the list filtered to Running. I launch a session with a long first message and go back to other work. The agent
fails to start. Failed sessions don't appear under Running, so I see nothing. I quit without a warning and my message is
gone.

I don't care which report arrived first. I expect Farhelm to know what happened to a session while it holds my only
copy.

#### Decision

Neither B nor C as written. While Farhelm holds text for a session, it should keep following that session even when a
filter hides it. The quit question then uses the current status.

#### Why

The disagreement between reports lasts only for one brief lookup. The larger gap is that a filtered-out session sends no
further status. Farhelm keeps the last one it saw, such as Running, and misses a later failure or reboot. Ordering the
reports (C) wouldn't fix that.

B would nag. Terminal agents never confirm reading the first message, so healthy hidden sessions would trigger warnings.

The list already follows the open session through any filter. Extending that to sessions holding text needs matching
changes in the helm and desktop, which ship together. It should also replace much of the special bookkeeping this plan
added. I estimate a medium change.

If that's too much, choose A.

#### What the user would still run into

- If a host is unreachable, its latest status is unknown. That's necessary.
- A session beyond a host's 500-session listing limit could still be missed. Reading it individually would fix that. Few
  people have that many.

#### Doubts

I read this in the code and didn't reproduce it. The maintainer has rejected similar work as an extreme edge case, and
nobody has measured how often this happens.

Option: other Confidence: unsure Limits: small

### Q3: A, final answer

#### As the user

My list is filtered to Running. A background session fails and drops out of view while Farhelm holds the only copy of my
message. I expect a warning before I quit, whenever the failure happened.

#### Decision

Do both:

- Follow the status of sessions whose message text Farhelm holds, even when a filter hides them.
- Until the first followed status arrives, warn if either report says the start failed, unless the session is known to
  be deleted.

Healthy sessions don't trigger warnings. Quit never waits for a check.

#### Why

Following fixes the larger loss. The interim rule covers the short gap before following begins. Ordering the reports
would fix neither later failures nor hidden ones.

I estimate a medium change across the helm, its protocol and the desktop. No host update is needed. It should read the
followed sessions together, because terminal agents never confirm reading a first message and copies can build up. It
should also replace the plan's special bookkeeping for hidden sessions, not add to it.

If that is too much, the interim rule alone is tiny and worth doing, but the larger gap remains.

#### What the user would still run into

- An unreachable host can't confirm its latest status. That's necessary.
- An extra warning can appear during a conflict, after an old interruption, or when a host has over 500 sessions and its
  list is cut short. Ordering reports and reading past the limit would remove these. They are uncommon and lose nothing,
  provided a cut list counts as uncertain.

#### Doubts

I'm confident about the gap and the direction. I'm unsure it's worth a medium change: nobody has measured it, and the
maintainer has rejected similar work as an extreme edge case.

#### What changed

All three of us now support both parts. I've made the interim rule part of the main decision and specified how a cut
list should behave.

Option: other Confidence: unsure Limits: small

### Q3: B, first answer

#### As the user

I start a container with a long first message and carry on working with another host selected. Later I quit for an
update. When I return, the agent never started and my instructions are gone.

I wouldn't expect the host filter I happened to have selected to determine whether Farhelm protected my writing. I'd
accept an occasional warning that turns out to be unnecessary.

#### Decision

Keep the message copyable and warn on exit or replacement when the reports conflict. Explain that delivery is uncertain,
make the copy reachable even while the session is hidden, and retire the warning when fresh evidence settles it.

#### Why

The desktop already has the text. The problem is deciding whether to offer it. A session-list update received during the
lookup can suppress the lookup's failure report without establishing which observation was newer.

Preserve that uncertainty and use a fresh targeted check to resolve it where possible. Don't delay quitting for the
check. This is a medium desktop change, including recovery access and handling late answers.

Ordering reports would help establish which status is newer, but a successful start still doesn't prove the agent read
the message. I wouldn't undertake coordinated protocol work for this case alone.

Keep the existing conservative handling of a stale interruption. Seeing the same queued messages again can be an older
observation.

#### What the user would still run into

An extra warning can persist while the host is unreachable or the evidence remains inconclusive. Nobody can establish
delivery from those reports alone. Better ordering could eliminate some unnecessary warnings, but encountering one
requires conflicting reports and quitting before resolution.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: B, final answer

#### As the user

I launch a container with detailed instructions and return to another host. The new agent fails while my filter hides
it. Whether that happens immediately or several minutes later, I expect Farhelm to protect my message when I quit.

#### Decision

Follow hidden sessions whose locally held messages depend on their status for recovery. Until fresh information settles
conflicting launch reports, protect the message if either report indicates failure. Keep uncertain text accessible for
copying.

#### Why

Continued observation catches later failures. The conservative rule covers the interval before observation begins.
Neither requires warning about every healthy terminal session whose agent cannot acknowledge reading its instructions.

Extend the existing mechanism that follows the selected session outside the filter. Read relevant statuses together and
stop following them when their recovery copies expire. Preserve existing interruption safeguards.

This is a medium coordinated desktop, helm and protocol change. It should replace some existing bookkeeping. Ordering
every report would still miss later failures behind filters.

#### What the user would still run into

An extra warning can appear until conflicting reports settle. An unreachable host cannot provide current information.

A supervisor reports only its newest 500 sessions. If that prevents checking a retained message, preserve recovery and
warn conservatively. Removing that uncertainty requires changing what the supervisor can report. It affects sessions
displaced by hundreds of newer ones.

#### Doubts

The number of retained first messages in long-running installations is unmeasured. That makes the performance cost
harder to judge.

#### What changed

A strengthened the case for reading statuses together. C confirmed why the interim safeguard remains valuable. I still
recommend both, with less certainty about whether the coordinated work justifies its cost.

Option: other Confidence: unsure Limits: small

### Q3: C, first answer

#### As the user

I create a session in a new container or sandbox with a long first message, move on while it builds, and have a sidebar
filter hiding that new session. If the session actually failed to start, quitting or updating Farhelm must warn me
rather than silently throwing away the only copy of my prompt. Seeing an occasional extra warning that clears as soon as
I remove the filter or open the session is far better than silently losing what I wrote.

#### Decision

When the new environment's lookup and the main session list disagree while a filter hides the session (and the session
has not been proven deleted), keep the first message protected and warn until a live session row settles it. When the
exit warning names a session hidden by the current filter, hint to clear the filter so the user can open it and either
copy the message or confirm it started. Keep the separate stale-interruption warning behavior as landed.

#### Why

Today's precedence (`drafts::keep_launch_message`) lets any pushed row seen during the lookup override the lookup reply.
Because the push can predate the lookup while still in flight, a stale healthy status (`Running`/`Idle`) overrides a
newer failure (`Error`)—which is the realistic transition for a brand-new session—and silently drops the quit warning.

Flipping disagreement to err on the side of warning (`first_offer(info) || observed.first` unless proven deleted) is a
tiny desktop-only change that eliminates silent loss. Once the user clears the filter or opens the session, the live row
enters the store and drives both the warning and `Copy first message` through the exact same predicate: if it failed,
Copy is right there; if it started, the warning vanishes.

Option C would actually only need helm/proto/GUI revision ordering for the environment lookup (both reports come from
the helm's cache, not separate hosts), plus supervisor changes to order stream replays for stale interruptions. That
cross-component work is disproportionate once Option B removes all silent loss.

#### What the user would still run into

- An extra quit or Replace warning can appear while filtered if a new environment session recovers from an unknown or
  failed state right between the lookup and a list push, or if a host recovers from interruption with the exact same
  queued prompt IDs before the list catches up. Both clear on viewing the session or clearing the filter. Avoidable via
  Option C's coordinated revision ordering; small because it is rare and loses no work.

#### Doubts

If the helm later gains a session-list revision for another reason, adopting it here would cleanly remove the
extra-warning race too.

Option: B Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I filter the session list to Running or to one host while working. A new container's agent fails to start, or another
background session holding queued prompts or an unconfirmed first message crashes or loses its host. Because my filter
hides it, Farhelm never updates its status and lets me quit or update without warning, losing my only copy.

#### Decision

Do both: keep following the status of any session for which Farhelm holds local drafts, partial answers, queued-prompt
copies, or an unconfirmed first message even while a sidebar filter hides it, and use the conservative local rule during
the brief handoff before the first followed status arrives (warning if either the lookup or list push reports failure,
unless deletion or delivery is established). Keep the existing stale-interruption guard.

#### Why

Continued observation fixes the root cause across both immediate lookup conflicts and later background failures
(including crashes that evict a session from the Running filter). Extending the helm's existing `selected_outside_query`
pattern (`ui_channel.rs`) to a batched watched-session set in `SessionQuery` avoids nagging on healthy terminal sessions
and retires most of `drafts.rs`'s `remember_hidden` shadow state. Keeping the one-line local conflict rule
(`first_offer(info) || observed.first` unless proven deleted) covers the split-second before a newly identified
environment session joins the watched set, and protects older helms.

**Cost:** Medium coordinated change across `farhelm-proto`, `farhelm-helm`, and `farhelm-gui` (no supervisor change). If
the maintainer declines coordinated work, the 1-line desktop-only conflict rule is a tiny fallback that closes the
lookup race while leaving later filtered failures uncovered.

#### What the user would still run into

- Delivery cannot be confirmed while a host is unreachable or for a terminal agent that never reports reads. Necessary.
- A session past a single host's 500-session cap can still be omitted from the helm's read. Avoidable by reading past
  the cap; small.
- A brief extra warning can still occur during the lookup handoff, after a stale interruption, or against an older helm
  until the list catches up. Small; loses no work.

#### Doubts

Unmeasured real-world incidence, and the maintainer has previously rejected medium helm/UI mechanisms for rare host-down
edge cases. Confidence in the design is high, but overall confidence stays `unsure` because the scope-versus-cost call
belongs to the maintainer.

#### What changed

Kept `other` (both continued observation and the interim conflict rule), now specifying batched watched reads, exact
limits, medium coordinated cost, and the tiny desktop-only fallback clearly per the chair's prompt.

Option: other Confidence: unsure Limits: small

### Q4: A, first answer

#### As the user

I leave a draft in one session, filter the list to another host and later quit. Farhelm warns me, but identifies the
session only by a long internal ID. I cancel to rescue the draft and can't tell which session it means. I'd have to
clear the filter and open sessions one by one.

That's an ordinary sequence, and I'd be irritated.

#### Decision

B. The quit question should always show the session's title and host, even when a filter hides it. With the title, I can
find it through the quick switcher or by clearing the filter.

#### Why

The brief for this work asks, “Can I find the reason for every warning by visiting the named session?” An ID fails that
test.

The question takes the title and host from the filtered list, so a hidden session has neither. Following these sessions
as in Q3 would fix this too. Without Q3, the desktop can remember the title and host when a filter removes a session.
That is a small, desktop-only change.

I'd leave the rest alone. Ignoring messages reachable only with Up was the maintainer's explicit choice. The outdated
website wording belongs in the next docs refresh.

#### What the user would still run into

- If Q3 isn't done, a title could be out of date after a rename elsewhere while the session is hidden. That's rare
  because it needs a rename during that time, and the ID is still shown.
- A session this app never received in its list may still show only an ID. Q3 would fix most of these cases.

#### Doubts

I found this by reading the code and haven't seen the dialog in this state.

Option: B Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

Quit says I'll lose work in a session and tells me to cancel and copy it. I need to recognize the session. When I open
it, I need to reach my words even if its host is offline, whether they are a draft, a message that never got through or
an answer I was typing.

#### Decision

B, with two follow-ups:

1. **Identification (confident):** Quit shows the title and host, with the ID, even when a filter hides the session.
2. **Offline access:** the unavailable screen offers Copy for text that Quit is protecting.
   - **Unsent drafts (confident).**
   - **Failed or unconfirmed messages (confident),** with what is known about delivery.
   - **Typed partial answers (unsure),** shown with their question. Selected choices alone aren't included.

Messages available only through Up stay excluded.

#### Why

The simple rule is that if Quit tells me to go and copy text, I can copy it there.

Identification is small and comes with Q3 if that is built. Drafts are also small, because ended sessions already have
the control. The first-message Copy strip is already drawn separately from the unavailable screen, so part of the
message work exists. Covering other messages and answers brings the total to medium.

Add this to the queued finding `unreachable-host-blocks-reading-chat.md`, which concerns the same screen. If partial
answers prove costly, they can wait without delaying the rest.

#### What the user would still run into

- Files held only on the offline host can't be copied, and delivery can't be confirmed. Both are necessary.
- Selected choices must be made again if the question is gone. Listing them would fix that, but they take seconds to
  redo.
- Without Q3, a title may be out of date after a rename elsewhere. The ID still identifies the session.

#### Doubts

Partial answers are the weakest part. They return if the host reconnects with the question still open, and text without
its question may be of little use.

#### What changed

I had limited offline access to drafts. B and C persuaded me that it should match what Quit warns about, or its advice
still fails for some text. I'm less sure than they are about partial answers.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I leave a half-written prompt in a remote chat, switch sessions and lose my network connection. Quit names the chat and
tells me to cancel and copy my work. I do that, open the chat and get a message saying the host is unavailable. I can't
reach the editor.

I shouldn't need the remote machine to come back before I can retrieve words I typed on this computer.

#### Decision

Offer **Copy draft** on the unavailable-session screen whenever Farhelm holds an unsent draft locally. Make other
locally recoverable message text accessible there too, with its delivery status. Keep the current rule excluding prompt
history alone.

#### Why

The desktop checks retained drafts even when no editor exists. Opening an unreachable session mounts no editor, and an
already-open one becomes inert. The unavailable screen takes precedence over the recovery screen that normally offers
Copy.

This is a concrete gap between the exit warning and what Cancel lets me do. Reuse the existing read-only draft and
message-copy controls without enabling sending or reconnecting. Draft text alone is a small change. Covering outstanding
messages and partial answers consistently is a medium one.

Also correct the Settings and Replace documentation at the next docs refresh. It still suggests broader protection than
the app provides.

#### What the user would still run into

Copying local text cannot retrieve an attachment whose only accessible copy is on the unreachable host, or establish
whether the agent received a message. Both require information or access the desktop lacks. The warning should
distinguish those cases.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: B, final answer

#### As the user

I spend several minutes answering an agent's question, switch sessions and lose my connection. Quit warns me about
unfinished work. I cancel, find the session and get an unavailable screen. I'd expect to retrieve my answer just as I
would an ordinary draft.

#### Decision

Show the session title and host in exit warnings whenever known. On the unavailable screen, offer read-only access to
locally retained drafts, partial answers and recoverable messages, including their delivery status where relevant.

#### Why

Identification and Copy draft are small changes. I'm confident both are warranted.

I'm also confident about including other locally recoverable writing. Partial answers can contain substantial work, and
the desktop already retains the form and its answers. Show entered selections as well as typed answers. Preserve the
distinction between unsent and uncertain messages. Keep history-only entries excluded.

This broader recovery work is medium-sized. The existing finding about reading an unavailable chat is a useful place to
coordinate it, but restoring the previous transcript alone wouldn't help someone opening a different session while its
host is offline.

Hidden-session status updates belong to Q3. Website wording can wait for the normal docs refresh.

#### What the user would still run into

An offline host cannot supply missing attachment contents or confirm delivery. Farhelm may have only an ID when it never
received a session title. Neither limitation prevents copying locally retained writing.

#### Doubts

None.

#### What changed

A's narrower proposal would leave partial answers inaccessible precisely when the exit warning tells users to retrieve
them. The queued offline-reading finding doesn't establish that those answers will be covered. I agree with C that they
should be included explicitly.

Option: B Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

I type a draft, press Up, send an older prompt instead, and later restart to update: Farhelm no longer warns me about a
chat that looks empty, while still catching real drafts, minimized answers, pending sends, and active recovery
offers—and Skip session confirmations behaves the same way on Replace.

#### Decision

Leave the rest of the existing-session warning as landed, and leave the remaining website wording updates for the
regular docs refresh.

#### Why

Within the desktop warning boundary the maintainer set, the landed predicates align what triggers Quit and Replace
warnings with what the user sees on returning to the session, without reviving history-only warnings.

One real gap remains outside Q3: while a sidebar status filter (Running, Waiting, Idle) or a host filter is active, if a
non-open session holding queued prompts or an unconfirmed first message crashes (`Error`) or its host reboots
(`Interrupted`), the helm does not push the failure—under a status filter, the failure itself removes the row, and
`drafts::remember_hidden` saves its previous healthy status. Quitting or updating before clearing the filter then
discards the only copy without warning. Fixing this without spamming false warnings on healthy filtered sessions
requires extending the helm's `SessionQuery` so the desktop watches sessions with local recovery copies outside the
filter (like `selected_outside_query` does for the open session). Because that is coordinated proto, helm, and GUI work
for a narrow combination, I recommend stopping here unless the maintainer wants to pay that cost.

#### What the user would still run into

- **Background failure while filtered:** If a non-open session with queued messages or an unconfirmed first message
  crashes or gets interrupted while a status or host filter hides it, Quit and Restart to update will not warn and will
  lose the local copy. Avoidable by extending `SessionQuery` across proto, helm, and GUI to push status updates for
  sessions holding local recovery copies; flagging as `avoidable` because losing typed messages is never small.
- **Website docs drift:** The Settings and Replace docs still use the broader pre-change wording until the next docs
  refresh. Avoidable and small.

#### Doubts

A maintainer who routinely works under a host or status filter could reasonably choose Option B—adding a small
watched-session list to `SessionQuery`—since it closes both this silent-loss gap and Q3's filter-clearing step in one
coordinated change.

Option: A Confidence: unsure Limits: avoidable

### Q4: C, final answer

#### As the user

I leave an unsent draft, a partial answer to an agent's question, or a failed/interrupted message in a remote session,
switch away, and either filter it out or lose the host connection. Quit warns me to cancel and copy my work—yet shows
only an unreadable ID when filtered, or opens a "Session unavailable" screen that locks me out of the text sitting on my
own computer.

#### Decision

Ship two desktop follow-ups beyond Q3's hidden-session status updates:

1. **Readable identification while filtered:** Always show the session's title and host in the quit warning (plus a hint
   to clear filters when hidden).
2. **Offline access to all quit-warned local text:** On the unavailable-session screen, offer read-only Copy for unsent
   drafts, interrupted queued messages, unconfirmed/refused outgoing messages, and partial form answers (with honest
   delivery status), keeping prompt history alone excluded.

Leave outdated website wording for the next docs refresh.

#### Why

Checking `review_feedback_queue/unreachable-host-blocks-reading-chat.md` shows why Member A's narrower draft-only scope
isn't enough: that finding covers reading an already-open chat transcript, whereas cancelling Quit and opening an
offline session mounts no chat view at all (`alone == true` in `session_pane.rs`). Anything Quit tells the user to
cancel and copy must actually be copyable on the unavailable screen.

`first_message` already renders above the overlay (`session_pane.rs:1494`), and `ended_draft` (`direct_agent/view.rs`)
plus `waiting_messages` (`card.rs`) already exist to reuse. Adding small read-only Copy blocks for outbox recovery
entries and partial form answers brings the unavailable screen into full parity with `drafts::unfinished` at
small-to-medium desktop-only cost. Identification is free if Q3 lands, or a tiny local cache when a row leaves the list.

**Confidence breakdown:** Confident on identification, offline **Copy draft**, and offline **interrupted queued
messages** (tiny, existing controls); slightly lower confidence on whether partial answers and in-flight outbox copies
must land in the same pass versus a quick second step, though doing all four together is cleaner and prevents broken
Quit advice.

#### What the user would still run into

- Attachments stored only on an unreachable host cannot be copied offline, and delivery cannot be verified while
  disconnected. Necessary.
- Without Q3, a cached title could lag a remote rename while filtered, and a session never listed before disconnect
  still falls back to its ID. Small.

#### Doubts

The maintainer could prefer landing the tiny reuse of `ended_draft` and `waiting_messages` immediately and handling
partial answers/outbox entries alongside `unreachable-host-blocks-reading-chat.md`, though one unified pass is modest.

#### What changed

Kept Option B (`confident`) and verified `unreachable-host-blocks-reading-chat.md` plus `session_pane.rs`: confirmed
that `first_message` already shows above the unavailable overlay, that un-dimming an open chat won't rescue text when
reopening an offline session, and therefore that partial answers and other locally recoverable messages belong on the
unavailable screen alongside drafts. Added separate confidence for each piece.

Option: B Confidence: confident Limits: small
