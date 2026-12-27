# Follow-ups after saving missed chat messages reliably on the host

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of keep-typed-messages
- Commit: 398e2d8fad79cf03cc71de12d9cae3a0c767234f
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

In chat sessions, messages that an agent missed or may have missed now stay saved on the host machine so you can press
Up to bring their text back after an exit, disconnect, or Restart. Four follow-up questions came out of reviewing these
changes:

1. **Messages possibly missing from Up after two rapid `/clear`s and a crash:** A successful `/clear` starts a new
   conversation and drops the old conversation's unsent messages once Farhelm on the host finishes saving that new
   conversation. A review flagged a possible gap: if you ran `/clear`, accumulated unsent messages, and ran a second
   `/clear` before the host finished saving the first one — and the agent process or host then crashed between the two
   saves — the messages from between those two clears could be missing from Up after Restart. Should Farhelm leave this
   as it is for good, fix it in a small follow-up (tracking each pending `/clear` separately or refusing a second
   `/clear` until the first finishes saving), or put it on the backlog for later?
2. **A clean shutdown of Farhelm's host service during a reconnect or a failed session Delete:** When Farhelm's
   background service on a host shuts down cleanly (for example during a restart or upgrade), it saves unsaved chat
   input before disconnecting. If that clean shutdown happens at the exact moment the service is reconnecting to the
   running agent process, or immediately after a failed attempt to Delete the session (both of which reset the host
   service's state to its last saved snapshot), your typed messages are still saved so you do not lose them, but other
   unsaved actions from that same moment can be dropped: a model or setting change, an unsaved permission answer (or a
   warning that one was not saved), or an unconfirmed withdrawal of a waiting message (so a message you pressed Escape
   to take back can still appear waiting). Should Farhelm keep this behavior as it is, plan a follow-up so clean
   shutdowns also save those non-message warnings, settings, and withdrawals during that collision, or put it on the
   backlog for later?
3. **Desktop app crashing if a broken host contradicts itself about one message:** While you send messages in chat, the
   desktop app tracks each message until the host confirms whether it was saved, refused, or withdrawn. If a buggy or
   broken host contradicts itself — first reporting that a message was refused (putting its text back in your text box),
   later claiming that the exact same message was queued or received, and then reconnecting without a final record of
   whether the agent got it — the desktop app crashes completely, closing every open window and dropping unsaved drafts
   in unrelated healthy sessions (running agents on hosts keep running). Farhelm's existing global policy accepts that a
   malicious or arbitrarily broken host can crash the desktop app rather than adding defensive complexity for impossible
   host states. Should Farhelm leave this crash path alone under that policy, fix the desktop app's inconsistent
   handling in a small follow-up so contradictory reports cannot crash the whole app, or put it on the backlog for
   later?
4. **Anything else needed after these changes:** Beyond items 1 through 3 (and excluding work already lined up to make
   the slash command menu run the exact command you picked instead of guessing from the text box, and later to prepare a
   fresh conversation in the background during `/clear`), does anything else in these changes need a fix, follow-up, or
   decision?

## As the user

1. I run `/clear` in chat to start a fresh conversation. While the new conversation is still opening, I can type a
   normal message to hold for the new conversation, but the app does not let me run a second `/clear` yet because it
   waits for the host to finish saving the first clear before moving me into the new conversation. Even from another
   window, Farhelm refuses to connect another window to the session while that save is still in progress. As a result, I
   cannot actually reach the overlap that the review worried about.
2. I switch the agent's model, answer a permission prompt, or press Escape to take back a waiting message just as two
   rare things happen at once: Farhelm's background service on the host loses its local connection to the running agent
   (or an attempt to Delete the session fails) and also begins a clean shutdown for an update or restart. When it comes
   back, my typed messages are still safe under Up. Farhelm never told me that my withdrawal or setting change
   succeeded, and on screen I see the unchanged model, the waiting permission prompt, or the queued message and repeat
   that single action.
3. I have several chat sessions open across different hosts, with half-typed drafts in two of them. One broken or buggy
   host contradicts itself about a single message — first refusing it so the text returns to my text box, later claiming
   it was accepted, and then reconnecting. I expect trouble or a warning to check that conversation, not for every
   Farhelm window to crash and wipe my unfinished drafts in completely healthy sessions on other hosts.
4. On my laptop I run `/clear` to start a fresh conversation and immediately submit its first instruction while the new
   conversation is opening (so Farhelm holds it to send once the new conversation is ready). My connection drops before
   it goes out. From another window I move on, run `/clear` again, and start a different task. When my laptop
   reconnects, it silently sends that earlier instruction into the later conversation I am working in now, where the
   agent may act on it. Separately, a few help guides still describe the old behavior — saying `/clear` throws away
   waiting messages (whereas `/clear` now refuses while messages are waiting) and Restart drops missed messages — until
   the next documentation update.

## Decision

1. **Messages possibly missing from Up after two rapid `/clear`s and a crash — confident:** Leave this as it is for
   good, with no code change. Checking how Farhelm actually behaves confirmed that a user cannot reach this sequence:
   while the host is still saving a newly opened conversation after `/clear`, it refuses new windows connecting to the
   session and refuses further `/clear` requests, and a second `/clear` cannot reach the agent before the first opening
   is saved. Adding extra tracking or a duplicate refusal was turned down because it would add complexity for an
   unreachable scenario.
   - _Limits:_ None. Farhelm prevents the overlap today, and a completed `/clear` drops the previous conversation's
     Up-arrow list of missed messages by design.
2. **A clean shutdown of Farhelm's host service during a reconnect or a failed session Delete — confident:** Leave the
   behavior as it is. During that collision, Farhelm guarantees that your typed messages are saved while accepting that
   unsaved setting changes, non-message warnings, and unconfirmed withdrawals may be dropped. Adding extra shutdown
   saving for those items was turned down because an ordinary clean shutdown with a healthy connection already saves
   everything, replaying unsaved settings or permission answers onto a conversation reset to an earlier saved state
   would be unsafe, delaying shutdown to re-establish the connection just to save short-lived warnings adds complexity
   for state already visible on screen, and already-scheduled work covers warning an open app whenever any reconnect
   cuts off a setting change or withdrawal.
   - _Limits:_ In that narrow double collision, a setting change or unconfirmed withdrawal may need to be repeated, the
     agent could start on a message whose withdrawal was not yet saved (though Escape stops it), and a warning about an
     unsaved permission answer or setting can be lost if the app is closed (avoidable by carrying pending actions or
     re-connecting during shutdown to save short-lived warnings; small, because two rare events must collide, Farhelm
     never confirmed the withdrawal succeeded, no typed messages are lost, and the screen shows the real state).
3. **Desktop app crashing if a broken host contradicts itself about one message — tentative (recommendation):** Fix this
   in a small follow-up so that once the desktop app has returned a message to your text box, contradictory later
   reports about that same message are handled consistently without crashing the app, keeping other open windows and
   drafts intact and warning you when delivery is uncertain so you can check before sending it again. Leaving the crash
   alone was turned down because most of the desktop app already treats a returned message as finished and only a few
   incoming status updates overwrite it, making the fix tiny and protective against future bugs as new coding agents
   (such as Codex) are added. The recommendation stays tentative for the maintainer to settle because Farhelm's global
   policy explicitly accepts desktop crashes from arbitrarily broken hosts even when avoidable, so a strict reading of
   that policy could still prefer leaving this untouched.
   - _Limits:_ If a host contradicts itself about whether it accepted a message, Farhelm cannot know whether the agent
     actually received it, so you must check the conversation before sending it again (necessary, because the only
     source of delivery truth gave incompatible answers).
4. **Anything else needed after these changes — confident:** Plan a small follow-up to fix a verified bug where a
   message held while `/clear` is opening can be silently sent into a later, unrelated conversation after a disconnect.
   A message typed while `/clear` is opening must go only to the conversation that `/clear` opened; if Farhelm cannot
   establish that destination, it must give the message back with an explanation so you can choose where to send it. The
   preferred fix identifies which `/clear` opened the conversation across reconnects (or, if avoiding changes to how the
   host and desktop app talk to each other until Codex support is built, at least ensures the conversation only moved
   forward by one `/clear` instead of accepting any later conversation). Doing nothing was turned down because silently
   delivering an old instruction into a different conversation risks the agent acting on it and contradicts the
   guarantee that held messages never follow a later `/clear`. Scheduling a separate follow-up for the outdated help
   guides was also turned down because Farhelm's regular documentation update process catches behavior changes
   automatically, and other minor gaps (such as losing the very first message if an agent fails to start on initial
   launch) are already tracked separately.
   - _Limits:_ When the conversation you asked for never opens or has already been replaced, Farhelm returns the held
     message and you must decide where to send it (necessary, because Farhelm cannot safely guess another destination).
     If the follow-up uses the simpler check first rather than identifying each `/clear` across reconnects, a `/clear`
     that fails while disconnected followed by another window's `/clear` could still send the held message to that later
     conversation (avoidable by identifying each `/clear` across reconnects; small if deferred, because single-window
     use does not hit it). Help guides stay briefly out of date until the next documentation update (avoidable by
     editing guides alongside code changes, turned down to match normal workflow; small, because Farhelm is now safer
     than the guides describe).

## Why

1. **Q1 (rapid `/clear` overlap):** No user can hit this sequence, so there is no user harm to fix. In
   `crates/farhelm-supervisor/src/direct_agent/runtime.rs` (`fresh_transcript`),
   `before_clear_list.get_or_insert(prior)` and overwriting `unsaved_opening` look vulnerable only when `Core::apply` is
   read in isolation from `DirectAgentHandle`. In the real runtime, as soon as the agent names a new conversation,
   `on_event` advances `state.install` while `opening_unsaved()` remains true until a checkpoint containing that step is
   saved; during that window `attach()` refuses new viewer attachments and `deliver()` rejects `/clear` from existing
   viewers (`seen != state.install`), while write-ahead `flush` saves the first opening before sending a second
   `session/new`. The test `restart_settings_wait_for_publication_and_a_saved_clear` injects the second clear directly
   inside the runtime rather than through a viewer path.
2. **Q2 (orderly stop during reconnect or failed Delete):** Typed messages are already preserved, and an ordinary clean
   shutdown with a live link saves settings, permission answers, and take-backs too (`needs_stop_checkpoint`). The
   narrowed orderly-stop rule (`R-4TAK1`) applies only when a shutdown collides with a reconnect or failed Delete, where
   `R-650Q4` already rolls back unconfirmed take-backs (which viewers never saw succeed) and drops unsaved non-prompt
   actions. Replaying unsaved permission answers or settings onto a rolled-back state would be unsafe, while delaying
   shutdown to reconnect and checkpoint reconstructed notices adds failure-path machinery for state already visible on
   screen. The queued `plans/queue/chat-reconnect-and-reload-warnings.md` plan covers warning an open app whenever any
   reconnect interrupts a setting change, `/clear`, or take-back, which helps far more often than this double collision.
3. **Q3 (contradictory host reports):** Although `view.rs` calls `put_back_gone` before `outbox.close()` (preventing the
   exact `close()` path named in the brief), members B and C verified a real reachable path on reconnect: in
   `crates/gui/farhelm-gui/src/direct_agent/outbox.rs`, `snapshot`, `close`, `take_back`, `clearing`, `release`, and
   `keep_after_save` all treat `State::Returned(_)` as terminal, while live-update methods (`queued`, `echo`, `listed`,
   `refused`, `retracted`, lines 226–285) silently overwrite `State::Returned(_)`. If a buggy or broken host sends
   `queued` or `echo` after `refused` (leaving `Place::Editor`), a subsequent reconnect `outbox.snapshot` that cannot
   settle that ID hits `unreachable!("possible delivery stays in history")` at `view.rs:9911`, crashing the whole
   desktop process and dropping unsaved drafts in unrelated healthy sessions. Keeping `State::Returned(_)` terminal in
   those methods and replacing the render-path `unreachable!` with an uncertain-delivery warning is ~5 lines that remove
   an internal state-machine inconsistency and protect against future supervisor bugs (such as upcoming
   `direct-agent-codex`), and touches the same file as Q4. The countervailing rule is `CONTRACT/global.md` `R-S4PS3`,
   which accepts desktop crashes from arbitrarily broken hosts "whether or not Farhelm could avoid it" and led the
   landing monitor to remove its earlier guard — hence the tentative recommendation.
4. **Q4 (held-message destination bug and other leftovers):** Member B found and the chair verified a concrete bug in
   `crates/gui/farhelm-gui/src/direct_agent/outbox.rs` (lines 316–322): `Outbox::snapshot` moves a `State::Held` message
   to `State::Ready` whenever `same && conversation > self.conversation && !clearing`. If a client disconnects on
   conversation 3 and reconnects on conversation 5 after another `/clear`, `5 > 3` silently delivers the held message
   into conversation 5 — violating the plan's own guarantee (`a_local_prompt_never_follows_a_second_clear_or_a_restart`,
   whose tests only checked observing conversation 4 and then 5 sequentially). Even tightening `>` to `checked_add(1)`
   still misfires if this viewer's `/clear` failed while disconnected and another viewer later cleared from 3 to 4.
   Members A and B favor giving `/clear` an identity that survives reconnect so the app matches held messages to the
   exact clear that opened the conversation; Member C notes that exact `+ 1` is a trivial GUI-only fix if a protocol and
   checkpoint clear ID waits for a wire bump such as `direct-agent-codex` (given single-UI v1 `R-JF0J0` / `R-B9WN9`).
   Other leftovers need no new follow-up: outdated docs pages are covered by the regular docs-refresh workflow
   (`website/docs-notes.d/README.md`, which reads `CONTRACT/` and the new `releasing/changelog.d/` fragments), and the
   failed-initial-start gap (`review_feedback_queue/undelivered-initial-prompt-lost.md`), take-back discoverability, and
   "agent's host" wording are already tracked.

