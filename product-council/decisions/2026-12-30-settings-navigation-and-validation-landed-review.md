# Where should a missed credential delivery appear?

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of settings-navigation-and-validation
- Commit: 6fdfdddedc30cc4c378befce52fc265bc1a0d82c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Should Save focus Add, or show delivery failures separately and restore my place? Are the test alert and confirmation
errors accurate?

## As the user

I replace a token far down the list. Focus goes to Add and I miss the warning above it. My host might still have the old
token. If I test an unsaved ntfy topic, I could also check the wrong subscription.

## Decision

Credential delivery (confident). Change — Ordinary Save can focus Add and scroll a missed delivery warning out of sight.
Keep a compact warning above the list, make affected hosts and reasons reachable, and restore focus to the edited row or
previous control. Keep the save-on-close behavior. Long lists still need scrolling. Reconnect unreachable hosts and
restart agents to pick up changed values.

Test alert (confident). Change — Say “the saved topic” instead of “this topic” on success. Send test still uses the
saved settings. Save edits to test them. Acceptance still doesn’t prove the phone received it.

Confirmations (confident). Change — Remove doubled punctuation when restoring confirmations fails. Keep the failure
reason followed by the warning that confirmations may still be off.

## Why

Saving a token commits it before delivery. A fixed summary can reuse the report and leave space for the list. The two
wording fixes remove ambiguity and a doubled period without changing any settings.

## Where the members differed

A learned that Add can scroll the warning away. B favored a summary, C a bounded banner. Both keep details reachable. A
came around to fixing the wording and B and C dropped putting the confirmation warning first.

## Members' answers

### Q5: A, first answer

#### As the user

I replace an expired token using the keyboard. It saves, but one of my machines didn't get it. What I need to know is
that this machine may still have the old token. Farhelm returns me to the list with that warning at the top, and the
keyboard is on **Add** instead of the row I edited. I would read the warning. I might press Tab a few extra times if I
wanted that row again.

#### Decision

Leave it. After a save that missed a host, keep the warning in view rather than jumping down to the edited row.

#### Why

- **The warning matters more than the row.** I have finished with the credential. My next step is fixing the machine,
  not editing that row again.
- **The save is real.** The new value is stored before delivery is tried, and the list names each machine that missed it
  and why. Returning to a distant row could hide that and make the save look complete.
- **It is the exception.** Normal saves return to the edited row.
- **B costs more than it gives.** A pinned warning needs layout that copes with many machines and small windows, to save
  a few key presses after an uncommon failure.

#### What the user would still run into

Keyboard focus lands on **Add** instead of the row I edited. Nothing fundamental requires this. A warning area outside
the scrolling list would remove it. It takes a missed delivery and a keyboard user who wants the same row again, and
nothing is lost, so a typical user wouldn't be bothered.

#### Doubts

Someone with many credentials and an unreliable machine would notice it more often. If a pinned warning area is ever
built for Settings, this should use it.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I replace an API endpoint token and save. One connected machine didn't get it. The list opens at **Add**, partway down
the page, and the warning may be above what I can see. I conclude that the change worked everywhere and carry on. I want
to be told then and there, and I'd like to land back on the credential I was editing.

#### Decision

Keep the missed-delivery warning fixed above the scrolling list, and return the keyboard to the edited credential as
after any other save.

#### Why

- **Today's compromise can fail at both jobs.** It gives up my place to keep the warning visible, but doesn't guarantee
  that. An existing test for closing Settings shows that a short window can't fit both the warning and the first **Add**
  button, even with one credential. The endpoint **Add** sits below the whole GitHub list.
- **A fixed warning removes the conflict.** The page heading is already fixed above the scrolling part, so there is a
  natural place for it.
- **Keep it modest.** Use the existing lines in a space with a maximum height. It needs no new state and no shortcut to
  the hosts. The special focus rule for ordinary saves can go, and the one for saving while closing may be able to go
  too.

#### What the user would still run into

- With many missed machines, I scroll inside the warning. Screen height makes that necessary.
- A machine may still receive the token after the warning appears. Farhelm can't know that yet.
- Opening and cancelling another credential clears the warning. Keeping it longer would take a rule for when it expires.
  The affected host still shows "Credentials not delivered" in the main window, so few would be hurt.

#### Doubts

Only connected machines can be reported as missed, so this is uncommon, and the main window's warning softens the harm.
That makes the work low urgency, not unnecessary.

