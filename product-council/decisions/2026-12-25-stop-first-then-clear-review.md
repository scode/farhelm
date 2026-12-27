# Follow-ups after making stopping and /clear work step by step in chat sessions

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of stop-first-then-clear
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

In chat sessions, pressing Escape now acts only on the work, queued message, or prompt that was actually shown on screen
when you pressed it, and `/clear` refuses to run while an agent is busy instead of throwing away waiting messages —
telling you to press Escape until the agent is idle and try again. Seven follow-up questions came out of reviewing these
changes:

1. **Escape when an approval dialog overlaps a waiting permission request:** Pressing Escape in a chat session is meant
   to bring a busy agent back to idle from nearly every state, including refusing a permission request waiting while no
   turn is actively running. One added exception keeps Escape from refusing that waiting permission request while an
   approval dialog (asking you to allow another agent to control Farhelm) is open at the top of the window, because the
   dialog can cover the permission bar and Escape would otherwise silently deny something you cannot see. Stopping an
   actively running turn with Escape still works while an approval dialog is open, and once you answer the approval
   dialog, Escape refuses the waiting permission request as normal. Should Farhelm keep this exception with no extra
   message, keep it and show a brief note explaining why Escape did nothing, or remove the exception so Escape refuses
   the waiting permission request anyway?
2. **Silent stop attempts while disconnected, and unexplained waits during a slow stop:** Pressing Escape or Ctrl+C to
   stop a working agent while the connection is down does nothing and shows no message, whereas pressing Enter to send a
   message tells you Farhelm is not connected. Also, when you stop a turn that takes a few seconds to wind down and send
   a new message in the meantime, that message sits in the queued list with no explanation of why it is waiting; and
   when you press Escape to take back a queued message, nothing shows that Farhelm is waiting for the host to confirm.
   Should Farhelm leave these gaps alone, leave them on the ordinary backlog to be prioritized later, or plan a
   dedicated follow-up once the work already underway to reliably track every typed message finishes?
3. **No visible way to stop a running chat turn during normal use:** While a chat agent is working, the status line
   above the message box simply says "Working" with no Stop button, and the small "Esc cancels the turn" hint in the row
   below the message box is hidden whenever that row already shows a model, setting, or queued message — which is almost
   always true. The Keyboard shortcuts help sheet also omits stopping a chat turn and taking back a queued message.
   Today, a user who wants to interrupt a turn has to already know about Escape, or discover it only after trying
   `/clear` and reading its refusal message. Should Farhelm leave this alone, leave it on the ordinary backlog, or plan
   a follow-up to add a visible Stop turn control and update Keyboard shortcuts?
4. **Four older `/clear` failure warnings still ending in "; it goes on as before":** Two `/clear` interruption warnings
   were updated to end cleanly with "This conversation continues." Four older `/clear` failure warnings (when the agent
   refuses to start a fresh conversation or hands back an unusable new conversation) still end with the slightly
   ambiguous wording "; it goes on as before". Should Farhelm leave them alone for good, update them the next time that
   part of the host is changed for a functional reason, or schedule a small cleanup now?
5. **`/clear` refusals beside the message box not spoken automatically by screen readers:** When you press Enter on
   `/clear` while an agent is busy, Farhelm keeps `/clear` in the message box and shows an immediate refusal line beside
   the box telling you to press Escape first. Screen-reader users can navigate to that line, but screen readers do not
   announce it automatically when it appears. Other immediate refusal lines beside the message box currently behave the
   same way. Should Farhelm leave this as is, or plan a small accessibility follow-up (bundled with item 6) so screen
   readers automatically speak these refusals without interrupting current speech?
6. **Ended and loading status lines not spoken automatically by screen readers:** When a chat agent ends (so the message
   box disappears) or while a conversation is still loading, Farhelm shows a status line explaining why you cannot type.
   Both lines were meant to be announced automatically so a screen-reader user hears why the message box disappeared (as
   their code comments claim), but in practice neither line triggers an automatic announcement. Should Farhelm leave the
   behavior as is and correct the comments, leave it on the ordinary backlog, or bundle a small accessibility follow-up
   with item 5 so both status lines announce automatically?
7. **Anything else needed after these changes:** Beyond items 1 through 6 (and excluding work already scheduled to track
   typed messages reliably, keep the user's slash-menu choice, and later prepare a fresh conversation in the background
   during `/clear`), does anything else in these changes need a fix, follow-up, or decision?

## As the user

1. My chat agent is idle between turns and asks permission to run a command, and at the same moment an approval dialog
   asking about another agent's Farhelm command opens at the top of the window. In a tall window I can still see the
   permission bar below it: its buttons are dimmed and it says "Answer the approval above first." In a short window the
   approval dialog hides the permission bar completely. I press Escape (perhaps right after `/clear` told me to answer
   the permission request or press Escape) and nothing happens. I do not want Escape silently refusing a request I
   cannot see, and the approval dialog sitting in front of me is the clear next thing to answer — after which Escape
   works as usual.
2. My agent starts doing the wrong thing right as my connection drops. I press Escape and get total silence — unlike
   Enter, which tells me I am disconnected — so I might walk away believing the agent stopped while it keeps editing
   files. Another time, I stop a slow turn and send a correction right away. Normally this agent accepts messages while
   working, so seeing my correction sit in the queued list with no reason is confusing; and when I press Escape over a
   slow link to take a queued message back, nothing tells me the take-back is under way.
3. My chat agent heads down the wrong path and I want to interrupt it now. The status line above the message box only
   says "Working", with no Stop button and no Escape hint. The only Stop button I see is the session's Stop button in
   the header, which ends the whole session and closes my terminal tabs. I open Keyboard shortcuts and find no entry for
   stopping a turn or taking back a queued message. I should not have to risk killing the session or discover Escape
   only by trying `/clear` first.
4. I run `/clear` and the agent fails to start a fresh conversation. Farhelm warns me: "The conversation was not
   cleared: the agent could not start a new one (…); it goes on as before." Starting with "The conversation was not
   cleared" tells me I am still in the old conversation, even though "it" is slightly awkward right after mentioning a
   new one and "This conversation continues." would read cleaner.
5. Using a screen reader, I type `/clear` and press Enter while the agent is busy. My text stays in the message box and
   I hear nothing at all. I do not know whether the command ran, stalled, or failed until I explore the screen and find
   the amber refusal line beside the box telling me to press Escape first — the same silence I get when sending a normal
   message is refused right next to the box.
6. Using a screen reader, I open a long conversation while it is still catching up, or the agent exits while I am typing
   and the message box disappears. Keys stop working and nothing tells me why I can no longer type or whether the
   transcript is still readable above. At the same time, when switching quickly to a fast-loading session, I do not want
   a noisy loading announcement on every switch.
7. I type `/clear` while my agent is working, read the amber warning beside the message box ("the agent is still
   working. Press Escape until it stops, then try again"), and press Escape. The agent stops and goes idle, yet that
   amber warning stays on screen claiming the agent is still working and telling me to press Escape — making me wonder
   whether the stop failed or whether I should press Escape again. Separately, if a permission request arrived behind an
   open approval dialog and that dialog just closed, I expect the permission request to actually appear on screen before
   pressing Escape can refuse it.

## Decision

1. **Escape when an approval dialog overlaps a waiting permission request — tentative (recommendation):** Keep the
   exception as implemented, with no extra message. While an approval dialog is open, pressing Escape continues to stop
   a running turn, but does not refuse a permission request waiting between turns until the approval dialog is answered.
   Removing the exception was turned down unanimously because it would let Escape silently refuse a permission request
   hidden behind the approval dialog. Adding a second notice guaranteed never to be covered by approval dialogs was
   turned down by the majority because the permission bar already shows "Answer the approval above first" whenever
   visible, the approval dialog itself sits right in front of you in a short window, and checking whether the existing
   blocked-permission line should speak to screen readers fits better in the accessibility follow-up under items 5
   and 6.
   - _Limits:_ In a short window where the approval dialog hides the permission bar — or right after `/clear` tells you
     to answer the request or press Escape — pressing Escape appears to do nothing until you answer the approval dialog
     (avoidable by showing an uncovered notice or having `/clear` name the approval dialog; small, because this
     combination is rare and the blocking approval dialog is right in front of you). An approval dialog for an unrelated
     session still holds up this session's permission request even when both are visible on screen (avoidable by
     checking actual overlap or letting you defer an approval, already declined by the maintainer; small).