## Where the members differed

- **Q1:** All three agreed from round 1 with confidence and no limits that no code change is needed after checking that
  the host refuses new attachments and further `/clear` deliveries while `opening_unsaved()` is true. _Chair correction
  to the script's readout:_ the script compared option letters literally and did not treat round 1 as unanimous because
  Member B wrote `Option: other` (closing the finding without changing how Farhelm saves conversations) while A and C
  wrote `Option: A`; the chair treated B's answer as Option A, making Q1 3–0 unanimous and settled without debate.
- **Q2:** In round 1, A and C chose Option A (confident, small limits) while B chose `other` (unsure, avoidable limit),
  proposing to include already-reconstructed warnings about unsaved permission answers and settings in the orderly-stop
  final save while leaving unconfirmed take-backs un-replayed. In round 2, B moved to Option A (confident, small limits)
  after A noted that Farhelm never confirms a take-back until it is saved and C argued that saving reconstructed
  warnings can require finishing a reconnect solely for transient notices while `chat-reconnect-and-reload-warnings`
  already warns an open app. The best argument against Option A is that an agent could still start on a message whose
  take-back was attempted but not yet saved before shutdown, and a closed app can lose a host-side warning about an
  unsaved permission answer.
- **Q3:** In round 1, A chose Option A (confident, citing `R-S4PS3`), B chose Option B (unsure, favoring a graceful
  uncertainty warning), and C chose Option B (confident, pointing to the `State::Returned` inconsistency in
  `outbox.rs`). After round 2 verified the `outbox.rs` overwrite path and its relevance to upcoming `direct-agent-codex`
  work, A moved to Option B (`unsure`), B moved to `confident` on Option B, and C moved from `confident` to `unsure` on
  Option B — giving 3–0 agreement on Option B, but `tentative` overall because A and C remained unsure. The best
  argument against Option B is `R-S4PS3`'s strict rule accepting desktop crashes from broken hosts "whether or not
  Farhelm could avoid it", on which the landing monitor removed its earlier guard.
