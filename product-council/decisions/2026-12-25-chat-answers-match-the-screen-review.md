# Follow-ups after making chat actions match what is on screen

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of chat-answers-match-the-screen
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent chat-view changes make `/clear` refuse to run until the connected conversation has appeared on screen, stop an
older view of a chat from answering a new permission request after a reconnect, make pressing Up in an empty message box
skip file-only messages (instead of trapping arrow-key navigation in message history when moving to waiting permission
buttons), scroll cut-off permission buttons into view before activating them, and withhold Allow on older sessions that
may have lost part of their earlier output. Reviewing what landed raised five follow-up questions:

1. **Silent failure when a reconnect cuts off a stop, setting change, or `/clear`:** Right as you press Escape to stop
   an agent, change a model or effort setting, or run `/clear`, your connection can drop or Farhelm can reattach to the
   agent behind the scenes. When that happens, the chat refreshes to its current state and your action can silently do
   nothing—even though a refused chat message returns as unsent and a failed question-form answer tells you it did not
   arrive. Should Farhelm leave this silent, try to send the "refused" notice before disconnecting, make sure those
   notices survive a reconnect, or have the app itself warn you after any reconnect?
2. **Agent question form buttons partly cut off in narrow windows:** Permission buttons in the chat view now refuse
   clicks and key presses when partly cut off outside the window, scrolling the pane sideways into view on a first key
   press. Agent question forms (structured questions an agent shows in place of the message box) do not have this check,
   so in a narrow window with a wide sidebar, buttons such as Submit, Decline, or Cancel question can still activate
   while partly off-screen. Should Farhelm leave question forms as they are, add a standalone visibility check, share
   the visibility check and sideways scroll with permission buttons in upcoming work, or fix the narrow-window layout by
   narrowing the sidebar so the whole session fits?
3. **Allow offered on waiting permission requests carried through `v0.48.0-rc.12`:** When you update Farhelm without
   restarting a running agent, Farhelm saves the session's state and reloads it in the new version. If an older Farhelm
   version dropped some of the agent's earlier output, the saved details for a waiting permission request could be
   incomplete or outdated, so Farhelm now withholds Allow when reloading older saved sessions. The review asked about a
   session that lost output on an earlier release, stayed running across an update to `v0.48.0-rc.12` (which re-saved
   the session in an intermediate format without recording that earlier loss), and still held a waiting permission
   request: could it still offer Allow with outdated details, and should Farhelm leave that gap or scan saved
   conversation history for past lost-output notices?
4. **`/clear` running when a wide sidebar leaves only a narrow strip of the chat visible:** `/clear` (whether typed or
   clicked from the command menu) now refuses to run until the connected conversation has been shown uncovered on
   screen, without the Reconnecting card over it. However, it still counts the conversation as seen when a very wide
   sidebar leaves only a thin strip of the chat area inside the window. Should Farhelm leave `/clear`'s check as it is,
   require a wider or full view of the conversation pane before `/clear` runs, or add a shared minimum-visibility check
   for chat actions?
5. **Anything else needed now that this has landed:** Beyond those four questions, does anything else from these changes
   need a fix or follow-up—including an edge case where a sent message containing only an invisible character stays in
   Up-arrow history, or anything else the review missed?

## As the user

1. I press Escape to stop an agent heading in the wrong direction, change a model or effort setting, or run `/clear`,
   just as my connection drops or Farhelm reconnects to the agent. The view refreshes and nothing changed: the agent is
   still working, or the old setting or conversation is still there. With a stop especially, I might switch to another
   session thinking the agent is stopping. I want a clear note telling me my action may not have gone through so I know
   to check and try again.
2. I widen the sidebar on a large monitor to read long session names, then tile Farhelm in a narrow window on my laptop.
   The wide sidebar pushes almost the whole session—terminal, chat, and agent question forms—past the right edge of the
   window with no horizontal scrollbar to show the pane can scroll sideways. If an agent asks a multi-step question and
   the Submit button is cut off, I cannot see whether the button says Next or Submit, so pressing Enter expecting
   another question can send my answer early. Mostly, the whole session looks broken and I want Farhelm to narrow the
   sidebar temporarily so the session fits, then restore my chosen width when the window has room again.
3. I leave an agent waiting for permission, update Farhelm without restarting the session, and come back later. I should
   not have to remember which release candidate a session passed through or whether it missed output earlier: if Farhelm
   cannot be sure the shown command details are complete, Allow should be withheld with a clear explanation.
4. When a session reconnects, I want `/clear` to wait until the new conversation is no longer hidden behind the
   Reconnecting card. Once the session fits on screen—and even in a small window where I can clearly see the sidebar
   covering part of the pane—I would find it surprising and frustrating if `/clear` refused a command I deliberately
   typed just because the right edge was slightly clipped.
5. I queue a follow-up message telling the agent to delete a folder, realize it names the wrong folder, and press Escape
   to take it back. Farhelm reconnects right then, and my take-back is silently ignored. If I switch to another session
   assuming I withdrew the message, the agent can run the instruction I tried to cancel. I want a clear note telling me
   whether that message is still queued or already went to the agent. By contrast, I would almost never send a message
   containing only an invisible character; even if Up-arrow history ever landed on one (looking empty while keeping
   arrow keys in message history instead of moving onto a waiting permission button), pressing Down or clicking a button
   gets me out.

## Decision

1. **Silent failure on reconnect-interrupted stop, setting change, or `/clear` — confident:** Plan a small follow-up
   after the upcoming changes to `/clear` (refusing while an agent is busy) and message tracking across reconnects land.
   Whenever any reconnect—an ordinary network drop or Farhelm reattaching to the agent behind the scenes—cuts off an
   unconfirmed stop, setting change, or `/clear`, the app checks the refreshed session and, whenever the action did not
   already take effect, shows a persistent note outside the conversation transcript (so refreshing the chat does not
   wipe it out) saying the action may not have gone through—or keeps any definite refusal that arrived—without ever
   retrying automatically.
   - _Why nicer alternatives were turned down:_ Trying to send a "refused" notice before disconnecting fails because the
     refreshed chat transcript immediately replaces notices placed inside the conversation, and ordinary network drops
     cannot send a refusal from the host at all. Recording every command's outcome on the host so the note is always
     definite adds heavy machinery for a state you can verify by glancing at the refreshed session.
   - _Limits:_ After a network drop (or whenever evidence is gone), the note can only say the action "may not have gone
     through" rather than giving a definite refusal (avoidable where the host could record every command outcome,
     necessary when evidence is genuinely lost; small because checking the refreshed session settles it). Until the
     follow-up lands, these interrupted actions stay silent (avoidable; small because the refreshed view shows the true
     state and trying again works).
2. **Cut-off agent question form buttons in narrow windows — tentative (recommendation):** Fix the narrow-window layout
   cause instead of adding per-button visibility checks to agent question forms: when the window is too narrow for the
   saved sidebar width plus the session pane, temporarily narrow the displayed sidebar down to its existing minimum
   width so the whole session pane fits inside the window, restore the user's chosen sidebar width when room returns,
   and start divider dragging and keyboard resizing from the sidebar's displayed position. Keep the existing visibility
   check on permission buttons as a backstop, and keep the already-planned work to share the brief accidental-trigger
   lockout pause between permission buttons and question forms. (The minority view is to share the wholly-in-window
   button check and sideways scroll-into-view with question forms in that same upcoming work so they do not wait on a
   layout change, while separately recommending the sidebar fix.)
   - _Why the alternative was turned down:_ Adding per-button visibility checks and extra keypresses to question forms
     only patches around a broken layout where almost the whole session is pushed off-screen, whereas auto-narrowing the
     sidebar keeps terminals, chat, question forms, and permission requests visible at every supported window size.
   - _Limits:_ Long session titles in the sidebar get shortened while the window is narrow (necessary because available
     window width is finite; small). If a window manager forces Farhelm below its normal minimum window size—or until
     the sidebar fix lands—a question-form button can still be clipped and activate (avoidable by also adding per-button
     visibility checks and sideways scrolling to question forms; small because normal windows respect the minimum size
     and form answers grant no permissions).
