# Where should the keyboard go after an approval?

- Outcome: confident
- Reserved: yes, unintended submissions or lost recordings
- Asked by: landed-plan review of safe-session-focus
- Commit: 6fdfdddedc30cc4c378befce52fc265bc1a0d82c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

When I leave an approval, should focus return to the previous control even if Enter could discard work? If that control
disappeared, should Farhelm pick a place where Enter sends a message? Should Add host follow the same rule?

## As the user

I leave a draft to inspect an approval. The button I came from disappears. Escape brings me back to the prompt and Enter
sends the draft. If I came from Cancel while dictating, Enter can erase my speech. Cancelling Add host can put me back
on Discard.

## Decision

Returning to chat (confident). Change — Leaving an approval or its warning can put Enter on Submit or an unfinished
prompt when the previous button disappears or is skipped. Land on the question frame or transcript instead. Move back to
send. A still-available editor you came from keeps your cursor. Terminal sessions still return to the terminal, where
Enter can run a command.

Live dictation (confident). Change — Returning from an approval or warning can focus Cancel and let Enter erase new
speech. Skip Cancel on return. Deliberate clicks and Escape still discard speech.

Add host (confident). Change — Cancelling Add host or its setup confirmation opened from an approval can return to
Discard. Skip Discard and Stop turn when restoring focus, including on expiry or reopening. If the previous control is
unsafe, return to the question frame or transcript in chat, or the terminal in a terminal session. Selecting Discard
again costs a step. In a rare dialog timing case Tab still gets you back to its controls.

## Why

An unintended send can start work immediately. Lost speech can take minutes to recreate. Farhelm already has neutral
places to put the keyboard and can use them without moving someone who was editing.

## Where the members differed

All wanted to protect live speech. A initially favored quick typing after return, then distinguished returning to an
editor from choosing a fallback. C found the Add host gap and A and B verified it.

## Members' answers

### Q1: A, first answer

#### As the user

I've half-written a prompt and tabbed up to a button in the session header. An agent asks to open a link. I look at the
warning, close it, and the cursor is back in my prompt. That's where I'd want it, because I'll probably keep typing. If
I press Enter, I can see it will send what I wrote.

If I'd finished answering a question, landing on Submit also makes sense. The odd case is a question that opened by
itself with the agent's choice already picked. An absent-minded Enter would send that choice. But Enter does the same
there whenever I'm in the prompt, with no approval involved.

#### Decision

Leave it. When the button you came from is gone or unsuitable, the keyboard goes back to where you normally work in that
session.

#### Why

This is different from landing on Discard. The prompt and Submit are the normal places to be, and Enter does what's on
screen. Moving to the transcript would make people press extra keys to continue. I found nothing there that passes
typing on to the prompt, so their next words would probably be lost.

It also takes a detour. You must have been on a button that vanished or that asks before acting. On a Mac, clicking a
button doesn't put the keyboard there.

If sending an untouched choice with Enter is wrong, the fix belongs in how such questions open, not in this one route
back.

#### What the user would still run into

- A reflexive Enter can send a draft, finished answers or the agent's preselected choice. Nothing fundamental requires
  this. Using the transcript here would be a small change, but typical users would rarely take this route, and would
  more often be bothered by losing the cursor.

#### Doubts

An agent may act on a preselected answer the user never read. That's the strongest case for B.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I've finished answering a question but want to check it once more. I tab to Delete in the session header, then an
approval takes my attention. I press Escape to leave it, and the keyboard lands on Submit. My next Enter sends the
answers.

If a question opened by itself, Enter could send the agent's suggestion before I've read it. I'd find that worse than
having to go back to the prompt.

#### Decision

If Farhelm can't put me back where I was after an approval or its warning, and Enter would send something in that chat,
it should use the question's frame or the transcript. If I was in the prompt or an answer field, I go straight back
there.

#### Why