2. **Silent stop attempts while disconnected, and unexplained waits during a slow stop — confident:** Plan a dedicated
   follow-up once the ongoing message-tracking work finishes — paired with an already-planned follow-up for stops cut
   off by a reconnect — so that:
   - pressing Escape or Ctrl+C to stop visible work while disconnected tells you the agent was not stopped (leaving idle
     Escape silent and preserving ordinary copying, draft clearing, and dialog dismissal);
   - a queued message waiting for a stopped turn to finish says so (including after reconnecting or reopening the app);
     and
   - taking back a queued message shows progress when waiting for the host takes noticeably long. Leaving these gaps
     alone or on the ordinary backlog was turned down because silent stop failures carry the highest cost — you may walk
     away believing the agent stopped while it keeps editing files — and waiting until the ongoing message-tracking work
     finishes avoids rewriting parts of the chat screen that work is actively replacing.
   - _Limits:_ While disconnected, Farhelm can only tell you the stop was not sent, not whether the agent is still
     running on the unreachable host, and must never replay the stop later against newer work (necessary). If an agent
     ignores a stop request, messages sent afterward still wait until you take them back or restart the session
     (necessary, to avoid delivering messages out of order while cancelling; the status line above the message box
     already offers Restart after ten seconds). Until the follow-up finishes after the message-tracking work, the silent
     disconnected stop remains (avoidable by fixing it sooner, turned down to avoid throwaway work; small, because the
     wait is short).
3. **No visible way to stop a running chat turn during normal use — confident:** Plan a follow-up (once the ongoing
   message-tracking work finishes) to show a keyboard-accessible "Stop turn" button on the status line above the message
   box whenever a turn is running — keeping the full "Stop turn" label so it is not mistaken for the session's Stop
   button, with Escape named on it or in its help — add a visible cue beside queued messages showing that Escape takes
   them back and noting that stopping a turn leaves queued messages to run next, and add both stopping a turn and taking
   back queued messages to Keyboard shortcuts. Leaving it alone or relying on the existing Escape hint below the message
   box was turned down because `/clear` now depends on knowing how to stop the agent, the only visible Stop button
   destroys the whole session, and the existing Escape hint is hidden almost all the time.
   - _Limits:_ Clicking "Stop turn" leaves queued messages in place so they run once the turn ends (whereas Escape takes
     queued messages back first), and cancelling an Antigravity agent turn can also end background commands carried over
     from earlier turns (avoidable for queued messages by holding them back, which is tracked separately, and necessary
     because Antigravity itself decides what happens to commands it started; small, mitigated by noting both in the
     button's help and beside queued messages). On very narrow panes, tight horizontal space alongside the status,
     elapsed time, and current tool name may require a compact layout or wrapping (necessary; small). A turn can finish
     before the stop arrives, so the button must still leave any newer turn untouched (necessary).
4. **Four older `/clear` failure warnings still ending in "; it goes on as before" — tentative (recommendation):** Leave
   the four warnings as they are for now, and change their ending to "This conversation continues." the next time that
   part of the host is edited for a functional reason. Scheduling a standalone cleanup or folding it into the other chat
   follow-ups was turned down by the majority because those follow-ups change only the desktop app while these warnings
   come from the host, and all four warnings open with "The conversation was not cleared" so the meaning is already
   clear on rare failure paths.
   - _Limits:_ Until that part of the host is next edited, those four rare warnings keep the slightly awkward and
     inconsistent "; it goes on as before" ending, and because no separate task tracks the wording change, it could be
     overlooked (avoidable by scheduling a small cleanup now; small, because the opening words are unambiguous and the
     failures are uncommon).
5. **`/clear` refusals beside the message box not spoken automatically by screen readers — confident:** Bundle a small
   accessibility follow-up with item 6 so immediate `/clear` refusals are automatically announced to screen readers in
   turn without interrupting current speech or moving focus — re-announcing if pressing Enter triggers the same refusal
   again — and apply the same automatic announcement to the other refusal and warning lines shown beside the message
   box. Leaving them silent was turned down because pressing Enter and hearing nothing while the text stays in the box
   is a silent failure for screen-reader users, and fixing only `/clear` would leave identical message refusals right
   beside it silent.
   - _Limits:_ A screen reader turned on after a refusal is already on screen still requires navigating to read it, and
     exact speech timing depends on the user's screen reader and settings (necessary, to avoid unsolicited speech on
     connect; small, and pressing Enter again repeats the refusal). Refusals in other parts of Farhelm remain silent
     until a separate broader accessibility pass covers them (avoidable; already tracked separately, small here).
     Automated tests verify what Farhelm exposes to screen readers rather than live VoiceOver or Orca speech (avoidable
     by manual spot-checking; small).
6. **Ended and loading status lines not spoken automatically by screen readers — confident:** Bundle with item 5 so both
   the status line that replaces the message box when an agent ends, fails, or loses its session and the initial loading
   status line are automatically announced to screen readers without interrupting current speech (once per change,
   without repeating every time the screen refreshes or reading elapsed times), while keeping them readable by
   navigation. Suppress noisy announcements on instant loads with a brief delay if straightforward, and keep initial
   loading distinct from automatic reconnects. Leaving both silent and editing the comments was turned down because
   losing the message box with no spoken explanation is disorienting and contradicts what those lines were meant to do.
   - _Limits:_ On a very fast load, either a brief delay skips speaking the loading line (intended, since the
     conversation arrives a moment later) or, without a delay, the loading line may announce briefly right as the
     transcript appears (avoidable with a brief delay; small). Automated checks verify what Farhelm exposes to screen
     readers rather than live VoiceOver or Orca speech (avoidable by live testing; small).
7. **Anything else needed after these changes — confident:** Plan a small fix (fitting cleanly with the item 5/6
   accessibility follow-up) to automatically clear a `/clear` refusal beside the message box as soon as the obstacle
   that caused it is gone — when the agent goes idle, or when a waiting permission request, question, setting change, or
   in-progress clear finishes (and updating or clearing it if one obstacle gives way to another). While making that
   change, two members also recommend ensuring a permission request that first arrived behind an approval dialog must
   actually appear uncovered on screen before Escape can refuse it (without adding an extra wait), and the third member
   would not object. Leave the remaining minor leftovers alone: three website guides (covering Antigravity, working in a
   session, and keyboard shortcuts) that still describe older `/clear` behavior wait for the next routine docs update; a
   rare dropped-connection warning edge case is already being rebuilt by the ongoing message-tracking work; messages
   typed after a failing `/clear` still going to the old conversation are already on the backlog; and abandoning a
   stalled `/clear` leaving an unused conversation inside the agent belongs with the later background-`/clear` work.
   - _Limits:_ If a turn finishes on its own right after you press Enter on `/clear`, clearing the refusal right away
     leaves `/clear` in the box ready for Enter without a lingering note explaining why it did not run (avoidable by
     holding the note briefly; small, matching how other immediate refusals already behave). Waiting until the
     permission request has appeared uncovered after an approval dialog closes is necessary so it is actually shown
     first; without a longer safety pause (which the maintainer declined), pressing Escape a moment after the dialog
     closes can still refuse a request before you finish reading it (avoidable with a pause; small, because the timing
     is rare and you can ask the agent again). Three website guides keep older `/clear` wording until the next docs
     update (avoidable by editing them now; small, because the old warnings err on the safe side). Abandoning a stalled
     `/clear` can still leave an unused conversation inside the agent (necessary for now, left to investigate with later
     background-`/clear` work).

## Why

1. **Q1:** Keeping the exception preserves `R-WSGMQ` ("never act on what you can't see") while still letting Escape stop
   a running turn (`stoppable_drawn` only populates `request` when `turn.is_none()`). The brief said Escape "silently
   does nothing", which omitted that `ask_bar` in `crates/gui/farhelm-gui/src/direct_agent/view.rs` already dims its
   buttons and displays `"Answer the approval above first"` whenever an approval dialog (`approval_card_open`) is open,
   and its hover text and spoken labels say the same. Adding a second notice guaranteed never to be covered by approval
   cards — with its own auto-clear lifecycle when dialogs close — would add UI complexity for a rare triple coincidence
   (between-turn permission request, open approval card, and a short window covering `ask_bar`) where the blocking
   dialog is literally in front of the user. Checking whether the existing `ASK_BLOCKED_ID` line should be politely
   announced fits naturally into the Q5/Q6 accessibility pass.
2. **Q2:** A silent stop failure violates `product-council/decisions/2026-12-24-no-silent-failures.md` at the worst
   possible moment: a user who believes the agent stopped may walk away while it keeps making changes. On the host,
   `crates/farhelm-supervisor/src/direct_agent/acp.rs` already tracks when `mid_turn_open` closes after `cancel_sent`,
   so the app can explain waiting prompts accurately even after a reconnect or reopen instead of relying on local
   ephemeral state. Waiting until `keep-typed-messages` lands avoids throwing away work in `view.rs`, because that plan
   replaces `Retracting` and `InFlight` with a unified host-tracked outbox that makes a slow `taking back…` indicator
   cheap, and it pairs directly with the existing post-`keep-typed-messages` TODO for reconnect-interrupted stops,
   setting changes, `/clear`, and take-backs.