3. **Allow guard on sessions carried through `v0.48.0-rc.12` — confident:** Do nothing more. Current Farhelm already
   withholds Allow (offering refusal only, with a warning) on every waiting permission request carried over from older
   saved formats—including `v0.48.0-rc.12`—and discards saved descriptions of actions already in progress so a later
   request about one cannot silently reuse stale context (the agent has to describe the action again instead).
   - _Why the alternative was turned down:_ Scanning saved conversation history for past lost-output notices would
     duplicate protection that is already live and would falsely trigger the guard on healthy sessions that had already
     recovered from an earlier output drop.
   - _Limits:_ A legitimate permission request that happens to be waiting during an upgrade from an older saved format
     also loses Allow once and must be refused so the agent can ask again (necessary because older saved files did not
     record whether details were complete; small). A very narrow edge case—a session that lost output before
     `v0.48.0-rc.12`, started an unseen action during that loss, never finished that turn across updates, and later gets
     a follow-up request that omits the command—could still offer Allow (avoidable only by falsely triggering the guard
     on recovered healthy sessions; small).
4. **`/clear` when a wide sidebar leaves only a narrow chat strip visible — confident:** Leave `/clear`'s visibility
   check as it is, counting any time the connected conversation is shown uncovered on screen as seen. The sidebar
   auto-narrowing fix in item 2 removes the narrow strip at supported window sizes, and even without it the wide sidebar
   is plainly visible.
   - _Why the alternative was turned down:_ Requiring the full chat pane inside the window (or an arbitrary partial
     width) would reject deliberate `/clear` commands whenever the right edge is slightly clipped, and clicking `/clear`
     in the command menu would do nothing until the user scrolled the pane sideways by hand, while upcoming work already
     changes `/clear` to refuse whenever an agent is busy or messages are queued (instead of discarding queued follow-up
     messages).
   - _Limits:_ Until the sidebar fix lands, or in a window forced below Farhelm's normal minimum size, `/clear` can run
     right after a reconnect while only a thin strip of the chat is visible (avoidable by adding a pane-width check for
     `/clear` or forcing full-pane visibility; small because the wide sidebar is plainly visible, the timing requires a
     fresh reconnect plus immediate `/clear`, and `/clear` will no longer discard queued follow-up messages).
5. **Anything else after landing — confident:** Include reconnect-interrupted Escape take-backs of queued follow-up
   messages in the item 1 reconnect-notice follow-up: when Farhelm reconnects and sees that a message you tried to
   withdraw is still queued or has already gone to the agent, show a clear note saying which happened, without retrying
   automatically or treating that Escape press as a request to stop a different agent turn. Leave the
   invisible-character Up-history quirk alone, and let the next regular documentation refresh describe the new chat
   behaviors.
   - _Limits:_ If the queued message already went to the agent before you see the note, Farhelm cannot recall it and you
     have to stop the agent yourself (necessary because a delivered message cannot be taken back; small). A sent message
     containing only an invisible non-whitespace character can still stop Up-arrow history on what looks like an empty
     box while navigating near a permission request (avoidable by treating invisible characters as blank or showing a
     history-browsing indicator; small because nobody sends one on purpose and pressing Down or clicking gets out).
     User-facing documentation pages do not yet describe `/clear` refusing until the conversation appears or Up skipping
     file-only messages (avoidable; small, handled in the next regular docs refresh).

## Why

1. **Q1:** All three members verified that draining `self.refusals` before returning `StreamFailed` in
   `crates/farhelm-supervisor/src/service/direct_stream.rs` (Option B) does not fix what the user sees:
   `Transcript::apply` stores `NoticeKind::InputRefused` only inside in-memory transcript items, and
   `Transcript::rebuild` discards it milliseconds later when the reconnect snapshot arrives (`R-6A50T`). Input arriving
   after detach gets no host refusal at all, and ordinary network drops silently lose stops, setting changes, and
   `/clear` far more often than internal host rebuilds. Because `plans/queue/keep-typed-messages.md` will also bump
   `CoreInstall` on every successful `/clear` (making stale-view refusals less rare) and both
   `plans/queue/stop-first-then-clear.md` (in flight) and `keep-typed-messages` already track pending stop and `/clear`
   actions, extending the app's own reconnect-settlement pattern to remember unconfirmed stops, setting changes, and
   `/clear` actions—comparing them against the refreshed snapshot and rendering a persistent note outside the rebuilt
   transcript (preserving any definite pre-disconnect refusal)—covers both internal and network reconnects cheaply and
   follows the maintainer's 2026-12-24 ruling on `2026-12-24-no-silent-failures.md`.
2. **Q2:** Farhelm's minimum window width is 720 px, the sidebar's minimum width is 296 px, and the main pane's floor is
   320 px (`296 + 320 = 616 <= 720`), whereas the stored sidebar width can reach 656 px and leave only a 64 px sliver of
   the session pane visible. Clamping the drawn width in `sidebar.rs` (`shown_width`) down to 296 px while preserving
   the stored preference—matching how host-rail expansion already yields (`R-WDYX3`)—and anchoring divider dragging and
   keyboard adjustments to the drawn width fixes terminals, chat transcripts, question forms, and permission requests
   together (tracked untriaged in `review_feedback_queue/wide-sidebar-hides-terminal.md`). By contrast,
   `crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs` already wraps buttons and scrolls the question body
   cleanly at 320 px without a `ScrollHandle`, so adding per-button bounds tracking and sideways scrolling there only
   papers over a broken layout for buttons that approve no privileged actions. Changing `R-3WZ1J` so the sidebar yields
   before horizontal scrolling begins requires maintainer sign-off, which is why the 2–1 split is a tentative
   recommendation while the planned `TODO.md` unification of the 0.4-second delay and redraw guard between `RenderedAsk`
   and `question_dock.rs` proceeds either way.
3. **Q3:** Commit `c233f41b7` (`fix(supervisor): distrust approval details an older version saved`, #6276, first shipped
   in `v0.48.0-rc.13`) bumped checkpoints to `FORMAT_V9` and makes `AcpDriver::on_restored` drop `wait.details`
   (withholding Allow with a warning) for every waiting permission request from any format earlier than `FORMAT_V9`—
   covering `v0.48.0-rc.12` (which wrote format 8) as well as format 7—and clears `call.action` on every tracked running
   call. Scanning saved transcripts for historical loss markers (Option B) cannot distinguish an unrecovered pre-`rc.12`
   loss from a post-`rc.12` loss whose turn already finished and legitimately cleared `tool_state_lost`, so it would
   falsely trigger the guard on healthy sessions.
4. **Q4:** `R-51AQN`'s uncovered shown-frame check guards against an invisible timing race right after connecting or
   reconnecting, not a wide sidebar the user can plainly see covering the pane. Q2's sidebar auto-narrowing eliminates
   the 64 px strip at every supported window size (`296 + 320 <= 720`), and in-flight
   `plans/queue/stop-first-then-clear.md` eliminates `/clear`'s prompt-discard risk by refusing `/clear` whenever a turn
   is running, prompts are queued, or a request or form is waiting. Requiring the full 320 px pane
   (`MAIN_PANE_MIN_WIDTH`) inside the window would reject deliberate `/clear` commands in readable clipped windows and
   dead-end mouse clicks, while picking a partial pixel width invents an arbitrary threshold.