An agent may act on a message immediately, and it can't be unsent. Going back to the prompt costs a key or a click.

The safe places already exist, and Farhelm uses them when it skips a button that discards work. I checked that a Delete
that asks first, or a button that has gone, doesn't get the same treatment. So turning confirmations off can make this
return safer, which nobody could guess.

This should be a small extension of the current return code, done together with the Q2 fix.

#### What the user would still run into

- After one of these returns, I must move back before typing or sending. Farhelm can't know whether my next Enter is
  deliberate, so this is necessary.
- In a terminal, the keyboard still goes to the terminal, where Enter could submit typed text. Farhelm can't reliably
  tell what is waiting there. Also necessary.

#### Doubts

Someone who starts typing at once may lose a few keystrokes on the transcript. That's visible and easy to redo.

#### What changed

I had treated the prompt and Submit as natural places to land. C's Delete example showed that the rule is inconsistent.
The maintainer had also already agreed to return people from approvals to places where Enter "neither submits nor
discards", at least when skipping a button that loses work. The same reasoning applies here. My concern about extra
navigation is weaker, because anyone who was in the prompt still returns to it.

Option: B Confidence: confident Limits: necessary

### Q1: B, first answer

#### As the user

I've finished answering a question but haven't sent it. I switch to an approval, and the request disappears just as I'm
about to press Enter. My answers go to the agent instead.

I'd be especially surprised if I hadn't even looked at a question yet and Farhelm sent the agent's suggested answer.

#### Decision

When Farhelm has to find a new place for the keyboard after an approval or its warning, use the question frame or
transcript if Enter would otherwise send something. Keep returning to the same field when I was actually editing there.

#### Why

Returning me to my own editing position is useful. Choosing Submit on my behalf is a different matter. An agent can
start acting on an unfinished instruction immediately.

The existing protections against held keys and premature answers help, but a fresh Enter can still arrive after those
protections expire. Questions that grant access already require a separate explicit submission.

Farhelm already supplies neutral destinations for these situations when skipping a control that discards work. Use them
for other fallbacks too, including when the old control disappears during the return. The later tunnel fixes don't cover
that distinction.

#### What the user would still run into

I have to move back to the answer before sending when my previous control can't be restored safely. That deliberate step
is necessary to distinguish my intention to send from an Enter intended for the approval.

A fresh Enter in the same answer field I deliberately left still works normally.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q1: B, final answer

#### As the user

I've half-written a prompt and moved to a session control. I visit an approval, and the control disappears while I'm
away. I press Enter intending to answer the approval just as it expires. Instead, my unfinished prompt goes to the
agent.

I'd be even more surprised if Enter answered a question I hadn't read using the agent's suggested choice.

#### Decision

When leaving an approval or its warning requires choosing a replacement destination, use the question frame or
transcript if Enter would otherwise send something. Preserve direct returns to the prompt or answer field I was editing.

#### Why

I expect to resume typing when I left a text field. When I left a button that has disappeared, Farhelm has to choose a
new destination. It shouldn't choose one that can commit my work unintentionally.

The existing `card_home` registrations already identify suitable destinations. Use them for these fallbacks regardless
of why the original control was skipped. Cover both ordinary card returns and warning recovery. Keep the existing
protections for questions that grant access.

#### What the user would still run into

I must move back to the editor or Submit before sending. That's necessary for a deliberate choice.

If I immediately start typing on the transcript, those characters won't enter my draft. Forwarding typing to the editor
could avoid that, but would complicate keyboard handling. It's a small limitation because I came from a button, and
ordinary returns from editing retain the cursor.

#### Doubts

None.

#### What changed

A identified a real cost to landing on the transcript. I still prefer it when Farhelm must choose a replacement. C's
observation that confirmation settings can change whether the same fallback protects an answer strengthens that
conclusion.

