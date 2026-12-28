# Should Restart setup hold the launcher open, and what can Undo discard?

- Outcome: tentative
- Reserved: yes, Undo can erase unsent writing
- Asked by: landed-plan review of launcher-choices-and-undo
- Commit: 8f7cccd6c04df585b25d59d866ff18f6f9befc27
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: partly 2026-12-28

## The question

Should Restart setup hold the launcher open, and what can Undo discard?

## As the user

Choose Set up and launch and immediately edit the folder. You can miss a failed save. Separately, switch agents, paste
your first message and press Undo in the permission warning. The message disappears with the other changes.

## Decision

**Change — wait for Restart setup (tentative).** Editing can hide a failed save. Keep the question open until either
answer saves or fails. Pause edits, closing, launching and Undo’s countdown meanwhile. The brief wait avoids tracking a
vanished question. A disconnect can still leave the result unknown.

**Change — warn before Undo loses writing (tentative).** Today the banner only describes increased permissions. Warn
there and in Undo’s help when it would erase later writing. Copy it first. Undo still restores the whole form with no
Redo. Keeping newer text would require deciding what still fits the old setup.

## Why

A missing save can leave a session without Restart, though a later hint or question helps. Waiting avoids a silent
failure. Existing checks already identify when Undo would discard edits.

## Where the members differed

A initially favored leaving saves alone and C switched to that view. A ultimately joined B on waiting. C considered the
double failure too rare. B identified the Undo risk and persuaded both others. All see irreversible loss as a
significant avoidable limit even with a warning.

## Members' answers

### Q3: A, first answer

#### As the user

I pick Grok, press "Set up and launch", then switch to another agent before the save finishes. If that save also fails,
nobody tells me. That's an odd sequence, because I just asked to launch Grok. I'd find out the next time I picked Grok,
when Farhelm asked again. If I had launched Grok anyway, a hint above the terminal would say Restart isn't set up. I'd
shrug and answer again.

#### Decision

Leave it. Farhelm asks again the next time you choose that agent, and nothing you made is lost.

#### Why

This needs a change of mind during a normally brief save, plus a failure of that save. The consequence is a setting that
stays off and a question that returns.

The same finding was confirmed and filtered out in earlier triage, as a race within a sub-second window that also needs
a failure. Nothing in the new report changes that.

Making the question modal fits our usual preference for short operations. However, the launcher deliberately lets you
edit the form during this save and reports a successful one afterward. Blocking would touch every way of editing the
form, including agents, templates, search and recent setups, and change an agreed rule. If someone reworks these
questions later, they should make this one wait too.

#### What the user would still run into

A failed save can go unseen. Nothing fundamental requires that. Blocking edits during the save, or keeping the result
visible afterward, would remove it. A typical user won't hit it, because it takes both a quick switch and a rare
failure, and the question comes back.

#### Doubts

Saves can queue behind a slow host, which makes the window longer than usual. It would still take a failed save to
matter.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I press "Set up and launch", or "Don't ask again", then change something in the form while it saves. If the save fails,
I hear nothing. I'd get over it, since Farhelm asks again or shows a hint. But I'd believe something false until then,
and a blink of waiting would have cost me nothing.

#### Decision

Keep the launcher on the question until the save succeeds or fails, and show any failure there. Editing, templates,
Undo, launching and closing wait until then. Plan it as a small, low-priority follow-up.

#### Why

This is a short operation, and nobody needs to edit the form during it. Waiting removes the problem for every kind of
edit, not only switching agents. It also lets us delete the handling and tests for a question that vanished during its
save.

The work touches several ways of editing and changes an agreed rule. That is moderate work, not extreme. Don't add a
second way of tracking a vanished save.

#### What the user would still run into

- A brief wait before editing or closing, longer if a slow host is holding up other work. Nothing fundamental requires
  it, because separate tracking of the save would allow editing. That would add the complexity this removes, and a
  typical user won't notice the wait.
- If the connection is lost during the save, the launcher closes and the result may be unknown. This is necessary.

#### Doubts

The failure is very rare and easy to recover from, so this shouldn't displace more important work.