5. **Q5:** Checking `crates/gui/farhelm-gui/src/direct_agent/view.rs` (`settle_stale`, `Transcript::has_prompt`) and
   `plans/queue/keep-typed-messages.md` shows that the app already tracks pending Escape take-backs by prompt ID and
   already inspects the refreshed snapshot after a reconnect to see whether that prompt is still `Waiting` or already
   `Sent`, yet deliberately stays silent in both cases. Unlike a harmless invisible-character entry in `recallable`
   (which uses `trim()` and requires sending a meaningless invisible-only message and recalling it during a waiting
   permission request), a silently dropped take-back across any reconnect can let the agent act on an instruction the
   user thought they had cancelled. Emitting a note from the check the app already runs adds almost no cost alongside
   Q1. The older `/clear` items in `efforts/direct-agent-slash-and-clear.md` sit only inside its dated superseded
   section and should stay untouched, and updating docs pages belongs to the next regular docs refresh.

## Where the members differed

- **Q1 (chair correction):** In round 1, A chose `other` (app-side tracking and persistent note across any reconnect), B
  chose Option C (guaranteeing refusal delivery across supervisor and app for internal reconnects), and C chose Option A
  (leaving it as-is because Option B fails and the internal fault seemed too rare). In round 2, after verifying that
  `Transcript::rebuild` discards `InputRefused`, that `keep-typed-messages` bumps `CoreInstall` on `/clear`, and that
  ordinary network drops lose the same three actions far more often than internal faults, both B and C moved to `other`
  adopting A's exact app-side reconnect-notice design, all three confident. Because all three voted `other`, the script
  reported "no majority (compare the `other` answers yourself)"; the chair corrected Q1 to `confident` after confirming
  all three converged on the same design. The best argument against the decision (C's round 1 view, noted by A as a
  doubt) is that if the app-side check turns out to require more machinery than expected, leaving interrupted non-prompt
  actions silent is tolerable since the refreshed view shows the live state.
- **Q2 (chair correction):** In round 1, A chose `other` (auto-narrowing the sidebar down to 296 px so the 320 px
  session pane fits without adding per-button visibility checks to question forms), while B and C chose Option C
  (sharing the wholly-in-window visibility check and sideways scroll-into-view with question forms in the planned dock
  merge). In round 2, the members swapped positions: B and C both moved confidently to `other` (adopting A's sidebar
  auto-narrowing fix without per-button form checks), while A moved confidently to Option C (convinced by B's round 1
  example of Enter unexpectedly submitting instead of advancing when the button is clipped, and by C's point about the
  already-planned dock merge, while still separately recommending the sidebar fix). Because B and C both voted `other`,
  the script reported "no majority (compare the `other` answers yourself)"; the chair corrected Q2 to a 2–1 `tentative`
  recommendation for the sidebar fix, with A's Option C as the minority view. The best argument against the majority
  recommendation is A's round 2 point: the sidebar fix changes `R-3WZ1J` and needs its own decision, whereas sharing the
  visibility check in the already-planned merge protects clipped forms immediately and covers windows forced below
  minimum size.
- **Q3 (chair correction):** All three members agreed unanimously and confidently from round 1 to do nothing more
  because commit `c233f41b7` (#6276) on `main` already withholds Allow for every waiting request carried from older
  saved formats including `v0.48.0-rc.12`. A and C recorded Option A while B recorded `other` to clarify that the
  protection is already live rather than an accepted gap; the script reported "majority (compare the `other` answers
  yourself)", which the chair corrected to `confident` with no debate round needed.
- **Q4:** In round 1, A and C chose Option A (leave `/clear`'s check as-is) while B chose Option B (require the full
  pane to be visible uncovered once, scrolling sideways on an early attempt). In round 2, B moved confidently to Option
  A after adopting Q2's sidebar auto-narrowing fix to eliminate the 64 px strip and accepting that rejecting deliberate
  `/clear` commands in readable clipped windows is unhelpful once busy agents refuse `/clear`, making Option A unanimous
  and confident. B noted that if the sidebar fix is declined, they would reconsider the narrower Option B guard.
- **Q5:** In round 1, A and C chose Option A (nothing else needed) while B chose Option B (raising silently dropped
  Escape take-backs of queued prompts across reconnects). In round 2, after verifying that `view.rs` and
  `keep-typed-messages` already know whether the prompt is still queued or already sent after a reconnect yet stay
  silent, both A and C moved confidently to Option B, making it unanimous and confident. The best argument against the
  decision (noted by A as a doubt) is that the landed plan and pending `keep-typed-messages` left take-back settlement
  silent intentionally, though likely with normal queue advancement in mind rather than a reconnect leaving the message
  queued.

## Members' answers

### Q1: A, first answer

#### As the user

I press Escape to stop the agent, change the model, or run `/clear`, just as Farhelm loses its connection to the agent.
The view refreshes and nothing has changed: the agent is still working, or the old conversation is still there. I'd
probably try again, but I'd wonder whether I pressed the wrong thing. With a stop, I might walk away believing it
worked. I want one line saying it may not have gone through.

#### Decision

Plan a small follow-up. After any reconnect, the app itself says when a stop, setting change or `/clear` was cut off
before it was confirmed, for example "Your /clear may not have gone through. Check the session and try again." The note
stays until I act.

#### Why

Option B wouldn't help much. The refusal is a line in the conversation, and the app rebuilds the conversation from the
host after reconnecting. The host doesn't keep refusals, so the line would vanish almost at once. Input arriving after
the old view is detached gets no refusal at all.

The app already remembers prompts cut off by a reconnect and explains them. It remembers nothing for these three
actions, so an ordinary network drop can lose them silently too. That is far likelier than the internal fault.

The maintainer has said silent failures get fixed unless the fix is extremely complex. Build this after
`stop-first-then-clear` and `keep-typed-messages`, which rework these actions. The second also refuses old-view input
after every successful `/clear`, so refusals become less rare.

#### What the user would still run into

- The note may say "may not have" rather than give a definite answer. Removing that needs the host to record each
  command's outcome, as is planned for messages. Checking the screen settles it, so this is small.
- Until it lands, the silence remains. It is rare, and trying again works.

#### Doubts

I read the code and ran nothing. Someone could reasonably accept this as too rare.

Option: other Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I press Escape to stop the agent as my Wi-Fi drops, or as Farhelm loses the agent for a moment. The view comes back and
the agent is still working. I can see that, but not why: did it ignore me, is it still stopping, or did my press never
arrive? If I run `/clear`, my typing disappears and the old conversation stays. I want one line telling me.

#### Decision

Plan a small follow-up. After any reconnect, the app says when a stop, setting change or `/clear` may not have gone
through. The note sits outside the conversation, stays long enough to read, and nothing is retried automatically.

#### Why

An app-side note covers both the rare internal reconnect and the ordinary lost connection. Refusals alone can't cover
the second, because nobody is left to send one. The app already keeps this kind of record for messages, so three more
actions extend an existing pattern.

It should follow `stop-first-then-clear` and `keep-typed-messages`, which rework the same actions. Until then, the
refreshed view at least shows the true state.

#### What the user would still run into

- The note may say "may not have" when the outcome is unknown. Recording every command's outcome on the host would
  remove that. The refreshed view usually settles it, so this is small.
- The silence remains until the follow-up lands. It is uncommon, and trying again works.

#### Doubts

I read the code and ran nothing. If this proves to need much new machinery, accepting the gap becomes reasonable.

#### What changed

My position held. C's best argument is rarity, but that counts only the internal fault. The app also silently drops
these actions when an ordinary connection fails, which C acknowledges. B and I want the same result for the user. I keep
`other` because option C promises only delivery of refusals, which misses the likelier case.

Option: other Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I press Escape because the agent is going in the wrong direction. The conversation briefly reconnects and the agent
keeps working. Did it ignore me, is it finishing something before stopping, or should I press Escape again? I need to
know that my instruction never reached it.

#### Decision

Make refusal messages survive an internal reconnect. Show them where I was working, long enough to read, and never retry
the instruction automatically.

#### Why

Seeing the current conversation doesn't tell me what happened to my instruction. That matters especially when I've asked
the agent to stop.