Option: B Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I'm in a chat session with a half-typed prompt, a completed set of answers waiting to be submitted, or an agent question
that opened with a preselected default I haven't touched. Focus is on Delete in the session header, or on a button that
disappears while I'm away—such as Stop turn when a turn finishes, or a transient banner's Dismiss. I jump to an approval
card and press Escape, or dismiss its warning. Instead of landing somewhere neutral, focus jumps into the prompt box or
straight onto Submit. One stray Enter sends my half-written prompt, submits answers I wasn't done checking, or answers
an untouched question with the agent's default. Strangely, turning confirmations off makes Delete safer here than
leaving confirmations on.

#### Decision

Whenever leaving an approval card or closing its warning falls back off a vanished or skipped control in a chat session
with an unsent draft or open question, put focus on the neutral question frame or transcript instead of Submit or the
prompt box. Keep returning directly to the prompt box or answer field whenever that is where the user already was.

#### Why

A stray Enter should not send an unintended answer or unfinished prompt just because the prior control vanished or asked
before acting. Skipping confirmed Delete onto Submit while unconfirmed Delete lands on the neutral frame is an
inconsistency no user could guess.

The neutral destinations already exist: `direct_agent` registers `focus::card_home` (`dock.frame` for an engaged
question, `transcript_stop` for a draft or untouched question). In `focus.rs`, `card_return_target` restricts
`card_home` to `button.discards`, and `recover_checking_discard` skips it when a warning's opener disappears. Using
`card_home` for any page fallback from a card or card warning simplifies `focus.rs` in roughly ten lines plus tests and
a `R-EN4P4` update, without adding extra steps when returning to a live, safe field.

#### What the user would still run into

- After coming back from a vanished control or skipped danger button, sending a draft or submitting answers requires
  moving from the transcript or question frame back to the prompt or Submit. This is necessary because Farhelm cannot
  tell a deliberate Enter from a stray one after focus did not return where it was.
- In terminal sessions, fallback focus still goes to the terminal, because Farhelm cannot tell whether a terminal holds
  an unfinished command. Necessary.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q1: C, final answer

#### As the user

I'm in a chat session with an unsent prompt draft, finished answers waiting to be submitted, or an agent question that
opened with a preselected default I haven't touched. Focus is on Delete in the session header, or on a button that
vanishes while I'm away—such as Stop turn once a turn ends, or a banner's Dismiss. I jump to an approval card and press
Escape, or dismiss its warning. Instead of landing somewhere neutral, focus jumps straight into the prompt box or onto
Submit. One stray Enter sends my unfinished prompt, submits answers I wasn't done checking, or sends an untouched
default choice. Worse, turning confirmations off makes Delete safer here than leaving confirmations on.

#### Decision

Whenever returning from an approval card or closing its warning has to choose a fallback because the prior control
vanished or was skipped, land on the neutral question frame or transcript instead of Submit or the prompt box. Keep
returning straight to the prompt box or answer field whenever that is where the user already was.

#### Why

Member A worries about taking the cursor away from someone editing a prompt. That doesn't happen here: a user who left
the prompt box or an answer field still returns straight to it because that control is safe and still drawn. `card_home`
(`dock.frame` in `question_dock.rs`, `transcript_stop` in `direct_agent/view.rs`) only runs when the prior control
vanished or was skipped and Farhelm must invent a new destination.

When Farhelm already invents a fallback after skipping a `discards` button, it uses `card_home` specifically so Enter
won't send a draft, finished answers, or an untouched preselected choice. Restricting `card_home` in
`focus.rs::card_return_target` to `button.discards`—and bypassing it in `recover_checking_discard` when a warning's
opener vanishes—leaves confirmed Delete and vanished controls landing on Submit or the prompt. Using `card_home` for all
card and card-warning page fallbacks simplifies `focus.rs` in about ten lines plus tests and an `R-EN4P4` update.

#### What the user would still run into