3. **Q3:** Because `stop-first-then-clear` now makes `/clear` refuse while busy and point users to Escape, hiding how to
   stop a turn is worse than before — especially when the only visible "Stop" button destroys the whole session and its
   terminal tabs. In `crates/gui/farhelm-gui/src/direct_agent/view/prompt_strip.rs`, `"Esc cancels the turn"` only
   renders when `settings.is_empty() && queued.is_none()`, which is almost never true for Antigravity (and will get
   tighter with Codex). Meanwhile, `crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs` (`dock_controls`)
   already builds a `Stop turn` button using the shown-frame target check (`stop_turn_shown`), just gated on a waiting
   question form. Extending that control to any running turn without stealing editor focus, adding a queued-row Escape
   cue, and updating `crates/gui/farhelm-gui/src/shortcuts.rs` fixes a high-frequency gap cheaply once
   `keep-typed-messages` finishes modifying the same screen.
4. **Q4:** All four warnings share one format string in `keep_conversation` in
   `crates/farhelm-supervisor/src/direct_agent/acp.rs` (right above the two `clear_cut_short` warnings that already end
   with `"This conversation continues."`), and every call site runs before switching conversations. Even though the edit
   is one line, all four warnings open unambiguously with `"The conversation was not cleared"` on rare agent-refusal
   paths. Because Q2, Q3, Q5/Q6, and Q7 are all desktop-app changes in `farhelm-gui`, bundling a supervisor change into
   them widens a GUI follow-up across crates and test suites, while spinning up a standalone plan adds review and
   landing overhead for minor polish. Both `keep-typed-messages` and the later background `/clear` work touch this same
   clear-failure path in `acp.rs`, giving a natural opportunity to update the string.
5. **Q5:** Telling a screen reader less than the screen shows is a silent failure
   (`2026-12-24-keyboard-and-screen-readers.md`). The fix is cheap: `HostSentence` already has
   `.announced(Live::Polite)` (used by `ACTIVITY_SAID_ID` and failed uploads), which `clear_notes()` and
   `prompt_warnings()` in `crates/gui/farhelm-gui/src/direct_agent/view.rs` simply omit. Applying it across the sibling
   editor-adjacent notices (`self.clear_refusal`, `self.refusal`, `self.attachment_refusal`, `self.late_paste`,
   `self.unsent`, `self.uncertain_before_clear`) keeps one consistent rule beside the message box, and tying each
   refused submission to a sequence bump (per `R-AMCX3`) ensures repeated Enter presses re-announce unchanged text
   without repeating on redraws.
6. **Q6:** Losing the message box when an agent exits, fails, or loses its session without a spoken reason is
   disorienting. Both `CONNECTING_ID` and `ENDED_ID` in `crates/gui/farhelm-gui/src/direct_agent/view.rs` already carry
   comments saying they are announced, but they only set `Role::Status`, which triggers no automatic announcement on
   macOS or Linux (`screen-readers-hear-changes` established that `host_text::announced(..., Live::Polite)` with
   `aria_value` is required). Fixing both uses the exact same helper as Q5 in the same file (and can check
   `ASK_BLOCKED_ID` and question-form status/alert lines at the same time). Suppressing the loading announcement during
   instant loads avoids chatter on routine session switches while keeping initial loading distinct from automatic
   reconnect attempts.
7. **Q7:** Two real bugs introduced by `stop-first-then-clear` in `crates/gui/farhelm-gui/src/direct_agent/view.rs` were
   verified directly in source and are not covered by Q1–Q6 or queued plans. First, `self.clear_refusal` auto-retires
   `NOT_READY_TEXT`, `NOT_CONNECTED_TEXT`, and `PICK_GONE_TEXT` when their causes clear, but stores `ClearObstacle`
   refusals as plain text and leaves `"the agent is still working. Press Escape until it stops, then try again"` on
   screen after Escape brings the agent to idle — contradicting the live screen during the exact recovery sequence the
   plan teaches. Tracking the active `ClearObstacle` and retiring or updating it when `self.clear_obstacle()` clears or
   changes is small and fits into the Q5/Q6 `view.rs` follow-up. Second, `stoppable_drawn` records a between-turn
   permission request even while `approval_card_open(cx)` is true, and closing the approval card calls `disarm_guards()`
   without clearing `escape_frame`, letting Escape act before an uncovered frame of the request is drawn; filtering
   `request` out of `stoppable_drawn` while `approval_card_open(cx)` is true closes that hole in roughly one line
   without adding the 400 ms answer delay. The remaining report leftovers (three outdated website guides picked up by
   the next docs refresh, the rare dropped-connection warning rebuilt by `keep-typed-messages`, an unused agent
   conversation after abandoning `/clear` left for background `/clear`, and post-failed-`/clear` messages already in the
   review queue) need no separate action.

## Where the members differed

- **Q1:** A and C chose Option A (keep the exception, no extra message) in both rounds; B chose Option B (brief
  uncovered, screen-reader-announced note on blocked Escape) in both rounds. All three rejected Option C from the start.
  After the chair verified that `ask_bar` already shows `"Answer the approval above first"` when visible, nobody moved
  in round 2. The best argument against A is B's point that Farhelm's own `/clear` refusal can tell you to press Escape
  while a short window hides the permission bar's explanation, leaving Escape silently unresponsive; A and C judged that
  triple coincidence too rare to justify a new always-uncovered notice layer when the approval dialog sits directly in
  front of the user.
- **Q2:** All three members agreed unanimously and confidently on Option C from round 1.
- **Q3:** All three members agreed unanimously and confidently on Option C from round 1.
- **Q4:** In round 1, A and C chose Option B (update on the next functional edit to `acp.rs`) while B chose Option C
  (bundle into the next small batch of chat-feedback fixes). In round 2, A and B swapped positions: A moved to Option C
  arguing that an unrecorded intention is easily forgotten and Q7 already opens a small fix batch, while B moved to
  Option B after seeing C's point that `keep-typed-messages` and background `/clear` both touch `acp.rs`'s clear path
  whereas Q2, Q3, Q5/Q6, and Q7 live in `farhelm-gui`. C held Option B, leaving a 2–1 majority for B. The best argument
  against B is A's point that without a tracked task, a one-line wording cleanup can easily be forgotten.
- **Q5:** All three members agreed unanimously and confidently on Option B from round 1, and all three independently
  recommended applying polite announcements across the sibling refusal lines beside the message box and re-announcing on
  repeated Enter.
- **Q6:** All three members agreed unanimously and confidently on Option C from round 1.
- **Q7:** In round 1, A chose Option A (nothing else needed), C chose Option B for the stale local `/clear` obstacle
  refusal, and B chose Option B for both the stale `/clear` refusal and the uncovered-frame gap in `stoppable_drawn`.
  After the chair verified both findings in `view.rs`, round 2 made Option B unanimous and confident: A moved to B on
  the stale `/clear` refusal, and C adopted B's uncovered-frame finding too. A remained skeptical that a one-frame
  window after an approval dialog closes makes a practical difference without a longer delay, though noted it would not
  object if someone is already editing that code. The best argument against fixing the uncovered-frame gap is A's point
  that nobody can read a permission request in one frame anyway; B and C countered that filtering it out of
  `stoppable_drawn` while an approval card is open takes roughly one line and closes a real hole in Q1's guard.

## Members' answers

### Q1: A, first answer

#### As the user

My agent has asked permission to run a command, and an approval dialog about another session opens at the top. I press
Escape to refuse the command, and nothing happens. If I can still see the request, its buttons are dim and it says
"Answer the approval above first". If the dialog hides the request, I certainly don't want Escape to refuse something I
can't read. I'd answer the dialog and press Escape again.

#### Decision

Keep the exception, with no extra message. The request already says what to do.

#### Why

The brief says that Escape "silently does nothing", but that leaves something out. While an approval dialog is open, the
permission request replaces its line of keys with "Answer the approval above first". The buttons' hover text and spoken
names say the same. The maintainer chose those words for `y` and `n`, and they explain Escape just as well. B would add
a second message for the same state.

C would refuse something the user may never have seen. The case for C is "stop right now", but a running turn can still
be stopped while the dialog is open. Only a request with no turn running has to wait, and nothing is running then.

