# Follow-ups after making approval cards show full actions and consequences

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of approval-cards-tell-everything
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Agent approval cards now explain what happens to managed checkouts on Delete, show Claude's fallback start command on
Restart, require a safety answer when an agent edits a template's resume command, keep keyboard focus when you open a
waiting request yourself from the keyboard, scroll to failed-answer reasons, and clear stale tunnel warnings. Four
follow-up questions came out of reviewing what landed:

1. **Keyboard focus when answering one approval card opens the next waiting request:** When multiple agent approval
   requests are waiting and you answer the first from the keyboard, the next request immediately opens in the same spot,
   but keyboard focus jumps back to the session's terminal (or a shell tab beside a gone agent's recovery card).
   Pressing Enter again out of habit can submit text to an agent or shell instead of acting on the new card. Should
   Farhelm leave focus returning to the terminal, or keep keyboard focus on the newly shown approval card?
2. **Keyboard shortcut to reach waiting approval cards:** When an agent asks for permission while you are typing in a
   terminal or working in another open dialog, Tab and Escape stay inside that terminal or dialog and there is no
   keyboard shortcut to jump to the waiting approval card. A keyboard-only user has to switch to the mouse or let the
   request time out and fail after nine minutes. Should Farhelm leave approval cards reachable only with the mouse, or
   add a dedicated keyboard shortcut that focuses waiting approval cards from anywhere in the window?
3. **Safety answer when creating a resume-only launch template:** Agents editing a launch template's resume command must
   now explicitly state whether the commands bypass safety checks (the YOLO setting). Creating a brand-new launch
   template that sets only a resume command and no start command still does not require that safety answer. Such a
   partial template cannot launch a session on its own, but it can be stacked onto another launch template in New
   session or from the command line, replacing the resume command without changing the earlier template's stored safety
   setting. Should Farhelm leave new resume-only templates without a safety-answer requirement, require the answer on
   creation, or also change how stacked templates combine their safety settings?
4. **Anything else needed now that this has landed:** Does anything else in what landed need a follow-up or fix?

## As the user

1. Two agents ask for permission while I work. I review the first card, tab to Allow, and press Enter. The next waiting
   request immediately opens in the exact same spot, so I assume I am still on the cards and press Tab or Enter—only for
   my keys to go straight into a live agent terminal or shell tab, where Enter could submit a half-written command.
2. I am typing to an agent in a terminal—or editing something in Settings or New session—when another agent submits an
   approval request. I see the card at the top of the window, but Tab and Escape stay trapped inside my terminal or
   dialog. Without a shortcut to jump there and come back, I have to reach for the mouse every time, or watch the
   agent's request time out after nine minutes.
3. I combine a launch template that starts an agent with a second partial template that sets only how Restart resumes.
   If the resume-only template bypasses safety checks, I do not want the combined session quietly labeled safe just
   because the base template was safe. Just as importantly, if the resume-only template is safe and I stack it onto a
   launch template that bypasses safety checks, I do not want stacking to quietly erase the YOLO warning for the start
   command.
4. Two rough edges still catch me on approval cards. First, an agent asks to restart a Claude session: the pinned
   heading at the top (and its entry in the list of waiting requests) promises "Restart a session, resuming its
   conversation," while a detail lower down explains that Farhelm may start a brand-new conversation instead. Second, I
   click "Review host…" on an Add host approval card while Settings is open (or a host change is running), see a red
   message telling me to close the other dialog or wait, do exactly that, and the red message stays stuck on the card as
   if something is still blocking me.

## Decision