- After coming back from a vanished control or skipped danger button, sending a draft or submitting answers takes moving
  from the transcript or question frame back to the prompt or Submit. Necessary, because Farhelm cannot tell a
  deliberate Enter from a stray one when focus did not return where it was.
- In terminal sessions, fallback focus still goes to the terminal, because Farhelm cannot tell whether a terminal holds
  an unfinished command. Necessary.

#### Doubts

None.

#### What changed

Held Option B. Member A's best argument—that users returning to a half-written prompt want their cursor there—does not
apply to someone who came from the prompt, who still returns straight to it; it only trades one navigation step on a
vanished or skipped button against accidentally sending an unfinished draft, review, or untouched default choice.

Option: B Confidence: confident Limits: necessary

### Q2: A, first answer

#### As the user

I'm dictating a long prompt hands-free and have tabbed to Cancel, unsure whether to start over. An agent asks to open a
link. I click it, read the warning, close it and keep talking. Then I press Enter for some other reason, and everything
I said is gone for good. I'd be angry, especially since Farhelm protects the same speech once the microphone has cut
out.

#### Decision

Closing the warning should not put you back on Cancel while you're recording. The keyboard goes to the session instead,
and the recording continues. Throwing it away takes a deliberate step.

#### Why

It's the same loss the maintainer already chose to prevent for interrupted recordings and for Cancel in editors with
unsaved work. A user couldn't guess why live speech is treated differently.

It's uncommon. Dictation needs a Mac, where reaching Cancel by keyboard takes Option-Tab or the system's Keyboard
navigation setting. But it can cost up to ten minutes of speech, and the fix is tiny. Farhelm already has a mark for
buttons that throw work away, and the live Cancel button lacks it. Adding the mark and a short test is enough, with no
new state. It doesn't need its own plan.

Cancelling stays easy, because Escape cancels a recording from the session too.

#### What the user would still run into

- Someone who really wanted to cancel has to press Escape or go back to Cancel. That follows from protecting the speech.
- In a terminal, Enter now goes to the agent and could submit something already typed there. That's how the terminal
  always works, and interrupted recordings already behave this way. Few people would have typed text waiting while
  dictating.

#### Doubts

An earlier council answer called live Cancel "already settled", but I found no maintainer decision saying so. From the
code, Escape on an approval during dictation also seems to cancel the recording. That's a separate question.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I'm dictating hands-free, with the keyboard on Cancel. I pause to deal with a request to open a link. When I dismiss the
warning, Enter can erase several minutes of speech.

If I was adding to an interrupted recording, I'd get the original back but lose everything I just added. I might have
spent longer on the addition than on the original.

#### Decision

Skip live Cancel when returning from an approval or its warning. Return somewhere that leaves the recording running and
neither sends nor discards it on Enter.

#### Why

I can't see a good reason for protecting speech only after the microphone stops. The words are equally difficult to
recreate while I'm still recording.

This requires hands-free dictation, keyboard focus on Cancel and an intervening approval. That's an unusual combination,
but it needs no particular timing between microphone failures or screen updates. The maintainer's decision against
protecting a held Cancel across two successive recording attempts concerned a much less plausible sequence.

The live Cancel button can use the existing designation for controls that discard work. Cover both a new recording and a
continuation, and ensure the fallback doesn't select Send.

#### What the user would still run into

If I meant to cancel, I have to select Cancel again or deliberately press Escape once the warning is gone and the Escape
guard has passed. Farhelm can't distinguish a purposeful Enter on the restored button from a stray one.

Escape still deliberately discards live speech. Changing that established shortcut would be a separate decision.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q2: C, first answer

#### As the user

I tap my dictation shortcut for hands-free recording (or click Continue on a kept recording) and speak for a couple of
minutes. While talking, focus rests on Cancel on the recording bar. An agent approval card appears; I click Tunnel and
open, read the warning, and dismiss it—or visit the card with the keyboard and press Escape. Focus returns straight to
Cancel. One stray Enter deletes everything I just dictated with no confirmation and no way to get it back, even though
Farhelm already protects Discard on an interrupted recording right beside it.