- **Q4:** In round 1, A and C chose Option A (nothing else needed), while B chose Option B (confident) after finding the
  `Outbox::snapshot` bug (`conversation > self.conversation`) and proposing to track outdated guides as well. In round
  2, A and C verified B's `Outbox::snapshot` bug and moved to Option B (confident), while B agreed with A and C to leave
  outdated guides to the normal docs-refresh workflow, making Option B 3–0 confident. On implementation depth, A and B
  favored identifying which `/clear` opened the conversation across reconnect (handling a failed `/clear` followed by
  another viewer's `/clear`), whereas C noted that exact `+ 1` (`checked_add(1)`) is a trivial GUI-only fix if a
  protocol and checkpoint clear ID waits for Codex's wire bump. The best argument against adding a clear ID immediately
  is avoiding a protocol and checkpoint bump when v1 is single-UI (`R-JF0J0` / `R-B9WN9`).

## Members' answers

### Q1: A, first answer

#### As the user

I can't come up with a realistic situation. I'd have to clear a conversation, have a message fail in the new one, clear
again, and have the agent's host die, all in the moment it takes to save the first clear. I had also just asked twice
for a clean slate. If it happened, I doubt I'd notice.

#### Decision

Leave this as it is for good. Up keeps bringing back missed messages in every situation a person can reach.

#### Why

The brief makes this look more reachable than it is. The host's bookkeeping does have the flaw it describes. But after
`/clear`, the app refuses another `/clear` until the host says the first one is settled, and the host says nothing until
it has saved. A second window can't get around this: only one viewer is attached at a time, and new attachments are
refused during that same moment. I found no other sender of `/clear`.

Messages typed meanwhile are held in the app, not on the host, so they aren't the ones at risk. A successful second
`/clear` would also have dropped the affected messages by design.

Refusing the second clear on the host would be a small change, but it would guard a sequence the app already prevents.
Tracking each clear separately would add states for no benefit.

#### What the user would still run into

None. Farhelm's own app can't produce the sequence.

#### Doubts

I read the code and ran nothing. If something other than the chat view could ever send `/clear`, the host should refuse
a second one until the first is saved.

Option: A Confidence: confident Limits: none

### Q1: B, first answer

#### As the user

I clear a conversation, send a follow-up, then decide to start fresh again. If the second clear succeeds, I expect that
follow-up to disappear. If Restart brings me back to the conversation I was leaving, I expect its undelivered messages
to be there too.

#### Decision

Keep that behavior. I would close this finding without changing how Farhelm saves conversations.

#### Why

I couldn't establish the sequence the brief describes. There are two independent reasons it shouldn't happen.

When the agent names a new conversation, the host immediately invalidates input from the old view. It refuses new
attachments until the opening is saved. There is no intervening viewer from which to issue another successful `/clear`.

Even bypassing that restriction, starting a second clear and **opening** its conversation are different events. The
second request must itself be saved before it reaches the agent. That save includes the first opening and releases its
backup before the second answer can arrive.

The test `restart_settings_wait_for_publication_and_a_saved_clear` starts a second clear directly inside the runtime. It
doesn't establish that two openings can overlap their saves.

The maintainer's ruling about lost messages matters here. I'd fix a demonstrated loss, however unusual, but I wouldn't
introduce another bookkeeping mechanism for this sequence.

#### What the user would still run into

None from the alleged overlap. A successful clear deliberately removes the preceding conversation's recovery history.

#### Doubts

A future agent integration that can open a conversation without first saving its request would need this reasoning
revisited.

Option: other Confidence: confident Limits: none

### Q1: C, first answer

#### As the user

I run `/clear` in chat to start a fresh conversation. If I immediately try to run `/clear` again before the host
finishes saving the first clear, the app will not even accept a second `/clear` yet because it waits for the first clear
to finish saving before reattaching me to the new conversation. I cannot get into a state where two clears and new
unsent messages all pile up inside one unsaved window.

#### Decision

Leave this as it is for good; no follow-up is needed because Farhelm already prevents a second `/clear` from running
while an earlier clear's save is still pending.

#### Why

A user cannot actually hit the scenario in the brief, so there is no user harm to fix. Checking the code shows that as
soon as the agent names the new conversation (`fresh_transcript` in `runtime.rs`), `on_event` advances `state.install`
under the state lock while `unsaved_opening` stays set until the host accepts a checkpoint holding that step. While
`opening_unsaved()` is true, `attach()` refuses new viewer attachments and `deliver()` refuses any existing viewer's
`/clear` (`seen != state.install`). The only non-viewer input path (`service/core.rs`) sends prompts, never `/clear`.
Furthermore, write-ahead delivery (`flush`) never sends a second `session/new` to the agent before checkpointing the
first opening. The `before_clear_list.get_or_insert(prior)` line only looks vulnerable when `Core::apply` is read in
isolation from `DirectAgentHandle`.

#### What the user would still run into

None.

#### Doubts

If a future feature ever exposes a non-viewer `/clear` path that bypasses `CoreInstall` and `attach()`, `Core::on_input`
would need to refuse `/clear` while `opening_unsaved()` is true; nothing does today.

Option: A Confidence: confident Limits: none

### Q2: A, first answer

#### As the user

I switch the model or press Escape to take back a waiting message, just as the connection to the agent hiccups and
Farhelm on that host restarts for an update. Afterwards the old model is showing, or my message is still waiting. I'd be
mildly puzzled and do it again. Losing a long message would upset me, and that doesn't happen.

#### Decision

Leave it as landed. A stop at that moment saves your messages, and a setting change or take-back may have to be
repeated.

#### Why

It takes two uncommon events at once, and the result is visible and quick to redo. The brief overstates one part: the
host never confirms a take-back until it is saved, so nobody is told that a message was withdrawn when it wasn't.

The part worth fixing is the silence, and that work is already queued. The plan `chat-reconnect-and-reload-warnings`
makes the open app say, after a reconnect, that a setting change may not have gone through or that a message is still
waiting. That fits better than more saving during shutdown, because it covers every kind of cut-off.

#### What the user would still run into

- A setting change or take-back may need repeating. Nothing fundamental requires this. Removing it would mean carrying
  those changes through a reconnect during shutdown. A typical user would hardly ever meet it.
- The agent could start on a message you had tried to take back. This is equally rare, and Escape stops it.
- A warning about an unsaved permission answer can be lost. If the answer never arrived, the agent should still be
  waiting for it.

#### Doubts

If the queued plan were dropped, these losses would stay silent, and I'd want that part reconsidered.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I switch models or press Escape on a waiting message just as Farhelm on that host loses touch with the agent and then
restarts for an update. Afterwards the old model is showing, or the message is still waiting. Farhelm never told me
either had worked, so I'm mildly puzzled and do it again.

#### Decision

Leave it as landed. Your messages are saved, and a setting change or take-back caught in that moment may need repeating.

#### Why

B is right that saving the extra warnings is a small change. But it would lengthen a shutdown to preserve a notice about
something already on screen: the old setting, the unanswered permission request or the waiting message.

The queued plan `chat-reconnect-and-reload-warnings` tells the open app about cut-off setting changes and take-backs
after any reconnect. That covers many more cases than this collision.

#### What the user would still run into

- A setting change or take-back may need repeating. This is avoidable by carrying it through the interrupted shutdown,
  but it takes two uncommon events at the same moment.
- The agent could act on a message you tried to withdraw. This is avoidable at a higher cost, by keeping and reapplying
  the exact withdrawal. It is small because the withdrawal must be caught before a normally brief save, and Farhelm
  never says that it worked.
- With the app closed, a warning can be lost entirely. The session still shows the real state.

#### Doubts

If the queued plan were dropped, I'd want B's change.

#### What changed

My position didn't. B's strongest point is that the agent might act on a withdrawn message. But B's own proposal leaves
that case open too, so it isn't a reason to prefer that proposal.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I press Escape to withdraw a message telling the agent to make a change. Farhelm reconnects during an update. I want to
know whether that message is still waiting or has already gone through. If I changed the model or answered a permission
request, I also want to know when Farhelm cannot confirm the result.

#### Decision

Preserve warnings about interrupted actions through an orderly shutdown. Keep the existing rule that an unconfirmed
take-back can fail, and tell me what happened to the message when Farhelm reconnects. Never automatically repeat a
permission answer or setting change.

#### Why

The brief overstates what the user saw. Farhelm withholds the queue removal and the returned message until the host
saves the take-back. A confirmed withdrawal isn't being undone.

The host can already reconstruct warnings about unsaved answers and settings after a reconnect or failed Delete. The
orderly-stop check overlooks those warnings when there is no other reason to save. Include them in the final save.

The pending `chat-reconnect-and-reload-warnings` plan already covers interrupted take-backs and settings in the app.
Coordinate with it. Replaying actions over a restored conversation would introduce a much harder problem, particularly
for permissions.

#### What the user would still run into

An unconfirmed withdrawal can leave a message waiting or allow it to run. Preserving an accepted but unsaved withdrawal
would require retaining and reconciling that exact removal across recovery. The combination of an interrupted save and
shutdown makes this uncommon, but the agent could act on consequential instructions.

An unreachable host can also prevent the final save.

#### Doubts

Whether preventing that last withdrawal failure warrants the additional recovery machinery deserves a maintainer
decision.

Option: other Confidence: unsure Limits: avoidable

### Q2: B, final answer

#### As the user

I press Escape to withdraw a waiting instruction just as Farhelm reconnects and the host service restarts. When the
session comes back, the instruction is still waiting or the agent has started on it. I want to know which happened. If I
changed the model, I'd check the setting and change it again if necessary.

#### Decision

Leave the shutdown behavior as landed. Keep the planned warnings about interrupted actions, and never automatically
repeat an unconfirmed action.

#### Why

Farhelm never shows a successful withdrawal until the host has saved it. That distinction matters. An interrupted
request can fail, but a message I saw come back into the editor cannot subsequently run because of this rollback.

The pending `chat-reconnect-and-reload-warnings` plan addresses the ordinary problem of finding out what happened after
reconnecting. Saving additional warnings during shutdown would help only when an unsaved action coincides with a broken
connection or failed Delete and an orderly stop.

For permission answers, an unanswered request that remains valid should still be visible. Repeating an answer
automatically would be unsafe.

#### What the user would still run into

A setting or withdrawal may need repeating. An agent could act before the user gets another chance to withdraw a
message. A permission warning could disappear. Avoiding these would require carrying pending actions and warnings
through recovery during shutdown.

This is small because the shutdown must coincide with an already interrupted operation, and the user never received
confirmation that the withdrawal succeeded.

#### Doubts

I'd reconsider if the planned reconnect warnings were dropped.

#### What changed

C persuaded me that saving a reconstructed warning can require completing a reconnect solely for that warning. A's
distinction between attempted and confirmed withdrawals also changed my assessment of the remaining risk.

Option: A Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I change an agent's model, answer a permission prompt, or press Escape to take back a waiting message, and in that same
fraction of a second two rare things happen together: the host service loses its local link to the agent (or a Delete
fails) _and_ the host service begins a clean shutdown for an upgrade or restart. When it comes back, my typed messages
are still safe under Up. My model change or permission answer did not apply (and I may not see a warning saying so), or
the message I tried to take back—which I never saw leave the queue—is still waiting. I see the unchanged model, the
waiting permission prompt, or the queued message right on screen and redo that single action.

#### Decision

Keep the behavior and narrowed orderly-stop rule as landed: preserve typed messages during a shutdown that collides with
a reconnect or failed Delete, without trying to save transient non-message warnings or unconfirmed take-backs in that
race.

#### Why

Typed work is already protected. During an ordinary clean shutdown with a live link, Farhelm saves everything—messages,
settings, permission answers, and take-backs (`needs_stop_checkpoint`). The narrowed rule (`R-4TAK1`) applies only when
a shutdown hits during an already-broken local link or right after a failed Delete. By then, the reconnect or rollback
has already dropped any unsaved setting change or unconfirmed take-back (which viewers never saw succeed, per
`R-650Q4`). Saving the setting or take-back would mean replaying unsaved inputs onto a rolled-back state, which risks
applying stale actions; saving only the warning notice would hold up shutdown purely to persist a notice for state the
UI already shows.

#### What the user would still run into

In that narrow double-race, a warning about an unsaved setting change, permission answer, or `/clear` can be dropped,
and an unconfirmed take-back can remain waiting. Removing this is avoidable—reconnecting during shutdown to checkpoint
notices, or replaying unsaved inputs—but no typed work is lost, the double-race is genuinely rare, and the screen
reflects the real state.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I switch the agent's model, answer a permission prompt, or press Escape to take back a waiting message just as two rare
things happen together: the host service loses its local link to the agent (or a Delete fails) and also starts a clean
shutdown for an upgrade or restart. When it returns, my typed messages are still safe under Up. My setting change or
permission answer did not apply, or the message I tried to take back—which I never saw leave the queue—is still waiting.
If the app was open, it tells me that action was cut off; otherwise I see the unchanged setting, waiting permission
prompt, or queued message on screen and redo it.

#### Decision

Leave the behavior and narrowed orderly-stop rule as landed: preserve typed messages when a clean shutdown collides with
a reconnect or failed Delete, without adding extra shutdown saving for transient warnings or unconfirmed take-backs.

#### Why

Typed messages are already saved, and an ordinary clean shutdown with a live link saves settings, permission answers,
and take-backs too (`needs_stop_checkpoint`). The narrowed rule (`R-4TAK1`) applies only when a shutdown collides with
an already-broken local link or a failed Delete, where `R-650Q4` already undoes unconfirmed take-backs (which viewers
never saw succeed) and drops unsaved non-prompt actions. Member B rightly notes that the host already reconstructs
warnings for unsaved settings/answers during reconnect, so saving them would be smaller than replaying inputs. Even so,
keeping shutdown waiting on extra reconnect/checkpoint cycles purely for transient notices adds failure-path machinery
for a rare double-race where the screen already shows the true state—and the queued `chat-reconnect-and-reload-warnings`
plan already notifies an open app whenever any reconnect cuts off a setting, `/clear`, or take-back.

#### What the user would still run into

In that narrow double-race, a host-side warning about an unsaved setting change, permission answer, or `/clear` can be
dropped, and an unconfirmed take-back can remain waiting (and could run if the agent finishes its turn first). Avoiding
this would take reconnecting during shutdown for transient notices or replaying unsaved withdrawals across rollback; no
typed work is lost, the collision is genuinely rare, and `chat-reconnect-and-reload-warnings` covers the open app.

#### Doubts

None.

#### What changed

Held Option A. Member A's pointer to `chat-reconnect-and-reload-warnings` (verified in
`plans/queue/chat-reconnect-and-reload-warnings.md`) further weakens the case for extra shutdown saving, and Member B's
best argument—persisting already-reconstructed warnings during reconnect—still does not justify holding up shutdown for
transient notices in a double-race where the UI reflects the actual state.

