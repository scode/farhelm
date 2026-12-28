# Where should focus return after an approval?

- Outcome: confident
- Reserved: yes, unintended loss of typed work
- Asked by: landed-plan review of skip-discard-on-card-return
- Commit: 95537137245ec8a82a43cd918d4ca07fcdf79efc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-28

## The question

Should Cancel and Back count as destructive? Should every editor get a new test?

## As the user

I paste a credential, deal with an approval and press Enter. Focus can return to Cancel and erase the token.

## Decision

**Return focus (confident)** Skip controls that immediately discard writing, including credential Cancel and Back and
equivalent exits elsewhere. Return to a field or neutral control where Enter neither submits nor discards. Keep
deliberate cancellation and safe dialog Cancel available. It can take extra navigation to cancel.

**Checks (confident)** Add short checks for existing Discard buttons alongside the focus change. Keep full keyboard
tests for shared behavior and new destinations. This adds no separate user-visible change.

## Why

The effect of the button matters more than its name. Returning to Save could be as surprising as returning to Cancel.
Shared checks alone can miss one unprotected editor.

## Where the members differed

A initially accepted Cancel and B focused on credentials. C identified other forms. All converged on safe destinations.
B persuaded A and C to check individual controls without repeating full interactions.

## Members' answers

### Q3: A, first answer

#### As the user

I've pasted a token into the credential editor and moved to Cancel. An approval card appears, I deal with it, and I'm
back on Cancel. If I press Enter, the editor closes and the token is gone. That's what Cancel says it does, and it's
where I was. I'd be more surprised to land somewhere else.

#### Decision

Leave it. Returning to Cancel is right when that's where I was.

#### Why

A recording's Discard destroys something I made. Here the text is normally a token copied from somewhere else, and the
button does what its label says.

Treating Cancel like Discard could make things worse. Focus could land on Back, which also drops the text, or on Save,
which could replace a working token with an unfinished one.

The real alternative is for Cancel and Back to ask first when something has been typed, as the recipe editor does. That
would also cover ordinary slips. But dropping the text without asking is documented and has its own test, so changing it
is a separate choice for the maintainer.

#### What the user would still run into

- Cancel and Back drop a typed token without asking, while closing Settings asks. Nothing fundamental requires that.
  Removing it means adding the recipe editor's question here. I call it small because the user pressed Cancel and can
  usually paste the token again.
- If I was on Delete before the card, focus could land on Cancel or Back without my choosing it. That needs a typed
  replacement, a visit to Delete and a card at once.

#### Doubts

Some services show a token only once, so losing it can mean creating another. Someone who values consistency with
recipes could reasonably choose to ask.

Option: A Confidence: unsure Limits: small

### Q3: A, final answer

#### As the user

I've pasted a token and moved to Cancel when an approval card appears. I answer it, or it expires just as I press Enter.
The Enter meant for the card lands on Cancel and my token is gone. Some services show a token only once. Losing a few
paragraphs of feedback the same way would be worse.

#### Decision

Plan a small follow-up. After an approval card, focus skips any button that would immediately drop what I've typed,
whatever its label. It goes to a place where Enter neither drops nor submits anything. Pressing Cancel or Back
deliberately works as it does today.

#### Why

In the credential editor, skip both Cancel and "‹ Credentials" while something is typed, and go to the token field,
where Enter does nothing. Delete is already skipped. Save must not be the landing place, because it could replace a
working token with an unfinished one. The Cancel in the Delete question stays a safe place to land.

Send feedback has the same problem on Cancel and its header Close. Add host and the inline host fields need the same
check.

A landing place has to be chosen for each form, because in some of them Enter in the field submits. That's why this is a
plan and not just a mark on each button. It should also stop an ordinary page's skipped Discard from landing on Save.

#### What the user would still run into

- If I meant to cancel, I have to move back to Cancel. That's necessary, because Farhelm can't tell a deliberate Enter
  from a stray one.
- Pressing Cancel in the credential editor or Send feedback still drops the text without asking. Asking first would
  avoid that, but it's a separate choice, already queued for feedback. It's small here because I chose the button.
- Rename may stay as it is, because Enter in its field saves. Only a short name is at risk, and it's quickly retyped.

#### Doubts

Fixing only the credential editor now would also be reasonable. I didn't check every form for other buttons that drop
text.

#### What changed