#### Decision

Move focus off live dictation's Cancel button whenever returning from an approval card or closing a warning opened from
one, returning to the session's safe landing spot so cancelling with Enter requires moving back to Cancel. Keep Escape
and deliberate clicks or Tab-and-Enter on Cancel working as today.

#### Why

Live speech is just as irreplaceable as an interrupted recording, and no user could guess why Farhelm shields speech
from a stray Enter once the microphone disconnects (`voice-discard`) yet deletes it on one Enter while the microphone is
still live (`voice-cancel`, whose own tooltip says "Discard this recording"). Hands-free dictation stays active across
approval cards and tunnel warnings, so the risk is real on both direct card returns and warning dismissals.

The fix is minimal: adding `.discards(true)` to `voice-cancel` in `crates/gui/farhelm-gui/src/voice/overlay.rs` reuses
the existing `R-XY93X` and `R-EN4P4` machinery for both cards and warnings, landing on the neutral chat target
(`card_home`) or session home (matching `voice-discard`), plus a spec line and a test.

#### What the user would still run into

- Someone who genuinely wanted to cancel live dictation after dismissing the warning must move back to Cancel or press
  Escape. Necessary, because Farhelm cannot distinguish a deliberate Enter from a stray one.
- In a terminal session, skipping Cancel returns focus to the terminal, where a stray Enter reaches the shell. Adding a
  non-terminal neutral stop would avoid this, which is small because it matches existing Discard behavior and requires a
  waiting command in the terminal.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I jump to Sessions and back, and my answer is where I left it. I close a warning, and Enter doesn't delete my work.
Apart from the live recording case in Q2, I can't think of an ordinary situation where I'd want more.

#### Decision

Nothing beyond the small Cancel fix in Q2.

#### Why

The change does what was asked. The later tunnel warning work also covered the neighboring cases: cancelling Quit after
a request expires, a request expiring before its warning appears, and a marked session disappearing while the warning
closes.

The other leftovers don't justify work:

- The keyboard guide says Escape returns you to where you were, without mentioning the exception for buttons that lose
  work. That general statement is fine, and the next docs refresh can add it if it reads naturally.
- The later work suggested one more test, for Stop with a real question on screen. The same check protects Stop and
  Delete, and Delete is tested.

#### What the user would still run into

- After closing a warning, focus sometimes isn't on the exact button they left, because that button would lose work.
  This is necessary: returning there is what made a stray Enter dangerous.
- The Enter behavior accepted in Q1. It's avoidable, but few people would meet it or mind.

#### Doubts

None, provided Q2 is fixed. If Q2 is declined, that gap remains here too.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I have an interrupted recording and the keyboard is on Discard. An agent asks to add a host. I click Add host, look at
the form and press Escape to refuse. I'm back on Discard, and Enter deletes the recording. Farhelm protects me from
exactly this after a tunnel warning, so I'd assume it does here too.

#### Decision

Make one small correction now: closing Add host or its setup confirmation, when opened from an approval, should avoid
buttons that throw work away, just as the tunnel warning does.

#### Why

The risk is real. Farhelm uses the protected return for these two dialogs only when a question or menu is underneath.
Over the ordinary page, it returns to the previous button without checking whether that button discards work. Clicking
the approval leaves the keyboard on Discard, so that's where it comes back.

The earlier decision was about dialogs opened from approvals in general, and its discussion named Add host. The fix is
to stop limiting the protected return to the tunnel warning, correct the written rule and add a test. It belongs with Q1
and Q2, because all three concern the same return.

No separate guide work is needed. The keyboard guide's general statement about Escape is fine, and the next docs refresh
can mention the exception.

#### What the user would still run into

- To discard on purpose after closing the dialog, I have to go back to the button. This is necessary to protect against
  a stray Enter.