Option: A Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I can't describe a realistic situation. The host would have to refuse my message, then claim it had accepted that same
message, and then close. If the app did crash, I'd be annoyed and could lose a half-typed draft, but my agents would
keep running on their hosts.

#### Decision

Leave it. Farhelm doesn't add handling for a host that contradicts itself.

#### Why

I looked for an ordinary route to this crash, since that would change my answer, and found none:

- The host refuses a message only when it has accepted nothing, and the app never sends the same message again under the
  same identity.
- After a reconnect, the old connection can no longer deliver a late message, so one returned to the text box can't
  later turn out to be accepted.

The maintainer's rule covers this directly: a broken host may crash the app, no complexity is added against it, and this
holds "whether or not Farhelm could avoid it". The landing added a guard and removed it for that reason. The council's
decision on containing failures dealt with slow or failing hosts in ordinary use, which is different.

The brief says a fix would keep other sessions running. They keep running anyway, because only the app closes.

#### What the user would still run into

None with a working host. With a badly broken one, the app could close and lose unsent drafts, which the existing rule
accepts.

#### Doubts

The guard would be only a few lines, so a sensible person might add it in case a future Farhelm bug sends contradictory
answers. If a crash report ever shows this, it should be fixed as an ordinary bug.

Option: A Confidence: confident Limits: none