#### What changed

I had assumed the warning would be in view. B and C were right that it may not be, and the code and that test bear it
out. My case for A rested on that mistake.

Option: B Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I'm rotating an endpoint token used on several hosts. I save it and find myself at Add. My edited credential is further
down the list. If the warning is above the visible area, I might think every host received the new token and start work
with the old one.

I want to know that the replacement was saved, which hosts need attention, and where I was in the list.

#### Decision

After an ordinary Save, return focus to the previous control or edited row and keep a compact delivery warning visible
outside the scrolling list, with a way to reach the affected hosts and reasons. Preserve the existing behavior when
saving while closing Settings.

#### Why

The helm commits a nonblank replacement before attempting delivery. A timeout can mean delivery is continuing. Some
cleanup failures even mean the new token is already installed. Reopening the editor as though Save failed would
misrepresent all three outcomes.

The current Add fallback doesn't guarantee visibility. The endpoint-token Add button follows the entire GitHub token
list, and the ordinary-save test checks that the warning was drawn, without checking its position inside the viewport.

A fixed summary can use the existing delivery report and leave the full list scrollable. The layout and keyboard work
are justified because this is the user's immediate indication that credential rotation may be incomplete.

#### What the user would still run into

A host can remain unreachable, and running agents retain their existing environment. Farhelm cannot confirm delivery
without reaching the host or change an already running process's environment through this save.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q5: B, final answer

#### As the user

I'm rotating an endpoint token. Farhelm saves it, but one machine hasn't received it. Focus moves to Add, and the
delivery warning is above the visible part of the list.

I could easily conclude that every machine received the replacement. I want the warning to stay visible and my keyboard
to return to where I was working.

#### Decision

After an ordinary Save, return focus to the previous control or edited row and show a fixed, compact delivery summary
with a way to reach the affected hosts and reasons. Preserve the separate behavior for saving while closing Settings.

#### Why

The replacement commits before delivery. A host may still have its old token, delivery may still be running, or the
replacement may already be installed with cleanup outstanding. The detailed reasons matter.

Add doesn't reliably keep those reasons visible. The endpoint-token Add button comes after the GitHub token list, and
even the first Add button can scroll the warning away in a short window.

Settings already has fixed headings and a place for notices. A compact summary can use the existing delivery report
while leaving the full host list in the ordinary scrolling area. That avoids a second scrolling region and removes the
special Add fallback.

#### What the user would still run into

Reading every reason may require opening or scrolling to the details. A short window cannot display an arbitrary number
of host failures alongside the edited row.

Farhelm cannot confirm delivery to an unreachable host or update the environment of an already running agent through
this save.

#### Doubts

None.

#### What changed

A's argument depends on Add keeping the warning visible, which it doesn't guarantee. I agree with C about separating the
warning, but would pin only the summary.

Option: B Confidence: confident Limits: necessary

### Q5: C, first answer

#### As the user

I scroll down Settings → Credentials to rotate an API endpoint token (or a token near the bottom of a long list), paste
the new token, and click Save. Farhelm saves the new token, but one of my hosts fails to receive it and still holds the
old token. I need to see that warning immediately so I don't think the rotation succeeded everywhere—and once I've seen
it, I don't want my keyboard place lost at the top of the list.

#### Decision

Display credential delivery warnings in a separate pinned banner above the scrolling Credentials list so they stay
visible while focus returns cleanly to the edited row (or prior control).

#### Why

Because the helm commits the replacement before pushing to hosts (`crates/farhelm-helm/src/credentials.rs`), a missed
delivery leaves the helm and host out of sync—making visibility of the warning a silent-failure concern.

Checking `crates/gui/farhelm-gui/src/settings/credentials.rs` reveals that Option A actually fails on both fronts for
ordinary Saves: the delivery warnings sit at the very top of the scrolling overview, above the intro, storage warning,
Tensorlake API key form, and both token lists. Focusing `Add` (`self.add[group.0]`) scrolls to `Add` (`R-4XB1H`), which
can still push the warnings off screen in shorter windows and routinely does so for API endpoint tokens sitting below
the GitHub tokens list—while still breaking keyboard place restoration (`R-DK175`).

`settings/frame.rs` (`page_pane`) already pins the page heading outside the scroll viewport. Adding a bounded,
height-capped pinned banner slot above the viewport for Credentials delivery warnings guarantees the warning stays
visible for every token group and window size, lets `Credentials::close_editor` drop its `missed_hosts` focus
workaround, and simplifies closing-Save focus handling too.