- If a dialog opens, a tunnel warning opens and its request expires before the screen updates once, the keyboard lands
  on the dialog itself. That's avoidable, but Tab fixes it and nothing is lost.

#### Doubts

I confirmed this by reading the code, not by running it.

#### What changed

I had said nothing was left beyond Q2. C found this gap, and the code supports it. My earlier review covered only the
tunnel warning.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I'm halfway through a written answer and want to check which other sessions need attention. I use the Sessions shortcut,
look around and come back. I want to continue typing exactly where I left off.

If I put the question away while looking around, I expect it to stay put away. If the agent withdrew it, I expect to be
back in the chat.

#### Decision

Apart from Q1 and Q2, leave the behavior as landed. Mention the exception to returning to the previous control at the
next keyboard guide refresh.

#### Why

The shortcut preserves the actual answer field and caret, avoids landing on Submit when returning from elsewhere in an
active question, and respects minimized and withdrawn questions. Deliberately choosing another session still works.

The subsequent tunnel fixes also cover cancelling Quit after the request expires, expiry before the warning appears, and
a marked action becoming destructive when another session disappears. Stop and Delete share that last check. I wouldn't
schedule another change solely to exercise Stop separately.

#### What the user would still run into

The keyboard guide still says Escape returns focus where it was. It could explain the safety exception now, but the
shortcut and session-list guides already describe the important everyday behavior.

If another dialog opens, the tunnel warning opens and the request expires before a single screen update, focus can land
on the dialog itself. Tab reaches its controls. Preserving its intended starting control through that sequence would
remove the extra step. The timing and harmless outcome make it poor grounds for more work.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: B, final answer

#### As the user

I've moved to Discard on an interrupted recording when an agent asks to add a host. I click through to inspect the
proposed host, then cancel. The keyboard returns to Discard. One Enter can erase my recording.

I'd expect the same protection I get after inspecting a request to open a tunnel.

#### Decision

Extend the protection against discarding work to Add host and its setup confirmation when opened from an approval card,
including a reopened Add host dialog. No separate keyboard guide task.

#### Why

The risk is real. Clicking the card leaves focus on the previous control. Add host records that control as its return
destination. Cancelling sends Deny, and once the helm accepts it, the dialog closes. The recording's Discard button can
still be there.

The existing safe return applies over a confirmation or menu. On an ordinary page, `CardWarning` additionally requires
`above_region`, which Add host never sets. Setup inherits the problem because Add host closes before setup opens.

Use the existing approval-origin marker to select the protective return policy independently of drawing order. This is a
small shared change, rule clarification and regression coverage. Ordinary Add host remains unchanged.

#### What the user would still run into

Deliberately discarding requires navigating back. That is necessary for protection.

The keyboard guide's general description omits this exception. It could be clarified during routine editing. The unusual
pre-draw dialog timing case still costs a Tab and would need additional focus tracking to eliminate.

#### Doubts

None.

#### What changed

C identified a path I missed. I checked the actual card opener, denial callback, setup handoff and closing policy. The
distinction between drawing order and safe return leaves a genuine gap.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I have a kept voice recording and focus is on Discard (or I have an unsent answer in a chat and focus is on Stop turn).
An agent asks to add a remote host, and I click Add host on its approval card. I cancel Add host or its setup
confirmation—or the request expires while the dialog is open. Focus drops straight back onto Discard or Stop turn, and
one Enter deletes my recording or withdraws my answer, even though dismissing a tunnel warning from a card already
protects me from the exact same loss.

#### Decision

Make one small correction now: apply the same discard-avoiding focus return to Add host and its setup confirmation when
opened from an approval card, not only to the tunnel warning. Leave the rest of `safe-session-focus` and
`quit-tunnel-warning-timer` as landed.

#### Why