### Q3: A, final answer

#### As the user

I wouldn't expect to see this with a working host. But if one session's host misreported a message, I'd expect trouble
in that session. I wouldn't expect every Farhelm window to close and take my half-typed drafts with it.

#### Decision

Fix it in a small follow-up. Once Farhelm has given a message back, contradictory news about it must not crash the app.

#### Why

The fix makes one inconsistent piece of bookkeeping consistent. Some parts of the app already treat a returned message
as settled, while others overwrite that. It needs no new tracking and no special handling of hostile hosts.

The timing matters too. The Codex work will add new ways for a message to be refused and handed back through this same
code. A mistake there would be Farhelm's own bug, and closing the whole app is a harsh result.

The follow-up I now support in Q4 changes the same file, so doing both together costs little.

#### What the user would still run into

If the host contradicts itself, Farhelm can't know whether the agent got the message. You would have to check before
resending. This is necessary, because the only source of that fact is unreliable.

#### Doubts

The maintainer's rule accepts such crashes "whether or not Farhelm could avoid it", and the landing removed a guard for
that reason. I read this fix as a correction rather than a defense, but the maintainer could fairly disagree. I still
know of no way for a working host to trigger the crash.

#### What changed

I had treated this only as protection against a broken host. C's point that the app's own handling is inconsistent, and
that Codex will build on it, changed my mind.