#### What the user would still run into

- When the dialog hides the request, its explanation is hidden too, so Escape seems dead until I answer the dialog. This
  is avoidable with a note elsewhere. It's small, because the dialog is in front of me and answering it takes a moment.
- An approval from an unrelated session holds up this request, even when the two don't overlap. This is avoidable, but
  the maintainer already decided it.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

An approval dialog about another session is open, and I press Escape to refuse my own agent's request. In a normal
window I see the request with dim buttons and "Answer the approval above first". In a short window the dialog covers the
request, and Escape seems to do nothing. The dialog in front of me is the obvious thing to deal with. After that, Escape
works.

#### Decision

Keep the exception, with no extra message.

#### Why

An extra message would help only when several things coincide: the agent asks for permission with no turn running, an
approval dialog is open, the dialog hides the request or its explanation, and I press Escape instead of answering the
dialog. Then the harm is one confusing key press, and nothing is lost.

The message isn't free. It needs a place that no dialog can cover, a rule for when it goes away, and a spoken version.
For someone using a screen reader, the request's buttons already say why they can't be used.

#### What the user would still run into

- In a short window, Escape does nothing visible until I answer the dialog. This is avoidable with B's note. It's small,
  because it's rare and the way out is on screen.
- If I use `/clear` in this state, the refusal says to answer the request or press Escape, and neither works until the
  dialog is gone. This is avoidable by naming the approval there. It's small for the same reason.

#### Doubts

If agents often ask for permission between turns, this would come up more than I assume.

#### What changed

Nothing in the decision. B's best point is that the state that blocks Escape can also hide the reason. That's true, but
the dialog itself then points to the next step. C noticed that the `/clear` advice is wrong in this state, so I added it
as a limit.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I tried to start over, and Farhelm told me to press Escape. Another agent has put an approval card over my chat. I press
Escape a few times and nothing changes. I don't know whether the agent is stuck or I'm pressing the wrong key. I
certainly wouldn't want those presses answering a question I haven't seen.

#### Decision

Keep the exception. When Escape would refuse a covered permission request, briefly explain that I need to deal with the
approval above first. Put the explanation somewhere the approval cannot cover, and announce it to screen readers.

#### Why

The approval card doesn't take focus. Escape can still reach the chat, and answering a hidden request would be
surprising even if the answer is always refusal.

The permission bar already says “Answer the approval above first,” following the maintainer's earlier decision about
overlapping approvals. That helps when I can see the bar. The very situation that warrants blocking Escape can also hide
that explanation.

A brief response to the blocked press is worthwhile. It should neither move focus nor require another dismissal.
Stopping a running turn should continue to work.

#### What the user would still run into

An unrelated approval can delay clearing a conversation even when the two requests happen to be visible together.
Removing that restriction would require letting the user put an approval aside or distinguishing actual overlap
reliably. The maintainer has already accepted this restriction. Given that it requires both requests to coincide and the
user to want to defer the approval, I consider it small.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I try `/clear` and Farhelm tells me to answer a permission request or press Escape. I press Escape and nothing happens.
There's an approval from another session at the top of the window. I don't know that it's the reason my usual shortcut
isn't working, especially since I can still type and stop running turns behind it.

#### Decision

Keep the exception and briefly explain a blocked Escape using the existing “Answer the approval above first” wording.
Make the explanation visible despite the approval and announce it politely to screen readers.

#### Why

The strongest reason to explain the press is that Farhelm can explicitly instruct me to press Escape while refusing to
act on it. The approval card alone doesn't explain that contradiction.

The permission bar already provides the right explanation when visible. Reuse it wherever possible. Avoid adding another
permanent line or moving the editor. A blocked press should bring the explanation to my attention, including when the
bar itself is obscured.

#### What the user would still run into

An unrelated approval still delays refusal of a permission request even when both are visible. Allowing approvals to be
put aside or reliably distinguishing actual overlap would remove that restriction. The maintainer has accepted it, and
it matters principally when I want to postpone one decision while resolving another. I consider it small.

#### Doubts

The benefit is modest if making the explanation visible above approval cards requires substantial new machinery.

#### What changed

A and C make a good case against duplicating an explanation that's already visible. I still favor feedback on the
blocked press because the existing explanation can be hidden, and the approval card doesn't otherwise prevent ordinary
chat interaction.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I have an Antigravity session open. Between turns, the agent happens to ask for permission to run something, and at the
same moment an approval dialog from another session opens at the top of Farhelm. If my window is tall enough to show the
permission bar below it, the bar's buttons are already dimmed and it says "Answer the approval above first." If my
window is short, the approval dialog covers the permission bar completely. If I press Escape, nothing happens to that
hidden permission request—and once I answer the approval dialog sitting in front of me, Escape works normally. I would
not want Escape to silently deny a permission request I cannot see, and answering the approval dialog in front of me is
already the obvious next step.

#### Decision

Keep this exception as implemented: while an approval dialog is open, Escape does not refuse a between-turn permission
request and adds no extra message.

#### Why

Blocking Escape from refusing an unseen permission request preserves the rule against acting on hidden prompts while
still letting Escape stop a running turn. Adding a dedicated follow-up note for this edge case is not worth the
complexity: it only happens when two rare conditions coincide—a permission request with no turn open (`stoppable_drawn`
only populates `request` when `turn.is_none()`) and an open agent approval card (`approval_card_open`). Whenever the
permission bar is visible, `ask_bar` already dims its buttons and displays "Answer the approval above first." Adding
another ephemeral notice above the editor would require new auto-clear state when approval dialogs close and compete for
vertical space in narrow panes.

#### What the user would still run into

If a short window hides the permission bar behind an approval dialog—or if the user tries `/clear`, sees "Answer the
request or press Escape," and presses Escape—Escape silently does nothing until the approval dialog is answered. Showing
a temporary note (or having `/clear` name the approval dialog) would avoid this, and checking actual overlap would avoid
holding back un-obscured requests (already settled by the maintainer). Both are small because the intersection is rare
and answering the visible approval dialog clears it immediately.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

Between turns, my Antigravity agent asks permission to run a command while an approval dialog from another session is
open at the top of Farhelm. Whenever the permission bar is visible below the dialog, its buttons are dimmed and it
already says "Answer the approval above first." If my window is short enough that the dialog hides the permission bar,
the approval dialog itself sits right in front of me. Pressing Escape does not silently deny a request I cannot see, and
answering the dialog in front of me immediately lets Escape work again.

#### Decision

Keep the exception as implemented: while an approval dialog is open, Escape does not refuse a between-turn permission
request and shows no separate message.

#### Why

Blocking Escape on a covered request protects against silently acting on something unseen while still allowing Escape to
stop any running turn. Member B's best point is that a short window can hide the permission bar's existing "Answer the
approval above first" line, and screen readers don't hear it automatically today. However, this only occurs when three
things coincide: a rare between-turn permission request (`turn.is_none()`), an open agent approval card, and a short
window covering the bar. Placing a second notice guaranteed never to be covered by approval cards—with its own
auto-clear lifecycle when dialogs close—adds UI complexity for a tiny, low-harm case where the blocking dialog is
literally in front of the user. The screen-reader gap is better handled by checking whether the existing
`ASK_BLOCKED_ID` line should be politely announced in the bundled Q5/Q6 pass rather than inventing a second message.

#### What the user would still run into

If a short window hides the permission bar behind an approval dialog, Escape does nothing without a separate explanation
until the dialog is answered. Adding a new always-visible notice would avoid this, and checking actual overlap would
avoid blocking visible requests (already settled by the maintainer). Both are small because the overlap is rare and
answering the visible dialog clears it immediately.

#### Doubts

None.

#### What changed

Nothing changed my vote. Member B rightly highlighted that a short window can hide the permission bar's existing
explanation and that screen readers don't hear it automatically, but the triple-rare intersection doesn't justify a new
notice layer, and the screen-reader side can be addressed on the existing `ASK_BLOCKED_ID` line in Q5/Q6.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

The agent is doing something wrong just as my laptop loses its connection. I press Escape and nothing tells me that the
stop went nowhere. I may walk away thinking I stopped it while it keeps editing files. Enter would have told me.

Another time I stop a turn, type a correction, and see only "queued". I'd wonder whether my stop worked, and whether the
correction will ever go.

#### Decision

After `keep-typed-messages` lands, fix all three gaps together with the already planned note about stops cut off by a
reconnect:

- Escape or Ctrl+C while disconnected says that the agent was not stopped.
- A message waiting for a stopped turn to end says so.
- A slow take-back shows that it's under way.

#### Why