I had argued that Cancel is where I was and does what it says. The same is true of Discard, and the maintainer chose to
skip that anyway. B and C are right that the effect matters, not the label. My worry about landing on Save or Back is
answered by choosing the landing place.

Option: C Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I paste a replacement token into Credentials, tab through the buttons and use the keyboard shortcut to handle an
approval. When I leave the card, a fresh Enter can throw away the token. I might already have copied something else, and
the service that issued the token might only show it once.

The same thing can happen from the button that takes me back to the credentials list.

#### Decision

When returning from an approval card, skip both Cancel and ‹ Credentials if they would discard a draft. Prefer an
editable field in that editor where Enter neither saves nor discards anything. Keep deliberate Back and Cancel working
as they do today.

#### Why

Both buttons immediately abandon the same editor. Protecting one leaves an identical loss behind a different label. The
editor's own Delete confirmation has a genuinely harmless Cancel and should retain it.

The existing focus mechanism already distinguishes destructive actions independently of their appearance. Marking these
two controls is cheap. Giving the editor a safe fallback also avoids accidentally directing Enter to Save, which can
replace a credential used by other hosts. Test both exits with new and replacement credentials, card dismissal and
disappearance, and deliberate cancellation.

There is no need to retain secrets after cancellation or introduce a confirmation.

#### What the user would still run into

Someone who deliberately parked on Cancel or Back must navigate there again after handling a card. Restoring that exact
focus would reintroduce the risk. The extra navigation is minor.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: B, final answer

#### As the user

I paste a replacement credential or compose a detailed feedback message, then leave the editor briefly to handle an
approval. When I return, I want my next Enter to leave my writing intact. I would be equally unhappy if it unexpectedly
sent the message or installed an unfinished credential.

#### Decision

Plan a follow-up covering controls that immediately abandon unsaved writing, including credential Back and Cancel,
equivalent header Close buttons and other editors' discard exits. Return to an editable field where Enter is harmless,
or a visibly focused neutral control where it isn't.

#### Why

The credential editor's two exits have identical consequences. Feedback, Add host, Rename, the launcher, Save as
template and inline host edits have related cases. Classify each exit by what it does in its current state. Preserve
ordinary confirmation Cancel, actions that ask before discarding and deliberate dismissal.

A correctly points out that skipping Cancel can redirect Enter to Save. The credential token field is safe, but Enter in
Rename saves, and Enter in Add host can start a connection. Even a dialog's background can submit it. Those editors need
an explicit harmless fallback, potentially a focusable heading or scroll region.

This requires more design and testing than marking two buttons. It needs no secret storage or additional confirmation
questions.

#### What the user would still run into

Deliberately returning to an exit after handling an approval takes extra navigation. Restoring its focus automatically
would undermine the protection. Ordinary deliberate cancellation remains immediate where it is today.

#### Doubts

None.

#### What changed

C established that the problem extends across editors. A's concern about accidental submission makes choosing a safe
destination part of the fix.

Option: C Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I'm adding or replacing a credential in Settings and have typed its name and pasted a token. An approval card pops up, I
handle or escape it, and focus returns to Cancel—or to the Back button at the top of the credential editor. I press
Enter and the editor closes immediately, wiping out the name and token I typed without asking. The exact same thing can
happen in other editors whose Cancel button immediately throws away what I wrote—such as Feedback, Add host, Rename,
Save as template, or an inline host-settings field edit. I don't care whether the button says "Discard", "Cancel", or
"Back"; I don't want leaving an approval card to drop me on a button that immediately erases my draft.

#### Decision

Plan a small follow-up that skips every button that immediately discards unsaved typed work when returning focus from an
approval card—covering Cancel and Back in the credential editor as well as the equivalent immediate-drop Cancel buttons
in other form editors—while keeping confirmation-dialog Cancel and ask-first Cancel buttons working as safe returns.

#### Why

Losing typed user work—especially a pasted one-time token or a drafted feedback message—is never small, and fixing only
`credential-cancel` would miss `credential-back` ("‹ Credentials") in the very same file
(`settings/credentials/editor.rs`, calling the same `leave()`) plus five other editors with the same immediate-drop
pattern (`feedback.rs` while unsent, `hosts/add.rs`, `hosts/settings.rs` inline edits, `session_list/rename.rs`, and
`templates/save_panel.rs`). Today `R-XY93X` is scoped by button label ("Discard buttons") rather than effect. A scoped
follow-up plan fits Option C: broaden `R-XY93X` to any control that immediately drops unsaved edits or a kept recording,
mark those controls with `.discards(true)` (using `!sent` for Feedback), leave confirmation-question Cancel, ask-first
Recipe Cancel, and live-recording Cancel untouched, and verify each dialog's `return_from_card` fallback lands on a safe
field rather than Save, Send, or Add.