Draining queued refusals first fixes one race, but it doesn't finish the job. Input can still arrive while the old
attachment is ending. And even a refusal delivered successfully goes into the displayed transcript, which the next
snapshot replaces without that refusal. I could miss the explanation entirely.

Plan the fix across the supervisor and app, alongside the work on stopping and clearing conversations. Keep the
explanation separate from the conversation being replaced. Check what the user actually sees after reconnecting,
including after switching sessions and back.

#### What the user would still run into

If the connection itself fails before Farhelm learns the outcome, it may only be able to say that the instruction's
outcome is unknown. That's necessary when the evidence is gone. The app should say so when it cannot settle the outcome
from the refreshed conversation.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q1: B, final answer

#### As the user

I press Escape to stop an agent that's heading in the wrong direction. Farhelm reconnects and the agent keeps working.
Did it ignore me, is it finishing something before stopping, or should I press Escape again? I'd particularly want to
know before switching to another session.

#### Decision

After any reconnect, tell me if a stop, setting change or `/clear` was refused or its outcome is still unclear. Keep the
explanation visible after the conversation returns. Never repeat the instruction automatically.

#### Why

The app knows what I asked it to do even when the connection fails before the host can answer. That makes it the right
place to remember an outstanding instruction and explain what happened afterward.

Draining refusals alone misses late input and leaves even delivered explanations vulnerable to disappearing when the
conversation refreshes.

Coordinate this with the planned changes to stopping, clearing and tracking messages. Those already provide more
information about pending changes and conversation replacements. Use that evidence to avoid unnecessary warnings, and
preserve a definite refusal whenever one arrives.

#### What the user would still run into

Sometimes Farhelm could only say that the instruction may not have gone through. Recording individual command outcomes
on the host would settle more cases, at considerable additional complexity. This is small because the refreshed session
usually shows whether further action is needed. A genuine loss of all evidence necessarily leaves uncertainty.

#### Doubts

None.

#### What changed

A convinced me that my original proposal addressed too narrow a failure. Ordinary disconnections can produce the same
experience. C's complexity objection weighs against guaranteeing delivery through every teardown, but remembering an
outstanding instruction in the app avoids that requirement.

Option: other Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

While I have a chat session open, an unusual fault makes Farhelm on the host reconnect internally to the running agent.
Right in that brief moment, before my screen catches up, I press cancel, change a model or effort setting, or run
`/clear`. My chat view reconnects and refreshes to the current state, and my action quietly didn't happen with no
message explaining why. Nothing wrong is approved, any prompt I sent still comes back as unsent, and any question-form
answer still tells me it didn't arrive, so I lose no work—I just see the live state (turn still running or old setting
unchanged) without a note saying my press was dropped.

#### Decision

Leave this as it is.

#### Why