#### What changed

I moved from A to B. I had relied on earlier triage, but a filter match says nothing about whether the behavior is
acceptable. The maintainer has since written that the only reason to leave a silent failure is rarity and consequence
weighed against "extreme complexity". On 2026-12-28 they also said the council should have made settings import and
export modal instead of handling concurrent changes. This is the same pattern. C's point about rarity affects the
priority, not the answer.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I choose Set up and launch, then notice I picked the wrong folder and change it. The question disappears. I close the
launcher believing automatic Restart setup is enabled. Later I discover Farhelm cannot reopen a conversation I expected
it to track.

I would want to know whether the setting saved before moving on. I would also expect Don't ask again to tell me if it
failed.

#### Decision

Keep the launcher on the Restart setup question while either answer saves. Show failures there and allow another choice.
Pause the permission warning’s Undo countdown during the wait.

#### Why

A short settings save is worth waiting for. The problem extends beyond switching agents. A folder edit or template can
also retire the question. The launcher decides whether it is saving by looking at that question, so losing it also
removes the protection against closing or undoing.

Plan a focused fix now. Block conflicting edits, shortcuts, Undo, dismissal and launch through both mouse and keyboard.
Leave the preliminary settings read asynchronous. Preserve checks for changes arriving from elsewhere and for
disconnection.

This is a moderate change because the current rules and tests explicitly accommodate edits and templates during a save.
Replace those cases with tests that the conflicting actions are blocked and a refusal stays visible. Remove the handling
needed solely for those edits. Avoid adding a second way to track a vanished question.

#### What the user would still run into

A brief wait before editing or closing. Allowing immediate edits would require keeping a separate record of the save and
its outcome. That complexity buys little during an ordinary settings round trip.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: B, final answer

#### As the user

I choose “Set up and launch,” correct the folder while the setting saves, and launch again. If saving failed, I want to
know before starting work that Farhelm might be unable to reopen my conversation.

#### Decision

Keep the launcher modal during either Restart setup save. Show failures before allowing further edits or dismissal.
Schedule a focused, low-priority follow-up.

#### Why

The failure requires an edit during a short save and a refusal. The next offer or terminal hint makes recovery
straightforward, although turning setup on afterward may require another launch.

The stronger argument for fixing this is simplicity. The launcher already tries to prevent closing and Undo during a
save. Editing removes that protection along with the question. Success has separate handling afterward, while failure
disappears.

Blocking conflicting input consistently would eliminate the need to handle saves whose questions disappeared through
editing. Replace the corresponding edit-during-save tests and update the existing contract. Keep checks for external
changes and disconnection. This is moderate work, with little inherent complexity.

#### What the user would still run into

A brief wait before editing or closing. Pause Undo’s countdown during that wait. Allowing continued editing would
require independent tracking and presentation of outstanding saves.

#### Doubts

The low incidence and straightforward recovery make deferral reasonable.

#### What changed

A and C make a convincing case for low priority. I still favor fixing it. Earlier filtering did not authorize the
overlap, and the maintainer’s subsequent guidance favors reporting failures unless the complexity is extreme. I see no
meaningful benefit to editing during this particular save.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I pick Grok or terminal Antigravity in the launcher, see the Restart setup question, and choose “Set up and launch” (or
“Don’t ask again”). While that preference is saving, I click another agent, switch tabs, or type in a field. The
question vanishes immediately, letting me close the launcher, hit Undo, or launch anyway. If the save fails, nothing
ever tells me—even if I stay in the launcher. I assume Restart tracking was turned on (or dismissed) and only discover
later that it failed.

#### Decision

Keep Restart setup modal while its preference save is in flight—blocking launcher edits, agent or tab switches,
templates, Undo, Reset, Launch, and closing until the save finishes and shows its result or failure. Schedule this as a
small dedicated plan.

#### Why