#### What the user would still run into

- Deliberately tabbing to Cancel or Back and pressing Enter in an editor that has no unsaved-changes confirmation (such
  as Credentials or Feedback) still discards the draft without asking. Adding confirmations there would remove this, but
  it is small for this issue since the user chose Cancel intentionally.
- Live-recording Cancel stays distinct as already settled. Avoidable; small.

#### Doubts

A sensible maintainer could prefer Option B—marking only Credential editor's Cancel and Back now—if they view standalone
dialogs' Cancel buttons as an expected close path rather than a discard trap.

Option: C Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I paste a newly created token into the credential editor in Settings (which the provider may show only once) and tab
through the buttons. An approval card pops up, I handle or escape it, and focus returns to Cancel or the Back button—or
worse, jumps to Save. One stray Enter either wipes out my token without asking or saves a half-finished replacement. The
same surprise happens on Feedback's Cancel button after I've written a message, or on other forms whose Cancel
immediately throws away what I typed.

#### Decision

Plan a small follow-up that skips both Cancel and ‹ Credentials in the credential editor whenever they would drop a
draft, returning focus to an editable field in that editor where Enter neither saves nor discards, and applies the same
safe-return rule to other forms where Cancel immediately discards writing without redirecting Enter onto Save or Send.

#### Why

Both `credential-cancel` and `credential-back` call `editor.leave()` (`settings/credentials/editor.rs`), immediately
erasing typed text; the editor's own Delete confirmation has a genuinely safe Cancel that stays untouched. Member A and
Member B caught a real hazard I missed in Round 1: `SettingsDialog`'s `safe_return` is captured once on the opening
section (`settings.rs`), which is not drawn inside the credential editor, so skipping Cancel and Back without naming a
safe fallback lets `closest_control` land on `Save`. Setting the editor's safe fallback to `editor.start(cx)`—where
Enter explicitly does nothing—avoids both data loss and accidental saves.

Across other immediate-drop forms, the fallback matters just as much: `feedback.rs` (unsent Cancel) already starts on
the multi-line message field where Enter inserts a newline; `templates/save_panel.rs` and `hosts/settings.rs` inline
edits need a verified non-submitting fallback so focus never jumps to Save; and single-line dialogs whose field submits
on Enter (`hosts/add.rs`, `session_list/rename.rs`) should skip Cancel only if a genuinely neutral fallback exists
rather than redirecting stray Enter onto Add or Save. Broadening `R-XY93X` beyond "Discard" labels and wiring safe
per-form fallbacks fits a focused Option C plan.

#### What the user would still run into

- Deliberately tabbing to Cancel or Back and pressing Enter in an editor with no unsaved-changes prompt still discards
  without asking. Adding confirmations there would avoid this; small for this issue since the press is intentional.
- Live-recording Cancel stays distinct as settled, and someone who intentionally parked on Cancel before a card must
  move back to it. Avoidable; small.

#### Doubts

