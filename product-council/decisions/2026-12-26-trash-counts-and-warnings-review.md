# Follow-ups after Checkout Trash counts, warnings, and focus fixes

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of trash-counts-and-warnings
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent updates fixed several problems in Checkout Trash: while one host removes a large trashed folder, Delete and Retry
buttons on other hosts stay usable and keyboard focus stays put during rechecks; Trash hover help leads with failed
deletions, names every host freeing space, and says when hosts are still being checked; "Delete all" skips checkouts
already being removed; and warnings about unconfirmed deletions clear once a newer list from the host no longer includes
those checkouts. Five follow-up questions came up afterward:

1. **Unconfirmed delete warning can clear too early after a mid-delete disconnect:** When a delete request loses its
   connection before answering, Checkout Trash warns that it could not confirm the deletion and now clears that warning
   once a newer list from the host no longer includes those checkouts. However, if the host happens to build its Trash
   list at the exact moment it starts removing a trashed folder, that list can leave out the checkout while the folder
   is still being removed on disk — clearing the warning early and risking a missed failure until you reopen Trash.
   Should Farhelm accept this narrow timing overlap as a documented quirk, leave both behavior and documentation as they
   are, or fix the host so a Trash list built right as removal starts still reports that checkout as being removed?
2. **Scrolling dialog text keeps keyboard focus until you move away, across every dialog:** When a dialog's scrollable
   text area initially has no buttons inside it, keyboard users can Tab into that text area to scroll it. While stopping
   Checkout Trash rechecks from pulling keyboard focus out of that text area onto a Delete button, Farhelm made that
   behavior apply to every dialog: once your keyboard focus is on a scrollable text area, focus stays there even if a
   button later appears inside it, until you move focus away. Should Farhelm keep this behavior across all dialogs, or
   limit it to Checkout Trash so other dialogs still move focus automatically when buttons appear?
3. **Checkout Trash re-sorts parent folder paths every time the dialog updates on screen:** This has no visible effect
   for ordinary Trash sizes. While Checkout Trash is open, Farhelm collects and re-sorts the list of parent folders
   holding trashed checkouts twice every time the dialog redraws on screen. Nobody has seen slowness with normal Trash
   sizes, though it could add unnecessary work if thousands of deleted checkouts are listed. Should Farhelm leave this
   alone unless slowness is actually observed, or store the sorted folder list once each time a host sends its Trash
   list?
4. **Six smaller Checkout Trash issues remain unfixed:** Six follow-on Checkout Trash issues remain open:
   - After a checkout finishes deleting, keyboard focus moves to the closest button (such as "Delete all") instead of
     staying near the next checkout.
   - Host totals flash "Measuring" (and the dialog total turns "partial") during rechecks while re-measuring folder
     sizes.
   - A focused Delete or Retry button that is temporarily waiting for an active check or removal still looks ready
     without explaining why pressing it does nothing.
   - Opening Checkout Trash before hosts answer shows "0 checkouts".
   - An unconfirmed-delete warning says "Rechecking Trash" even when no check is running, leaves out the folder name,
     and can leave an earlier failed-deletion message shown under a resolved notification in Notifications.
   - Trash hover help says "Some checkouts could not be deleted" even when a delete answer simply never arrived.

   Should Farhelm leave all six for later work, schedule follow-up work now for the highest-impact items (and leave any
   remainder for later), or drop them?
5. **Anything else needed after these Checkout Trash updates:** Beyond items 1 through 4, does anything else in these
   updates need a fix, follow-up, or decision?

## As the user

1. I delete a large trashed checkout to free disk space on a remote host, and my connection drops before the host
   answers. When the connection comes back, Checkout Trash warns that it could not confirm the deletion — and then both
   the warning and the checkout disappear even though the host has only just started removing the folder on disk. I
   assume the space is free, and if the removal fails quickly afterward, Farhelm can stop checking the host so I do not
   hear about the failure until I happen to reopen Trash.
2. I open a dialog whose scrollable body has no buttons yet — such as Checkout Trash while a host is still checking, or
   a dialog showing a long notice — and Tab into the text area so I can scroll with Space or arrow keys. While I am
   paging through, a button appears inside the dialog. I expect my next Space press to keep scrolling rather than
   suddenly pressing that button (which in Trash could permanently delete a checkout without asking). When I want the
   new button, I press Tab to move to it.
3. I open Checkout Trash to review or delete a handful of old checkouts, or maybe a few dozen. Scrolling, hovering, and
   deleting feel instant; I have no way to tell that Farhelm re-sorts parent folder paths while updating the dialog on
   screen.
4. I am clearing old checkouts one by one with the keyboard because some still hold work I want to keep. After one
   finishes deleting, my focus jumps to "Delete all" for that host; pressing Enter again opens a confirmation dialog
   with "Delete permanently" already selected, so a repeated Enter can wipe every trashed checkout on that host instead
   of moving through the list. At other times I open Trash looking for a deleted session's folder and see "0 checkouts"
   while hosts are still answering, watch host totals flash "Measuring" and the dialog total flicker to "partial" during
   a removal, press a focused waiting button that looks ready yet ignores me without saying why, or see contradictory
   messages after an unconfirmed delete — hover help claiming checkouts "could not be deleted", a dialog warning saying
   "Rechecking Trash" with no folder named even when no check is running, and an earlier failed-deletion message
   lingering in red under a resolved notification in Notifications.
5. I click "Delete all" in Checkout Trash and confirm, which closes the dialog while the host removes the folders in the
   background. While the Trash button shows that space is being freed, I hover over it to check progress. Farhelm tells
   me it is freeing space — and then invites me to click to permanently delete the checkouts. If I open Trash wondering
   whether my first request worked, every checkout is already being removed and no delete button is available.
   Separately, the session-list documentation page does not yet spell out that "Delete all" skips checkouts already
   being removed, though the button's hover help and confirmation dialog already make that clear in the app.

## Decision

1. **Unconfirmed delete warning can clear too early after a mid-delete disconnect — confident:** Fix the timing overlap
   on the host so that when a host builds its Trash list just as removal starts, it still reports the checkout as being
   removed instead of leaving it out — preventing the warning from clearing early and preventing missed removal
   failures. Accepting the quirk as documented behavior (or leaving both behavior and documentation untouched) was
   turned down because omitting an actively removing checkout can stop Trash from checking back and hide a quick removal
   failure until you reopen Trash, while fixing this on the host is small enough that documenting the gap is not worth
   it.
   - _Limits:_ While a host is disconnected, Farhelm cannot confirm whether removal finished until the host answers
     again (necessary). A remote host running older software can still omit a checkout during that brief moment until
     the host is updated (necessary, because Farhelm cannot change software already running on an un-updated host).