Checking the code shows Option B alone does not actually fix what the user sees. Draining `self.refusals` before
returning `StreamFailed` in `direct_stream.rs` sends `NoticeKind::InputRefused` on the wire right before the detach—but
`Transcript::apply` stores `InputRefused` only in the in-memory transcript items, and `Transcript::rebuild` discards it
milliseconds later when the reconnect's fresh snapshot arrives (`R-6A50T`). Really showing the refusal (Option C) would
require both draining the sender and adding new GUI state (and lifetime rules) to carry transient refusals across
reconnect snapshots. Even then, any cancel or setting change already in flight during an ordinary disconnect is still
dropped silently unless every input kind is tracked across reconnects. Given the extreme rarity (an abnormal internal
reconnect fault coinciding with a narrow input window) and small consequence (no lost work, prompts and forms already
explain themselves, and the refreshed view shows the true state), the added complexity is not worth it (principle 8, and
the maintainer's complexity carve-out on `2026-12-24-no-silent-failures.md`).

#### What the user would still run into

A cancel, setting change, or `/clear` sent during the brief window of an internal reconnect fault can silently have no
effect while the view refreshes to the current state. This is avoidable (by draining refusals before teardown and
persisting `InputRefused` across reconnect snapshots, or tracking those inputs across disconnects), and small because it
requires a rare internal fault plus tight timing and loses no work.

#### Doubts

Once `stop-first-then-clear` adds `ClearRefused` (which restores `/clear` into durable editor/history state), draining
`self.refusals` before `StreamFailed` would at least make `ClearRefused` arrive reliably during that window, though
losing six typed characters on a rare fault still doesn't justify special handling on its own.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I press Escape to stop an agent going the wrong way, change a model or effort setting, or run `/clear`, just as Farhelm
loses its connection to the agent. The view reconnects and refreshes, and nothing changed: the agent is still working or
the old setting or conversation is still there, with no word that my press didn't take effect. For a stop especially, I
might switch away thinking the agent is stopping. I want a clear note telling me my action may not have gone through so
I know to try again.

#### Decision

Plan a small follow-up, after the in-flight stopping and message-tracking work lands, where the app notices when a stop,
setting change, or `/clear` is cut off by any reconnect and shows a persistent note (such as "Your stop may not have
gone through. Check the session and try again.") whenever the refreshed session hasn't already carried it out. Never
retry automatically.

#### Why

Member A's argument changes my view. All three of us verified that draining `self.refusals` alone (Option B) fails
because `Transcript::rebuild` discards `NoticeKind::InputRefused` as soon as the reconnect snapshot arrives. In Round 1
I assumed covering ordinary disconnects would require heavy host-side tracking. Checking
`plans/queue/keep-typed-messages.md` shows two things I missed: `CoreInstall` will also bump on every successful
`/clear` (making stale-view refusals less rare), and ordinary network drops silently lose these same three actions far
more often than internal faults do. The app already tracks pending stops (`stop-first-then-clear`) and pending `/clear`
(`keep-typed-messages`); keeping a lightweight app-side record of unconfirmed stop, setting-change, and `/clear` actions
across reconnects, comparing it against the refreshed snapshot (and preserving any definite pre-disconnect refusal
outside the rebuilt transcript), solves both internal and network reconnects cheaply—honoring principle 5 and
`2026-12-24-no-silent-failures.md`.

#### What the user would still run into

After a network drop, the note can only say the action "may not have gone through" rather than giving a definite
refusal. Giving a definite answer would require recording every command's outcome on the host; checking the refreshed
session settles it, so this is small.

#### Doubts

None.

#### What changed

Changed from Option A to `other`, adopting Member A's app-side reconnect-notice design (which also satisfies Member B's
goal across both internal and network reconnects). Seeing that `keep-typed-messages` bumps `CoreInstall` on `/clear` and
that the app can check pending actions against the refreshed snapshot without host-side tracking removed my complexity
objection.

Option: other Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I widened the sidebar on a big monitor, then put Farhelm on half a laptop screen. Most of the session is now past the
window's right edge, and nothing tells me I can scroll sideways. An agent's question is cut off, and so is everything
else. I wouldn't think about whether a half-visible Submit should work. I'd think Farhelm looks broken, and I'd want the
session to fit.

#### Decision

Fix the layout instead of the buttons. When the window is too narrow, Farhelm draws the sidebar narrower so the whole
session pane fits, and restores my chosen width when there is room. Question forms need no visibility check of their
own.

#### Why

The cut-off button is a symptom. The sidebar can be 656 pixels wide, the smallest window is 720, and the session pane
needs 320. Shrinking the sidebar to its existing 296-pixel minimum always leaves enough room at that window size.

This fixes the terminal, message box, forms and approvals together, and it also covers Q4. The sidebar already gives up
space this way when host names are expanded. The problem is recorded, untriaged, as `wide-sidebar-hides-terminal.md`.

A guard on forms alone would add scrolling and a second key press to a screen that remains unusable. A form answer also
approves nothing. The permission check should stay as a backstop.

#### What the user would still run into

- Session titles are shortened while the window is narrow. Something has to give at that size, so this is necessary.
- A window manager that forces the window below Farhelm's minimum can still cut off a form. Sharing the permission check
  would remove that. Few people would meet it, so it is small.

#### Doubts

It changes the written rule that a narrow window scrolls sideways, so that rule needs updating.

Option: other Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

Farhelm is in a narrow window beside my editor, with the wide sidebar I set on a bigger screen. An agent asks a question
and the form's buttons are cut off. I press Enter expecting the next question, and it submits, because I couldn't see
that the button said Submit. I'd want to see the button first, as with permission requests. Mostly, I'd want the session
to fit.

#### Decision

Plan the follow-up: Submit, Decline and Cancel question act only when fully visible, and a key press first scrolls them
into view. Do it with the planned merge of the two sets of safety checks. Separately, I recommend fixing the sidebar so
it narrows when the window is too small.

#### Why

These answers can't be taken back, and they steer what the agent does. The merge is already on the to-do list, and the
permission buttons already have both the visibility check and the sideways scroll. Leaving the check out of the shared
version would preserve a difference nobody could explain.

The sidebar remains the underlying cause. It also cuts off the terminal and message box, so
`wide-sidebar-hides-terminal.md` deserves its own decision. This follow-up shouldn't wait for it.

#### What the user would still run into

- A click on a partly hidden button does nothing until I scroll sideways or widen the window. Scrolling on a click would
  fix that but move the button under the pointer. It takes a narrow window and a very wide sidebar, so it is small.
- The rest of the session stays cut off until the sidebar is fixed. That is a separate, existing problem.

#### Doubts

If the sidebar is fixed first, this check will rarely matter at normal window sizes.

#### What changed

B's example of Enter submitting unexpectedly showed me that harm is possible even though a form approves nothing. C's
point about the planned merge removed my cost objection. I still think the sidebar is the root problem, but it doesn't
replace this check.

Option: C Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I narrow Farhelm to work beside another window. The agent asks me to choose an approach. I fill in an answer, press
Enter, and discover that I've sent it when I thought I was moving to the next question. I couldn't see the button that
would have told me which was about to happen.

I'd expect the same protection I get when answering a permission request.

#### Decision

Require Submit, Decline and Cancel question to be fully visible before they act. A keyboard attempt should bring the
button into view and wait for a fresh press. Keep editing and moving between questions responsive.

#### Why

An answer can determine what the agent does next, even if it grants no permission. Declining or cancelling also ends the
opportunity to answer that question.

The permission buttons already check both their own visible area and the window, and can scroll the main pane sideways.
The form checks whether it has been shown and whether the safety pause has passed, but misses the individual button's
position.

Share those checks as part of the existing work to bring the two sets of buttons into line. Keep the distinction between
navigating a form and sending its answer.

#### What the user would still run into

A partially visible button whose label I can already read may take an extra keypress. With the mouse, I'd have to scroll
sideways or widen the window before clicking. This takes a narrow window and unusually wide sidebar. Letting the first
click reveal the button could save the manual scroll, but would move the target under the pointer.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

I widen the sidebar on a large monitor to read long session titles. Later I tile Farhelm beside another window on my
laptop. The agent's question, its buttons and most of the conversation disappear past the right edge. I'd want the
session to fit automatically and my preferred sidebar width to return when I have room again.

#### Decision

Temporarily narrow the sidebar enough to keep the session pane inside the window. Preserve my chosen width when resizing
the window, and let me adjust the divider from where I actually see it.

#### Why

This fixes the conversation, question forms, permission requests and ordinary terminals together. Even the smallest
supported window has enough room for both panes at their minimum widths.

The form already wraps its buttons and gives the question body its own scrolling area. Its layout tests include a
320-pixel pane. Keeping that pane inside the window addresses the reported problem without another activation check.

This changes the existing horizontal-scrolling rule. It also requires care with divider dragging and keyboard
adjustments, which currently start from the stored width. Otherwise moving the divider left could appear to do nothing
for many presses.

Keep the permission check and proceed with sharing the existing safety delay and redraw logic.

#### What the user would still run into

Long session titles get less room while the window is narrow. The available screen space requires that tradeoff. A
window forced below Farhelm's supported minimum could still clip controls. Sharing the button visibility check would
cover that unusual case.

#### Doubts

None.

#### What changed

A's proposal removes the cause across the whole application. C's consistency argument matters, but making the buttons
visible in the first place gives users that consistency without an extra press.

Option: other Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I have Farhelm in a narrow window with a wide sidebar, pushing the right side of the chat pane past the window edge. The
agent shows a structured question form in place of the message box, and Submit, Decline, or Cancel question is partly
cut off. Clicking a barely visible sliver or pressing Enter should not send an irreversible answer before I can see the
full button. Permission requests in the same spot already refuse clipped buttons and scroll them into view on the first
key press; I expect question forms to behave the same way.

#### Decision

Plan a follow-up that shares the wholly-in-window visibility check and sideways scroll-into-view between permission
requests and agent question forms, coordinated with the existing open work to unify their safety-delay and dimming
guards.

#### Why

Submit, Decline, and Cancel question cannot be undone, which is why `question_dock.rs` already enforces the 0.4-second
safety pause, uncovered check, and single-click guard (`dock_ready`, `first_click_only`). Allowing them to fire while
clipped off-window violates acting on what was seen (principle 4) and leaves an unexplained inconsistency between two
twin controls in the same dock. `TODO.md` already schedules unifying the 0.4-second guard and redraw logic between
`RenderedAsk` and `question_dock.rs` so the two copies stop drifting apart (maintainer-agreed 2026-12-26). A standalone
patch now (Option B) would add another divergent copy right before that unification, whereas folding window-bounds
checking and `reveal_main_pane` (which already guarantees bringing the whole 320 px pane into view) into the planned
follow-up fixes the pattern once (principle 12).

#### What the user would still run into

Clicking a partly cut-off Submit, Decline, or Cancel question button does nothing until you scroll sideways or widen the
window, while keyboard activation scrolls the pane into view and needs a second press (requiring full visibility is
necessary for the safety rule; not scrolling on click is avoidable and small, matching permission requests).
Non-submitting form controls (options, Next/Back) stay usable when partly clipped (avoidable, small since they send
nothing irreversible).

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I widen the sidebar on a large monitor to read long session names, then move Farhelm to half of a laptop screen. Today
Farhelm pushes almost the entire session pane past the right edge of the window with no horizontal scrollbar, cutting
off the terminal, chat messages, and agent question forms alike. I wouldn't want to fight invisible horizontal scrolling
and extra keypresses on a broken 64-pixel sliver; I want Farhelm to narrow the sidebar temporarily so the session fits.

#### Decision

Fix the layout root cause instead of adding a per-button visibility guard to question forms: when the window is too
narrow for the stored sidebar width plus the session pane, draw the sidebar narrower (down to its existing 296-pixel
minimum) so the entire session pane fits, and restore the user's chosen width when the window is wider. Keep the
existing permission-button check as a backstop.

#### Why

Member A's pointer to `review_feedback_queue/wide-sidebar-hides-terminal.md` and `sidebar.rs` is a textbook application
of principle 13 ("Fix the cause, not the place where it shows"). Farhelm's minimum window width is 720 px, the sidebar's
minimum is 296 px, and the main pane's floor is 320 px (`296 + 320 = 616 <= 720`). Clamping the drawn width in
`shown_width` down to 296 px while preserving the stored preference—just as host-rail expansion (`R-WDYX3`) already
does—keeps terminals, chat transcripts, question forms, and approvals wholly inside every supported window. By contrast,
`question_dock.rs` renders `Submit`, `Decline`, and `Cancel question` in a `flex_wrap` footer without a `ScrollHandle`,
so adding per-button window-bounds tracking there adds complexity solely to work around a broken layout, for buttons
that grant no permissions. Updating `R-3WZ1J` so the sidebar yields down to 296 px before horizontal scrolling begins
fixes the root problem everywhere at once.

#### What the user would still run into

Long session titles in the sidebar truncate while the window is narrow (necessary: something must yield at narrow
widths). If a window manager forces Farhelm below 616 px (under its 720 px minimum), a question-form button could still
clip and activate (avoidable by also adding per-button bounds tracking to `question_dock.rs`; small, since normal
windows respect the 720 px floor and form answers grant no permissions).

#### Doubts

Updating `R-3WZ1J` changes the existing narrow-window horizontal-scroll rule and needs maintainer sign-off, though
`wide-sidebar-hides-terminal.md` already identifies that behavior as broken UX.

#### What changed

Changed from Option C to `other`, adopting Member A's sidebar auto-narrowing fix. Member B's strongest scenario—pressing
Enter on a clipped question form in a half-screen window without seeing whether the button says Next or Submit—is solved
far better by keeping the whole 320 px session pane inside the window than by bolting per-button bounds tracking onto a
64-pixel sliver.

Option: other Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I update Farhelm while an agent is waiting for permission. If Farhelm can't be sure what it shows is accurate, I don't
want to be offered Allow. I wouldn't know or care which release candidate I had passed through. I'd want a clear reason
and a way to carry on.

#### Decision

Do nothing more. Current Farhelm already withholds Allow in this case. A request carried over from `v0.48.0-rc.12` can
only be refused, and a warning says why.

#### Why

The brief describes the code as this plan left it. A later change, `c233f41b7` (#6276), closed the gap. It distrusts the
saved details of every waiting request from any earlier saved format, including the one rc.12 wrote, whether or not
output was lost.

It also discards what was saved about steps already running. A new request about one of them is declined until the agent
describes the whole step again.

Both changes first shipped in `v0.48.0-rc.13`, so no release has this plan's fix without the later one. Option B would
add a second check for something already covered. If the gap were still open I would fix it, because approving outdated
details is a security problem however rare it is.

#### What the user would still run into

- A valid request waiting during the update also loses Allow, once. This is necessary: the older version kept no record
  of whether its details were complete.
- If Farhelm had already stopped tracking a step, a later request about it shows only what that request contains. This
  is a written, accepted gap that needs unusual conditions, so it is small.

#### Doubts

I confirmed this from the code, the written rule and the release tags, not by running an upgrade.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I leave an agent waiting for permission, update Farhelm, and come back later. If Allow is offered, I expect the command
I'm reading to be the one I'm approving. I can't reasonably be expected to remember which updates this session has lived
through or whether it lost output last week.

#### Decision

Keep the protection already on main. A permission request carried through rc.12 can only be refused, with an
explanation. No additional fix is needed for this case.

#### Why

The brief describes the situation before [#6276](https://github.com/scode/farhelm/pull/6276/changes). I checked the
release tag, and rc.12 actually writes format 8. The later fix distrusts saved permission details from every format
before 9, including both 7 and 8, regardless of whether the conversation records lost output.

It also discards the saved details of running steps. A subsequent request about one is cancelled until the agent
supplies the whole action again. The supervisor enforces the restriction even if an older view still offers Allow.

The tests cover these older formats through a second save and restore. Searching their history for lost-output markers
would add nothing to the protection of the waiting request.

#### What the user would still run into

An entirely accurate request waiting during that update also loses Allow. I may have to refuse it and ask the agent to
try again. The older saved information cannot establish whether it was accurate. Once the original details are gone,
Farhelm needs fresh evidence before it can safely offer approval.

#### Doubts

None.

Option: other Confidence: confident Limits: necessary

### Q3: C, first answer

#### As the user

I had a long-running chat session from an older release that lost some output, kept it running through an update to
`v0.48.0-rc.12` without restarting, and now update Farhelm again while a permission request is waiting. I would never
want Allow offered on outdated details—and in fact, with what is already on `main`, Allow is already withheld there.

#### Decision

Leave this narrow upgrade-path gap as it is, since waiting permission requests carried through `v0.48.0-rc.12` already
have Allow withheld.

#### Why

Checking the code reveals that the brief's main concern is already closed on `main`. Commit `c233f41b7` (#6276, shipped
in `v0.48.0-rc.14`) bumped checkpoints to `FORMAT_V9` and makes `AcpDriver::on_restored` drop `wait.details`
(withholding Allow with a warning) for every waiting permission request in `format < FORMAT_V9`—which covers
`v0.48.0-rc.12`'s format 7—and clears `call.action` on every tracked running call. The only remaining sliver requires a
session that lost output before `rc.12`, started an unseen tool call during that loss, passed through the now-superseded
`rc.12` without restarting or finishing that turn, and later receives a brand-new permission request naming that unseen
call while omitting its command. Scanning format 7/8 transcripts for historical loss markers (Option B) cannot tell an
unrecovered pre-`rc.12` loss from a post-`rc.12` loss that legitimately cleared `tool_state_lost` when its turn ended,
so it would falsely trigger the guard and cancel running calls on healthy `rc.12`–`rc.13` sessions.

#### What the user would still run into

In that five-condition edge case on an already-superseded release candidate, a new permission request about an unseen
pre-`rc.12` tool call could still offer Allow if its turn never finished across upgrades. This is avoidable only by
falsely triggering the guard on healthy format 7/8 sessions that already recovered, and small because virtually nobody
can hit it.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I can't come up with a realistic situation. The session would have to reconnect while only a strip of it was visible,
and I'd have to run `/clear` without looking at what came back. The message box would be mostly outside the window too.
Someone typing `/clear` there almost certainly means the conversation they already had open. What would bother me is the
strip itself.

#### Decision

Leave `/clear`'s check as it is. The sidebar fix in Q2 removes the narrow strip at every window size Farhelm normally
allows.

#### Why

The check exists to stop `/clear` from acting on a conversation that has just appeared or is still hidden by the
Reconnecting card. It does that. A minimum visible width would be an arbitrary number, and it would refuse a deliberate
command for a reason the user could hardly guess.

The harm is shrinking as well. `stop-first-then-clear`, already in progress, makes `/clear` refuse when the agent is
busy or messages are waiting, so it will no longer throw those messages away.

Option C would build a shared visibility rule around a layout that shouldn't occur. Fixing the layout is simpler and
helps with everything in the pane.

#### What the user would still run into

- Until the sidebar fix lands, or in a window forced below Farhelm's minimum size, `/clear` can run with only a strip
  visible. Nothing fundamental requires this. Removing it takes the Q2 fix, plus a width check for forced sizes. A
  typical user wouldn't meet it, because it needs a very wide sidebar, a small window and a fresh reconnect together. It
  is small.

#### Doubts

If the sidebar fix is rejected, I would still leave this check alone.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I still can't describe a realistic case. My session would have to reconnect while only a strip of it showed, and I'd
have to run `/clear` from a message box that is mostly out of sight, without scrolling to look. If I can read enough of
the chat to work, I'd be annoyed if `/clear` refused because its right edge was cut off.

#### Decision

Leave `/clear`'s check as it is.

#### Why

The check covers something I can't see coming: a conversation that has just connected or is still behind the
Reconnecting card. A sidebar covering most of the session is plainly visible, and I put it there.

B's version needs no arbitrary width, and the scrolling already exists. But it refuses a deliberate command from anyone
whose session pane is even slightly cut off after each reconnect. `stop-first-then-clear` also removes the worst
consequence, because `/clear` will refuse when messages are waiting or the agent is busy.

This differs from Q2. There, the hidden button is the only thing telling me what my key will do. Here, I typed or picked
the command by name.

#### What the user would still run into

- `/clear` can run when only a strip of a reconnected conversation is showing. Requiring the full pane, or narrowing the
  sidebar, would remove this. It needs a very wide sidebar, a small window and a fresh reconnect together, so it is
  small.

#### Doubts

None.

#### What changed

Nothing in the decision. B's best point is that I could be in the wrong session after a reconnect. A reconnect doesn't
switch sessions, though, and the sidebar shows which one is open. My answer no longer relies on the sidebar fix being
accepted.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I reconnect to a session in a narrow window and bring up the command menu. I can see `/clear`, but almost none of the
conversation it would replace. I might have picked the wrong session or missed the agent's last reply. I'd want Farhelm
to bring the conversation into view before acting.

#### Decision

Count the connected conversation as shown only after its pane has been fully visible and uncovered at least once. If I
try `/clear` too early, reveal the pane, keep my draft and attachments, explain the refusal and wait for another press
or click.

#### Why

At the supported minimum window width and maximum sidebar width, only 64 pixels of the 320-pixel conversation pane can
be visible. That's enough to draw the conversation but hardly enough to recognize it.

The existing horizontal scrolling can bring the whole pane into view without resizing the window or changing my sidebar
preference. Use that capability and the existing record of which connection I've seen. There's no need to invent a
minimum readable width or impose the restriction on unrelated chat actions.

The planned refusal to clear a busy agent removes one serious consequence. An idle conversation can still be replaced
before I've seen it.

#### What the user would still run into

If I recognize the conversation from a partly clipped pane, I may need one extra press. A less strict width threshold
would avoid some of those presses but would require guessing how much information was visible. Once I've seen this
connection's conversation, narrowing the window again shouldn't require another preview.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: B, final answer

#### As the user

I reconnect to a conversation while working in a small window. I want the conversation to appear before `/clear` can
replace it. Once I can see it, I'd find an extra refusal surprising, particularly if I deliberately typed the whole
command.

#### Decision

Keep the existing requirement that the connected conversation has appeared uncovered. Fix the sidebar layout as proposed
in Q2 so the conversation fits at supported window sizes.

#### Why

The layout change removes the case where Farhelm considers a 64-pixel strip sufficient. It also lets me read the
conversation before deciding whether to clear it, without first attempting the command.

The existing check still matters when reconnecting. It prevents a command aimed at the old conversation from acting
before the refreshed one has appeared. The separate work to refuse `/clear` while the agent is busy also removes the
risk of silently discarding waiting messages.

A new width condition just for `/clear` would add another way for the command to refuse without addressing the rest of
the unusable session.

#### What the user would still run into

Until the sidebar change lands, a very wide sidebar can still leave only a strip visible when a conversation reconnects.
A window forced below the supported minimum could do so afterward. A separate visibility check would cover those cases.
The combination of narrow layout, reconnect and immediate clearing makes this a small remaining risk once busy agents
refuse `/clear`.

#### Doubts

If the sidebar change is declined, I'd reconsider the narrower fix.

#### What changed

My earlier recommendation assumed that the existing sideways-scrolling layout should stay. A offered a better way to
remove the strip, and C identified the inconvenience of rejecting a deliberate command over an otherwise readable
conversation.

Option: A Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I resize my window narrow with a very wide sidebar so only a thin strip of the chat shows. Unlike a one-frame reconnect
race where new messages haven't appeared yet, the giant sidebar covering the pane is plainly visible in front of me. On
the other hand, if I deliberately work in a compact split-screen where I can still read enough of the chat and type
`/clear`, I would be surprised and annoyed if Farhelm refused `/clear` because part of the pane's right edge extended
past the window.

#### Decision

Leave `/clear`'s visibility check as it is, counting any uncovered draw of the conversation as seen.

#### Why

`R-51AQN`'s shown-frame check guards against an invisible timing window right after connecting or reconnecting, not
against a sidebar the user can plainly see covering the window. Moreover, `plans/queue/stop-first-then-clear.md`
(already claimed and in flight) eliminates `/clear`'s queue-discard risk entirely: `/clear` will refuse whenever a turn
is running, prompts are queued, or a request or form is waiting, so it will only start a fresh conversation on an idle
agent. Requiring the full 320 px pane (`MAIN_PANE_MIN_WIDTH`) inside the window would block intentional `/clear` in
readable narrow windows unless it also scrolled sideways on Enter (and still dead-ended mouse clicks), while choosing an
arbitrary partial-width threshold invents a magic number and new refusal wording for a scenario nobody runs into
(principle 8).

#### What the user would still run into

If someone leaves only a thin strip of the chat visible behind a very wide sidebar and runs `/clear` right after
reconnecting without scrolling sideways to read the chat, Farhelm counts the uncovered draw as seen and runs `/clear`.
This is avoidable (by requiring a minimum visible width or scrolling the pane into view on first Enter), and small
because the wide sidebar is obvious and `/clear` is losing its prompt-discard behavior anyway.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

With the sidebar auto-narrowing at smaller window sizes (Q2), the whole chat pane stays inside the window, so the
narrow-strip situation doesn't happen in normal use. Even if a window manager forces the window smaller than Farhelm's
minimum, the wide sidebar covering the pane is plainly visible—unlike a one-frame reconnect race—and if I can still read
enough of the chat to intentionally run `/clear`, I wouldn't want Farhelm refusing it because the right edge was
clipped.

#### Decision

Leave `/clear`'s visibility check as it is, counting any uncovered draw of the conversation as seen, and let the Q2
sidebar fix eliminate the narrow strip at supported window sizes.

#### Why

Member B's strongest point—that a 656 px sidebar in a 720 px window leaves only 64 px of the 320 px pane visible—is
eliminated at the root by Q2's sidebar auto-narrowing (`296 + 320 = 616 <= 720`). Even without Q2, or in a window forced
below 616 px, `plans/queue/stop-first-then-clear.md` (already in flight) removes `/clear`'s prompt-discard risk so it
only starts a fresh conversation on an idle agent. Requiring the full 320 px pane inside the window (Option B) would
refuse deliberate `/clear` presses whenever even a few pixels on the right edge are clipped, and mouse clicks on
`/clear` wouldn't scroll and would silently dead-end until the user scrolled manually.

#### What the user would still run into

Until Q2's sidebar fix lands, or if a window manager forces the window below 616 px, `/clear` can run while only a strip
of the chat pane is visible. This is avoidable (through Q2 plus a pane-bounds gate for forced sizes), and small because
the narrow strip is plainly visible and `/clear` is losing its queue-discard behavior.

#### Doubts

None.

#### What changed

Held Option A. Member B's best argument (only 64 px visible at 720 px) is cured at the source by Q2's sidebar fix;
adding a full-pane bounds gate to `/clear` would still reject deliberate commands in readable clipped windows and
dead-end clicks for shrinking risk.

Option: A Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

After this work, keys and clicks in the chat view act on what I've seen. The remaining oddity is a sent message
containing only an invisible character. Pressing Up would land on what looks like an empty box, and the arrows would
keep moving through old messages instead of a permission request's answers. I can't picture sending such a message on
purpose. If it happened, pressing Down or clicking the answer would get me out.

#### Decision

Nothing else needs to happen beyond the follow-ups in Q1 and Q2.

#### Why

The invisible-character case needs an accidental, meaningless message and then a walk back to it while a permission
request waits. Nothing is lost or wrongly approved. Pasting already strips hidden control characters, which removes one
way of creating it.

The effort brief mentions the old `/clear` problems only in a section marked as superseded, so nobody will be misled.
The documentation says nothing false, and the next docs refresh can mention the new behavior.

Taking back a queued message from an outdated view does nothing and gives no message. The message stays visibly queued,
and I can take it back once the view updates. `keep-typed-messages` is already planned to rework how messages are
tracked.

#### What the user would still run into

- Up can stop on a message that looks empty. Treating invisible characters as blank would fix it. Almost nobody would
  meet it, so it is small.
- A take-back at the moment of an internal reconnect is ignored without a word, and the message could be sent if its
  turn comes first. A note like the one in Q1 would cover it. It needs a rare fault at that moment, so it is small.

#### Doubts

I read the report, the rules and the relevant code, not every line of all six changes.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I queue "now delete the old folder", realize it's the wrong folder and press Escape to take it back. The connection
drops and returns. The message is still queued, but I think I withdrew it and switch to another session. The agent then
acts on it. I'd be upset, especially because Farhelm could see that the message was still there.

#### Decision

Add take-backs to the Q1 follow-up. If a reconnect interrupts one, Farhelm says whether the message is still queued or
has already gone to the agent. It doesn't retry or stop anything by itself.

#### Why

After a reconnect, the app already looks up the message I tried to withdraw. When it finds it, still queued or already
sent, it says nothing. The answer is in hand, so reporting it is cheap.

The consequence can be worse than in Q1: an agent carries out an instruction I tried to cancel. An ordinary connection
drop is enough to cause it. The pending `keep-typed-messages` plan keeps the silence, so it won't fix this on its own.

I'd still leave the invisible-character message alone.

#### What the user would still run into

- If the message goes to the agent before I read the note, I can only stop the agent. This is necessary, because a
  message already delivered can't be recalled.
- Up can still stop on a message that looks empty. Treating invisible characters as blank would fix it. Nobody sends
  such a message on purpose, so it is small.

#### Doubts

The landed plan kept this silence on purpose, so the maintainer may see it as settled. I think that choice considered
the queue moving on by itself, not a lost connection.

#### What changed

B changed my mind. I had called this a rare fault, but the code treats any reconnect the same way, and an unwanted
instruction can run. B is also right that the paste fix may not cover the chat's message box, so I no longer rely on it.

Option: B Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I queue a follow-up, realize it names the wrong folder and press Escape to take it back. Farhelm reconnects and the
message stays queued. If I turn to another session, the agent could act on the instruction I thought I'd withdrawn.

I'd want a clear warning while there's still a chance to correct it.

#### Decision

Add failed take-backs to the reconnect follow-up. When Farhelm can tell that the message I tried to withdraw is still
queued or has already gone to the agent, tell me which happened. Never turn that press into an instruction to stop
something else.

#### Why

This case is deliberately silent in the landed plan and remains so in the pending work on keeping typed messages. The
existing app can already recognize the same message in the refreshed queue or conversation. Its tests expressly expect
no note in either case.

A queue moving on just before Escape is an understandable race. A reconnect leaving the same message queued after I
asked to withdraw it deserves an explanation. Reporting that outcome requires no automatic retry or change to which
message Escape targets.

I'd leave the invisible-character history case alone. The paste fix concerns terminal input and doesn't establish that
chat filters invisible Unicode. But this takes a message with no visible text that nevertheless contains such a
character, followed by recalling it around a permission request. The character also makes the editor count as occupied,
so Enter won't directly approve the request.

#### What the user would still run into

An invisible-only entry can still make the arrows appear to misbehave. A visible indication that I'm browsing history
would address that without throwing away text. The combination above makes it a small remaining inconvenience.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: B, final answer

#### As the user

I queue a follow-up, realize it names the wrong folder and press Escape to take it back. Farhelm reconnects. I switch
sessions expecting the instruction to have been withdrawn. The agent could start work on the wrong folder before I
return.

I'd want a warning while I still have a chance to intervene.

#### Decision

Include interrupted take-backs in the reconnect follow-up. Tell me when the message I tried to withdraw is still queued
or has already been sent. Never interpret that attempt as permission to stop a different turn.

#### Why

The pending `keep-typed-messages` plan already remembers which message I asked to withdraw and distinguishes waiting,
sent and successfully withdrawn messages after a reconnect. It explicitly leaves the first two outcomes without an
explanation of the failed take-back.

Use that information for a note. Distinguish a message sent from one the agent is known to have read. There's no need
for another tracking mechanism.

I'd leave the invisible-character history case alone. The paste change covers terminal controls and doesn't establish
that chat removes invisible Unicode. Even so, the problem requires recalling an apparently empty message containing such
a character while navigating a permission request.

#### What the user would still run into

A take-back cannot undo work the agent has already begun. An invisible-only history entry can still confuse arrow
navigation. A visible history indicator would address that uncommon inconvenience without discarding text.

#### Doubts

None.

#### What changed

I checked A's argument that the refreshed queue already shows the outcome. It does, but it can empty again before I
look. The pending plan already knows enough to explain that my withdrawal failed. That makes the additional cost small
enough to justify the warning.

Option: B Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

With all six changes from this plan in place, `/clear` waits until the conversation is on screen, stale views cannot
approve reused requests, Up skips file-only messages so arrow keys reach permission answers, cut-off permission buttons
scroll into view before answering, and older sessions that lost output withhold Allow. Beyond Q1–Q4, nothing left over
from this plan gets in the way of normal use.

#### Decision

Nothing else needs to happen beyond Q1–Q4.

#### Why

Inspecting all six commits, the plan, the report, and the landing leftovers turns up no other meaningful gap.
`recallable` in `view.rs` uses `trim()`, so a message containing solely an invisible non-whitespace character (such as a
zero-width space) could still appear in Up history, but nobody types such a message intentionally and paste already
strips control characters (#6141); fixing it is not worth a follow-up (principle 8).
`efforts/direct-agent-slash-and-clear.md` lists the two old `/clear` items only inside its dated 2026-12-23 historical
assessment, which is a superseded snapshot and should stay untouched. Leaving the docs pages for the next refresh
matches principle 16, as nothing currently written there is wrong.

#### What the user would still run into

A message containing only an invisible non-whitespace character can still stop Up history (avoidable by filtering
default-ignorable characters in `recallable`; small because nobody sends one on purpose). The docs pages do not yet
mention that `/clear` waits for the conversation to appear or that Up skips file-only messages (avoidable; small).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

I queue a follow-up message, realize it names the wrong folder, and press Escape to take it back. Right then Farhelm
reconnects, and my take-back is silently ignored—the message stays queued or already went to the agent. If I switch to
another session thinking I withdrew it, the agent can run an instruction I tried to cancel. I want a clear note telling
me the take-back didn't happen and whether the message is still queued or already sent.

#### Decision

Include failed take-backs across a reconnect in the Q1 reconnect-notice follow-up: when Farhelm reconnects and sees that
a message the user asked to take back is still queued or already went to the agent, show a clear note saying which
happened, without retrying automatically or changing what Escape targets. Leave the invisible-character history quirk,
the superseded effort brief section, and the docs refresh alone.

#### Why

Checking `view.rs` (`settle_stale`, `Transcript::has_prompt`) and `plans/queue/keep-typed-messages.md` confirms Member
B's fact: both today and in pending `keep-typed-messages`, the app already tracks a pending take-back by prompt ID and
already checks whether that exact prompt is still `Waiting` or already `Sent` in the refreshed snapshot—yet explicitly
drops it without a word. Unlike an invisible-only message in Up history (rare and harmless), a silently dropped
take-back can let the agent execute an instruction the user thought they had cancelled, and it occurs on _any_
reconnect, not just the rare internal host rebuild that PR #6170 kept silent. Emitting a clear note from the outbox
settlement check `keep-typed-messages` already runs costs almost nothing alongside Q1's reconnect notices and directly
honors principle 5 ("Don't fail silently").

#### What the user would still run into

A message containing only an invisible non-whitespace character can still enter Up history (avoidable by filtering
default-ignorable characters in `recallable`; small because nobody sends one on purpose). Docs pages don't yet mention
the `/clear` wait or Up skipping file-only messages (avoidable; small).

#### Doubts

None.

#### What changed

Changed from Option A to Option B, adopting Member B's finding on failed take-backs across reconnects. In Round 1 I
missed that both `settle_stale` today and `keep-typed-messages`'s outbox table deliberately keep a reconnect-interrupted
take-back silent even though the app already holds the prompt ID and knows whether it stayed queued or went to the
agent. Folding that notice into the Q1 follow-up closes a real silent-failure hazard at negligible cost.

Option: B Confidence: confident Limits: small