#### What the user would still run into

If many hosts fail delivery at once, or in a very short window, the pinned warning banner must be height-capped and
scrollable inside itself so the token list remains usable, requiring scrolling inside the banner to read every host.
This is necessary because of finite screen height.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q5: C, final answer

#### As the user

I scroll down Settings → Credentials to rotate an API endpoint token (or a token near the bottom of a long list), paste
the new token, and click Save. Farhelm saves the new token, but one of my hosts misses the delivery and may still be
using the old token. I need to see that warning immediately—without having to guess whether something scrolled off the
top—and once I've seen it, I want my keyboard place back on the credential I just edited.

#### Decision

Show credential delivery warnings in a pinned banner above the scrolling Credentials list (capped in height and
scrollable if many hosts fail) so they stay visible while an ordinary Save returns focus to the edited row or prior
control. Keep the existing closing-Save behavior when saving on close.

#### Why

Weighing visibility, focus, and cost:

- **Visibility:** the helm commits a nonblank replacement before pushing to hosts
  (`crates/farhelm-helm/src/credentials.rs`), so missing the warning leaves a silent mismatch where a host still uses
  the old token. On ordinary Saves, focusing `Add` (`self.add[group.0]`) does **not** guarantee visibility: the warnings
  sit at the very top of the scrolling overview above the intro, storage callout, Tensorlake API key form, and (for API
  endpoint tokens) the entire GitHub tokens list. Focusing `Add` can scroll the warnings right off screen
  (`credentials.rs:514-517` notes this; the test only checks `drawn`, not viewport visibility).
- **Focus:** moving the warning outside the scroll viewport lets ordinary Save return focus cleanly to the edited row or
  `opener` (`R-DK175`) without trading away warning visibility, while closing Save keeps its dedicated `settings_close`
  / overview flow.
- **Cost:** `settings/frame.rs` (`page_pane`) already pins a header above the scrolling viewport. Adding an optional,
  height-capped pinned banner slot there (or a fixed summary with access to full details) is localized GUI layout work,
  well justified to fix a real silent-failure visibility gap alongside focus restoration.

#### What the user would still run into

- If many hosts miss delivery at once or the window is very short, the pinned warning band must cap its height and
  scroll internally so the credential lists stay usable. Necessary due to finite screen space.
- Unreachable hosts still require fixing and reconnecting, and running agents keep their old environment until
  restarted. Necessary.

#### Doubts

None.

#### What changed

Held Option B. Member A's argument for Option A assumes focusing `Add` keeps the delivery warning in view, which fails
for API endpoint tokens and shorter windows—so Option A gives neither reliable visibility nor clean focus return. Added
Member B's explicit point to preserve closing-Save behavior as landed.

Option: B Confidence: confident Limits: necessary

### Q6: A, first answer

#### As the user

I close Settings with a bad value and see why it wasn't saved. I search for a credential setting without losing the
token I was typing. I send a test alert, nothing arrives, and Farhelm tells me to check that my phone is subscribed.
That is what I would hope for.

#### Decision

No other work from this plan.

#### Why

- **The reported problems are fixed.** Landing also covered failed credential saves and deletes that search could hide.
- **"Accepted" is the honest claim.** Farhelm can learn that the ntfy server took the alert, not that my phone showed
  it.
- **The larger keyboard annoyances are separate and already recorded.** Choosing a Settings section leaves many Tab
  presses before its page, and Enter does nothing in some fields. Both deserve attention as usability work, but this
  plan neither caused them nor promised to fix them.
- **Two wording flaws don't justify a follow-up.** They can be fixed when those lines are next edited.

#### What the user would still run into

- A failed switch can show two periods in a row. This is avoidable by checking how the reason ends, but it is only
  cosmetic.
- After I type a new topic without saving, "this topic" in the test result means the saved one. Saying "the saved topic"
  would fix it. A note beside **Send test** already says it uses saved settings, so few people would be misled.
- Farhelm can't confirm that the phone received the alert. This is necessary, because the server's reply doesn't say.

#### Doubts