2. **Scrolling dialog text keeps keyboard focus until you move away, across every dialog — confident:** Keep this
   behavior across all dialogs as it works today: once keyboard focus is on a dialog's scrollable text area, focus stays
   there even if a button later appears inside the dialog, until you move focus away. Limiting it to Checkout Trash
   alone was turned down because moving focus mid-scroll can turn a Space press into an unintended button press in any
   dialog where buttons appear while the dialog is already open, and giving different dialogs different keyboard rules
   would make scrolling unpredictable.
   - _Limits:_ If you Tab into a dialog's scrollable text area while waiting for a button to appear, you need one Tab
     press to reach the new button instead of having focus jump there automatically (avoidable by moving focus
     automatically when a button appears, which was turned down because Farhelm cannot tell whether your next keystroke
     is meant for scrolling or for the button; small because one Tab press is minor compared to pressing a button by
     mistake).
3. **Checkout Trash re-sorts parent folder paths every time the dialog updates on screen — confident:** Leave the
   repeated parent folder sorting as is unless slowness is actually observed. Storing the sorted folder list ahead of
   time was turned down because ordinary Trash collections are small and checkouts on one host usually share one or two
   parent folders, so sorting is imperceptible while storing an extra list adds more state to keep up to date — and if
   thousands of checkouts ever make Trash feel slow, other work done while drawing the dialog would matter far more than
   folder sorting and should be measured first.
   - _Limits:_ With thousands of deleted checkouts on one host, Trash does unnecessary sorting work each time it updates
     on screen on top of drawing all those rows (avoidable by storing the sorted folder list and drawing only visible
     rows; small because typical users do not accumulate thousands of deleted checkouts in Trash and nobody has seen
     slowness).
4. **Six smaller Checkout Trash issues remain unfixed — confident:** Schedule one small Checkout Trash follow-up now
   covering:
   - keeping keyboard focus safely near the next checkout after a checkout finishes deleting, landing on a
     non-destructive spot so Tab reaches the next checkout without ever landing on "Delete all" or directly on an
     unguarded immediate-Delete button;
   - distinguishing an unanswered first check from an empty Trash instead of showing "0 checkouts" while hosts are still
     answering;
   - preserving previously measured host and dialog totals during rechecks instead of flashing "Measuring" and
     "partial";
   - explaining why a focused waiting button ignores presses;
   - fixing unconfirmed-delete wording across the dialog and Trash hover help so Farhelm distinguishes missing answers
     from real failures, names the affected folder or batch, and says "Rechecking Trash" only while a check is actually
     running.

   Leaving all six for later work was turned down because keyboard focus landing on "Delete all" risks wiping trashed
   work (its confirmation opens with "Delete permanently" selected), the misleading messages contradict one another
   across different places in the app, and fixing them together keeps closely related Trash work in one small update.
   Dropping them was turned down because these are real user-facing bugs. Focusing the next checkout's Delete button
   directly was turned down because individual Delete acts immediately without asking, so a repeated Enter could
   permanently delete the wrong checkout. Skipping folder-size measurement during rechecks was also left out unless
   slowness is actually observed. Two of the three members also include clearing an earlier failed-deletion message
   shown under a resolved notification in Notifications as part of this follow-up, while the third leaves that minor
   detail for later.
   - _Limits:_ Deleting checkouts one by one with the keyboard takes one extra Tab press per checkout to reach the next
     Delete button (avoidable by focusing the next Delete button directly, which was rejected to prevent accidental
     immediate deletion; small because safety outweighs one extra Tab, and "Delete all" exists when clearing
     everything). Rechecks while Trash is open still re-measure folder sizes so sizes stay current (avoidable by
     skipping re-measurement during rechecks; small because no slowness has been observed). If the Notifications
     failed-deletion detail is left for later rather than included, a resolved notification can still show an earlier
     failure message underneath (avoidable with a small fix; small because it requires an earlier failure followed by a
     resolution).
5. **Anything else needed after these Checkout Trash updates — tentative:** Recommendation (two of three members): fold
   one small hover-help wording fix into the item 4 follow-up so that when every remaining checkout in Trash is already
   being removed (leaving nothing left to delete), the Trash button's hover help invites you to review progress without
   offering permanent deletion. Leaving that sentence unchanged was turned down by the majority because confirming
   "Delete all" closes the dialog while removal runs, so hovering the Trash button right afterward routinely offers a
   deletion that is unavailable inside — and item 4 already updates that same hover help. All three members agree that
   updating the session-list documentation page to mention that "Delete all" skips checkouts already being removed
   should wait for the next regular documentation update rather than getting a separate change now, because the in-app
   hover help and confirmation dialog already make that clear.
   - _Limits:_ Until the next regular documentation update, the session-list documentation page does not explicitly
     state that "Delete all" skips checkouts already being removed (avoidable by editing the page now; small because the
     in-app hover help and confirmation dialog already explain it). If the recommended hover-help wording fix is
     declined, hovering the Trash button while every remaining checkout is already being removed continues to invite you
     to permanently delete them even though no deletion is available (avoidable by checking whether any checkout can
     still be deleted; small in the dissenting member's view because the hover help opens by saying Trash is being
     emptied, though worth fixing to the majority because it is a tiny wording adjustment alongside item 4).

## Why

1. **Host-side listing race:** Omitting a checkout whose removal just started does more than clear the unconfirmed
   delete warning a moment early. In `crates/farhelm-supervisor/src/service/trash_remover.rs`, `annotate` attaches
   failure state only to entries already present in `listing.checkouts`; if the removal fails quickly and the worker
   becomes idle before the listing finishes, `listing.removing` also comes back false, so the app stops polling and
   hides the failure until the user reopens Trash. In `crates/farhelm-supervisor/src/checkout_trash.rs`, `list` reads
   the database snapshot before calling `open_archive`. If `retire_archive` journals `.rm:` and renames the folder in
   between, `open_archive` returns `Ok(None)` and `working_copies::forget_retired_at` deletes zero rows because the
   destination changed, yet `list` still drops the entry. Having `forget_retired_at` report when zero rows were deleted
   and re-reading that single row under the same database lock emits the checkout as removing with no extra lock
   contention — fixing the root cause cleanly instead of recording a supervisor race as a GUI gap in `R-77RVK`.
2. **App-wide dialog scroll-stop focus:** Pulling keyboard focus off a scrollable text area when controls appear
   asynchronously violates user expectations in any dialog (such as Trash, announcements, Feedback, or launcher
   notices), because a user reaches that scroll stop only by deliberately Tabbing or clicking into it; dialogs still
   open with focus on their own initial control. Keeping one uniform rule in `DialogFrame` (`R-KNSJK`, consistent with
   `R-1AA63`) is simpler than adding a Trash-only exception, and the scroll stop cleanly disappears as soon as the user
   Tabs out to the new control.
3. **Per-redraw parent folder sorting:** Most trashed checkouts on a host share one or two parent folders, so collecting
   and sorting distinct parent paths in `HostTrash::listing` (`folders` in
   `crates/gui/farhelm-gui/src/trash/listing.rs`, called twice per redraw in
   `crates/gui/farhelm-gui/src/trash/dialog.rs`) takes negligible time for ordinary Trash sizes (well below the
   10,000-item scale noted in `R-WN4TF`). Caching derived folder lists would add invalidation coupling around in-place
   mutations (`accepted_cleanup` via `Rc::make_mut`), and if Trash ever grows to thousands of checkouts, unvirtualized
   row rendering, layout hashing, and per-row `selection_size` ID sets would dominate far more than folder sorting.