Option: B Confidence: unsure Limits: necessary

### Q3: B, first answer

#### As the user

I wouldn't expect a working host to reject a message and then say it accepted it. If that happened, I'd want to keep my
drafts and other sessions open and see a warning before sending the same instruction twice.

#### Decision

Handle contradictory delivery reports without crashing the desktop. Preserve the text, say delivery is uncertain, and
leave other sessions alone.

#### Why

The exact crash sequence in the brief misses a step. In `view.rs`, the app calls `put_back_gone` before
`outbox.close()`. That removes the editor entry the alleged crash requires.

There is another way to reach the same assumption. A contradictory queue update can change the state of an editor entry.
A subsequent reconnect whose record cannot settle that ID can classify it as possibly delivered while its editor
placement remains. The warning renderer still considers that combination impossible.

The global policy explicitly accepts crashes caused by arbitrarily broken hosts. I would make a narrow exception here.
Replacing the impossible-case panic with an honest warning requires no new tracking mechanism or attempt to reconstruct
what a broken host really did. Ignoring the later acceptance could encourage a duplicate send.

#### What the user would still run into

Farhelm cannot determine whether the agent received the message when its source of delivery information contradicts
itself. The user must check before resending. That uncertainty is necessary.

#### Doubts

The existing policy deliberately rejects extra complexity even for preventable crashes. I favor the small fallback, but
leaving this alone is defensible given that a working host cannot produce the contradiction.

Option: B Confidence: unsure Limits: necessary

### Q3: B, final answer

#### As the user

I have several chats open, with unfinished drafts in two of them. One host gives conflicting reports about a message. I
want Farhelm to keep my work intact and tell me to check that conversation before sending the instruction again.

#### Decision

Fix the inconsistent handling of returned messages. A conflicting report must never crash the desktop or cause Farhelm
to send the message again.

#### Why

The original crash sequence is prevented by the cleanup before closing the outbox. The reconnect sequence identified in
the first round remains possible with contradictory reports.

C identified the more important point. The outbox already treats a returned message as settled when processing a
snapshot, closing, or acknowledging a save. Several live updates silently undo that settlement. Applying one consistent
rule simplifies reasoning about every subsequent operation.

I would preserve the returned text and use a truthful uncertainty warning if conflicting evidence reaches the display.

The global policy accepts desktop denial of service by arbitrarily broken hosts. I would retain that policy. This
particular correction is worthwhile because it removes an inconsistency in Farhelm's own handling of messages without
requiring a general defense against broken hosts.

#### What the user would still run into

A host giving incompatible answers cannot establish whether the agent received the instruction. The user may need to
inspect the conversation before sending it again. That uncertainty is necessary.

#### Doubts

None about correcting the inconsistent transitions. I would avoid expanding this into a broader validation project.

#### What changed

A correctly points out that the agents themselves survive a desktop crash. Unfinished local work can still disappear.
C's explanation of the existing settlement rule convinced me that the correction is simpler and more general than the
defensive fallback I initially considered.

Option: B Confidence: confident Limits: necessary

### Q3: C, first answer

#### As the user

I have several agent sessions open in Farhelm across different hosts. On one host, a glitchy or broken agent service
contradicts itself about a single message—first refusing it so it returns to my text box, then later claiming it was
queued or received, and then reconnecting. Because of that one misbehaving host, the entire Farhelm desktop app crashes,
closing all my open windows and wiping any unsaved drafts or local messages I had in completely healthy sessions on
other hosts. One broken session should never take down the whole app.

#### Decision

Fix this in a small follow-up so once the desktop app has returned a message to the user, it ignores contradictory later
updates for that same message instead of crashing the app.

#### Why

Crashing the whole desktop app loses unsaved drafts and local messages across unrelated healthy hosts, and this is not
only about hostile hosts—a bug in a future supervisor driver (such as upcoming Codex support) or a version mismatch
could trigger the same panic. Checking the code shows that while `put_back_gone` avoids the crash on `outbox.close()`,
the exact same `unreachable!` panic (`view.rs:9911`) is still reachable on reconnect via `outbox.snapshot` after a
refused prompt with `Place::Editor` is overwritten by `outbox.queued` or `outbox.echo`. The cause is a state-machine
inconsistency inside `outbox.rs`: `snapshot`, `close`, `take_back`, `clearing`, `release`, and `keep_after_save` all
treat `State::Returned` as terminal, while `queued`, `echo`, `listed`, `refused`, and `retracted` silently overwrite it.
Keeping `Returned` terminal there (and replacing the render-path `unreachable!`) is ~5 lines that _reduce_ inconsistency
rather than adding DoS defense complexity against `R-S4PS3`.

