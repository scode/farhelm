# Can Close hide a failed setting change?

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of order-configuration-transfer-results
- Commit: 95537137245ec8a82a43cd918d4ca07fcdf79efc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: disagree 2026-12-28

## The question

If a transfer and a switch both fail, which failure should I see? Are there other transfer fixes to make?

## As the user

I turn off automatic sandbox creation, export my settings and close the window. The switch can revert without my
realizing it.

## Decision

**Failed saves (confident)** Show each unseen switch or choice failure before closing Settings, even after leaving its
page. Mark the page and reveal the failed control. Keep unseen export errors independently. Two errors can take two
Close presses, a small cost.

**Other transfers (confident)** Leave import and export behavior otherwise unchanged. A failed import check still stops
a waiting Close but needn’t hold every later Close. Its result remains on the page.

## Why

A transfer error shouldn’t conceal a spending or permission choice that didn’t stick. Handling offscreen failures covers
more than the original overlap.

## Where the members differed

B and C initially wanted a narrow fix. A considered that too before all settled on one plan because failures also occur
without Close waiting. Everyone agreed the rest could stay.

## Members' answers

### Q1: A, first answer

#### As the user

I'm exporting my settings, I flip a switch, and I press Close twice because Settings hasn't gone away. The export fails,
then the switch fails to save, and Settings closes. I was told about the export but not the switch. I'd care if the
switch controlled something like creating paid sandboxes without asking. I'd probably never meet this, because saving a
switch normally takes an instant and almost never fails.

#### Decision

Plan one small follow-up: a switch that failed to save gets the same mark in the section list as a failed form, and
Settings won't close until you've seen it. Do it together with the similar problem already in the review queue.

#### Why

The transfer is only one way to reach this. Settings remembers an unseen failed form save, but it reports a failed
switch only to a Close that is already waiting. If that Close has gone or is holding another failure, the switch's
failure is lost. The queued import and Tensorlake finding loses it by another route.

Letting the later failure replace the transfer's, as the landing report suggests, fixes only this ordering. Adding
failed switches to the existing list of unseen failures should fix both. I estimate a few dozen lines plus tests and a
sentence in the written rule.

The maintainer has said that only extreme complexity justifies leaving rare silent failures, and this isn't complex.

#### What the user would still run into

With two failures, each Close shows one. Showing both at once is possible, but nobody would be bothered.

#### Doubts

It's very rare, and reopening Settings shows the switch's real position. Leaving it would also be reasonable. I read the
code but didn't reproduce it.

Option: C Confidence: unsure Limits: small

### Q1: A, final answer

#### As the user

I turn off "create sandboxes without asking", export my settings and press Close. Both fail. I read about the export and
press Close again, and Settings closes. I believe Farhelm will ask before spending my money, and it won't.

It can also happen without an export. If I move to another page before the switch's save fails, nothing on that page
tells me, and Close doesn't either.

#### Decision

Plan one small follow-up. A switch or choice that fails to save marks its page, and Settings won't close until I've seen
that page. If several things fail while Close is waiting, each later Close shows the next one.

#### Why

Settings already has a list of unseen failures that marks pages and is checked before closing, but only failed form
saves go into it. I checked how switches and immediate choices report failure. They all go through one shared step
except the Tensorlake switch, which has its own. Recording failures in those two places covers every one of them.

I'd add one thing. A waiting Close remembers only the first failure, so a failed Test, Clear or Delete can be lost
behind another failure too. Any failure that loses its place should go on the same list.

I expect a few dozen lines, plus tests for both orders, repeated Close and leaving the page early.

#### What the user would still run into

- Two failures take two presses of Close. Showing them together would need a new kind of message. It's small because
  both failing at once is rare.
- A failure counts as seen once its page is shown, even if its line is further down. Checking the exact line, as exports
  do, would avoid that. It's small because Close scrolls to the failure when it stops for one.
- A Test, Clear or Delete that fails on another page with no Close waiting still isn't marked. That's a wider change,
  and it's small because the result is there when I return to that page.

#### Doubts

I read the code but didn't reproduce any of this.

#### What changed

I moved back from a direct fix to a small follow-up. The written rule already covers a switch that fails while Close is
waiting. It doesn't cover one that fails with no Close waiting, and marking that page is new behavior the rule has to
describe. C was right about that. I also claimed last time that every unseen failure would be shown, which was too
broad, so I've listed what isn't covered.

Option: C Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I turn off the option that lets Farhelm create billed sandboxes without asking, export my configuration and close
Settings. The export fails. I read that message and close Settings again. I have no reason to suspect that my change to
the switch also failed. The next sandbox could cost me money I expected to be asked about.

#### Decision

Keep Settings open for an unsuccessful switch change even when a transfer also failed. Show me each failure I still need
to see, once, and let me close normally afterward.

#### Why

A successful save of something else tells me nothing about whether the switch changed. The combination is unusual, but
some switches govern permissions, confirmations or spending.