A stop is the action where silence costs most, because the user acts on the belief that it worked. The maintainer has
already ruled that whatever is dropped is reported where you acted.

`TODO.md` already has a follow-up for a stop, setting change, `/clear` or take-back that a reconnect interrupts,
scheduled after the same two plans. A stop pressed while already disconnected is the same problem a second later.
Handling both in one plan gives one standard and avoids a separate project.

Waiting is right, because `keep-typed-messages` replaces how take-backs and waiting messages are tracked.

#### What the user would still run into

- A stop can't reach an agent while the connection is down. This is necessary, and Farhelm shouldn't send it later by
  itself, since it could hit different work.
- Until the follow-up lands, the silence remains. That is a matter of order, and it's short.

#### Doubts

The take-back indicator matters least. It should appear only when the answer is slow, or it will flicker.

Option: C Confidence: confident Limits: necessary

### Q2: B, first answer

#### As the user

The agent is making changes I want stopped. I press Escape just as my connection drops. I need to know immediately
whether the stop went through. Once connected, I send a correction, see it waiting, then decide to take it back. If
nothing changes when I press Escape, I might press again and take back another message or interrupt another turn.

#### Decision

Schedule a follow-up after `keep-typed-messages`. Explain unsuccessful stop attempts, why a correction is waiting for a
turn to end, and whether a request to take a message back is still outstanding.

#### Why

Mistaking an unsuccessful stop for a successful one matters considerably more than an unexplained delay. An agent can
continue working while the app is disconnected.

The host already knows whether it has requested cancellation and consequently stopped accepting prompts mid-turn. The
app currently forgets its stopping indication on reconnect. Use the host's knowledge to explain a continuing wait after
reconnecting or reopening the app, too.

The incoming plan records take-back requests and allows subsequent presses to move past them. Showing that progress
becomes particularly important then. Building the indicators against that record avoids another independent account of
what happened.

Only explain a blocked stop when the key was actually an attempt to stop. Preserve ordinary copying, draft clearing and
dialog dismissal.

#### What the user would still run into

A broken connection can leave delivery uncertain. Farhelm must distinguish a stop it knows it didn't send from one whose
outcome it cannot establish. It cannot make an unreachable agent stop, or guarantee that an agent honors cancellation.
Never replay a stop against later work.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q2: C, first answer

#### As the user

My connection drops while an Antigravity agent is working. The pane still shows the running turn, so I press Escape or
Ctrl+C to stop it—and nothing happens at all. When I press Enter in the same state, Farhelm tells me it isn't connected;
pressing Escape gives me silence, so I can't tell whether the stop went through or was ignored. Another time, I stop a
slow turn and immediately send my correction. Normally Antigravity accepts messages while working, so seeing my
correction sit in the queued list with no reason is puzzling, and pressing Escape again unexpectedly pulls it back. And
over a slow link, pressing Escape to take back a queued message gives no sign it is in flight.

#### Decision

Plan a dedicated follow-up after the in-flight message-tracking redesign lands to show a not-connected notice when
Escape or Ctrl+C tries to stop something while disconnected, explain on queued prompts that they are waiting for a
stopped turn to finish, and show take-back progress while waiting for the host.

#### Why

Silent drops break a core principle and the maintainer's no-silent-failures ruling: when the user explicitly tries to
stop visible work while disconnected, Farhelm should say it isn't connected just as Enter does (while leaving idle
Escape untouched). Explaining why a prompt queued after a stop (`mid_turn_open` closes once `cancel_sent` is set)
prevents confusion about why a normally mid-turn agent is holding the correction. Waiting until `keep-typed-messages`
lands avoids throwing away code in `view.rs`, because that plan replaces `Retracting` and `InFlight` with a unified
outbox that already tracks take-back requests—making a `taking back…` cue cheap. This also pairs cleanly with the
existing post-`keep-typed-messages` follow-up for reconnect-interrupted stops.

#### What the user would still run into

While disconnected, Farhelm can only report that the stop was not sent, not whether the agent is still running on the
unreachable host (necessary: the host cannot be queried). If an agent ignores a stop, prompts sent afterward still wait
until the user takes them back or uses Restart (necessary: delivering mid-cancel risks misordering, and the activity
line already names Restart after ten seconds).

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q3: A, first answer

#### As the user

The agent is heading the wrong way and I want to interrupt it now. The screen says "Working". The only Stop I can see
ends the whole session. I might press that and lose far more than I meant to. Everyone new to this view meets this,
usually in a hurry.

#### Decision

Show a "Stop turn" button beside "Working" whenever a turn runs, and name Escape on it or in its hover text. Show on a
waiting message that Escape takes it back. Add both to the Keyboard shortcuts sheet.

#### Why

`/clear` now depends on the user knowing how to stop the agent, so hiding it is worse than before. Discovering Escape
through a refused `/clear` is backwards.

It's also cheap. The button already exists, but only appears while the agent's question form is waiting. The hint "Esc
cancels the turn" exists too, but it's hidden whenever the strip shows a model or a queued message. A button is better
than relying on that hint, because the strip is crowded and the Codex work will need room there for its own keys.

Plan it after `keep-typed-messages`, which changes the same screen.

#### What the user would still run into

- Stop turn leaves waiting messages alone, so they go out as soon as the turn ends and the agent starts again. Escape
  takes them back first. A visible button makes this easier to hit. The follow-up should at least say so on the button
  when messages wait. Holding them back would remove the limit, and that is already a separate queued finding. It's
  small, because Antigravity normally takes messages at once and rarely has any waiting.

#### Doubts

The button must not be mistaken for the session's Stop, so it should keep the full label "Stop turn".

Option: C Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I see the agent going down the wrong path. I want to interrupt it without ending my session or closing the shell where
I'm working. The obvious Stop action belongs to the whole session. I shouldn't have to risk using it or search the
documentation to discover how to interrupt a reply.

#### Decision

Show a keyboard-accessible **Stop turn** button on the activity line whenever a turn is running. Add stopping and taking
back queued messages to Keyboard shortcuts, and show what Escape will do next where I type.

#### Why

The existing button appears only when a question form waits. The ordinary Escape hint disappears as soon as the agent
reports a setting or a prompt queues. Whether Antigravity always reports settings doesn't matter. Showing the model
shouldn't cost me the way to stop it.

A button is preferable to an unconditional Escape hint. With a question open or messages queued, Escape has other work
to do first. The button can stop the displayed turn directly.

Make its consequences clear. Queued prompts can run next, and cancelling an Antigravity turn can also end commands
carried over from earlier turns. Both deserve explanation in the control's help, with the queue consequence visible
beside waiting messages. Keep the existing protection against stopping a newer turn.

#### What the user would still run into

A turn can finish before the stop arrives. Its successor must remain untouched. Antigravity controls what happens to
commands it started when its turn is cancelled. Farhelm cannot promise to preserve them.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q3: C, first answer

#### As the user

An Antigravity agent starts editing the wrong files. The status line above my message box says "Working · 8s" with no
Stop button and no keyboard hint. The only "Stop" button I see is the session's Stop button in the header, which kills
the whole agent and closes my terminal tabs. I open Keyboard shortcuts to see how to cancel a turn or pull back a queued
message, and neither is listed. Unless I read the website or try `/clear` first and read its refusal, I have no idea
that Escape stops the turn or takes back queued prompts.

#### Decision

Plan a follow-up to show a visible Stop turn control (with Escape named on it or in its help) whenever a chat turn is
running, add a clear cue for taking back queued prompts with Escape, and add chat-view stop and take-back entries to
Keyboard shortcuts.

#### Why

Now that `/clear` refuses while busy and relies on Escape to stop work first, discoverability matters for every user
under time pressure—especially when the one visible "Stop" button destroys the whole session and its tabs. In
`prompt_strip.rs`, `"Esc cancels the turn"` only appears when `settings.is_empty() && queued.is_none()`, which is almost
never true because Antigravity advertises its model and mode. Meanwhile, `question_dock.rs` (`dock_controls`) already
renders a `Stop turn` button on the activity line that respects the shown-frame target check (`stop_turn_shown`), just
gated on a waiting form. Extending that control to any running turn—without stealing focus from the editor—adding a
queued-row cue, and documenting both in `shortcuts.rs` solves a high-impact everyday gap and will carry straight over to
Codex in the same view.

#### What the user would still run into

On very narrow panes, the activity line shares limited width with the status, elapsed time, and current tool name, so
the stop control or hint may need a compact label or clean wrapping (necessary: finite horizontal space at minimum pane
width).

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q4: A, first answer

#### As the user

I run `/clear` and the agent fails to start a new conversation. I read "The conversation was not cleared: the agent
could not start a new one (…); it goes on as before". I understand that I'm still in the old conversation. The ending is
a bit clumsy, but I wouldn't stop over it.