Swallowing a save failure violates our no-silent-failures principle. In `hook_question.rs`, the bug is wider than
switching agents: `retire_hook_answer` clears `hook_question` on _any_ edit while a write is in flight, immediately
dropping `hook_write_in_flight` and `answer_saving` to false (breaking `R-JGR7C`) and sending any refusal to a dropped
prompt. A helm preference write is a short operation, so making it modal follows our short-UI-operations rule and avoids
duplicating `yolo_question`’s detached-write state machine (`yolo_writes_in_flight`, `yolo_setting_result`). It also
lets us delete the retired-save branch (`!same_question` in `continue_launch`) and edit-during-save tests, while keeping
guards for background updates and connection resets. Cost is one small GUI PR (~150–250 lines plus updating `R-5BEXS`).

#### What the user would still run into

While the preference saves, you cannot switch agents, edit fields, Undo, or close the launcher until the save settles
(or the connection resets, which necessarily closes the dialog). Allowing concurrent edits during a slow helm reply is
avoidable only with extra detached-write machinery, which is small because preference saves normally finish in
milliseconds.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I pick Grok, press “Set up and launch” (or “Don’t ask again”), and immediately edit the folder or another field while
that quick local save is still running. If the save succeeds, Farhelm tells me so. If it fails, nothing tells me and the
question is gone—I can close the launcher or press Launch without knowing. Recovery is still mild: nothing I wrote or
ran is lost, the setting stays off, the next pick asks again, and launching without setup shows the session hint bar
above the terminal.

#### Decision

Keep the current edit-during-save behavior and do not start separate work for this failure now; if launcher inline
questions are reworked later, make this save wait for its result.

#### Why

A silent failure requires both editing inside a sub-second local helm write and that write failing, with benign,
self-healing recovery. Making the launcher modal here is moderate work: it must block every edit surface, shortcut,
template, and pause Undo’s countdown, plus rewrite `R-5BEXS` and its tests.

Still, the counterarguments carry real weight: a retired question reports success (`hook_setup_saved`) while dropping
refusals silently and breaking `R-JGR7C`, prior triage filters were not maintainer rulings, and our short-UI-operations
rule plus the December 24 silent-failures decision lean toward fixing it unless the cost outweighs the harm. Leaving
this knowingly is a genuine tradeoff for the maintainer.

#### What the user would still run into

If you edit the form during the brief preference save and the save also fails, the refusal goes unseen and you can close
or Undo before it settles. This is avoidable (making the save modal or surfacing detached failures), but small because
the double coincidence is rare and the prompt or session hint recovers it.

#### Doubts

Because prior triage filters did not get maintainer approval, our short-UI-operations rule favors waiting for a short
save, and the December 24 decision set a high bar against silent failures, the maintainer could reasonably prefer Option
B.

#### What changed

I keep Option A but move from `confident` to `unsure`. Both members and the chair highlighted that prior triage filters
aren’t a maintainer ruling and that the asymmetric silent failure sits directly across the tension between Principle 8
and Principles 5/7.

Option: A Confidence: unsure Limits: small

### Q4: A, first answer

#### As the user

I press Enter on the other tab, see what's there, then press Enter again to launch. I search for my project and get my
project. If I undo an agent change, the setup question I hadn't answered returns. Before I replace a session, I'm told
that it will be deleted and its Restart action will go with it. All of this matches what I see on screen.

#### Decision

Nothing more. The four fixes do what was asked.

#### Why

The important fix is that Enter can no longer start an agent I can't see, possibly in YOLO mode. The extra press is the
point of that change, and it applies only when Enter lands on a tab that isn't showing.

The maintainer already considered the remaining rough edges while planning this work and chose to keep them. The failed
save in Q3 was there before and doesn't justify more work here.

#### What the user would still run into

- An unavailable search result can still be highlighted, so I press an arrow key to skip it. Nothing requires this, but
  it costs one key press.
- If only "Restart with…" could have reopened the chat, Replace doesn't warn me, and I may have to find the conversation
  ID myself. Nothing fundamental requires this either. A broader warning would remove it, but would also appear when
  Farhelm has no known conversation to bring back. The agent's own history isn't deleted, so a typical user is unlikely
  to be stuck.

#### Doubts