A maintainer could reasonably prefer Option B (fixing only the credential editor's Cancel, Back, and safe fallback now)
if they want standalone dialogs like Feedback left alone.

#### What changed

Kept Option C, but incorporated Member A and Member B's critical catch that skipping Cancel/Back without a per-editor
safe fallback lets `closest_control` land on Save, narrowed the credential editor skips to when a draft exists (with
`editor.start(cx)` as the safe target), and distinguished multi-line/safe-field forms from single-line Enter-submitting
dialogs like Rename and Add host. Member A's Option A didn't persuade me because losing a one-time token to a stray
Enter is avoidable and safe-fallback targeting eliminates the Save hazard.

Option: C Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I was on Discard when an approval card took my attention. I leave the card, press Enter, and my draft or recording is
still there. In the close question I land on Keep editing, and after a recording I'm back in the session. That's what
I'd want.

#### Decision

Nothing more is needed for this change.

#### Why

I found the protection on every Discard button the plan named: recordings, Settings, custom agents, recipes, templates
and host settings. Dialogs opened from an approval card are covered by a separate plan that is already claimed.

Only some of those buttons have their own test, so a later edit could remove the protection from one unnoticed. They
share the same button and question code, and each needs only a simple mark. I'd add a check when someone next works
there, not schedule work for it.

#### What the user would still run into

- On an ordinary settings page, focus goes to the safe button nearest the card. That could be Close, or in principle
  Save, so a blind Enter could save edits I meant to throw away. Nothing fundamental requires that. Choosing a fixed,
  harmless landing place for each page would remove it. It's small because the focused button is visible, a card must
  arrive while I'm on Discard, and my edits aren't lost.

#### Doubts

I worked out the Save case from how the nearest button is chosen. I didn't see it happen.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I leave an approval card and my draft is safe, whether it's a recipe, a template or a host's settings. I notice no
difference between them today. If a later update quietly removed that protection from one of them, I'd find out by
losing my edits.

#### Decision

Change nothing in how Farhelm behaves. Add a short check to existing tests for each Discard button that has none, in the
same change as the third question's work. Don't build separate full-window tests for each editor.

#### Why

The shared tests prove that focus skips a button marked as discarding work. They can't notice that one editor has lost
its mark, and each editor sets its own.

The cost is lower than I assumed. A reusable test card already exists and works in any window test. The Settings test
uses it in a few lines: go to Discard, move to the card, dismiss it, and check where focus went. The recipe tests
already open the leave question and choose Discard, and the host settings tests already press Discard buttons. The
addition is about five lines in each place, for roughly seven buttons.

Full keyboard scenarios should stay with the shared behavior and the third question's new landing places. The page
footers need checking there anyway, because where focus lands after skipping Discard would change.

#### What the user would still run into

- Until the third question's work is done, focus on an ordinary settings page can land on Save if that's the nearest
  safe button. Choosing a harmless landing place removes that. It's small because the focused button is visible, a card
  must arrive while I'm on Discard, and my edits aren't lost.

#### Doubts

I didn't confirm that the template tests reach their Discard button as easily. If one editor needs a lot of new setup,
I'd skip it. Leaving all of this out would do no harm today.

#### What changed

I moved from leaving it alone to adding the short checks. Last time I said they'd be reasonable if they took only a few
lines each. I've now looked, and the reusable card makes that true. C's objection is to separate full-window scenarios
for seven buttons, and I agree with it, but B is no longer asking for those.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I expect the same protection when editing a recipe, a launch template or a host's settings. I cannot see a current
difference between those editors, but I would care considerably if a later update made Enter throw away my edits in just
one of them.

#### Decision

Keep the current behavior and add focused automated checks for the remaining places where returning from an approval
card could discard work. Include the credential exits from Q3.

#### Why

I found the intended protection on the current Discard buttons. The remaining concern is that each editor has to declare
the consequence of its own button. The existing Settings and recording tests prove the shared focus mechanism works, but
they cannot catch a missing declaration in a recipe or template question.

Reuse the existing editor tests that already create unsaved changes and reach Discard. Add a shared check that moves
focus to a card, removes it, verifies a safe return and confirms the draft survived. Keep checks that intentional
Discard still works. This is a modest test-only addition, with no need for a new testing framework or for every editor
to repeat every focus scenario.

The separate work on dialogs opened from approval cards is already scheduled. I would leave that work there.

#### What the user would still run into

None beyond the deliberate extra navigation described in Q3.

#### Doubts

A smaller set of representative checks could be reasonable if the remaining editors required substantial new test
machinery. Their existing discard tests make that look unnecessary.

Option: B Confidence: confident Limits: none

### Q4: B, final answer

#### As the user

I expect leaving an approval card to protect my unsaved work equally in Settings, recipes, templates and host settings.
That appears to work today. I would care if a later change accidentally removed protection from just one editor.

#### Decision

Add lightweight checks for existing Discard controls alongside the new focus work in Q3. Do not schedule a separate
suite of full-window approval interactions for already protected editors.

#### Why

The shared tests establish that Farhelm skips controls marked as destructive. They cannot detect an editor accidentally
omitting that mark.

Existing recipe, template and host-settings tests already bring up the relevant controls and deliberately discard edits.
A test-only helper could inspect the focused control's registered classification before those tests activate it. That
would exercise the actual declaration without another window, simulated approval or separate setup for each editor.

Keep complete interaction tests for each newly introduced fallback behavior, including whether Enter unexpectedly saves
or sends anything. Use the lighter check for unchanged controls where existing tests already reach them. Leave out sites
that would require substantial additional setup.

#### What the user would still run into

None from this testing decision. Choosing harmless fallback destinations belongs to Q3.

#### Doubts

None.

#### What changed

A and C make a convincing case against a standalone test project. I still recommend the inexpensive assertions as part
of Q3. The independently supplied marks are precisely what the existing shared tests cannot protect, and the relevant
editor tests already exist.

Option: B Confidence: confident Limits: none

### Q4: C, first answer

#### As the user

If focus was on a Discard button—in Settings, on a host settings page, on an unsaved-changes question, or on a kept
voice recording—and I leave an approval card, focus now moves to a safe control like Keep editing or back to the session
instead of landing back on Discard. Deliberate Discard, ordinary dialog closing, and Mac Tab order work the same as
before.

#### Decision

Leave the rest of this change as landed, beyond Q3 and the already-planned work for dialogs opened from approval cards.

#### Why

Every `"Discard"` button in the GUI now registers as destructive for approval-card returns (`Button::discards` or
`Answer::discard`, with host settings' danger-tier Discard already covered by `Tier::Danger`). The landing monitor's
remaining note is that several Discard sites (recipes, templates, custom agents, checkout fields, host settings) were
verified by review rather than given individual GUI tests. Because all of them share the exact same `Button::discards`
and `Answer::discard` mechanism—which is tested end-to-end on real controls in `settings/tests.rs`,
`session_pane/tests.rs`, and `layers_tests.rs`—writing a separate test for each already-protected call site isn't worth
the extra test-maintenance cost on its own. Returning safely when a dialog opened from a card closes over a confirmation
or menu is already tracked and claimed in `plans/queue/card-dialog-safe-focus-return.md`, and the three older Clippy
warnings are unrelated.

#### What the user would still run into

- Nothing directly once Q3 and `card-dialog-safe-focus-return` land. Internally, a future refactor that accidentally
  drops `.discards(true)` from an individually untested Discard site (such as recipes or templates) would not trip a
  dedicated test; adding per-site tests would avoid that, and the risk is small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

When I leave an approval card while editing a recipe, template, custom agent, checkout field, or host settings, my draft
stays safe just as it does on an ordinary Settings page. I wouldn't notice missing tests today, but I would care if a
later edit quietly removed that protection from one editor and let Enter erase my work.

#### Decision

Add lightweight checks inside the existing editor tests for the remaining independently marked Discard buttons—without
building separate full-window card tests for each—while keeping full keyboard-and-card interaction tests for the shared
mechanism and Q3's new behavior.

#### Why

There is a real difference between full-window approval-card tests and lightweight registration checks. Repeating full
card-open, focus-steal, Escape, and Enter scenarios across seven editors would be noisy and fragile (even
`settings/tests.rs::a_card_skips_discard_in_settings` had to position the card over Close because of geometry). By
contrast, each remaining Discard button—in `recipes/editor/leaving.rs`, `templates/dialog.rs`, `custom_agents.rs`,
`checkout_field.rs`, and `hosts/settings` (main, credentials, tunnels)—relies on an invisible, opt-in `.discards(true)`
or `.discard()` call with no visual or compiler check. Shared tests prove the focus coordinator respects the mark, not
that each editor still sets it.

Existing tests already open those editors, create unsaved drafts, and reach Discard. Adding a tiny `#[cfg(test)]` helper
on `focus.rs` (reading the existing `control_kind` registration) lets each existing test verify in a couple of lines
that its rendered Discard button registered as destructive, with zero new fixtures or production code. Because silently
losing user work is never small, that low-cost check is worth doing alongside Q3 rather than leaving it to chance.

#### What the user would still run into

- On an ordinary Settings page, skipping Discard still falls back to the nearest safe control, which can be Save
  depending on where the card sits (as `settings/tests.rs` notes). Q3's per-dialog safe-fallback work addresses that;
  avoidable and small meanwhile.

#### Doubts

If any of those existing tests don't actually focus Discard (only clicking it directly), focusing it first adds a line
or two; still modest.

#### What changed

Switched from Option A to Option B. Member B's distinction between separate full-window card suites (unnecessary) and
2–3 line registration checks inside existing discard tests (cheap and directly catches dropped opt-in `.discards(true)`
/ `.discard()` marks) changed my mind after I verified `focus.rs` already tracks `control_kind` on focused controls.

Option: B Confidence: confident Limits: small

## Maintainer review

No reason given.