#### Decision

Leave the wording until that code is next changed, then make it end with "This conversation continues."

#### Why

The important part, "The conversation was not cleared", comes first and is clear. The warning appears only when the
agent refuses or gives an unusable answer, which should be uncommon.

All four warnings share one sentence in one place, so the edit is trivial whenever someone is there. A change of its own
would still need a plan, a review and a landing, and the user would hardly notice the result. If one of the follow-ups
from Q2 or Q3 touches this code, it should take the edit along.

#### What the user would still run into

- Two similar warnings end differently, and "it" is slightly vague in one of them. This is avoidable by editing one
  sentence. It's small, because the meaning is still clear and few users will see it.

#### Doubts

The edit is so small that doing it now would also be reasonable. The difference between B and C is mostly about process.

Option: B Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I asked for a fresh conversation, and the warning ends "the agent named the conversation it already had; it goes on as
before". Is "it" the agent or the conversation? I can work it out, but what I want to know is where my next message will
go.

#### Decision

Change the ending to "This conversation continues." together with the next small batch of chat-view fixes. It gets no
plan of its own.

#### Why

It's one sentence in one place, and it's accurate in all four cases. The two neighboring warnings already use the new
ending.

My objection was the cost of a separate change. That no longer applies, because Q7 now calls for a small fix in this
area, next to the ones from Q2, Q3, Q5 and Q6. That batch will have a wording review anyway.

"When the code is next changed" also has a weakness: nothing records it. Whoever changes that code next won't know about
it, so it would probably be forgotten.

#### What the user would still run into

None, once the batch lands.

#### Doubts

The benefit is small. If the batch turned out not to touch the host's side at all, waiting would be fine too.

#### What changed

I moved from B to C. Settling it alongside other work, as member B proposed, costs almost nothing. Leaving it as an
unrecorded intention mostly means that it won't happen. I also underrated how unclear "it" is in the warning quoted
above.

Option: C Confidence: confident Limits: none

### Q4: B, first answer

#### As the user

I asked for a fresh conversation and got an error saying the agent named a conversation Farhelm couldn't use. Before I
type anything else, I want to know which conversation will receive it. “It goes on as before” is understandable, but I
have to work out what “it” refers to.

#### Decision

Change all four warnings to end with “This conversation continues.” Include the change with the next small batch of chat
feedback improvements.

#### Why

The most important fact after a failed `/clear` is that my next message will still be understood in the context of the
conversation I tried to leave. Saying that directly is useful, especially when the rest of the warning mentions another
conversation or quotes the agent's error.

All four cases share one sentence in `keep_conversation`. I checked that each reaches it before Farhelm switches to the
new conversation. The replacement is accurate in all four cases and already used for the two nearby interruption
warnings.

This doesn't warrant delaying the message-handling work or opening a separate project. It is cheap enough to settle now
and include in the wording review for the other changes.

#### What the user would still run into

None.

#### Doubts

None.

Option: C Confidence: confident Limits: none

### Q4: B, final answer

#### As the user

I ask for a fresh conversation and the agent fails to open one. “The conversation was not cleared” tells me what
happened. The ending “it goes on as before” is slightly awkward, particularly after a long error from the agent, but I
understand that I'm still in the old conversation.

#### Decision

Change the ending to “This conversation continues.” when the affected code is next edited for a functional reason. Don't
schedule separate work for it.

#### Why

The important information comes first and is unambiguous. The proposed wording makes the outcome easier to read, but the
existing wording gives me enough information to proceed safely.

All four warnings share one sentence in `keep_conversation`. The upcoming message-handling work changes what happens to
prompts during an unsuccessful clear, and the later background clear will revisit how Farhelm handles failure again.
There should be a natural opportunity to make the edit.

#### What the user would still run into

Until then, similar failures have slightly different explanations. Updating one sentence now would avoid that
inconsistency. It's small because the opening already states the outcome and these warnings require the agent to reject
a new conversation or return an unusable answer.

#### Doubts

None.

#### What changed

My original recommendation assumed the wording could accompany another batch of chat feedback improvements. C points out
that functional work is already coming to this particular failure path. That makes waiting for the next edit preferable
to actively tracking a wording task.

Option: B Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I run `/clear` and the agent refuses or returns an invalid conversation. Farhelm warns me, for example, "The
conversation was not cleared: the agent could not start a new one (busy); it goes on as before." That is slightly less
crisp than "This conversation continues," which two related warnings now use, and "it" is mildly awkward after "a new
one," though I still understand that my current conversation stayed open.

#### Decision

Leave these four warnings alone for now and update them to end with "This conversation continues." the next time that
code is changed for a functional reason.

#### Why

All four messages come from a single format string in `keep_conversation`
(`crates/farhelm-supervisor/src/direct_agent/acp.rs`), right above the two `clear_cut_short` warnings that already end
with `"This conversation continues."` Changing that one string is trivial, but spinning up a standalone cleanup plan and
full review cycle just to polish four rare, already-understandable error messages is unnecessary churn. Both the
in-flight `keep-typed-messages` work and the later background `/clear` change touch this exact clear path in `acp.rs`,
so updating the string when that code is next modified gets consistency at negligible cost.

#### What the user would still run into

Until that code is next touched, those four rare agent-refusal warnings keep the slightly less consistent "; it goes on
as before" wording. Doing a standalone cleanup now would avoid that, but the limit is small because the failures are
rare and the meaning is already clear.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I run `/clear` and the agent refuses or returns an unusable conversation. Farhelm warns me, for example, "The
conversation was not cleared: the agent could not start a new one (busy); it goes on as before." Because the message
starts with "The conversation was not cleared," I understand that my current conversation is still open, even though
"This conversation continues." would read a little more cleanly.

#### Decision

Leave those four warnings alone for now and update them to end with "This conversation continues." the next time that
code is changed for a functional reason.

#### Why

All four warnings come from one format string in `keep_conversation`
(`crates/farhelm-supervisor/src/direct_agent/acp.rs`), and the meaning is already clear despite the slightly awkward
pronoun. Member B proposes piggybacking this on the next small batch of chat feedback improvements, which is the
strongest argument for C. However, those follow-ups (Q2, Q3, Q5/Q6, Q7) are desktop GUI changes in `farhelm-gui`,
whereas `keep_conversation` lives in `farhelm-supervisor` with its own host tests and wording review. Bundling it there
unnecessarily widens a GUI follow-up across crates, while scheduling a standalone cleanup plan adds full
review-and-landing overhead for a minor stylistic mismatch on four rare agent-error paths.

#### What the user would still run into

Until that supervisor clear path is next edited, those four rare agent-refusal warnings keep the slightly less
consistent "; it goes on as before" wording. Scheduling a small cleanup now would avoid that, but the limit is small
because the failures are uncommon and the opening words are already unmistakable.

#### Doubts

Because it is a one-line string change, scheduling it anyway would be low risk; the choice between B and C is mainly
about avoiding unnecessary process and cross-crate churn.

#### What changed

Nothing changed my vote. Member B's piggybacking idea is appealing, but because the queued chat-feedback follow-ups are
GUI changes while `keep_conversation` is in the supervisor crate, leaving it for the next functional edit to `acp.rs`'s
clear path remains the cleaner tradeoff.

Option: B Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

I use a screen reader. I type `/clear`, press Enter, and hear nothing. The text is still in the box. Did it work? Is it
loading? I have to go exploring to find a line telling me to press Escape first. A sighted user sees it at once.

#### Decision

Have screen readers speak the refusal when it appears. Do the same for the other lines beside the message box that say a
message or command didn't go, not only for `/clear`.

#### Why

Pressing Enter and hearing nothing is a silent failure for this user. The maintainer called screen-reader support best
effort, but worth fixing when it isn't costly. This isn't: Farhelm already has a standard way to make such a line speak.

Fixing only `/clear` would leave an odd result. A refused `/clear` would speak, while a refused message in the same
place would stay silent. Failed uploads beside the box already speak, so the claim that the other lines all behave the
same is no longer quite true. One rule for refusals beside the box is easier to understand and to keep.

This narrows the queued finding about results and refusals across the app. It doesn't have to wait for the rest of it.

#### What the user would still run into

- Pressing Enter again with the same obstacle may not repeat the words, because unchanged text isn't spoken twice. This
  is avoidable by treating each refusal as new. It's small, since the user has already heard it once.
- Refusals in some other parts of Farhelm still don't speak. This is avoidable, and that finding is already queued.

#### Doubts

Nobody has tried this with a real screen reader.