The current waiting close remembers only its first refusal. A later Close deliberately forgets a finished transfer
refusal, which can leave it with nothing to report. Keep the outstanding switch refusal independently, using the
existing machinery for revealing a failed control. Cover both failure orders, another save finishing successfully and
repeated Close or Escape. This is a modest change confined to Settings.

The similar queued finding about choosing an import file appears superseded. The current code withdraws the previous
close and lets the next one register again for the outstanding save.

#### What the user would still run into

Two independent failures can take two Close presses to review. Showing both together would require another presentation
for errors on different pages. Given the overlap required, that seems little inconvenience.

#### Doubts

I verified the ordering in source, without reproducing it.

Option: B Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I turn off automatic sandbox creation, move to another Settings page and export my configuration. The export fails, and
I close Settings after reading the error. I need to know if Farhelm also failed to save my change to the switch.
Otherwise I might authorize spending without realizing it.

#### Decision

Keep every failed switch change visible until I have had a chance to see its error or supersede the change. Preserve
unseen export failures independently. A failed import check should still stop the Close waiting on it. Schedule one
focused follow-up.

#### Why

The existing list of unseen form failures is a good starting point, but adding switches to it alone is insufficient.

The Tensorlake switch reports through a separate completion path that currently reaches the dialog only when Close is
waiting. Also, drawing a page currently clears every unseen refusal associated with it. Two switches on that page could
fail separately, with one error below the fold.

Record failures per control, including when no Close is waiting. Retire each when its error comes into view or becomes
obsolete. Reuse the existing section marks, scrolling and export visibility checks. Test multiple failures, both
completion orders, repeated Close and successful retries.

This extends the current product rule beyond waiting closes, which warrants a small follow-up.

#### What the user would still run into

Failures on different pages can require multiple Close presses. A combined error display could avoid that, but
simultaneous failures are unusual.

#### Doubts

None.

#### What changed

A convinced me the older queued issue needn't determine scheduling. I still favor C because the shared approach needs
additional handling for independently reported and offscreen failures.

Option: C Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I flip a switch in Settings, start a configuration export or import check, and also have another save running when I
press Close. Settings waits for them to finish. Both the transfer and the switch fail. I press Close again while the
last save is still running; when that save succeeds, Settings closes without telling me the switch failed. Even without
a third save, if a transfer and a switch both fail while Close waits, Settings shows the transfer error and lets my next
Close leave without mentioning the switch. I walk away thinking the setting changed when it reverted.

#### Decision

Fix this now so a failed transfer never hides a switch or other setting failure while Settings waits to close, even if I
press Close a second time.

#### Why

Silently dropping a failed setting save violates the principle against silent failures, especially when the switch
controls something like updates or sandbox confirmations. Although the overlap is rare, the fix is tiny and the expected
behavior is already settled (`R-NR1D5`). In `crates/gui/farhelm-gui/src/settings/editing.rs`, `PendingClose::refuse`
keeps only the first refusal and ignores later ones, while `wait_to_close` clears a `Section::Transfer` refusal on a
second Close. Letting any non-transfer refusal replace a `Section::Transfer` refusal in `PendingClose::refuse` (or
storing transfer and non-transfer refusals separately so a second Close clears only the transfer slot) fixes both the
three-operation and two-operation overlaps in a few lines plus a unit test, while unseen export failures keep their own
independent guard.

#### What the user would still run into

- If a form save fails first and a switch save on another page fails second during one waiting close (with no transfer
  involved), Settings still keeps only the first refusal, so after handling the form a later Close can miss the switch
  failure. Removing that would mean recording unseen switch refusals like clean form refusals (`R-NS0X3`), which is
  avoidable, rare and small.
- If an import file check and a switch both fail during one close, Settings opens on the switch's page rather than
  jumping to the failed file check. Avoidable by queuing both refusals; small.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I turn off automatic sandbox creation in Settings, switch to Export & import or start an export, and press Close. Both
fail. Even if I press Close a second time while another save succeeds—or if I left the switch's page before its save
failed with no Close waiting yet—Settings can close without telling me the switch reverted. I walk away thinking a
spending or permission setting changed when it didn't.

#### Decision

Show every unseen failed switch or choice save before Settings closes—marking its section and revealing the failed
control, one failure per Close, alongside any unseen failed export—and schedule this as one small follow-up plan across
Settings.

#### Why

All three members now agree on the shared approach: put unseen switch/choice failures into Settings' existing
`unseen_refusals` list (which already stores `CloseRefusal::switch`, marks the section, and stops Close one failure at a
time) and stop `PendingClose` from losing them behind a `Section::Transfer` refusal.

Does that cover every unseen switch failure? Almost automatically—with two concrete details to wire. First,
`SettingsDialog::switch_settled` (`settings.rs`) covers switches, theme, link-click, voice device, and workspace trust,
but `TensorlakeSection::toggle` (`settings/tensorlake.rs`) lives in a child view and currently notifies `SettingsDialog`
only through a waiting close's `save_receipt`; it needs to report refusals even when no close is waiting. Second, a
failure should clear when the user sees that page or supersedes/successfully retries the switch, and must not be dropped
if its page was shown only briefly before `PendingClose` switched to another refusal.