The "this topic" wording could confuse someone changing topics, which is exactly when they would send a test. The note
beside the button makes that unlikely to last.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I type a new ntfy topic and press **Send test** before saving. Farhelm says the alert was accepted and to check that my
phone is subscribed to "this topic". I check the topic I just typed, but the test went to the saved one. Separately, I
turn confirmations back on and the save fails. I look beside the switch and want to know what happened, why, and whether
confirmations are still off. The current message tells me all three in that order. The only flaw is an occasional double
period.

#### Decision

Make two small fixes. The test result should say "the saved topic". The confirmation message should keep its words and
order, with a single period between the reason and the warning.

#### Why

- **"This topic" can send me to the wrong subscription.** Change it only in the test result. The advice beside the Topic
  field really does mean the topic being entered there.
- **The current order reads naturally.** "Could not save" answers my click, and the warning explains what that leaves
  behind. The other switches in Settings also start by saying the save failed.
- **The order hides nothing.** The message sits beside the switch and wraps in full, so even a long reason only pushes
  the warning down a line or so.
- **The punctuation fix is just as small.** Farhelm already has a helper that adds a period only when the reason lacks
  one. Reordering would rewrite approved wording to solve a problem nobody has reported.

Nothing else changes. **Send test** still uses the saved settings, and the Tab and Enter questions stay with their
separate work.

#### What the user would still run into

- An accepted test doesn't prove that the phone received the alert. This is necessary, because the ntfy server doesn't
  tell Farhelm.
- Testing a newly typed topic means saving it first. Nothing fundamental requires that. Removing it would mean letting
  **Send test** use unsaved settings. The note beside the button explains it and saving is one step, so few would be
  bothered.

#### Doubts

Putting the warning first would also be fine. If failure reasons often turned out to be very long, C's order would be
better.

#### What changed

My position is the same. C's best point is that a long reason could bury the warning. I checked how the message is
drawn, and it is shown in full beside the switch, so the warning stays readable. C is right that the product rules allow
either order, but that isn't a reason to change it.

Option: B Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I change my ntfy topic and press Send test before saving. Farhelm says the server accepted the alert and tells me to
check my subscription to “this topic.” I check the topic I just typed, even though the test went to the previously saved
one.

Separately, if I try to turn confirmations back on and that fails, I want the warning that they may still be off to be
immediately apparent.

#### Decision

Say “the saved topic” in the successful test result. Lead a failed attempt to restore confirmations with the warning
that confirmations may still be off, followed by the reason.

#### Why

The test deliberately uses saved settings and already explains that beside the button. The result should say the same
thing when read on its own. There's no need to display the topic or change what Send test sends.

Putting the confirmation warning first makes the consequence clear even when the reason is long. It also avoids joining
another sentence to an error that may already end in punctuation. Both changes are small wording and test updates.

The longer keyboard route into a Settings page and Enter behavior in fields deserve their existing separate decisions.
Automatically submitting a credential or a multi-field form is a different question from restoring focus.

#### What the user would still run into

An accepted test cannot establish whether the phone received the notification. That requires information Farhelm doesn't
have.

Testing a newly typed topic still requires saving it first. The explicit saved-settings behavior is useful because the
user can check the existing setup without committing their edits.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q6: B, final answer

#### As the user

I type a new ntfy topic and press **Send test** before saving. The result tells me to check my subscription to “this
topic,” so I check the new one even though the alert went to the old one.

Separately, I try to restore session confirmations. The save fails and I see two periods before the warning that
confirmations may still be off. The message is understandable but looks unfinished.

#### Decision

Say “the saved topic” in successful ntfy test results. Keep the confirmation warning after the failure reason and
correct the punctuation between them.

#### Why

The test result should identify which subscription to check. Leave “this topic” beside the Topic field, where it
correctly refers to the value being entered. Preserve the test destination, priority and quiet-hours guidance.

For the confirmation error, the existing `sentence_gap` helper supplies the appropriate punctuation. Use it only when
restoring confirmations fails. This preserves the approved wording and the familiar order of failure messages across
Settings.

Update the corresponding test expectations. Leave keyboard navigation and submission behavior alone.

#### What the user would still run into

A long failure reason could make the confirmation warning less prominent. Reordering would address that, but I found no
evidence of an ordinary refusal obscuring it.

Testing a new topic still requires saving first. Supporting unsaved tests would require deciding which server and
credentials to use. The extra save is a small inconvenience.

Server acceptance cannot establish phone delivery.

#### Doubts

None.

#### What changed