1. **Keyboard focus when answering one approval card opens the next — confident:** Plan a high-priority follow-up
   (together with item 2) so that when you are working on an approval card with the keyboard and it closes while another
   waiting request opens in its place, keyboard focus stays on the new card on a harmless control (such as Copy ID or
   the card's heading, where pressing Enter answers nothing) instead of dropping back to the terminal. Focus must still
   never be stolen from someone typing in a terminal or answering with the mouse, and returns to your previous work once
   the queue is empty.
   - _Limits:_ Landing on a harmless control takes a few Tabs to reach Allow or Deny (avoidable by focusing Allow
     directly, turned down so a repeated Enter cannot approve an unread request; small). After the last card closes,
     focus still returns to the terminal, so an extra Enter after the queue visibly clears can still reach it (avoidable
     with a brief delay, existing accepted behavior; small). Whether a card timing out or being canceled by its agent
     while you are reading it should also move focus to the next card is a minor detail left to planning (avoidable
     either way; small).
2. **Keyboard shortcut to reach waiting approval cards — confident:** Plan a follow-up (together with item 1) to add a
   dedicated window-wide keyboard shortcut that focuses the waiting approval card on a harmless control from anywhere in
   the window—including a terminal or an open dialog—without closing the dialog or losing drafts. Show the shortcut on
   the card and in Keyboard shortcuts, keep Tab navigating inside the card while focused over a dialog, and let Escape
   return focus to where you came from without answering. Any SSH tunnel consent warning shown on top of the cards must
   remain protected so the shortcut cannot activate controls hidden behind it.
   - _Limits:_ Reaching Allow or Deny from the landing control still takes a few Tabs (avoidable by direct approve/deny
     keys, turned down so nothing is approved unread; small). Other waiting prompts, such as SSH sign-in questions, are
     not reached unless separately bound (avoidable; small and outside this question's scope). Users still have to learn
     the shortcut, which showing it on the card and in Keyboard shortcuts mitigates (necessary for any shortcut). The
     exact cross-platform key chord needs confirmation during planning so it does not collide with terminal or OS keys.
3. **Safety answer when creating a resume-only launch template — tentative (recommendation: require on create and fix
   template stacking in both directions):** Require agents creating a new launch template with a resume command to
   declare explicitly whether it bypasses safety checks (matching template edits), **and** fix template stacking so
   applying a partial template in either order can neither carry an earlier template's "not YOLO" label onto a command
   that never stated its safety level nor let a "not YOLO" resume-only template clear an earlier launch template's YOLO
   warning (covering New session, templates stacked from the command line or by agents, and older partial templates
   saved without a safety answer). Requiring the safety answer on creation alone was turned down because a safe
   resume-only template would then erase an earlier launch template's YOLO warning when stacked. The minority position
   is to leave both creation and stacking unchanged so applying a template stays identical to making the same edits by
   hand.
   - _Limits:_ An already-running agent that learned the older behavior and creates a resume-only template without a
     safety answer gets one refusal explaining what to add before retrying (avoidable by allowing omitted answers;
     small, and the same tradeoff already accepted for edits). Farhelm still trusts the declared safety answer rather
     than inspecting arbitrary command text, and keeps one combined YOLO flag covering both start and resume commands
     (necessary). Under the recommendation, applying a partial template no longer behaves identically to typing that
     single field by hand in New session (avoidable by keeping the minority position or clearing the safety choice
     whenever you edit a command by hand too; small unless partial-template stacking is common).
4. **Anything else — confident:** Do one small follow-up with two fixes: (a) update the Restart approval card heading
   and its label in the list of waiting requests whenever a fresh conversation is possible (such as Claude sessions) so
   the heading does not unconditionally promise to resume while details below warn it may start fresh; and (b)
   automatically clear stale Add host refusal lines ("close the other dialog first" and "wait for the host change to
   finish") as soon as the blocking dialog closes or the host change ends, matching how the tunnel warning line now
   clears.
   - _Limits:_ Farhelm cannot know until the old agent stops whether a Claude Restart will resume or start fresh,
     because the conversation can change while the approval card waits; stating both possibilities is necessary. The
     Restart card still does not warn separately that resuming can fail if Claude cannot find the conversation
     (avoidable; small, because Claude reports that failure in the session). None of the new card texts has been viewed
     on a real Mac screen yet (avoidable by a live check; small, covered by automated UI tests).

## Why

1. When a second approval card opens in the exact spot of the first, dropping focus to a live terminal (or a shell tab
   beside a recovery card after `tab-closes-ask-and-report`, `9ae7b6bd3`) breaks what the screen suggests and risks
   sending Enter to an agent or shell. `#6291` already built a safe landing target (`OpenCard::copy_id` plus deferred
   reveal; Member B prefers a focusable card heading so a stray Enter cannot overwrite the clipboard), and waiting SSH
   questions already follow this handoff (`R-AMC9A`). Updating `R-613A0` to keep focus on the next card when the user
   was already working on the cards—while preserving `R-GF2M4` for unsolicited arrivals and mouse clicks—closes the
   keyboard hazard cleanly.
2. Answering agent requests is core keyboard work with a 9-minute timeout (`R-DKHMF`). `R-54J4H` already records the
   missing shortcut as a known gap, and `R-1Q5TH` keeps approval cards usable over dialogs. Implementing the full
   round-trip—global shortcut from terminals and dialogs, Tab/Shift+Tab staying inside the card over a dialog, Escape
   returning focus without discarding drafts, and respecting tunnel consent warnings above the cards—pairs naturally
   with Q5.
3. Requiring `--yolo`/`--no-yolo` on create alone (Option B) actually makes one hazard easier to hit: in
   `crates/farhelm-proto/src/launcher.rs` (`apply_template`),
   `if let Some(yolo) = fields.yolo { next.yolo = Some(yolo); }` overwrites `next.yolo` unconditionally, so a
   resume-only template honestly created with `--no-yolo` strips `yolo = true` off an earlier YOLO launch template.
   Conversely, leaving both alone (Option A) lets a resume-only template with `yolo: None` inherit
   `next.yolo = Some(false)` onto an unjudged resume command—and contrary to the brief's assumption, hosts granted
   permission to run Farhelm commands without asking skip the template approval card, CLI `--template` stacking skips
   the launcher form, and plain Restart skips the launch-time YOLO check (`R-PSRNR`). Fixing both
   `write_template_for_agent` (`crates/farhelm-helm/src/agent_requests.rs`) and `apply_template` (plus ensuring the GUI
   applies the combined `yolo` result rather than individual template fields) is roughly 10–20 lines and closes both
   directions, covering GUI-created and legacy partial templates too. However, Member A raised a real product tradeoff:
   it changes the existing rule that applying a template behaves identically to making the same edits by hand.
4. In `crates/gui/farhelm-gui/src/approvals/model.rs`, `action_words` hardcodes
   `"Restart a session, resuming its conversation"` for every Restart even when `restart_can_start_fresh()` is true—
   contradicting the fresh-start box near the bottom of the scrollable body, even though pinned headings are read first,
   serve as screen-reader names and waiting-list summaries, and stay visible when lower text scrolls (launches with an
   initial message already adjust their heading per `R-2Q33Z`). Meanwhile, `Region::drop_settled_refusal` and
   `enum Holds` in `approvals/region.rs` (`4d3fc2f0a`) already clear stale tunnel warnings and
   `Holds::WhileOtherRequestOpen`, leaving only `NotOpened::AnotherDialog` and `NotOpened::HostChangeInFlight` stuck on
   `Holds::UntilPressed` (`review_feedback_queue/add-host-refusal-line-stays-stale.md`); adding two `Holds` variants
   (~15–20 lines) finishes this plan's guiding rule ("A message is tied to what it is about and goes away with it"). The
   report's note about unknown commands needs no fix because the current helm refuses Restart before showing a card if
   it cannot read the launch.

## Where the members differed

- **Q5:** All three members agreed unanimously and confidently on Option B from round 1. Minor design preferences within
  B differed: A and C landed focus on Copy ID while B preferred a focusable card heading so a stray Enter does not
  replace the clipboard; A and B wanted expiry or withdrawal while focused to transfer focus to the next card too, while
  C limited handoff to keyboard answers.
- **Q6:** All three members agreed unanimously and confidently on Option B from round 1, and all three recommended
  planning Q5 and Q6 together with Escape returning focus to where the user came from.
- **Q7:** In round 1, A chose Option A (confident), B chose `other` (unsure), and C chose `other` (confident), with B
  and C independently proposing the same combined fix (requiring `--yolo`/`--no-yolo` on create plus fixing template
  stacking in `apply_template`). The script compares option letters only and reported `other` as no majority, even
  though B and C agreed on the direction. In round 2, after verifying `apply_template` and that permitted hosts can
  write templates without an approval card, B became confident on `other` (matching C and noting that the GUI must also
  apply the combined safety result and cover both stacking orders), while A stayed on Option A and dropped from
  confident to unsure—arguing that changing stacking breaks the promise that applying a template matches hand edits, and
  that any fix belongs to hand edits and templates alike. That leaves a 2–1 tentative recommendation.
- **Q8:** In round 1, A chose Option A (nothing else needed), B chose Option B for the misleading Claude Restart
  heading, and C chose Option B for stale Add host refusal lines (`add-host-refusal-line-stays-stale.md`) plus checking
  template kind before YOLO. The script treated B and C as agreeing on letter B even though they had raised two
  different items. In round 2, all three members converged confidently on Option B covering both fixes—updating the
  Restart heading when a fresh start is possible and automatically clearing stale Add host refusal lines. Within the
  heading wording, A preferred a calmer plain `"Restart a session"` over B's
  `"Restart a session, possibly starting a new conversation"` so ordinary Claude restarts do not look alarming.

## Members' answers

### Q5: A, first answer

#### As the user

Two agents are waiting for permission. I tab to Allow on the first and press Enter. The second request opens in the same
spot, so I believe I'm still there and carry on. But my keys now go to an agent's terminal, where Enter could submit a
half-written prompt or accept a highlighted choice. I'd care a lot: I was answering requests, and Farhelm moved me
without saying so.

#### Decision

If the keyboard was on a request that goes away and another opens in its place, the keyboard should move to the new
request, on a button that answers nothing. Prioritize this follow-up.

#### Why

- **It breaks what the screen suggests**, and the stray key can reach a running agent.
- **The target exists.** Opening a waiting request yourself already puts the keyboard on its Copy ID button, so another
  Enter approves nothing. This should work the same way.
- **It should cover every way the focused request can go**, including expiry and withdrawal, since the user is misled
  equally.
- **It must never take the keyboard from elsewhere.** Someone typing in a terminal, or answering with the mouse while
  the terminal has focus, stays there.

A current rule (`R-613A0`) says that a request opening this way takes no focus, and a test enforces it. Both must change
deliberately. The rule's purpose, not interrupting someone working elsewhere, still holds.

#### What the user would still run into

- **A few Tabs from Copy ID to Allow each time.** Starting on Allow would remove them, but a repeated Enter could then
  approve something unread. Most users would accept that trade.
- **After the last request, the keyboard returns to the terminal**, so an extra Enter goes there. A short delay could
  reduce this. It is existing, accepted behavior, and by then the requests have visibly gone.

#### Doubts

None about the direction.

Option: B Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

Two agents need permission. I answer the first request with Enter, and the next one opens in exactly the same place. I
press Tab to inspect its details, or Enter again out of habit. Instead, I’m typing into a terminal. If I left a command
half-written in a shell, I may just have run it.

#### Decision

When I’m using the keyboard on an approval card and another waiting request replaces it, keep focus visibly on the new
card, away from its answers. Return to my previous work when the queue is empty or I leave the cards.

#### Why

From my perspective I’m still answering requests. The risk of sending input elsewhere is real, even with protection
against holding Enter down. A second deliberate keypress is ordinary input.

The current focus rule explicitly excludes cards opened after an answer. I’d change that exception. Preserving focus
within a queue I’m already using is consistent with keeping unsolicited requests from taking focus.

The same principle should cover a request being withdrawn while I’m reading it. A request arriving while I’m typing
elsewhere must leave me alone.

I’d prefer a focusable card heading over Copy ID for automatic transitions. An accidental Enter on Copy ID replaces the
clipboard.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q5: C, first answer

#### As the user

Two or three agents ask for approval while I work. I jump to the waiting approval cards, review the first one, Tab to
Allow, and press Enter. That card disappears and the second waiting request immediately opens in the exact same spot
right in front of me. I expect my keyboard to stay on the approvals I am actively working through. Instead, focus
silently drops back into the live terminal (or shell tab) behind the card: my next Tab or Enter goes straight into an
agent or shell, and I am locked out of answering the second card from the keyboard.

#### Decision

When you answer an approval card from the keyboard and another waiting request immediately opens in its place (with no
dialog open and without you having moved elsewhere), move focus to the next card's harmless Copy ID button instead of
returning it to the terminal.

#### Why

Dropping focus into a live terminal while another approval card opens in the same place violates both keyboard
ergonomics and "keys act on what you saw." Worse, a stray Enter can submit half-typed text to an agent or shell, and
without a mouse the user loses access to the remaining cards.

Farhelm already has the exact precedent for waiting SSH questions (`R-AMC9A`), and `#6291` already built the safe target
(`OpenCard::copy_id` plus deferred reveal) so a repeated Enter on the new card approves nothing. Scoping the handoff
strictly to keyboard-answered cards (checking focus was on the answered card and applying the moved-on test while the
answer is in flight) preserves `R-GF2M4`: mouse answers from the terminal, unsolicited arrivals, and background
withdrawals still never steal focus, and answering the last card returns focus home to the terminal as expected.

#### What the user would still run into

- If a waiting card expires or is withdrawn by its agent while I am reading it (without answering), focus still falls
  back to the terminal. Keeping that avoids letting unsolicited events move focus, and is small.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

I'm typing to one agent when another asks for permission. I see the request, but Tab and Escape go to the terminal and
no key takes me there. I reach for the mouse every time, many times a day. If I can't use a mouse, I can't answer, and
after nine minutes the agent's request fails.

#### Decision

Add one shortcut that moves the keyboard to the waiting request from anywhere in the window, including a terminal or an
open dialog. Show it on the request and in the shortcuts list, and let Escape return me to where I was.

#### Why

- **Answering agents is core work**, and Farhelm is meant for power users on the keyboard. The maintainer has already
  said that everything should work with only the keyboard.
- **It should move the keyboard, not answer.** Landing on Copy ID, as in Q5, means a stray Enter approves nothing. The
  request still never takes focus by itself.
- **The cost is moderate.** Other app shortcuts already work from terminals. The harder part is dialogs, which keep the
  keyboard inside today. Moving to a request and back must not close the dialog or lose what was typed in it.

Plan it together with Q5, since both concern where the keyboard goes around requests. The spec already lists the missing
shortcut as a known gap.

#### What the user would still run into

- **A few Tabs from the landing point to an answer.** This is deliberate, so that nobody approves by accident. Direct
  approve and deny keys would remove it at the cost of approving things unread. I don't think it would bother a typical
  user.

#### Doubts

Which key to use is unsettled. It must not collide with common terminal programs or existing shortcuts on Mac or Linux,
so the maintainer should confirm the choice during planning. That doesn't affect whether the shortcut should exist.

Option: B Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I’m editing a command in one session when another agent needs permission. I can see the request, but Tab belongs to my
terminal. If I’m editing a launch instead, Tab stays in that dialog. I shouldn’t have to abandon what I’m doing or reach
for a mouse to keep the other agent working.

#### Decision

Add a dedicated window shortcut to focus the waiting requests, show it on the card and in the shortcuts list, and let
Escape return me to where I was. Make it work from terminals and dialogs without discarding drafts or answering
anything.

#### Why

This is a basic keyboard operation with a nine-minute deadline. Arriving requests should continue to leave my typing
alone. An explicit shortcut gives me control over when I switch.

The shortcut needs to do more than move focus once. Today Tab from a card over a dialog goes back into that dialog, and
Escape on the card is swallowed. While I’m deliberately working through approvals, Tab and Shift+Tab should reach the
cards’ contents, answers and waiting list. Leaving them should restore the previous control if it still exists.

A tunnel consent warning raised above the cards needs particular care. The shortcut must never let me activate something
hidden behind it. Keep the warning intact and make any switch between them explicit and visible.

#### What the user would still run into

None, provided the shortcut includes that return trip and works through the ordinary dialog cases.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q6: C, first answer

#### As the user

I am typing to an agent in a terminal—or editing something in Settings or New session—when another agent submits an
approval request and a card appears at the top of the window. Tab and Escape stay inside my terminal or dialog, and
there is no shortcut to jump to the card. If I want to work from the keyboard, I literally cannot answer the agent; I
have to reach for the mouse or watch the request time out and fail after nine minutes.

#### Decision

Add a dedicated global keyboard shortcut that focuses the open waiting approval card's harmless Copy ID button from
anywhere in the window (including a focused terminal or open dialog), display the shortcut on the card and in Keyboard
shortcuts, keep Tab navigating the card while focused over a dialog, and have Escape return focus to where you came from
without answering.

#### Why

Answering agent approvals is a core workflow, and keyboard orientation is foundational to Farhelm. Today a keyboard-only
user is completely blocked from reaching waiting approvals whenever focus is in a terminal or modal dialog, even though
`R-54J4H` already intends a shortcut to reach waiting items and approval cards deliberately stay usable over dialogs
(`R-1Q5TH`).

Landing on Copy ID reuses `#6291`'s safe target so a stray Enter never approves anything. Pairing the jump shortcut with
Escape-to-return (today Escape on a card is swallowed) and Tab support over dialogs fixes the whole round-trip: a user
can jump to inspect a card, decide to check something in their terminal or dialog first, press Escape to go right back,
and never get stranded.

#### What the user would still run into

- Other waiting items, such as SSH sign-in prompts, are not reached by this approval shortcut unless separately bound
  (small; outside this question's scope).
- Users still have to notice or learn the shortcut, which showing it on the card and in Keyboard shortcuts mitigates
  (necessary for any shortcut).

#### Doubts

Choosing a cross-platform chord that avoids macOS/Linux system keys, terminal control keys, and existing Farhelm
shortcuts needs care when planning the follow-up.

Option: B Confidence: confident Limits: small

### Q7: A, first answer

#### As the user

I ask an agent to save a template that holds only a resume command, meant to be combined with others. I see the request
and approve it. Later I apply it on top of a command template, and the launcher shows the combined form before I start.
I can hardly picture doing this. If I did, I'd expect the template to change only the resume command.

#### Decision

Leave it as it is. A new template with only a resume command shouldn't need a YOLO answer.

#### Why

- **Requiring an answer could make things worse.** A template's answer replaces the one already in the launcher. Suppose
  an agent marks its harmless resume command "not YOLO". Stacking it on a template whose launch command is YOLO would
  then relabel the whole launch as not YOLO. Today that answer stays untouched.
- **Edits are different.** They could silently keep an old answer that was given about another command. A new template
  has no old answer.
- **It can't launch anything alone.** A person approves its creation and then combines it in a form they can read.
- **It would refuse something running agents may have learned**, for little gain.

#### What the user would still run into

- **A session can be marked "not YOLO" although its resume command skips safety checks**, if they stack such a template
  and don't correct the answer. Nothing fundamental requires this. Removing it properly would mean asking again in the
  launcher whenever a template replaces the resume command, not when the template is created. It takes an unusual
  template, an unusual combination and an overlooked field, so a typical user won't meet it.

#### Doubts

If stacking resume-only templates became common, the launcher question would be worth adding.

Option: A Confidence: confident Limits: small

### Q7: A, final answer

#### As the user

I have a template that changes only how Restart resumes, and I combine it with a command template. I'd expect it to
change that one thing. In New session I see the resume command and the YOLO choice together before I launch. If I had
typed the same resume command there by hand, my YOLO choice would have stayed too.

#### Decision

Leave it as it is. Creating a resume-only template shouldn't need a YOLO answer, and combining templates should keep
working like making the same edits by hand.

#### Why

- **An answer on creation alone makes things worse.** B and C agree. A resume-only template marked "not YOLO" would
  clear the YOLO mark of the launch it is added to.
- **Changing how templates combine breaks a basic promise.** Applying a template is defined as exactly the same as
  making its edits by hand, and omitted fields keep their values. Under the proposal, a template would drop or ignore a
  YOLO choice where typing the same text keeps it.
- **It would interrupt legitimate use.** Someone who deliberately leaves YOLO out of a small template would be stopped
  to answer again.
- **It isn't a security boundary.** The YOLO mark on a command is an unchecked claim. An agent that wants to mislead can
  simply claim "not YOLO".

#### What the user would still run into

A combined session can carry a "not YOLO" mark that nobody gave for its resume command, or lose a YOLO mark to a later
template. Nothing fundamental requires this. Removing it would mean asking again whenever either command changes, by
hand or by template. It takes an unusual combination and an overlooked choice, so a typical user is unlikely to meet it.

#### Doubts

The maintainer did fix the same stale answer for template edits, and may want it fixed here too. That would change an
agreed rule about templates, so it is the maintainer's call.

#### What changed

My answer didn't, but my confidence did. I was wrong that a person always approves the template: a host allowed to run
Farhelm commands without asking skips that. The others' best argument is that an answer given for one command shouldn't
cover another. I agree in principle, but the fix belongs to hand edits and templates alike, and I don't think the case
is common enough to justify it.

Option: A Confidence: unsure Limits: small

### Q7: B, first answer

#### As the user

I have a template that starts an agent with safety checks enabled. I add another template that changes how Restart
works. The launcher still says the commands keep their safety checks. I’d expect that answer to cover what will actually
run.

I’d be equally surprised if adding a cautious resume command made a launch command that bypasses checks appear safe.

#### Decision

Require the explicit safety answer when an agent creates a template with a nonblank resume command. Also make the
launcher and agent commands require a fresh answer for the combined commands whenever stacking leaves their safety
uncertain or would clear an existing YOLO warning without replacing the command it covered.

#### Why

B closes only one direction of the problem. Templates apply their safety answer independently of their commands, and the
later answer wins. A resume-only template saying `--no-yolo` can therefore override an earlier `--yolo` while leaving
the original launch command intact.

The brief also overstates the approval safeguard. A host granted permission to run Farhelm commands without asking can
write this ordinary template without a card. Plain Restart skips the launch-time YOLO check.

The right place to settle this is where Farhelm combines commands, including older partial templates. Preserve an
established warning or require an explicit judgment of the resulting pair. Never infer safety by inspecting command
text.

#### What the user would still run into

An agent or user can give an incorrect answer. Farhelm cannot reliably determine the behavior of an arbitrary command. A
fresh answer is necessary when the existing declarations don’t cover the combination.

#### Doubts

The best way to preserve useful partial templates without asking unnecessarily deserves design work.

Option: other Confidence: unsure Limits: necessary

### Q7: B, final answer

#### As the user

I combine a template that starts an agent with another that changes how it resumes. If either command bypasses safety
checks, I expect Farhelm to warn me. I wouldn’t expect the order in which I picked the templates to determine whether I
get that warning.

#### Decision

Require an explicit safety answer when an agent creates a template with a nonblank resume command. When combining
templates, preserve existing YOLO warnings for commands that remain, and require a fresh answer when the resulting
commands haven’t both been judged.

#### Why

A identifies the strongest objection to B. A harmless resume command marked non-YOLO could overwrite the warning for a
dangerous launch command. That makes fixing both sides essential.

The same problem occurs in reverse when a launch-only template replaces the answer while retaining a resume command. The
combination rule needs to cover both orders, including older templates without answers.

The GUI currently validates through `apply_template` but then applies the original fields individually. It must use the
corrected safety result too. Agent launches must follow the same rule.

An authorized agent can write ordinary templates without a card, and plain Restart skips the launch-time YOLO check.

#### What the user would still run into

Older agents may need one retry with the new flag. Accepting incomplete declarations would avoid that friction but leave
the safety question unanswered. Farhelm must still trust the declaration because arbitrary commands cannot reliably be
classified automatically.

#### Doubts

None.

#### What changed

A’s objection reinforces the need to fix stacking. C’s proposed rule helped clarify the implementation, but it also
needs to cover the opposite stacking order and the GUI’s separate application of fields.

Option: other Confidence: confident Limits: small

### Q7: C, first answer

#### As the user

An agent creates a reusable template that holds only a resume command—say, one that runs an agent with safety checks
bypassed—without stating whether it is YOLO, and I approve the template. Later, I or an agent stack that template onto a
normal, non-YOLO command template in the launcher. The launch keeps the base template's "not YOLO" label even though
Restart will run the unjudged YOLO resume command without asking again. Conversely, if Farhelm forces that resume-only
template to declare "not YOLO" and someone stacks it onto a YOLO launch template, stacking would silently flip the
combined launch from YOLO to "not YOLO."

#### Decision

Require `--yolo` or `--no-yolo` when creating a new template with a nonblank resume command (matching edits), **and**
fix template stacking so applying a partial template with a resume command can neither inherit "not YOLO" onto an
unjudged command nor let a resume-only "not YOLO" template clear an earlier template's YOLO flag.

#### Why

The plan exempted template creation assuming a new template has no earlier YOLO answer to inherit, which overlooks
template stacking (`apply_template` in `crates/farhelm-proto/src/launcher.rs`). Checking `apply_template` reveals a
two-sided flaw:

1. Without a YOLO flag on create, stacking a resume-only template onto a non-YOLO template leaves
   `next.yolo = Some(false)` covering an unjudged resume command.
2. Requiring `--yolo`/`--no-yolo` on create alone (Option B) actually makes the reverse hazard easier to hit:
   `if let Some(yolo) = fields.yolo { next.yolo = Some(yolo); }` lets a resume-only template honestly created with
   `--no-yolo` overwrite a base launch template's `yolo = true` with `false`.

Fixing both `write_template_for_agent` (uniform rule on create and edit) and `apply_template` (clear `Some(false)` if a
partial template replaces a command/resume without a YOLO answer; preserve `Some(true)` if a resume-only template
carries `yolo = false` without replacing `command`) closes both consent holes at small complexity and covers GUI-created
or legacy partial templates too.

#### What the user would still run into

- An already-running agent trained on an older release that creates a resume-only template without a YOLO flag gets one
  refusal explaining which flag to add, then can retry immediately (small; same tradeoff already accepted for edits).
- A launch still carries one combined YOLO flag covering both start and resume commands rather than separate flags
  (necessary design tradeoff: either command being YOLO makes the session YOLO).

#### Doubts

None.

Option: other Confidence: confident Limits: small

### Q7: C, final answer

#### As the user

I stack a reusable resume-only template onto an existing command template—either in New session or through an agent
creating a session for me. If the resume-only template runs with safety checks disabled, I expect the combined session
to be marked YOLO, not quietly inherit "not YOLO" from the base template. Conversely, if the resume-only template is
safe and I stack it onto a YOLO launch template, I expect the combined session to stay marked YOLO rather than silently
losing its warning.

#### Decision

Require `--yolo` or `--no-yolo` when creating a new template with a nonblank resume command (matching edits), **and**
fix template stacking so applying a partial template with a resume command can neither inherit "not YOLO" onto an
unjudged command nor let a resume-only "not YOLO" template clear an earlier launch template's YOLO warning.

#### Why

Member A rightly pointed out that requiring `--yolo`/`--no-yolo` on create _alone_ (Option B) can make stacking worse,
because `apply_template` (`crates/farhelm-proto/src/launcher.rs`) unconditionally replaces `next.yolo` whenever
`fields.yolo` is `Some`—so a resume-only `--no-yolo` template strips `yolo = true` off an earlier YOLO launch command.

However, Member A's conclusion—leaving both alone (Option A)—leaves a real safety boundary broken. As verified, hosts
that permit agent commands without asking allow template writes with no approval card, CLI `--template` stacking
bypasses the launcher form, and plain Restart skips the YOLO guard (`R-PSRNR`). Fixing both `write_template_for_agent`
(uniform create/edit rule) and `apply_template` (clear `Some(false)` when a template supplies a command/resume with
`yolo: None`; preserve `Some(true)` when a resume-only template sets `yolo: Some(false)` without replacing `command`) is
roughly 10 lines of deterministic logic, requires no command parsing, protects GUI-created and legacy partial templates
too, and closes both directions cleanly.

#### What the user would still run into

- An already-running agent trained on an older release that creates a resume-only template without a YOLO flag gets one
  refusal explaining which flag to add, then can retry immediately (small; same tradeoff already approved for edits).
- Farhelm trusts the explicit YOLO assertion rather than inspecting arbitrary shell commands, and stores one combined
  YOLO flag for both commands (necessary).

#### Doubts

None.

#### What changed

Held `Option: other`, `Confidence: confident`, `Limits: small`. Member A's point about `--no-yolo` overwriting a base
template's YOLO warning reinforces why fixing `apply_template` alongside create is essential, while the verified fact
that permitted hosts skip template approval cards refutes leaving Option A in place.

Option: other Confidence: confident Limits: small

### Q8: A, first answer

#### As the user

An agent asks to delete or restart something, and the request now tells me what happens to my checkout and which
commands could run. If my answer is refused, I see why. That covers what I need to decide. Beyond the keyboard problems
in Q5 and Q6, I can't think of a moment where I'd be stuck or misled.

#### Decision

Nothing else needs to happen beyond Q5–Q7.

#### Why

I went through the remaining points in the report:

- **Claude Restart doesn't say that resuming can fail.** The request shows the command that will run, and Claude reports
  the failure in the session. Another warning on every Restart would add noise.
- **Restart says "resume command: unknown" when Farhelm has no record of the commands yet.** That is honest, and it was
  so before this plan.
- **An agent can be told the wrong reason first.** If it gives a resume command for the wrong kind of template, it is
  asked for the YOLO answer before hearing that the change can't work. It costs the agent one more try, and the user
  sees nothing.
- **Agents already running can be refused once.** The maintainer approved this, and the message says what to add.

#### What the user would still run into

- **The Restart request doesn't mention that a resume may fail.** Farhelm can't know the outcome beforehand, though it
  could mention the possibility. A typical user learns it from Claude in the session and wouldn't be bothered.

#### Doubts

Nobody has looked at the new Delete, Restart and refusal texts on a real Mac screen. They are covered by tests in a
simulated window, so I'd expect layout problems at worst.

Option: A Confidence: confident Limits: small

### Q8: A, final answer

#### As the user

I have Settings open when an agent asks to add a host. I press "Review host…", and the request says in red that another
dialog is open and I should close it first. I close Settings, and the red line still says so. I'd look for a dialog that
isn't there.

Separately, an agent asks to restart a Claude session. The heading says "resuming its conversation", while the text
below says that a start command might run instead. I'd want the heading not to promise what the details take back.

#### Decision

Do one small follow-up with two fixes. The Add host message should go away once the dialog closes or the host change
finishes. The Restart heading should stop promising to resume when a fresh start is possible.

#### Why

- **The stale message breaks a decision this plan was built on:** a message goes away with what it is about. The plan
  fixed it for tunnels and left this one out only because no finding covered it. One now does. The mechanism exists, and
  one of the Add host messages already uses it, so this is a small extension.
- **The heading is the part most likely to be read**, and it also names the request in the waiting list. The fix is a
  few words. I'd use a plain "Restart a session" for these agents, not B's "possibly starting a new conversation". A
  fresh start happens only when nothing was saved and Farhelm saw no finished turn, so that warning would alarm people
  on every Claude restart.

C's point about the order of an agent's error messages needs no work of its own. The user never sees it.

#### What the user would still run into

- **Farhelm can't say beforehand whether Claude will resume or start fresh.** This is necessary: it is known only once
  the old agent has stopped.
- **The request doesn't mention that a resume can fail.** It could, but Claude reports it in the session, and a typical
  user wouldn't be bothered.

#### Doubts

Both are minor, and pressing "Review host…" again already works. Nobody has seen the new texts on a real Mac.

#### What changed

Both others found something I had missed. I checked C's stale message in the code, and it is real and easy to run into.
B is right that the heading contradicts the details, though I prefer calmer words.

Option: B Confidence: confident Limits: small

### Q8: B, first answer

#### As the user

An agent asks to restart a Claude session. The heading says “Restart a session, resuming its conversation.” That’s the
outcome I want, so I’m inclined to approve. Farther down, the card says a different command might start a fresh
conversation.

I’d want to know that possibility when I first read the request, especially if recovering the conversation is the whole
reason I’m restarting.

#### Decision

Change the heading for a Restart that can start fresh so it doesn’t promise to resume. Keep both commands visible and
explain when Farhelm may start a new conversation.

#### Why

The plan explicitly kept the old heading. I think that undermines the improvement. The heading stays visible while the
details scroll, doubles as the card’s accessible name, and supplies the waiting-list summary. It’s the most likely part
to be read.

A short heading such as “Restart a session, possibly starting a new conversation” would make the consequence clear
immediately. The details can explain the missing transcript and absence of a recorded finished turn.

The landing report’s concern about missing command details is mistaken for the current helm. It refuses Restart before
showing a card if it cannot read the launch. I’d keep that behavior. The extra refusal an agent can encounter when
editing the wrong kind of template doesn’t warrant a separate project.

#### What the user would still run into

Farhelm can’t always tell which command will run until the old agent stops. The conversation can change while the
request waits. Showing both possibilities is necessary.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q8: B, final answer

#### As the user

A Restart request promises to resume my conversation, while a detail farther down says it might start fresh. I could
easily approve based on the heading alone.

Separately, I close Settings because an approval card tells me another dialog is blocking Add host. The card still says
another dialog is open. I’d wonder what else I have to close.

#### Decision

Make the Restart heading acknowledge the possibility of a fresh conversation where applicable. Clear Add host warnings
when the dialog or host operation that caused them ends.

#### Why

The Restart heading is also the waiting-list summary and the card’s accessible name. A short heading such as “Restart a
session, possibly starting a new conversation” gives the user the important qualification before they scroll.

The current helm refuses Restart before showing a card if it cannot read the launch details. The report’s concern about
an unknown command therefore needs no additional fix.

The Add host messages use `Holds::UntilPressed`, while the same card already knows how to retire messages when a tunnel
warning or another request’s dialog closes. Extend that mechanism to the two remaining conditions.

I’d also report incompatible template kinds before requesting a YOLO answer when Q7 changes that validation.

#### What the user would still run into

Farhelm cannot always know which Restart command will run until the old agent stops. Showing both possibilities is
necessary.

#### Doubts

None.

#### What changed

C identified a concrete stale-message problem that I missed. I verified both conditions and agree they deserve the same
treatment as the tunnel warning. A’s concern about excessive warnings is reasonable, but correcting a misleading heading
requires no additional warning.

Option: B Confidence: confident Limits: necessary

### Q8: C, first answer

#### As the user

I have Settings open (or a host update is running) when an agent asks to add a host. I click "Review host…" on the
approval card and get a red error telling me to close the other dialog first (or wait for the host change to finish). I
do exactly what it says—I close Settings, or the host change finishes—yet the red error stays on the card claiming
another dialog is still open or a host change is still running, leaving me confused about what is still blocking me.

#### Decision

Follow up on `approval-cards-tell-everything` by clearing those Add host refusal lines automatically as soon as the
blocking dialog closes or the host change finishes, matching how the tunnel warning line now clears. (When Q7 touches
template-write validation, also check launch-kind mismatches before demanding a YOLO flag so an invalid edit gets the
real reason first.)

#### Why

This plan's own guiding decision from the maintainer was: "A message is tied to what it is about and goes away with it."
PR 1 (`4d3fc2f0a`) built `Region::drop_settled_refusal` and `enum Holds` in `approvals/region.rs` to clear the tunnel
warning line—and another change already added `Holds::WhileOtherRequestOpen` for a second agent's Add host dialog—yet
`NotOpened::AnotherDialog` and `NotOpened::HostChangeInFlight` still use `Holds::UntilPressed`
(`review_feedback_queue/add-host-refusal-line-stays-stale.md`). Adding the two remaining `Holds` variants reuses the
exact mechanism PR 1 introduced in roughly 15–20 lines, finishing the pattern cleanly.

Checking all six landed commits (`4d3fc2f0a`, `a93f39eba`, `96637d6df`, `67257f478`, `ea4088587`, `a0074f6bf`) turns up
no other user-facing bugs beyond Q5–Q7; the remaining report notes (unknown commands when the helm lacks a record, and
the narrowed Claude fresh-start condition) are accurate and need no change.

#### What the user would still run into

None beyond Q5–Q7.

#### Doubts

A reasonable person could consider `add-host-refusal-line-stays-stale.md` minor enough to leave for routine queue triage
since clicking "Review host…" again works. Also, the new approval card wording and layout were verified by simulated
window tests rather than viewed on a live Mac screen.

Option: B Confidence: confident Limits: none

### Q8: C, final answer

#### As the user

Two rough edges remain in approval cards. First, an agent asks to restart a Claude session; the pinned heading at the
top (and in the waiting list) promises "Restart a session, resuming its conversation," even though Restart may actually
start a brand-new empty conversation—a caveat buried near the bottom of the scrollable details. Second, if I click
"Review host…" on an agent's Add host card while Settings is open or a host change is running, the red error telling me
to close the other dialog or wait stays stuck on screen even after I do exactly what it asked.

#### Decision

Follow up on `approval-cards-tell-everything` with two small fixes: (1) change the Restart approval card's heading and
waiting-list summary whenever the agent can fall back to a fresh start so it does not unconditionally promise to resume;
and (2) automatically clear stale Add host refusal lines ("close the other dialog first" / "wait for the host change to
finish") once that dialog closes or the host change ends. (Optionally, when Q7 touches template-write validation, check
launch-kind mismatches before demanding a YOLO flag.)

#### Why

Checking `crates/gui/farhelm-gui/src/approvals/model.rs` confirms Member B's point: `action_words` hardcodes
`"Restart a session, resuming its conversation"` for every Restart, even though right above it Farhelm already alters
launch headings when a first message is included (`R-2Q33Z`) precisely because pinned headings are read first, serve as
screen-reader names and waiting-list labels, and stay visible when lower details scroll below the fold. Adjusting
`action_words` via `restart_can_start_fresh()` is a few lines.

Meanwhile, `Region::drop_settled_refusal` and `enum Holds` from PR 1 (`4d3fc2f0a`) already clear stale tunnel-warning
lines and another waiting request's Add host line, yet leave `NotOpened::AnotherDialog` and
`NotOpened::HostChangeInFlight` stuck until pressed (`review_feedback_queue/add-host-refusal-line-stays-stale.md`).
Adding those two `Holds` variants (~15–20 lines) finishes the maintainer's rule for this plan: "A message is tied to
what it is about and goes away with it."

#### What the user would still run into

- Farhelm still cannot know whether a Claude Restart will resume or start fresh until the old agent stops, because the
  conversation can change while the approval card waits; stating both possibilities is necessary.

#### Doubts

A reasonable person could leave `add-host-refusal-line-stays-stale.md` for routine queue triage since clicking "Review
host…" again still works. Also, the new card layouts were checked in simulated window tests rather than on a live Mac
screen.

#### What changed

Kept `Option: B` and updated `Limits` from `none` to `necessary` to reflect the unavoidable uncertainty of Claude's
Restart fallback. Adopted Member B's Restart heading fix after verifying that `action_words` unconditionally promises to
resume while the fresh-start box sits at the bottom of the scrollable body, and retained our fix for stale Add host
refusal lines, which Member A did not address and which finishes PR 1's own `drop_settled_refusal` mechanism.

Option: B Confidence: confident Limits: necessary