4. **Scheduling one small Trash follow-up now:** Keyboard focus jumping to "Delete all" after an individual removal can
   cause real data loss because the confirmation dialog opens with "Delete permanently" selected, while landing directly
   on the next checkout's immediate-Delete button would be even riskier; keeping position on a harmless element near the
   next checkout protects users with one extra Tab. The remaining items are direct untruths or silent waiting controls
   (the bright-red waiting button look came from switching focused unavailable buttons from `disabled` to `busy` without
   busy styling on `Tier::DangerOutline`), contradict the maintainer's 2026-12-24 rulings on truthful messages, and live
   in the same few files (`trash/listing.rs`, `trash/dialog.rs`, `rail_notices.rs`). Because `review_feedback_queue/`
   holds 1,367 open findings, leaving these tightly coupled follow-ons there risks stalling them indefinitely, whereas
   bundling them into one small follow-up retires their queue entries cleanly without duplicating tracking.
5. **Trash hover-help wording when all checkouts are removing (and docs page):** `Snapshot::help` in
   `crates/gui/farhelm-gui/src/trash/listing.rs` still checks raw `count == 0` rather than whether any reachable host
   has an eligible (non-removing or unchecked) checkout, even though "Delete all" now skips active removals and becomes
   unavailable when nothing else remains. Confirming "Delete all" closes the dialog while removal runs, so hovering the
   Trash button hits this contradiction routinely, and using the same eligibility check in `Snapshot::help` alongside Q4
   costs only a few lines. The dissenting member views the opening "emptying the trash" sentence as enough context and
   considers another text branch unnecessary. On the session-list docs page
   (`website/src/content/docs/docs/using/session-list.mdx`), all three members agree routine docs refreshes already read
   `R-ADFJ2` and the changelog fragment (`releasing/changelog.d/trash-delete-all-skips-removing.md`), and the unrelated
   intermittent supervisor test failure noted at landing is already recorded in `FLAKES.md` and `TODO.md`.

## Where the members differed

- **Q2 and Q3:** All three members agreed unanimously and confidently on Option A from round 1, with no debate needed.
- **Q1:** In round 1, Members B and C chose Option C (confident) to fix the host-side listing race, while Member A chose
  Option A (confident) to accept the race and document it in `R-77RVK` (noting C was simple enough to be defensible). In
  round 2, Member A moved from A to C (confident) after weighing Member B's finding that omitting the entry can end
  Trash polling before a quick removal failure surfaces, reaching unanimous confidence on Option C. (Members noted a
  minor detail difference on whether passive single-helm refreshes hit this race — Members A and B noted that one helm
  serializes listings after its own deletes so it takes a dropped connection or a second helm, while Member C thought
  passive refreshes could overlap too — without affecting their unanimous agreement on C.) The best argument against the
  decision is that the disconnect-plus-rename timing overlap is rare and a host-side fix needs a timing test and an
  updated host binary.
- **Q4:** In round 1, the three members split on scope and venue: Member A chose Option B (confident) for keyboard focus
  (landing on a harmless element near the next checkout) plus the false/flashing wording items, leaving the waiting
  button and the old refusal under a resolved notification in the queue; Member B chose Option B (confident, with
  `Limits: avoidable`) for items 2–6 while leaving item 1 (keyboard focus) in high-priority keyboard triage to avoid
  landing directly on an immediate Delete button; and Member C chose Option A (confident) to leave all six in
  `review_feedback_queue/` to avoid duplicate tracking and piecemeal splits. In round 2, all three converged confidently
  on Option B to schedule one small Trash follow-up now: Member B adopted Member A's harmless focus destination so item
  1 joins the follow-up safely, Member A added the waiting-button explanation and the Notifications refusal sub-item,
  and Member C moved from A to B after verifying the queue holds 1,367 open findings and agreeing that retiring the
  related entries together avoids splitting tightly coupled work. One small scope difference remains inside the
  unanimous Option B vote (which the script recorded simply as `A=B B=B C=B`): Members A and C include clearing an old
  refusal under a resolved notification in Notifications in this follow-up, while Member B leaves that minor sub-item in
  ordinary triage/review. The best argument against the decision is that all six issues are already tracked in
  `review_feedback_queue/`, so pulling them out here departs from leaving queued findings to ordinary triage.