I retain my previous round's recommendation. C makes a reasonable case for putting the safety consequence first, but the
demonstrated problem is punctuation. The existing helper fixes it without changing the message's emphasis.

Option: B Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

Two small rough edges remain in Settings after these fixes. First, if I try to turn session confirmations back on and
the helm refuses with a message ending in a period, I see two periods in a row (".. Confirmations may still be off for
this helm."). Second, if I type a new ntfy topic without saving and click Send test, the success message tells me to
check that my phone is subscribed to "this topic," even though the test actually went to the previously saved topic.

#### Decision

Make two tiny wording corrections now: avoid doubling the period before the confirmation warning, and say "the saved
topic" in the ntfy test success message. Leave broader Settings keyboard navigation for separate work.

#### Why

Both slips were flagged by the executor and landing monitor only because the plan prescribed exact strings. Fixing the
double period in `crates/gui/farhelm-gui/src/settings/choices.rs` is a one-line reuse of Farhelm's existing
`host_text::sentence_gap` helper (already used across `transfer.rs`, `hosts.rs`, and `notices.rs`). Changing
`"this topic"` to `"the saved topic"` in `crates/gui/farhelm-gui/src/settings/ntfy.rs` (`tested_line`) is a one-word fix
plus five unit-test string updates, and prevents someone with an unsaved topic edit from subscribing their phone to the
wrong topic.

Checked the rest of PRs #7390, #7393, and #7396: departing-page refusal scrolling, host refusal reasons on
switches/pickers, search target reveals, editor focus return (beyond Q5), and the landing fixes for hidden credential
errors and cross-row clicks all hold up cleanly. Sidebar Tab stops and Enter-to-save in single-line fields are larger,
separate keyboard design decisions already tracked outside this plan.

#### What the user would still run into

- Pressing Tab after picking a sidebar section still walks through many controls before reaching the page body, and
  Enter still does nothing in some single-line Settings fields. Neither is fundamental—they need dedicated
  keyboard-interaction design—and keyboard users do notice them, though they belong to separate planned work rather than
  this plan.

#### Doubts

The double period is purely cosmetic; if the maintainer prefers zero churn for tiny copy polish, only the
`"the saved topic"` change prevents user confusion.

Option: B Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

I edit my ntfy topic without saving and click **Send test**. Farhelm reports the server accepted the alert and tells me
to check that my phone is subscribed to "this topic," which sounds like the new topic I just typed even though the test
used the saved one. Separately, if turning session confirmations back on fails with a reason that already ends in a
period, I see two periods in a row before the warning that confirmations may still be off.

#### Decision

Make two tightly scoped wording fixes now: change "this topic" to "the saved topic" in every successful ntfy test
result, and keep the failed confirmation-restore message's existing wording and order while adding a period before the
warning only when the reason needs one. Leave broader Settings keyboard work outside this plan.

#### Why

Exact scope of the changes:

- **`crates/gui/farhelm-gui/src/settings/ntfy.rs` (`tested_line` only):** replace `"this topic"` with
  `"the saved topic"` (plus its five unit-test assertions). Keep `"this topic"` in the subscription note directly under
  the Topic input, and don't change what **Send test** sends.
- **`crates/gui/farhelm-gui/src/settings/choices.rs` (`Choice::SkipSessionConfirmations` with `!sent` only):** keep
  `"Could not save: <reason>"` followed by `"Confirmations may still be off for this helm."`, joining them with
  Farhelm's existing `host_text::sentence_gap(reason)` helper. This preserves the reviewed wording and the
  `"Could not save"` lead shared with the other switches, fixes the actual punctuation defect in one line, and needs no
  test rewording beyond adding a period-ending case.
- **Out of scope:** Settings sidebar Tab stops and Enter-to-save in single-line fields remain separate keyboard work.

#### What the user would still run into

- An accepted ntfy test cannot prove the phone received the notification. Necessary, because the ntfy server doesn't
  report subscriber delivery.
- Testing a newly typed topic still requires saving first. Avoidable, and small because testing saved settings before
  committing edits is intentional and `"the saved topic"` makes it clear.

#### Doubts

None.

#### What changed

Returned to my round-1 `host_text::sentence_gap` fix and kept the existing order of the confirmation warning. Both
Members A and B make a stronger case for preserving the already-reviewed wording and `"Could not save"` lead, since
preference-save refusals are short and `sentence_gap` resolves the doubled punctuation directly with minimal churn.

Option: B Confidence: confident Limits: small