#### What the user would still run into

None.

#### Doubts

The maintainer could still prefer Option A under a strict reading of `R-S4PS3` to avoid even a tiny follow-up PR for a
state a working host should never emit.

Option: B Confidence: confident Limits: none

### Q3: C, final answer

#### As the user

I have several agent sessions open across different hosts. One broken or buggy host contradicts itself about a single
message—first refusing it so it returns to my text box, later claiming it was queued or received, and then reconnecting.
Because of that one misbehaving host, the entire Farhelm desktop app crashes, closing all my windows and losing any
unsaved drafts or local messages in healthy sessions on other hosts.

#### Decision

Fix this in a small follow-up so the desktop app handles contradictory host reports without crashing, keeping other open
windows and drafts alive and warning the user when delivery is uncertain.

#### Why

Crashing the whole app drops unsaved drafts across unrelated healthy hosts, and this is not only about hostile hosts—a
bug in a future supervisor driver (such as upcoming Codex support) could trigger the same panic. Both Member B and I
verified that while `put_back_gone` shields `outbox.close()`, `queued` and `echo` still overwrite a `State::Returned`
entry that has `Place::Editor`, so a subsequent reconnect `outbox.snapshot` hits
`unreachable!("possible delivery stays in history")` (`view.rs:9911`). Keeping `State::Returned` terminal in
`queued`/`echo`/`listed`/`refused`/`retracted`—matching `snapshot`, `close`, `take_back`, `clearing`, `release`, and
`keep_after_save`—plus replacing the render-path `unreachable!` with an uncertain-delivery fallback is ~5 lines that
_remove_ an internal state-machine inconsistency rather than adding anti-DoS architecture.

#### What the user would still run into

If a broken host contradicts itself about whether it accepted a message, Farhelm cannot know whether the agent actually
received it; the user has to check the conversation before resending. That uncertainty is fundamental when the sole
authority contradicts itself.

#### Doubts

Member A's reading of `R-S4PS3` ("whether or not Farhelm could avoid it") is strong, and the landing monitor removed a
guard on that exact basis; the maintainer could reasonably prefer Option A rather than spending even a tiny PR on a
state a working host should never emit.

#### What changed

Held Option B, moved `Confidence` from `confident` to `unsure`, and moved `Limits` from `none` to `necessary`. Member
A's strict `R-S4PS3` argument is genuinely defensible—a sensible person could easily go the other way, so a person
should settle whether `R-S4PS3` bars a 5-line internal invariant fix. Member B also rightly noted that even without
crashing, contradictory host reports leave delivery inherently uncertain.

Option: B Confidence: unsure Limits: necessary

### Q4: A, first answer

#### As the user

My agent dies, I restart it, press Up, and my messages are there. Uncertain ones are marked, and I'm told how many files
to add again. That is what I wanted. If I look in the guide, it still says that `/clear` throws away waiting messages
and that Restart drops them, which would mislead me until the guide is updated.

#### Decision

Nothing else needs to happen because of this work. The remaining gaps are already recorded or belong to the normal
documentation refresh.

#### Why

I checked each leftover in the report:

- **Outdated guides:** the report says that nothing tracks this. But a docs refresh reads every change since the last
  one and checks every page against it, so it should find these passages.
- **A first message lost when an agent never starts:** still open in the review queue, with this case described.
- **Nothing on screen says a waiting message can be taken back:** also still in the queue.
- **"Agent's host" wording:** already a to-do.
- **The unreliable test found during landing:** recorded.
- **Drafts lost when the app closes:** the maintainer was offered this separately and didn't choose it.

#### What the user would still run into

- The guide is wrong until the next refresh. This is avoidable, but small: the app's behavior is safer than the guide
  says, so nobody loses a message by believing it.
- The first-message loss remains, but it is older than this work and is tracked separately.

#### Doubts

I read the report, the rules and the central code, not every line of the six changes. If a release is close, the docs
refresh should come before it.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

On my laptop I run `/clear` and type the first instruction for the new conversation. The connection drops before it goes
out. I move to my desktop, clear the session there and start something else. When the laptop wakes, it sends that old
instruction into the work I'm doing now. I'd be alarmed, because the agent may act on it.

#### Decision

Fix this. A message typed during `/clear` goes only to the conversation that this `/clear` opened. If Farhelm can't
tell, it gives the message back.

#### Why

I checked the code, and B is right. After a reconnect, the app accepts any later conversation as the intended one. The
written rule says to give messages back if the conversation "changes again", so skipping over a conversation breaks its
intent.

It is worse than the example with two later clears. If the laptop's `/clear` never arrived, a single clear on the
desktop is enough. Checking for exactly one step forward would miss that, so the fix should identify which clear opened
the conversation.

This is rare, since it needs a second window and a badly timed disconnect. But Farhelm would silently send an
instruction to the wrong place, and the fix is modest.

The follow-up should cover only this bug. The guides don't need separate tracking, because the documentation refresh
reads every change and checks every page.

#### What the user would still run into

- You sometimes have to resend a returned message yourself. This is necessary when its conversation never opened or is
  already gone.
- The guides stay outdated until the next refresh. This is avoidable but small, since they describe Farhelm as less safe
  than it is.

#### Doubts

Identifying the clear probably changes what the app and host tell each other. I haven't estimated that closely.

#### What changed

I missed this bug in my first answer. B found it, and the code and the written rule both support B.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I start a fresh conversation and immediately type its first instruction. My laptop loses its connection to the session.
From another window I start over again, this time for a different task. When the laptop reconnects, I don't want the
earlier instruction silently sent into that later conversation.

I'd also be annoyed to learn that I retyped a long message because the Restart guide never told me Up could recover it.

#### Decision

Send a held message only to the conversation it was intended for. Give it back when Farhelm cannot establish that
destination. Track a correction to the chat and Restart guides as well.

#### Why

`Outbox::snapshot` releases a held message when the conversation number is **any higher number** in the same run. It
correctly rejects a second switch once it has already observed the first. But if the first reconnect skips straight from
conversation three to five, it sends the message to five.

The existing tests cover seeing four and subsequently five. They miss going straight to five. This requires no
overlapping saves or broken host.