- **Q5:** In round 1, Members A and C chose Option A (confident) while Member B chose Option B (confident), spotting
  that Trash hover help still invites permanent deletion when every remaining checkout is already being removed. In
  round 2, Member C verified `Snapshot::help` and moved from A to B (confident), while Member A held Option A
  (confident), leaving a 2-1 tentative recommendation for Option B. The best argument against the recommendation (Member
  A's view) is that the hover help opens by saying Trash is being emptied and naming the host freeing space, so the
  closing invitation reads as a general description of Trash rather than a sign that the deletion failed, and another
  branch adds a tiny bit of text to maintain (though Member A acknowledged Q4 already edits the same help text). All
  three agreed that the session-list docs page waits for the routine docs refresh.

## Members' answers

### Q1: A, first answer

#### As the user

I empty Trash on a remote host and my connection drops at that moment. When it returns, Trash says it couldn't confirm
the deletion. In a rare case the warning goes while the folder is still being removed. I asked for that folder to be
deleted, and it is being deleted. I wouldn't notice, and I'd lose nothing.

#### Decision

Leave the behavior alone, and add one sentence to the written rule saying the warning can clear early in this case.

#### Why

It takes two unlikely things at once. The connection must drop and return during the delete, and the new listing must
catch the instant a folder is moved aside. Normally Farhelm makes listings wait for a running delete, so an ordinary
slow delete doesn't cause this.

The result is harmless, because the deletion goes on. The host-side fix is small, but it still needs a timing test and a
host update. The rule now says the warning stays until the folder is gone, so one honest sentence is worth adding.

#### What the user would still run into

- The warning can go early, and the checkout can be missing from the list. The brief calls this momentary. From the
  code, it can last until Trash is next read, for example by opening it. A failed removal would also show up only then.
  Nothing fundamental requires this: the host could look again when a record changes mid-listing. A typical user won't
  meet it.

#### Doubts

The fix is simple enough that C is defensible. I read the code and did not reproduce the race.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I delete a large checkout to free space on a remote host, and my connection drops. When it returns, the warning goes and
the checkout is missing from the list, so I assume the space is free. If the removal then fails, I might not hear about
it until I next open Trash.

#### Decision

Fix the host's listing, so that a checkout whose removal is just starting is shown as being removed and never left out.

#### Why

Trash should not suggest that something is gone when the host knows it is not. The cause is one stale lookup. The host
already notices that the record changed and keeps it, but still leaves the checkout out of its answer. Reading that
record again closes the gap without new states or waiting.

That is hardly more work than writing down an exception, and a known exception would have to be explained to every later
reader.

#### What the user would still run into

- A host that hasn't updated yet can still show the gap. This is necessary, because Farhelm can't change code that is
  already running there.

#### Doubts

The case is still very rare. If the fix turned out to need more than rereading one record, I'd go back to accepting it.

#### What changed

I move from A to C. B's strongest point is that the gap can end Trash's rechecks, so a failed removal goes unreported
until Trash is read again. I had seen that the checkout could stay missing, but I gave it too little weight. I had also
called the fix simple, which removes the main reason to accept the gap.

I don't accept C's claim that ordinary refreshes hit this. One Farhelm makes its listings wait for its own running
delete, so it takes a dropped connection or a second computer managing the same host. I also found no sign that shared
cleanup notices resolve early, because a checkout being retried is always listed.

Option: C Confidence: confident Limits: necessary

### Q1: B, first answer

#### As the user

I delete a large checkout to make room on a remote host. The connection drops, Farhelm warns me that it couldn't confirm
the deletion, then the warning and checkout disappear. I'd assume the space was available. If deletion actually failed,
I'd want to know without having to reopen Trash to find out.

#### Decision

Fix the host's listing so a checkout being removed stays visible until removal succeeds or Farhelm can show why it
failed.

#### Why

The brief understates the consequences. The warning goes away permanently when the checkout disappears from a listing.
More importantly, the next check isn't guaranteed.

The host can read the old folder name, miss the folder after its rename, and omit the checkout. Its removal worker only
adds failure information to entries already in that listing. If the worker fails and becomes idle before the listing is
finished, the answer can also say nothing is being removed. The app then stops polling. A later opening of Trash would
reveal the failure.

The host still has the checkout's record. Rechecking that record when the old folder is missing should close this gap
without holding up ordinary listings or deletions. This differs from the previously accepted case where the host
genuinely discarded the record.

#### What the user would still run into

A disconnected host cannot tell Farhelm whether removal finished. The uncertainty must remain until a trustworthy answer
arrives.

#### Doubts

The timing requires a disconnect and a particularly unlucky overlap. That argues for a small, targeted fix. The
possibility of missing a failure makes it worthwhile.

Option: C Confidence: confident Limits: necessary

### Q1: B, final answer

#### As the user

I delete a large checkout to make room on a remote host. The connection drops, Farhelm warns me that it couldn't confirm
the deletion, then the warning and checkout disappear. I'd assume the space was available. If deletion failed, I'd want
to know without having to reopen Trash to find out.

#### Decision

Fix the host's listing so a checkout being removed stays visible until removal succeeds or Farhelm can show why it
failed.

#### Why

The important consequence is that Farhelm can miss a failure until something else causes another check.

The host can read the old folder name, miss the folder after its rename, and omit the checkout. The removal worker adds
failure information only to entries already in the listing. If it fails and becomes idle before the listing is finished,
the answer can also say nothing is being removed. The app then stops polling.

The host retains the checkout's record. When pruning the apparently missing folder changes no record, rereading that one
record can recover its new location and removal status. This also protects other consumers of the listing.

#### What the user would still run into

A disconnected host cannot report whether removal finished. A host running the earlier software can still omit the
checkout until updated.

#### Doubts

None.

#### What changed

A is right that ordinary requests through one helm are serialized and the disconnect timing is unusual. But a
potentially missed failure makes the consequences more significant than an early warning disappearing. C's explanation
of the conditional database deletion strengthens the case for a narrow fix.

Option: C Confidence: confident Limits: necessary

### Q1: C, first answer

#### As the user

I'm in Checkout Trash deleting a large folder on a remote host, and the connection drops before the host answers. Trash
shows a warning that it couldn't confirm the deletion. When the connection comes back and Trash refreshes, the folder
briefly disappears and the warning vanishes as if everything were already finished, even though the host has only just
started removing the folder on disk. If removal fails later, the checkout reappears with the error; if it succeeds, it
finishes a moment later. Even without a disconnect, refreshing Trash right as a deletion starts can make that checkout
briefly vanish instead of showing as removing.

#### Decision

Plan a small follow-up to fix the host-side listing race so a Trash listing built while a deletion starts still reports
the checkout as being removed instead of omitting it.

#### Why

A user looking at Trash while a deletion runs expects to see that removal in progress until the files are actually
gone—not watch the item vanish and clear warnings prematurely. Fixing this on the host also fixes the same momentary
omission when a passive refresh overlaps deletion without any disconnect, and prevents shared cleanup notices from
resolving early on that listing.

The fix is very small and adds no lock contention. In `crates/farhelm-supervisor/src/checkout_trash.rs`, `list` reads
the database snapshot before opening archives; if `retire_archive` journals `.rm:` and renames the folder in between,
`open_archive` returns `Ok(None)` and `working_copies::forget_retired_at` safely deletes zero rows because the
destination changed, yet `list` drops the entry anyway. Having `forget_retired_at` report when zero rows were deleted
and re-reading that single row under the same database lock lets `list` emit it as removing (or omit it only if removal
truly finished). This plugs the root cause directly instead of documenting a supervisor race as a GUI gap in `R-77RVK`.

#### What the user would still run into

A remote host running an older supervisor that hasn't updated yet can still show this brief omission until updated. That
is necessary: Farhelm cannot change code already running on an un-updated host.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q1: C, final answer

#### As the user

I'm in Checkout Trash deleting a large folder on a remote host, and the connection drops before the host answers. Trash
shows a warning that it couldn't confirm the deletion. When the connection comes back and Trash refreshes, the folder
disappears and the warning vanishes as if everything finished, even though the host only just started removing the
folder on disk. Worse, if that removal fails quickly, Farhelm can stop checking the host altogether, leaving the failure
hidden until I think to reopen Trash myself.

#### Decision

Plan a small follow-up to fix the host-side listing race so a Trash listing built while a deletion starts still reports
the checkout as being removed instead of omitting it.

#### Why

Member B confirmed a worse consequence than a brief flicker: in
`crates/farhelm-supervisor/src/service/trash_remover.rs`, `annotate` only attaches failure state to entries already
present in `listing.checkouts`. If `checkout_trash::list` omits a checkout mid-rename and background removal fails
quickly, `listing.removing` also comes back false, so the app drops the unconfirmed warning and stops polling—hiding the
failure until Trash is reopened. Even without a disconnect, a passive refresh overlapping deletion can make a checkout
vanish or resolve shared cleanup notices early.

Member A notes the overlap is rare because the helm normally orders listings after deletes, and a host fix requires a
timing test and host update. Even so, the fix is tiny and adds no lock contention: have
`working_copies::forget_retired_at` report when zero rows were deleted and re-read that single row under the same
database lock so `list` emits it as removing. Fixing the root cause in the supervisor beats documenting a host race as a
GUI gap in `R-77RVK`.

#### What the user would still run into

A disconnected host cannot confirm completion until reachable again, and a remote host running an un-updated supervisor
keeps the old omission until updated. Both are necessary.

#### Doubts

None.

#### What changed

Held C. Member B's finding that omitting the entry can also end polling before a quick failure surfaces strengthens the
case for fixing the host, and Member A's rarity and testing-cost argument does not outweigh how small and clean the
root-cause fix is.

Option: C Confidence: confident Limits: necessary

### Q2: A, first answer

#### As the user

I'm paging through a dialog with the keyboard when a button becomes available in it. I expect to keep scrolling. If
focus jumped to that button, my next Space would press it. In Trash that could permanently delete a checkout without
asking.

#### Decision

Keep it in every dialog. Focus stays on the text I'm scrolling until I move it.

#### Why

Only the user should move focus, and that is as true in an announcement or a host removal dialog as in Trash. Limiting
it to Trash would make the same keys behave differently between dialogs, for a reason nobody could guess. It would also
leave the hazard for the next dialog whose buttons appear late.

The change sits in the one shared dialog component and has a test for the general case. Narrowing it would add a special
case and make things worse.

#### What the user would still run into

- When a button appears, I press Tab to reach it. This is necessary: Farhelm can't know whether my next key is meant for
  scrolling or for the button.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

### Q2: B, first answer

#### As the user

I'm paging through a long dialog with Space while Farhelm finishes loading something. A button appears. I expect the
next Space to keep scrolling. I'd be startled if it pressed the button, and furious if that permanently deleted a
folder.

I'd expect the same behavior when reading an announcement or reviewing a list of affected sessions.

#### Decision

Keep the behavior across dialogs. When I'm scrolling text with the keyboard, let me decide when to move to a newly
available control.

#### Why

A button becoming available tells Farhelm nothing about whether I've finished reading. Moving focus assumes I have, and
gives a key I'm already using a different meaning.

The shared dialog behavior is quite narrow. It preserves focus only when the scrolling region already has it. It doesn't
change which button initially gets focus when a dialog opens. The shared component test also checks that Tab reaches a
newly appearing link and that the extra stop disappears once focus leaves it.

A Trash exception would leave the same surprise elsewhere and require separate rules for otherwise identical keyboard
interactions.

#### What the user would still run into

Someone waiting for a button to appear may need to press Tab before activating it. That's a small cost of keeping the
scrolling keys predictable. Automatic movement would require guessing whether the person was waiting or reading.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

### Q2: C, first answer

#### As the user

I open a dialog in Farhelm whose body currently has no buttons—for instance, Checkout Trash while a host is still
checking, or a dialog showing a long notice—and Tab into the text area to read and scroll it with Space or arrow keys.
While I'm paging through, a host finishes answering or the dialog updates and a button appears inside that area. I
expect my focus to stay on the text I'm scrolling so my next Space press keeps scrolling rather than suddenly pressing a
button I wasn't aiming at. When I'm ready to act on the new button, I'll press Tab to move to it.

#### Decision

Keep this behavior app-wide as landed: whenever a user has focused a dialog's scrollable text stop, focus stays there
even after controls appear inside it, until the user moves focus away.

#### Why

Moving focus automatically when controls appear violates a user's expectations everywhere, not just in Checkout Trash.
In any dialog that uses a scrollable body or notices region (such as Trash, Feedback, or the launcher's notices), a user
only reaches that scroll stop by deliberately Tabbing or clicking into it to scroll—dialogs always start focus on their
own initial control such as Close or an answer button. Pulling focus off the scroll stop mid-read risks turning the next
Space press into an unintended button press.

Keeping one uniform rule in `DialogFrame` (`R-KNSJK`, consistent with `R-1AA63`) is also simpler than adding a
Trash-only switch. Once the user presses Tab, focus moves straight into the newly appeared control and the scroll stop
cleanly disappears.

#### What the user would still run into

If a user deliberately Tabs to an empty dialog body while waiting for buttons to load, they need one Tab press to reach
the first button once it appears instead of having focus jump there automatically. That is avoidable (a dialog could opt
into moving focus), but intentional and unlikely to bother a typical user.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I open Trash with a handful of deleted checkouts, perhaps a few dozen, and it feels instant. I can't picture having
thousands listed and also keeping the dialog open long enough to care.

#### Decision

Leave it as it is unless someone sees Trash being slow.

#### Why

Sorting a few dozen folder paths costs nothing anyone could feel. Checkouts on one host also usually share a parent
folder, so the sorted list is normally one or two entries long.

The follow-up probably wouldn't help the extreme case either. The dialog builds every checkout's row on each redraw,
including those scrolled out of view, and that likely costs far more than the sorting. If Trash ever is slow with
thousands of entries, the fix is to draw only the visible rows. Caching the folder list would add something to keep in
step for no visible gain.

#### What the user would still run into

- Trash could feel slow with thousands of checkouts. Nothing fundamental requires that, and removing it would mean
  drawing only visible rows. A typical user won't get there.

#### Doubts

Nobody has measured it. My view of which part costs most comes from reading the code.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I might accumulate hundreds of checkouts over time, especially if I rarely empty Trash. I'd care if opening the dialog
or moving through it became sluggish. I wouldn't notice how often Farhelm sorts the folder names unless that caused a
delay.

#### Decision

Leave this alone unless there's evidence that drawing Trash is slow. If that happens, measure where the time goes before
choosing what to cache.

#### Why

Most checkouts on a host are likely to share a trash directory. The code visits every path twice per redraw, but the
sorted collection contains only distinct parent directories. Hundreds of checkouts needn't mean hundreds of different
folders to sort.

There are also more obvious candidates for slowdowns at large sizes. When individual deletes are available, drawing each
row can count the distinct IDs across the entire listing and search it again for that row. That work grows much faster
with the number of checkouts.

Caching the folders would save some allocations and comparisons, but it adds another result that has to stay current
when a listing changes locally after deletion. There's no evidence it would make an appreciable difference.

#### What the user would still run into

An unusually large Trash could feel slow. That's avoidable by reducing repeated work during drawing. It seems small for
ordinary use given the shared directories, the absence of reported delays and the fact that the work happens only with
Trash open.

#### Doubts

There are no measurements establishing the cost either way. I'd reconsider if ordinary collections showed a measurable
delay.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I open Checkout Trash to review or delete a handful of old checkouts, maybe a few dozen at most. While the dialog is
open, I scroll, hover, or click Delete. Everything feels instant; I have no way to tell that Farhelm re-sorted the list
of unique parent folder paths while redrawing.

#### Decision

Leave the per-redraw folder sorting as is unless actual slowness is observed.

#### Why

For ordinary Trash sizes, collecting and sorting unique parent folder paths takes microseconds—imperceptible next to
drawing the dialog. Even if a user somehow accumulated thousands of trashed checkouts, caching parent folders alone
wouldn't make Trash fast: `TrashDialog::render` already lays out every checkout row unvirtualized, hashes every checkout
field in `layout`, and computes `selection_size` (building a `HashSet` of all IDs) several times per frame. `R-WN4TF`
already notes that Trash is built for ordinary collections well below 10,000 items.

Meanwhile, `HostTrash::listing` is mutated in place by `accepted_cleanup` (via `Rc::make_mut`), so caching derived
folder lists on the listing would introduce cache-invalidation coupling for no measurable gain today. Avoiding
speculative optimization keeps the code simpler.

#### What the user would still run into

With thousands of trashed checkouts on one host, Trash does unnecessary per-redraw sorting work on top of rendering
thousands of rows. Removing the sorting overhead is avoidable by caching derived listing metadata when a listing arrives
or mutates, but typical users won't accumulate thousands of trashed checkouts or notice this.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I'm clearing old checkouts by keyboard. I press Enter on one and it says "Removing…". When it goes, my focus is probably
on "Delete all" for that host. I press Enter for the next checkout and a question opens with "Delete permanently"
already selected. Another Enter erases everything in that host's trash, including unpushed work I meant to look at.

Separately, I open Trash looking for lost work and it says "0 checkouts" while hosts are still answering. I believe it
and give up.

#### Decision

Schedule one small Trash follow-up now:

- **Focus:** after a checkout goes, keep my place in the list on something harmless, so that Tab reaches the next
  checkout's Delete. Never land on a Delete or Delete all.
- **Words:** fix "0 checkouts", "Rechecking Trash" with no folder named, "could not be deleted" when no answer came, and
  the flashing totals.

Leave the waiting button's missing explanation and the old refusal under a resolved notification in the queue.

#### Why

The focus problem can cost real work, and the question's text is the only guard. Landing on the next checkout's Delete,
as the brief suggests, is riskier, because that button asks nothing.

The wording items are false statements, and the maintainer already chose to correct those. Their fixes are mostly worked
out and sit in the same few files. The review queue holds over a thousand findings, so "later" could be very long.

#### What the user would still run into

- One extra Tab per checkout. This is avoidable by focusing the next Delete, which I reject for safety.
- A waiting button still doesn't say why it ignores me, and an old refusal can still show in red under a resolved
  notification. Both are avoidable with small changes, and neither causes harm.

#### Doubts

Earlier reviews often left queued items alone. I didn't confirm where focus lands in a running app.

Option: B Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I'm clearing checkouts by keyboard. One finishes, and my focus has probably moved to "Delete all" for that host. I press
Enter for the next checkout, and a question opens with "Delete permanently" already selected. Another Enter erases
everything in that host's trash, including unpushed work.

At other times Trash tells me "0 checkouts" before the hosts have answered, or ignores my press on a button that looks
ready.

#### Decision

Schedule one Trash follow-up now that covers all six items. After a checkout goes, my place in the list is kept on
something harmless, and Tab takes me to the next checkout's Delete. Focus never lands on a button that deletes or on
Delete all.

The same follow-up corrects the false counts, flashing totals and delete messages, and makes a waiting button's help say
what it is waiting for. A resolved notification no longer shows an old refusal in red.

#### Why

The focus jump is the item that can cost real work, so it should not be the one left behind. The wording items are
untrue or missing explanations of the kind the maintainer already chose to fix. All six sit in a few closely related
files, and the queue entries already sketch most of the fixes.

#### What the user would still run into

- One extra Tab per checkout when deleting several by keyboard. This is avoidable by focusing the next Delete, but that
  button deletes at once without asking, so I'd keep the Tab. Someone clearing everything has Delete all.

#### Doubts

I worked out where focus lands by reading the code, not by running the app.

#### What changed

I still choose B, but now for all six items. B persuaded me to include the waiting button, because a press that does
nothing and says nothing is an ordinary annoyance.

B's reason for leaving focus out is that landing on the next Delete is dangerous. That is an argument against that one
design, and keeping my place on something harmless avoids it.

C's best argument is that picking items out splits related work and tracks it twice. Taking all six together and
removing them from the queue answers that. C also says that Delete all still asks first. It does, but the question opens
with the deleting answer selected, so asking is weak protection for someone pressing Enter repeatedly.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I open Trash looking for work from a deleted session and see zero checkouts. I might leave immediately. Later I delete
something and get three different impressions of what happened depending on whether I read the button's help, the dialog
or Notifications.

I'd also find it frustrating to press a perfectly ordinary-looking Delete button and get no response.

#### Decision

Schedule the inaccurate counts, changing totals, unexplained waiting buttons and misleading delete messages together.
Keep the question of where focus goes after a checkout disappears in high-priority keyboard triage.

#### Why

Items 2–6 all concern telling users what Farhelm knows and what it's waiting for. They fit the maintainer's earlier
decisions to correct false messages and remove obsolete ones.

Use the last measured totals while refreshing the same host, distinguish an unanswered first check from an empty Trash,
and explain unavailable actions. Distinguish actual refusals, uncertain outcomes and failures to save notifications.
Identify the affected checkout or batch, and say a check is running only while it is.

Moving focus deserves separate consideration. Delete all asks first. The next checkout's Delete acts immediately. Moving
there automatically could turn a repeated key into irreversible loss.

#### What the user would still run into

Someone deleting several individual checkouts by keyboard can still lose their place after each removal. That's a
plausible annoyance. A better design could preserve the position at the next checkout while requiring a deliberate fresh
action before deleting it. The existing high-priority finding should cover that work.

#### Doubts

Ordinary triage could deliver the wording fixes together too. I'd schedule them now because the same event currently
produces contradictory advice across several surfaces.

Option: B Confidence: confident Limits: avoidable

### Q4: B, final answer

#### As the user

I'm deleting old checkouts individually because some contain work I want to keep. When one disappears, I want to stay
near the next checkout. Finding myself on Delete all would be unsettling, particularly if I pressed Enter again.

I also want to know whether Trash is empty, still checking, or waiting for a deletion whose outcome it doesn't know.

#### Decision

Schedule items 1–4, the unconfirmed warning and missing checkout identification in item 5, and item 6 together. After a
checkout disappears, keep my place somewhere harmless from which Tab reaches the next available checkout action.

#### Why

The focus change should preserve position without making another permanent deletion the destination of an unexpected key
press. Delete all asks first, but its confirmation starts on the destructive answer.

The remaining scheduled changes belong together. Preserve known totals during rechecks, distinguish an unanswered first
check from an empty Trash, explain why a waiting button ignores presses, and distinguish missing answers from actual
failures throughout Trash.

Use the existing queue entries to track this work. Leave the resolved notification's treatment of an earlier refusal in
ordinary triage.

#### What the user would still run into

One additional Tab between individual deletions buys protection against accidental deletion. An old refusal can still
appear under a resolved notification. That requires both an earlier refusal and a subsequent resolution that leaves the
refusal recorded. The panel could distinguish historical details from current failures without discarding useful
evidence.

#### Doubts

None.

#### What changed

A's harmless focus destination resolves my objection to moving focus directly onto another Delete. C's batching argument
makes sense, but these findings already form a coherent batch. Their existing records can serve that purpose without
duplicating tracking.

Option: B Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

Using Checkout Trash now, the big annoyances are gone, though a few rough edges remain. If I clear checkouts one by one
with the keyboard, after each row disappears focus jumps to "Delete all" or Close instead of the next checkout, so I
have to Tab back down the list (though "Delete all" still asks before deleting anything). If I open Trash right after
starting Farhelm, the dialog header says "0 checkouts" while hosts are still answering, even though the Trash button
outside says "checking hosts". During a large removal, the host total flashes "Measuring…" and the dialog total flashes
"partial" every few seconds, and a focused Delete button that is temporarily waiting still looks red and ready. After a
timed-out delete, the warning says "Rechecking Trash" even when no read is running, omits the folder name, and the Trash
button hover text says "Some checkouts could not be deleted."

#### Decision

Leave all six items in the review queue for ordinary triage rather than scheduling piecemeal follow-ups from this
review.

#### Why

Every one of these six issues is already accurately recorded in `review_feedback_queue/` with its bucket and
cross-references, and none causes data loss or breaks a security boundary. The landed plan did not introduce or worsen
them—even keyboard focus after deletion is better than before (it now stays on the row until deletion finishes instead
of jumping on every recheck), and the focused-waiting red outline is a minor visual side-effect of keeping focus on the
button.

Pulling items out piecemeal here would duplicate tracking and split tightly related Trash work that ordinary triage can
batch cleanly (for example, the header's "0 checkouts" and "partial" flicker touch the exact same summary line, and the
unconfirmed-delete wording items belong together). The keyboard focus jump after a row vanishes is already marked `high`
in its queue file so ordinary triage will surface it promptly.

#### What the user would still run into

Until ordinary triage schedules them, keyboard users deleting checkouts one by one still have to Tab back into the list
after each removal, and users can still see the misleading "0 checkouts", "Measuring…"/partial flicker, red-outlined
waiting button, and imprecise unconfirmed-delete text. All are avoidable (fixing them takes small targeted changes
already sketched in their queue entries), but leaving them to the existing triage queue rather than creating duplicate
follow-ups is a small interim limit with no data risk.

#### Doubts

Item 1 (focus jumping to "Delete all" or Close after deleting a single checkout) is genuinely irritating for
keyboard-heavy cleanup, and items 4–6 contradict the spirit of the maintainer's earlier "messages tell the truth"
ruling; a sensible reviewer could prefer pulling those forward now rather than waiting for the next triage pass.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

Clearing checkouts one by one with the keyboard, I press Enter on a checkout and wait for it to disappear. When it does,
my focus jumps to "Delete all" for that host—where an Enter opens a confirmation with "Delete permanently" already
focused, risking wiping other trashed work I wanted to inspect—and forces me to Tab back into the list after every
removal. Separately, if I open Trash right after launching Farhelm, the header says "0 checkouts" while hosts are still
answering, even though the button outside says "checking hosts". During a large removal, host and dialog totals flash
"Measuring…" and "partial" every few seconds, a focused waiting Delete button still looks bright red while ignoring
presses, and a timed-out delete says "Rechecking Trash" even when nothing is being read, omits the folder name, and
makes the button hover text claim checkouts "could not be deleted".

#### Decision

Schedule one small Trash follow-up now covering all six issues: keep keyboard focus safely at the next checkout after a
removal finishes (never jumping to "Delete all" and never letting a stray or repeated Enter delete the next checkout
immediately), fix the misleading "0 checkouts", flashing totals, and unconfirmed-delete wording across the button,
dialog, and Notifications panel, and explain when a focused Trash button is temporarily waiting. Leave out skipping
folder-size measurement during rechecks unless slowness is actually observed.

#### Why

Checking `review_feedback_queue/` confirms it holds 1,367 open findings (34 marked high). Leaving the five
`other`-bucket wording and visual items there means the unfinished halves of PRs 1–5—several of which contradict the
maintainer's 2026-12-24 rulings on truthful messages and keyboard use—could sit indefinitely. Moreover, PR 5 itself
introduced the bright-red waiting button look by switching focused unavailable buttons from `disabled` to `busy`
(`Tier::DangerOutline` has no busy styling); adding waiting hover text in `trash/dialog.rs` fixes that cheaply without
altering other dialogs.

For keyboard focus (item 1), Member A is right that landing on "Delete all" is a real safety and workflow hazard, and
both A and B rightly warn against naively focusing an active immediate-Delete button. Including item 1 in this
follow-up—preserving position at the next checkout (or previous at the end) while requiring a deliberate fresh action
before deleting it—resolves the highest-impact keyboard issue without leaving an avoidable hazard behind. Bundling items
1–6 into one small plan retires those queue entries cleanly across the same few files (`trash/listing.rs`,
`trash/dialog.rs`, `rail_notices.rs`).

#### What the user would still run into

Rechecks while Trash is open will still spend up to two seconds re-measuring folder sizes so sizes stay current;
skipping that is avoidable, but nobody has seen it feel slow. Keeping a safety guard (such as a brief pause or extra Tab
before deleting the next checkout) is intentional to prevent accidental loss.

#### Doubts

Combining the keyboard-focus change with the wording fixes could slightly delay the trivial wording corrections if focus
design takes extra care; if so, splitting focus into its own PR within the same small follow-up plan is easy.

#### What changed

Changed from A to B. Member A's observation that the review queue holds over a thousand findings (verified: 1,367) and
the real risk of focus landing on "Delete all", combined with Member B's point that the same event currently shows
contradictory status across surfaces, convinced me that leaving these closely coupled siblings of PRs 1–5 in the general
queue is worse than retiring them together in one small follow-up.

Option: B Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

After this change, Trash keeps its buttons usable during a large removal, names every host that is freeing space, and
drops warnings that are no longer true. Apart from the points above, I can't find a situation where these changes leave
me stuck or misled.

#### Decision

Nothing else needs to happen beyond Q1 and Q4.

#### Why

I checked the report's remaining leftovers:

- **Docs page:** it doesn't say that Delete all skips checkouts already being removed. The report says nothing else
  records this, but the change has a release note, and the docs refresh reads those. The app's own help also says it. No
  separate note is needed.
- **Unreliable test found during landing:** it is unrelated to Trash and is already recorded in the flake list and the
  to-do list.
- **Not tried by hand with a real host:** automated tests cover lost and late answers through the same code the app
  runs. This isn't risky enough to ask for a manual pass.
- **A refusal that stays on screen until restart:** this was deliberate and the maintainer accepted it, because it may
  be the only sign that a folder was left on disk.

#### What the user would still run into

- The docs page stays slightly incomplete until its next refresh. This is avoidable by editing it now, but hardly anyone
  would be misled.

#### Doubts

I read the main code paths and the report, not every line of all five commits.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I empty Trash, close it and hover over the can. The help first says that it is emptying the trash and names the host
that is freeing space. Then it gives the count, explains how checkouts get there, and says I can click to review or
permanently delete them. I'd understand that my request is running. I wouldn't read the last sentence as a sign that it
had failed.

#### Decision

Nothing else needs to happen beyond Q1 and Q4.

#### Why

B is right that the help offers deletion even when every remaining checkout is already being removed. But that sentence
describes what Trash is for, and it comes after the sentence saying the removal is running. Inside the dialog, each
checkout says "Removing…", and Delete all's help says that it skips those.

Another version of the help for this short period would add a case to maintain for almost no gain. The documentation gap
will be picked up by the normal docs refresh, which reads the release note for this change.

#### What the user would still run into

- For as long as a removal runs, the help mentions deleting although nothing is left to delete. This is avoidable with
  one more condition, but a typical user wouldn't be bothered.
- The docs page doesn't yet say that Delete all skips checkouts being removed. This is avoidable by editing it now, but
  the app already says so.

#### Doubts

The Q4 follow-up changes this same help text, so whoever does it could adjust the sentence at almost no cost. I wouldn't
object, but it doesn't need a decision of its own.

#### What changed

Nothing. I checked B's point against the code and the fact is correct. It didn't change my mind because the help opens
by saying that the trash is being emptied, which answers the worry B describes.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I empty Trash, close the dialog and hover over the can while the host is still working. Farhelm tells me it's freeing
space and invites me to permanently delete the checkouts. I open Trash and find that every checkout is already being
removed and no deletion is available.

I'd wonder whether the first request had actually worked.

#### Decision

Include one more wording correction in the Trash help follow-up. When every remaining checkout is already being removed,
invite me to review progress without offering another deletion.

#### Why

The help still uses the total checkout count to decide whether to offer permanent deletion. That count deliberately
includes active removals. The new Delete all behavior correctly excludes those checkouts and leaves the button
unavailable when nothing else remains.

This is an ordinary sequence because confirming Delete all closes the dialog while removal continues. The help can use
the same distinction the deletion controls already make.

The report's documentation omission can wait for the normal refresh. The session-list guide already describes background
removal, and both the updated product rule and the changelog fragment explicitly describe what Delete all skips. The
refresh process reads both. The unrelated intermittent supervisor test failure has also been recorded.

#### What the user would still run into

Until the documentation refresh, someone comparing the dialog total with the confirmation may wonder why they differ. A
sentence in the guide would explain it. The buttons' existing help already does, so the remaining inconvenience is
small.

#### Doubts

The invitation could be read as a general description of what Trash does. Since Farhelm already knows when nothing
remains eligible, more precise wording costs little.

Option: B Confidence: confident Limits: small

### Q5: B, final answer

#### As the user

I empty Trash and hover over the can while the host is still working. Farhelm says it's freeing space and invites me to
permanently delete the checkouts. I open Trash and find every checkout already being removed, with no deletion
available.

I'd wonder whether the first request had worked.

#### Decision

Include one more wording correction in the Trash follow-up. When every remaining checkout is already being removed,
invite me to review Trash without offering another deletion.

#### Why

The button's help uses the total checkout count to decide whether to offer permanent deletion. That count deliberately
includes active removals. The new Delete all behavior correctly excludes them.

This situation arises naturally because confirming Delete all closes the dialog while removal continues. The same
distinction that determines which checkouts belong in a new deletion can inform the help. A simple “Click to review
Trash” is sufficient.

The documentation omission can wait for the normal refresh, which reads both the changed product rule and the release
note. The unrelated intermittent test failure is already recorded.

#### What the user would still run into

Until the documentation refresh, someone comparing the dialog total with the confirmation may wonder why they differ. A
sentence in the guide would explain it. The Delete all buttons' help already does, so the remaining inconvenience is
small.

#### Doubts

The existing invitation could be understood as a general description of Trash.

#### What changed

A and C correctly explain why the documentation needs no separate follow-up. Neither addresses the difference between
the Trash button's invitation and the actions actually available after emptying Trash. The wording correction is small
enough to include alongside Q4.

Option: B Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

With this plan landed, Trash now reports every host freeing space, puts deletion failures first in hover help, stops
calling initial checks failures, clears unconfirmed-delete warnings once checkouts are gone, skips in-progress removals
in "Delete all", and keeps buttons and keyboard focus steady during rechecks. The session list documentation page still
describes "Delete all" broadly without mentioning that it skips checkouts already being removed, though the button's
hover text and confirmation dialog already make that clear in the app.

#### Decision

Nothing else needs to happen beyond what Q1–Q4 already cover.

#### Why

Inspecting the plan, report, and all five landed commits shows the six agreed outcomes are cleanly implemented, verified
with unit tests and updated goldens, and matched to the specs and changelog fragments. The only leftover noted at
landing outside Q1–Q4 is that `website/src/content/docs/docs/using/session-list.mdx` doesn't explicitly state that
"Delete all" skips checkouts already being removed. That does not need a standalone follow-up:
`website/docs-notes.d/README.md` notes that scheduled docs refreshes already read `CONTRACT/` (`R-ADFJ2`) and
`releasing/changelog.d/` (`trash-delete-all-skips-removing.md`) directly, and skipping already-removing checkouts is
intuitive behavior rather than a surprising caveat.

#### What the user would still run into

The session list docs page won't explicitly mention that "Delete all" skips checkouts already being removed until the
next docs refresh. That is avoidable by editing the page now, but a typical user wouldn't be confused or bothered
because the in-app tooltip and confirmation count already show what will be deleted.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

I click "Delete all" in Checkout Trash and confirm, which closes the dialog while the host removes the folders in the
background. While the Trash can is upside down and bobbing, I hover over it to check progress. Farhelm tells me it is
freeing space—and then immediately invites me to click to "permanently delete" those checkouts. If I open Trash
wondering whether my request worked, every delete button is unavailable because everything is already being removed.

#### Decision

Add one small hover-help wording fix to the Q4 Trash follow-up: when every remaining checkout in Trash is already being
removed (so nothing is eligible to delete), invite the user to open Trash to review progress without offering to
permanently delete them. Leave the session-list documentation page to the routine documentation refresh.

#### Why

Verifying `Snapshot::help` in `crates/gui/farhelm-gui/src/trash/listing.rs` confirms Member B's catch. PR 2 deliberately
suppressed `"Click to review or permanently delete them."` when a host is over the 10,000-item limit because nothing can
be deleted there, and PR 4 made "Delete all" skip checkouts already being removed and become unavailable when nothing
else remains. Yet `help()` still checks raw `count == 0` rather than whether any reachable host actually has something
deletable (a checkout not already being removed, or an unchecked entry).

Since Q4's follow-up already edits `Snapshot::help`, using the same eligibility test there is a few lines and removes a
direct contradiction users hit every time they confirm "Delete all" and hover over the bobbing can. Meanwhile, all three
members agree the session-list docs page needs no separate PR because routine docs refreshes read `R-ADFJ2` and the
changelog fragment automatically.

#### What the user would still run into

The session-list docs page won't explicitly state that "Delete all" skips checkouts already being removed until the next
scheduled docs refresh. That is avoidable by editing the page now, but unlikely to bother anyone since the in-app
tooltip and confirmation count already show it.

#### Doubts

None.

#### What changed

Changed from A to B. Member B spotted a real, verifiable contradiction in `Snapshot::help` exposed directly by PR 4's
"Delete all skips removing" change—and because Q4 already touches `Snapshot::help`, fixing it costs almost nothing.

Option: B Confidence: confident Limits: small