If people often use Replace on sessions where ordinary Restart isn't available, the second limit would matter more. I
have no data on that.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I switch agents, see a red warning about permissions, and paste my first message. If I then press Undo, the message goes
too. With a visible line saying so, I can copy the message first or keep the new agent and change its permissions.

#### Decision

Keep Undo as it is. When it would discard something written since the change, say so in the banner and in the button's
help. Do it now as a small fix.

#### Why

The warning is sufficient for now because it turns a surprise into a choice, while respecting the maintainer's decision
to leave Undo's behavior alone. The launcher already detects this case, so the cost is one conditional line and focused
tests. No confirmation is needed. The matching item in the review queue can be removed with the fix.

#### What the user would still run into

- Undo discards the later message, name, folder and other edits, and nothing brings them back. Nothing fundamental
  requires this. Restoring only what the agent change or template altered would remove it, but would change the behavior
  the maintainer kept and need rules for edits that depend on the new agent.
- Someone who acts quickly may miss the line.
- The extra arrow key past an unavailable result and the narrower Replace warning remain. Both are avoidable, minor and
  already accepted.

#### Doubts

The maintainer kept whole-form Undo, but may not have been weighing a lost first message. They may prefer to keep later
writing.

#### What changed

My decision is the same. C now rates the remaining loss as small once the user is warned. I disagree, because the text
is something the user made and it can't be recovered. That deserves the maintainer's attention.

Option: B Confidence: confident Limits: avoidable

### Q4: B, first answer

#### As the user

I switch agents, see a warning that permissions increased, and paste my first message before deciding to undo the
switch. The warning is about permissions, so I could easily expect Undo to leave my message alone. Losing it would be a
much worse surprise than needing another Enter to launch.

#### Decision

Keep the four changes and the existing whole-form Undo behavior. Make the permission warning say when Undo will also
discard edits made since the switch.

#### Why

The fresh Enter protects against launching an unseen choice. Search now distinguishes a real project match from an agent
suffix. Unanswered setup questions come back without replaying an earlier launch. The replacement warning accurately
describes the loss of Restart, including when the replacement might reopen the same chat.

The remaining concern is distinct from the save failure in Q3. Undo restores the entire earlier draft. The current
tooltip says it restores earlier settings, and the visible warning describes only permissions. The launcher already
detects when Undo would discard writing to prevent keyboard focus returning there after an approval.

Use that information for a visible warning too. This is a small follow-up with focused tests, without changing what Undo
restores or introducing a second draft history.

#### What the user would still run into

Undo still discards later writing if deliberately chosen. Preserving it automatically would require deciding which edits
remain valid for the restored agent. The explicit warning is important.

An unavailable result can still take an arrow key to skip. Replacement can still remove a recovery route when only
Restart with… was available. The maintainer explicitly retained both limitations. Extending the warning would address
the latter.

#### Doubts

The maintainer may consider the existing Undo tooltip sufficient. I would give possible loss of a typed message more
weight.

Option: B Confidence: unsure Limits: avoidable

### Q4: B, final answer

#### As the user

I paste my first message after switching agents, then press Undo on a warning about increased permissions. I would
expect my message to survive unless the warning clearly told me otherwise.

#### Decision

Keep whole-form Undo. Add a visible warning whenever it would discard subsequent writing, and make its hover help
equally explicit. A warning is sufficient for this follow-up.

#### Why

Someone who sees “Undo also discards your later edits” can copy the message first or keep the current draft. That
addresses the misleading impression without another confirmation on ordinary Undo.

The launcher already detects when restoring its earlier draft would discard writing. Reuse that information, checking
that it covers all editable fields on both tabs. This is a small change with focused tests.

Automatically retaining later edits would require deciding which values remain appropriate after restoring an earlier
agent, template or command. The maintainer explicitly chose to retain whole-form restoration.

#### What the user would still run into

Undo can still erase later writing irreversibly, including if someone misses the warning. That is avoidable and
potentially consequential. Recoverable Undo would require retaining the displaced draft and offering a way to restore
it. I would leave that larger decision separate.

The accepted occasional extra arrow key and narrower Replace warning remain.

#### Doubts

None.

#### What changed