Checking for exactly one increment closes that example. A failed clear followed by another viewer's successful clear can
also produce one increment. Give the clear an identity that survives reconnect so Farhelm can distinguish those cases.

I also confirmed that the Antigravity and session guides still describe discarding queued messages, and the Restart and
survival guides omit recovery through Up.

#### What the user would still run into

If a requested conversation never opens or has already been replaced, the user must decide where to send the returned
message. Farhelm cannot choose that safely.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q4: B, final answer

#### As the user

I start a fresh conversation and immediately type its first instruction. My laptop disconnects. In another window I
finish with that conversation and start a different task. When my laptop reconnects, I don't want its old instruction
sent into the conversation I'm using now.

#### Decision

Deliver a held message only to the conversation it was written for. Return it with an explanation whenever Farhelm
cannot establish that destination. Leave the outdated guides to the normal documentation refresh.

#### Why

The app currently treats any increase in the conversation number as evidence that the intended conversation opened.
Missing two completed clears sends the instruction into the wrong conversation.

Checking for exactly one increment would catch that example. It would still fail when the original clear failed and
another viewer subsequently opened a conversation. The host should identify which clear opened the conversation so the
app can match it to the held messages.

This also explains why the existing tests missed the problem. They cover observing one new conversation and then
another, whereas the reconnect can skip the intermediate observation entirely.

The guides should describe recovery through Up, taking messages back with Escape and the current behavior of `/clear`.
The ordinary refresh already has the inputs needed to find those changes.

#### What the user would still run into

When the intended conversation never opened or has been replaced, the user must choose where to send the returned
instruction. Only the user knows the appropriate destination.

The guides remain misleading until refreshed. Updating them immediately would remove that temporary discrepancy.

#### Doubts

None.

#### What changed

I retain the delivery finding. A and C persuaded me that a separate documentation tracking item would duplicate the
existing refresh process. The correction should happen through that process.

Option: B Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

After an agent exits, disconnects, or restarts, I can press Up to recover every message the host saved that the agent
missed or might have missed, even after switching sessions or closing the app. Messages I type while `/clear` opens go
to the new conversation or come back cleanly, Escape takes back a message still on its way, and drafts I set aside
survive switching sessions. I still see older guidance on a few documentation pages until the next docs update, and if
an agent fails on its very first launch I still have no text box to press Up in.

#### Decision

Nothing else needs to happen for this plan beyond Q1–Q3.

#### Why

The landed stack delivers the core goal and removes all eleven old message-fate-guessing mechanisms from the chat view,
replacing them with one host record and one app outbox covered by the seeded property test (`one_prompt_has_one_fate`).
The remaining leftovers do not warrant extra follow-ups here:

- The four out-of-date docs pages are handled by Farhelm's standard docs-refresh workflow, which reads the updated
  `CONTRACT/` rules and the four new `releasing/changelog.d/` fragments directly.
- The supervisor test including `outbox.rs` via `#[path]` (`runtime/tests.rs`) is test-only, documented, passes layering
  checks, and fails to compile immediately if moved.
- Losing the first prompt when a session's very first start fails (with no editor or Restart), take-back
  discoverability, and "agent's host" wording are already tracked in `review_feedback_queue/`.
- Losing purely local drafts or messages held during `/clear` when closing the app was already decided by the
  maintainer.

#### What the user would still run into

- Documentation pages briefly lag the new chat and Restart behavior until the next scheduled docs refresh (avoidable by
  editing docs in code PRs, but small and intentionally separated by repo workflow).
- A failed very-first agent start still leaves no editor for Up (already queued in
  `review_feedback_queue/undelivered-initial-prompt-lost.md`, small to leave to ordinary triage here).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I run `/clear` to start a fresh conversation and immediately type its first instruction while it opens. My connection
drops or another window takes over, and another `/clear` starts a different conversation before I reconnect. When my
window reconnects, Farhelm should give my held instruction back so I can decide where it belongs—never silently send it
into a different conversation I never meant it for.

#### Decision

Plan a small follow-up to tighten `Outbox::snapshot` so a message held during `/clear` is only released into the
intended conversation and otherwise returned to the user. Do not add a separate follow-up for the outdated documentation
pages.

#### Why

Member B found a real, verified bug in `outbox.rs:316–322`: `State::Held` releases whenever
`same && conversation > self.conversation && !clearing`. If a client disconnects on conversation 3 and reconnects on
conversation 5 (after another `/clear`), `5 > 3` silently sends the held message into conversation 5—contrary to the
plan's own goal (`a_local_prompt_never_follows_a_second_clear_or_a_restart`). Tightening `>` to exact `+ 1`
(`checked_add(1)`) is a trivial GUI-only fix (easily paired with Q3 if approved). Fully ruling out a failed clear
followed by another viewer clearing `3 -> 4` would require a clear ID across protocol and checkpoint; because v1 is
single-UI (`R-JF0J0`) and treats multiple concurrent helms as a non-goal (`R-B9WN9`), that heavier wire/checkpoint
change should only be considered if piggybacked on an upcoming bump such as Codex.

I disagree with Member B on tracking the outdated guides here: `website/docs-notes.d/README.md` explicitly delegates
guide updates to the dedicated docs-refresh workflow, which reads the updated `CONTRACT/` rules and four new
`releasing/changelog.d/` fragments automatically.

#### What the user would still run into

- With exact `+ 1` alone (without a wire clear ID), if this viewer's `/clear` fails while disconnected and a second
  viewer runs a separate `/clear` (`3 -> 4`) before reconnect, the held message would still go to conversation 4.
  Avoiding that takes a protocol and checkpoint clear ID; it is small because v1 enforces one UI per helm and does not
  target multi-writer sharing.
- Guides stay briefly out of date until the next docs refresh (small; standard repo workflow), and a failed first launch
  still has no editor for Up (already queued in `review_feedback_queue/`).

#### Doubts

If the maintainer wants multi-viewer `/clear` provenance guaranteed immediately rather than relying on exact `+ 1` plus
single-UI v1, the follow-up should add a clear ID to `NewConversation`, the snapshot, and the checkpoint.

#### What changed

Changed from Option A to Option B. Member B's verified code finding in `outbox.rs:317`
(`conversation > self.conversation`) is a genuine bug I missed in Round 1 where a held prompt can be auto-sent into a
later conversation; I scoped Option B to that `Outbox` fix and kept docs out of scope for the reason Member A and I
gave.

Option: B Confidence: confident Limits: small