Option: B Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I type `/clear`, press Enter and hear nothing. My text is still there. I might press Enter again, wonder whether the
agent is responding slowly, or move around the screen looking for an explanation. The instruction I need is already on
screen beside the box.

#### Decision

Announce the refusal and its suggested next action politely, without moving focus. Bundle this with Q6 and use the same
treatment for other immediate refusals beside the message box.

#### Why

An unsuccessful command needs a response where I issued it. Being able to find the explanation later assumes I know
there is one to find.

The refusal already has an accessible text element. Farhelm has a way to announce that element when it appears or
changes, and the landing fixes used it for stopping. The maintainer has favored inexpensive improvements of this kind.

One detail matters here. If I deliberately retry and receive the same refusal, I should hear it again. A stable label
with unchanged words won't accomplish that by itself. Tie the announcement to each refused submission, so ordinary
redraws don't repeat it.

Keep the announcement to the explanation. Reading the surrounding editor, queued messages or attachment names again
would make recovery harder.

#### What the user would still run into

A screen reader connected after the refusal appeared may require navigating to the existing text. Farhelm could replay
outstanding notices on connection, but that would add unsolicited speech every time someone activates a reader. The user
can also retry the command to hear the current reason. I consider this small.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

Using a screen reader, I type `/clear` and press Enter while the agent is busy. Visually, an amber line appears above
the message box explaining that the agent is still working and telling me to press Escape first. To my screen reader,
nothing is spoken at all: my cursor stays on `/clear` and Enter appeared to do nothing. The same silence happens if I
press Enter on an ordinary message while disconnected or while a question form waits.

#### Decision

Plan a small accessibility follow-up (bundled with Q6) so local `/clear` refusals are automatically announced politely
to screen readers when they appear—and re-announced if pressing Enter repeats the same refusal—and apply the same polite
announcement to the sibling local refusal and warning lines beside the message box.

#### Why

Telling a screen reader less than the screen shows is a silent failure for someone who relies on it, matching the
maintainer's 2026-12-24 accessibility ruling. The fix is cheap: `HostSentence` already supports
`.announced(Live::Polite)` (`host_text.rs`), which `clear_notes()` and `prompt_warnings()` in `direct_agent/view.rs`
simply omit today. Fixing the pattern across the sibling editor-adjacent notices (`self.refusal`,
`self.attachment_refusal`, `self.late_paste`, `self.unsent`, `self.uncertain_before_clear`, plus a sequence bump for
repeated Enter per `R-AMCX3`) avoids fixing `/clear` while leaving identical Enter refusals silent right next to it.

#### What the user would still run into

Exact announcement timing depends on the user's screen reader and settings (necessary). Automated tests verify the
accessibility tree rather than live VoiceOver or Orca speech; live testing would avoid platform quirks, which is small
for most users though worth checking during a Mac spot-check.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

I use a screen reader and I'm typing to an agent when it ends. The message box disappears. I press keys and nothing
happens, and nothing tells me why. That is disorienting. A conversation that takes long to load is a milder case: I'd
like to know that it's still loading, but I don't want to hear that each time I switch sessions.

#### Decision

Have screen readers speak the line that replaces the message box when the agent ends, fails or is lost. Speak the
loading line too, but only if loading takes noticeably long. Do this together with Q5.

#### Why

Losing the place where you type is one of the most confusing things that can happen without sight. The code's comments
show that the announcement was always intended. It just never worked, because marking a line as a status isn't enough to
make it speak. The same standard helper as in Q5 fixes it, so the cost is small and in line with the maintainer's
ruling.

Correcting only the comments would document a failure instead of fixing it. Leaving it in the queue would cost more than
fixing it alongside Q5.

The delay on the loading line matters. That line can flash by when a conversation opens, and speaking it each time would
be noise.

#### What the user would still run into

- During a very short load, nothing is spoken. That is intended, since the conversation is there a moment later.

#### Doubts

I didn't measure how long the loading line normally stays up. If it rarely appears for short loads, the delay is
unnecessary. Real screen readers weren't tried either.

Option: C Confidence: confident Limits: none

### Q6: B, first answer

#### As the user

I switch back to a long conversation and hear no transcript yet. I want to know whether it's loading. Later, the agent
exits and the message box disappears. I especially want to hear why I can no longer send anything and whether I can
still read the conversation.

#### Decision

Announce the initial loading line and the line that replaces the message box when the agent can no longer take prompts.
Use polite announcements and keep them available to read again.

#### Why

The two situations are slightly different from the brief. During initial loading, the editor can still be present and
accept typing. Sending is unavailable. When the agent ends, the editor really does disappear.

Both explanations are useful. The existing status roles expose words for navigation, but the project's accessibility
implementation explicitly says those roles alone trigger no automatic announcement on either supported platform. The
comments describe a capability the current elements lack.

Use the same announcement mechanism as the stopping line, including the accessible value required on macOS. Announce
each transition once, without reading elapsed times or repeating the explanation on redraw. Keep the existing
distinction between initial loading and successive automatic reconnect attempts.

#### What the user would still run into

A quick load can finish before a polite announcement is spoken. Delaying the loading announcement briefly and
suppressing it if loading has finished would reduce unnecessary speech. I'd include that if the existing timing
machinery makes it straightforward. A momentary loading message on an otherwise successful switch is a small
inconvenience.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

Using a screen reader, I open a chat session while it is still loading, or the agent exits while I am reading and the
message box disappears. A status line appears telling me the transcript is catching up or that the agent exited and I
can still read the transcript above. Visually it explains why I cannot type, but my screen reader says nothing unless I
go hunting for that text.

#### Decision

Plan a small accessibility follow-up (bundled with Q5) so both the loading status line and the ended/failed/lost status
line are politely announced to screen readers when they appear, matching what the code already intends.

#### Why

When the editor disappears because an agent ended, failed, or lost its session, a screen-reader user needs to hear why
without navigating around the pane. Both `CONNECTING_ID` and `ENDED_ID` in `direct_agent/view.rs` already have comments
explicitly stating they are announced so a screen reader hears that the pane is loading or why the editor went—they
simply predate `screen-readers-hear-changes`, which established that bare `Role::Status` is silent on both macOS and
Linux and requires `host_text::announced(..., Live::Polite)` on a `Role::Label` (or with `aria_value`). Fixing both
takes a few lines alongside Q5, and the same pass can check `ASK_BLOCKED_ID` and question-form status/alert lines that
still use bare `Role::Status`/`Role::Alert`.

#### What the user would still run into

On a fast local connection, the loading line may briefly announce right before the transcript arrives (necessary timing
if drawn before the snapshot). As with Q5, automated checks verify the accessibility nodes rather than live
VoiceOver/Orca speech (avoidable by live testing, small).

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q7: A, first answer

#### As the user

I press Escape until the agent stops, then `/clear`, and I get a fresh conversation. My waiting messages are safe. That
is what I wanted. If I read the website, it still warns me that `/clear` throws queued messages away, which makes me
more careful than I need to be.

#### Decision

Nothing else needs to happen beyond Q1 to Q6.

#### Why

I looked for leftovers and found each one either harmless or already covered:

- **Outdated docs pages:** the next docs refresh reads the commits and release notes since the last one, and these
  changes are plain in both. The mistake is on the safe side.
- **Release note:** it names one exception to "Escape always gets the agent idle" and omits the one from Q1. A release
  note doesn't need every rare exception, and the screen explains that case.
- **A message left only under a warning after a rare connection loss:** `keep-typed-messages` rebuilds this part.
- **An unused conversation left with the agent after giving up on `/clear`:** the user never sees it. The later
  background `/clear` is the place to look again.
- **Messages typed after a `/clear` that then fails:** they still go to the old conversation. That was so before, and
  it's already in the review queue.

Giving up on a setting change or `/clear` wasn't tried on a real agent. It has automated tests and an honest warning
that the outcome is unknown, so I wouldn't ask for a manual check.

#### What the user would still run into

- Outdated docs until the next refresh. This is avoidable by refreshing now. It's small, because following the old text
  loses nothing.

#### Doubts

If the next release ships before a docs refresh, the outdated pages will describe the released version wrongly.

Option: A Confidence: confident Limits: small

### Q7: A, final answer

#### As the user

I type `/clear` while the agent works. Farhelm says that the agent is still working and that I should press Escape until
it stops. I press Escape and it stops. The line still says that the agent is working. Do I press Escape again? Did the
stop fail? This is the ordinary way to stop and clear, so I'd see it nearly every time.

#### Decision

Fix the first finding: when whatever blocked `/clear` is gone, its line goes away. The second finding doesn't need a
follow-up.

#### Why