A and C now support the visible warning. I agree with A about the remaining limit. Warning people makes deliberate Undo
reasonable, but does not make lost writing a small consequence.

Option: B Confidence: confident Limits: avoidable

### Q4: C, first answer

#### As the user

Using the launcher from the keyboard, pressing Enter on an inactive Agent or Command tab now shows that tab first and
waits for a fresh press before launching, so I will not accidentally start a hidden YOLO agent. Typing “farhelm” no
longer preselects an unrelated recent project solely for its “(Farhelm)” agent suffix. Undo restores an unanswered
Restart setup question for Grok or Antigravity when it becomes visible again without repeating a cancelled or answered
one. Replace with… clearly explains that it deletes this session and removes its Restart action without implying the
agent’s chat is lost.

#### Decision

No other work is needed after this change, beyond fixing the Restart setup save behavior in Q3.

#### Why

All four PRs (`#7153`–`#7156`) implement the maintainer’s recorded decisions cleanly, update their contracts and
history, and cover delayed templates, recent setups revealing parked offers, and search and replacement edge cases. No
other gaps remain in the delivered behavior.

#### What the user would still run into

- An unavailable search result can still require an arrow key to skip (avoidable, small—already accepted).
- Pressing Enter on an inactive tab takes a second press even for safe choices (intentional safety tradeoff, small).
- Replace with… still omits the Restart-loss warning when only “Restart with…” (not plain Restart) could reopen the chat
  (avoidable, small—already accepted).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I switch agents or apply a template, see the red banner warning that permissions increased, and type or paste my first
message before deciding to undo the switch. Because the banner mentions only permissions—and hovering Undo says it
reverts my settings—I expect my message to stay. Pressing Undo wipes out what I wrote with no way to bring it back.

#### Decision

Keep whole-form Undo as it works today, and add a small follow-up so the permission banner visibly warns (and updates
Undo’s hover help) whenever Undo will also discard edits or writing made since the switch.

#### Why

Given the maintainer’s explicit decision to leave what Undo restores alone, a visible warning is the right immediate
safeguard: it removes the surprise so the user can keep or copy their prompt before clicking Undo, without adding
confirmation dialogs or complex partial-draft merging.

The fix is tiny because `escalation.rs` already computes `drops_edits` on every frame (currently used only for
approval-card focus return). Adding a conditional line such as “Undo also discards what you’ve typed since” (without
re-announcing the whole alert) and matching tooltip costs ~30–40 lines plus tests, and should also address or reference
the open queue item `permission-undo-discards-later-typing.md`.

#### What the user would still run into

- Even with the warning, whole-form Undo still discards any prompt, session name, folder, or other text typed after the
  switch, with no Redo. Nothing fundamental requires this—preserving unrelated fields typed since the switch while
  reverting only the agent/permission change would remove it—and losing text the user wrote is never small
  (`avoidable`).
- Unavailable search results can still take an arrow key to skip, and Replace with… still omits the Restart-loss warning
  when only Restart with… could reopen the chat (both avoidable, small, and already accepted).

#### Doubts

The maintainer may prefer changing Undo to preserve later typing (as proposed in
`permission-undo-discards-later-typing.md`) rather than only warning about the loss.

#### What changed

I keep Option B (`confident`) and change `Limits` from `small` to `avoidable`. Both A and B rightly flagged that even
with a visible warning, whole-form Undo still forces losing (or manually copying) user-written text, which is an
avoidable limit that shouldn’t be labeled small.

Option: B Confidence: confident Limits: avoidable

## Maintainer review

The proposal to make the launch operation modal here (i.e., the pausing of edits) should be a confident outcome. This is
yet another classic case where some agent in the past has introduced ridiculous complexity by not making this a basic
modal behavior. I'm in a launcher dialog, and I click Launch. That's it. Allowing some kind of raceful editing of fields
after you click Launch but before the launch starts is just adding insane, ridiculous complexity with no user benefit.
Ideally, the product council would have arrived at that conclusion here and simply said, "This is due to ridiculous
complexity. We should simply make the save operation here be completely modal, and that would fundamentally remove the
complexity."