That scope makes this Option C rather than Member A's Option B: it extends `R-NS0X3` in
`CONTRACT/settings-and-preferences.md` (which today covers only clean form refusals and unseen exports) to switches and
non-closing page switches across both `SettingsDialog` and `TensorlakeSection`, plus removing the already-superseded
`review_feedback_queue/trailing-import-close-switch-refusal.md`.

#### What the user would still run into

- Two failures on different pages take two Close presses to review. Showing multiple pages' failures at once would need
  new UI; small given how rarely failures overlap.

#### Doubts

None.

#### What changed

Held Option C after verifying `TensorlakeSection` lacks a non-closing refusal path to `SettingsDialog` and that covering
all unseen switch failures extends `R-NS0X3`. Member A's Option B assumes behavior is already settled, which holds only
for the narrow waiting-close overlap, not for off-page switch failures generally.

Option: C Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I open the file picker, cancel, and my last import result is still there. I close Settings during an export, it fails,
and Settings stays open to show me. That's what I'd want.

One oddity remains. A file check fails while I'm on another page and something else is still saving. If I press Close
again, Settings can close without showing me that failure. I'd notice that nothing had been imported and try again.

#### Decision

Nothing more is needed beyond the first question.

#### Why

The plan asked that a file check that had already failed shouldn't block a later Close. A failed check changes nothing,
and I never reached the question that confirms an import. A failed export is different, because I might believe I have a
backup. That one still holds Settings open until I've seen it.

The report's other leftovers are three code style warnings that no user can notice.

#### What the user would still run into

- The file-check failure above can go unseen. Nothing fundamental requires that. Removing it would mean treating it like
  a failed export, which reverses what the plan asked for. It needs a failed check, another save still running and a
  second Close, and it costs one retry.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I check a configuration file, get an error, then open the picker to look for another copy. I cancel because I want to
reread the original error. It should still be there. If I have already finished checking a file and moved on, I expect
Close to work.

#### Decision

Keep the landed behavior apart from the failed switch save in Q1. Preserve the distinction between checking a file and
exporting a configuration.

#### Why

Cancelling the picker gives Farhelm no new result to show. A genuine picker error or a new file check does.

A failed export matters after leaving the page because I may be counting on having a backup. A failed inspection has
made no changes and cannot proceed to replacement without my separate confirmation. The settled request explicitly
allows a later Close to proceed after a finished inspection.

The current implementation records the result before resuming a waiting close and independently protects unseen export
failures. The related older issue about a withdrawn close retaining the switch's outstanding save has already been
addressed in the current checkout. I found no additional product problem in the report that warrants another change.

#### What the user would still run into

If I leave the import page while a check runs and close Settings after it fails, I can miss the reason. Removing that
limit would require treating unseen inspection failures like unseen exports. Someone trying to import would ordinarily
stay for the confirmation, and someone who moved on can repeat the check without undoing anything.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I open the file picker to import a configuration, cancel it, and the previous import result is still right there until I
actually pick another file to check. If I press Close while an export or file check is running and it fails, Settings
stays open and shows the failed card instead of closing past it. Once I've seen a finished file-check failure, pressing
Close again lets me leave, while an export failure I haven't seen still holds Settings open until I view it.

#### Decision

Leave the rest of this change as landed, beyond the Q1 fix.

#### Why

Cancelling a second file selection preserves the previous import result until inspection starts
(`settings/transfer.rs`), and moving completion onto `LineEvent::Settled` while `Phase::Settling` holds the close
prevents an operations notification from racing ahead of the refusal. The landing report noted an older queued item
(`review_feedback_queue/trailing-import-close-switch-refusal.md`) about a second Close skipping an already-armed
Tensorlake switch receipt after a file choice withdraws the first Close; checking current `main` shows
`SaveReceipt::close_armed` (`settings/editing.rs`) already checks `press.get().mark().is_some()`, which returns `false`
once `take_back_close` sets `ClosePress::Withdrawn`, so that bug is already fixed on `main` (only stale queue cleanup
remains). The three pre-existing Clippy warnings are unrelated lint debt, and automated in-process tests cover the
behavior without needing a manual pass.

#### What the user would still run into

- A finished import file-check failure on Export & import does not hold a later Close open if I switched away to another
  Settings page before closing again; only unseen export failures keep that guard. Nothing fundamental requires
  this—import failures could carry the same unseen-failure guard—but it is small because the user initiated the check on
  that card and can still read it there.

#### Doubts

None.

Option: A Confidence: confident Limits: small

## Maintainer review

This is an example where I would have liked the council to simply step back and say: "This entire situation is because
of unneeded complexity, and the entire operation of importing and exporting settings should simply be modal (so that all
of these complexities around concurrent changes simply go away to begin with)."