**The line that stays.** I checked the code and the finding is right. The neighboring lines about starting, reconnecting
and a vanished menu pick already go away once they no longer apply. The new ones about a busy agent, a permission
request, a question or a setting don't. The first step of this effort added them, and they contradict the screen in the
very steps they describe. The fix is small and fits in the batch with Q5. If one obstacle gives way to another, the old
line should go too.

**The hidden request.** The gap is real, but it lasts about one frame after the dialog closes. Nobody can read a request
in that time, so waiting for that frame wouldn't protect the user in practice. An Escape pressed a moment later refuses
the request anyway, because the maintainer accepted that Escape needs no safety pause. The harm is one refused request,
which I can ask the agent to repeat.

The outdated docs pages can wait for the next docs refresh.

#### What the user would still run into

- An Escape pressed just as the approval dialog closes can refuse a request I haven't read. This is avoidable with a
  pause for Escape, which the maintainer decided against. It's small, because the timing is rare and the result can be
  undone.
- If the agent finishes right after I press Enter on `/clear`, the line may vanish before I've read it. This is
  avoidable by keeping it a little longer. It's small, because `/clear` is still in the box.

#### Doubts

The second finding could probably be closed with one added condition. If someone is changing that code anyway, I
wouldn't object.

#### What changed

I moved from A to B. I missed the line that stays, which B and C both found, and it's a common, visible fault in the new
behavior. B's second finding is correct, but it makes no difference that a person could notice.

Option: B Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

I try `/clear` while the agent is working, follow the instruction to press Escape, and watch the turn finish. The
message beside my draft still tells me the agent is working. Am I supposed to press Escape again or try Enter now?

I'd also expect a permission request hidden by an approval to become answerable only once I've actually seen it.

#### Decision

Retire obsolete `/clear` instructions when their cause disappears, and require a newly uncovered permission request to
have appeared on screen before Escape can refuse it. Correct the three outdated guides in the next docs refresh.

#### Why

The new local refusal survives ordinary turn completion. `view.rs` clears it on editing, another submission, closure or
replacement of the run, but doesn't retire the busy explanation when the turn ends. The maintainer previously agreed
that warnings should disappear with their cause.

There is also a narrow gap in Q1's protection. `stoppable_drawn` records requests even under approval cards. The saved
Escape action can be reused unchanged when the card disappears, and `stop_shown` checks only whether a card is waiting
now. A request first drawn behind a card can therefore become eligible before an uncovered frame appears. Require that
presentation, without introducing the 400 ms answer delay.

The Antigravity, working-in-a-session and keyboard guides still describe discarded prompts or an empty-editor
requirement.

#### What the user would still run into

An abandoned request may leave an unused conversation inside the agent. No supported way to retract its creation was
identified. Keep investigating that with background `/clear`.

#### Doubts

I established the presentation gap from source. I couldn't establish how often users encounter that timing.

Option: B Confidence: confident Limits: necessary

### Q7: B, final answer

#### As the user

I try `/clear`, follow the instruction to press Escape, and see the agent finish. The warning still says the agent is
working. I don't know whether to press Escape again or retry `/clear`.

Separately, if another agent's approval disappears just as I press Escape, I don't want that key to refuse a permission
request that was hidden behind it.

#### Decision

Fix both. Retire obsolete `/clear` instructions as their causes disappear, and require a permission request to have
appeared uncovered before Escape can refuse it.

#### Why

The stale warning occurs during the ordinary recovery sequence this change teaches. Keep the draft, retire the obsolete
advice, and let the user retry. If another obstacle remains, the explanation should describe that obstacle accurately.

The second finding requires much tighter timing, but the remedy is narrow. The saved Escape action currently includes
requests drawn under an approval card. Once the card disappears, the same action can remain eligible without an
uncovered presentation.

Track whether that request was presented uncovered. Preserve immediate refusal once it has been shown, without imposing
the ordinary 400 ms answer delay or interfering with stopping a running turn.

#### What the user would still run into

A refusal that becomes obsolete almost immediately might disappear before I read it. A brief factual acknowledgement
that the clear didn't run could avoid that. The remaining inconvenience is small because the draft stays ready to retry.

#### Doubts

None.

#### What changed

C independently identified the stale warning and supplied a convincing ordinary example. A's argument for leaving the
other reported leftovers alone is sound, including relying on the next documentation refresh. Neither finding here is
addressed by that refresh or the queued message-handling work.

Option: B Confidence: confident Limits: small

### Q7: C, first answer

#### As the user

I try `/clear` while an Antigravity agent is working. Farhelm keeps `/clear` in the message box and shows an amber
warning above it: "The conversation was not cleared: the agent is still working. Press Escape until it stops, then try
again." I press Escape. The agent stops immediately and goes idle—the activity line disappears—yet the amber warning
right above my message box still claims "the agent is still working. Press Escape until it stops, then try again." I
might press Escape again wondering why it still says it's working, even though the agent is already idle and ready for
`/clear`. The same stale warning stays after I answer or dismiss a permission request or question form.

#### Decision

Fix stale local `/clear` obstacle refusals so that once the obstacle that blocked `/clear` is gone (the agent becomes
idle, or the permission request, question, setting, or clear resolves), the refusal line clears automatically. No
separate action is needed for the three outdated website docs pages, which the next docs refresh picks up from the
changelog fragments and updated contracts.

#### Why

This hits the core stop-first-then-clear workflow introduced in `8bf83ef56`. In `direct_agent/view.rs`,
`self.clear_refusal` already auto-retires `NOT_READY_TEXT` on ready, `NOT_CONNECTED_TEXT` on live, and `PICK_GONE_TEXT`
when a pick returns specifically so a stale line never contradicts the live screen—but `ClearObstacle` refusals store
only a plain string and never retire when `self.clear_obstacle()` changes or clears. Tracking the `ClearObstacle` and
retiring it when no longer active is tiny and fits naturally into the Q5/Q6 follow-up in `view.rs`.

#### What the user would still run into

If a turn finishes on its own milliseconds after pressing Enter on `/clear`, retiring the refusal immediately leaves
`/clear` in the box with no lingering note explaining why it didn't run. Keeping it until the user acts would avoid
that, but it is small because `/clear` remains ready for one Enter and the existing not-ready and not-connected refusals
already behave this way.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q7: C, final answer

#### As the user

I run `/clear` while an Antigravity agent is working, see the warning telling me "the agent is still working. Press
Escape until it stops, then try again," and press Escape. The agent stops and goes idle, yet the amber warning still
sits above my message box claiming the agent is still working and telling me to press Escape. Also, if a permission
request arrived behind an approval dialog and that dialog just closed, I expect to actually see the permission request
on screen before pressing Escape can refuse it.

#### Decision

Follow up on two verified gaps from this change: automatically clear a local `/clear` refusal once the obstacle blocking
it is gone, and require a permission request that appeared behind an approval dialog to be shown uncovered on screen
before Escape can refuse it. Leave the three outdated website guides to the next docs refresh.

#### Why

Both issues are concrete bugs in `crates/gui/farhelm-gui/src/direct_agent/view.rs` introduced by this plan and not
covered by Q1–Q6 or queued plans. First, `self.clear_refusal` auto-retires `NOT_READY_TEXT`, `NOT_CONNECTED_TEXT`, and
`PICK_GONE_TEXT`, but leaves `ClearObstacle` refusals on screen after Escape brings the agent to idle—affecting the core
workflow of this plan. Second, Member B found a real hole in Q1's safety guard: `stoppable_drawn` records a between-turn
permission request even while `approval_card_open(cx)` is true, and closing the approval card calls `disarm_guards()`
without clearing `escape_frame`, letting Escape refuse a request before an uncovered frame appears. Filtering `request`
out of `stoppable_drawn` while `approval_card_open(cx)` is true fixes it in roughly one line without adding the 400 ms
answer delay. Both fit cleanly into the Q5/Q6 `view.rs` follow-up.

#### What the user would still run into

If a turn ends on its own right after `/clear` is refused, clearing the note leaves `/clear` in the box ready for Enter
without a lingering explanation (avoidable by keeping it until acted on; small, matching not-ready and not-connected
refusals). Waiting one frame after an approval closes before Escape acts is necessary so the user sees the request.
Outdated website docs wait for the next refresh (avoidable; small, since old wording errs on the safe side).

#### Doubts

None.

#### What changed

Held B and adopted Member B's second finding after verifying it in `view.rs` (`stoppable_drawn` and `approvals_open`).
Member A's Option A missed both the stale `/clear` refusal in the primary workflow and the uncovered-frame gap in Q1's
guard.

Option: B Confidence: confident Limits: small