The 2026-12-28 council decision covered dialogs opened from approval cards and specifically noted Add host. However,
`layers.rs::opened_from_approval_card` sets `ReturnTo::CardWarning` only when `layer.above_region` is also true. Only
the tunnel warning raises itself above the approval region; `hosts/add.rs` and `hosts/setup.rs` do not, so when closing
over the page (without a confirmation, menu, or inline question) they bypass the `discards` check completely. Setting
`ReturnTo::CardWarning` in `opened_from_approval_card` regardless of `above_region` closes both dialogs in roughly five
lines in `layers.rs`, a small update to `R-DK175`/`R-EN4P4`, and one test—easily bundled with Q1 and Q2.

Everything else holds up: `quit-tunnel-warning-timer` (#7265–#7267) fixed Quit inheritance, pre-paint expiry, and
marked-row disappearance; its three-event single-frame container fallback does no harm; Stop shares Delete's tested
redraw check; and the keyboard shortcuts guide's plain `Escape` summary fits plain product documentation.

#### What the user would still run into

- In `quit-tunnel-warning-timer`, a dialog opening, clicking Tunnel and open, and request expiry all before one frame
  draws leaves focus on the dialog container until Tab is pressed. Fixing pre-paint target tracking for that triple race
  is avoidable and small.
- Marked-bar Stop relies on Delete's test of the shared redraw check, and the shortcuts table omits the card-return
  exception on `Escape`. Both are avoidable and small.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I have a kept voice recording and focus is on Discard (or I have an unsent answer in a chat and focus is on Stop turn).
An agent asks to add a remote host, and I click Add host on its approval card. I cancel Add host or its setup
confirmation—or the request expires while the dialog is open. Focus drops straight back onto Discard or Stop turn, and
one Enter deletes my recording or withdraws my answer, even though dismissing a tunnel warning from a card already
protects me from the exact same loss.

#### Decision

Make one small correction now: give Add host and its setup confirmation opened from an approval card the same
discard-avoiding focus return as the tunnel warning. Leave the rest of `safe-session-focus` and
`quit-tunnel-warning-timer` as landed, with no separate keyboard-guide task.

#### Why

This is a real discard risk on close. Clicking an approval card leaves focus on the page (`R-EN4P4`), so when Add host
(`hosts/add.rs::open_for_agent`) or its setup confirmation (`hosts/setup.rs`) opens over a page with no modal, menu, or
inline question (`requires_safe_return` is false), `layer.opener` is `voice-discard`, `Stop turn`, or unconfirmed header
`Delete`. Because `layers.rs::opened_from_approval_card` sets `ReturnTo::CardWarning` only when `layer.above_region` is
also true—which only the tunnel warning sets—closing Add host or its setup confirmation returns straight to that
discarding button.

The 2026-12-28 council decision covered dialogs opened from approval cards and specifically noted Add host. Setting
`ReturnTo::CardWarning` in `opened_from_approval_card` regardless of `above_region` actually simplifies `layers.rs`
(about five lines), aligns `R-DK175`/`R-EN4P4`, and needs one regression test—easily bundled with Q1 and Q2.

No separate keyboard-guide work is needed: the guide's plain `Escape` line fits general product documentation and can
mention the safety exception opportunistically during a future refresh if it reads naturally.

#### What the user would still run into

- In `quit-tunnel-warning-timer`, a dialog opening, clicking Tunnel and open, and request expiry all before one frame
  draws leaves focus on the dialog container until Tab is pressed. Fixing that triple race is avoidable and small.
- Marked-bar Stop shares Delete's tested redraw check without a separate test, and the shortcuts table omits the
  card-return exception on `Escape`. Both are avoidable and small.

#### Doubts

None.

#### What changed

Held Option B. Neither A nor B noticed the `above_region` gate in `layers.rs` that leaves `hosts/add.rs` and
`hosts/setup.rs` returning straight to discarding page buttons; verified that gap is real and simpler to fix than to
keep. Explicitly separated out the keyboard guide as needing no task.

Option: B Confidence: confident Limits: small
