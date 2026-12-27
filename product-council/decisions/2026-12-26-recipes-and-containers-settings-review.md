# Follow-ups after guarding paid snapshot builds and updating recipe and container settings

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of recipes-and-containers-settings
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Farhelm's desktop app recently updated recipe and container settings so paid snapshot build buttons ("Build snapshot",
"Rebuild snapshot", and "Retry") in Settings and the New sandbox form only act after being shown on screen for that
recipe (holding back presses for one frame when recipes or build buttons change), container recipes show "Preparing"
ahead of older build failures while preparing an image and no longer tell you to rebuild an impossible snapshot, an open
recipe editor refreshes newly added credentials, keyboard focus stays on a leftover container's Delete button while
deletion runs, failed or slow cleanup messages clear on Refresh once a newer listing confirms a deleted container or
sandbox is gone, and compact session rows show "Deleting" or "Delete failed". Four follow-up questions came out of
reviewing these changes:

1. **Text changes inside a recipe row shifting paid snapshot build buttons below it without pausing them:** Paid
   snapshot build buttons in Settings and the New sandbox form now hold back clicks for one frame when recipes are
   added, removed, or reordered, or when a build button itself changes. However, if a status or warning line appears
   inside a recipe row above and pushes another recipe's paid build button down by a line, Farhelm does not pause clicks
   for that frame — so a click in the split second before the screen updates could still land on the moved button.
   Should Farhelm leave the one-frame guard as it is, or also pause paid build buttons whenever text changes shift a
   button vertically on screen?
2. **Switching a recipe from a cloud sandbox base to a container-only base leaving a billed Tensorlake snapshot
   behind:** When you switch a recipe from a cloud sandbox base to a container-only base, Farhelm no longer gives
   impossible advice to rebuild the snapshot. However, the old snapshot remains stored in Tensorlake — where Farhelm
   warns that snapshot storage is billed — with no way to delete it short of deleting the whole recipe and re-entering
   it (switching back to a sandbox base to build again would only replace one billed snapshot with another). In
   addition, if an earlier snapshot for that recipe failed to delete when it was replaced, its pending cleanup note
   still promises to retry "on the next build", which can never happen for a container-only base. Should Farhelm leave
   this as is, defer deciding for later, delete the snapshot automatically on Save, or schedule a follow-up now to
   explain the unused snapshot, fix the stale cleanup text, and offer a confirmed Delete snapshot action without
   deleting the recipe?
3. **A leftover container deletion taking longer than 20 seconds staying listed until you press Refresh:** In Settings
   under Containers, if deleting a leftover container takes longer than 20 seconds, Farhelm tells you cleanup is
   continuing in the background. When the deletion later finishes, Farhelm does not automatically update the list — the
   already-deleted container remains listed with a working Delete button and its status message until you press Refresh
   (which sits beside the Container hosts heading rather than the leftover containers list). If that slow deletion
   instead fails after 20 seconds, Farhelm only logs the failure, so even pressing Refresh leaves the container sitting
   there claiming cleanup is still carrying on without explaining why it failed. Some leftover containers still have an
   entry in Farhelm's Hosts list while others are unregistered leftovers that exist only on the container host. Should
   Farhelm leave manual Refresh as is, defer deciding for later, re-read the list only when a Hosts entry changes, or
   track and report slow leftover deletion completions and late failures directly for both kinds of leftover containers?
4. **Anything else needed after these recipe and container settings changes:** Looking across everything these changes
   shipped beyond items 1 through 3, does anything else need a fix or follow-up? Three real issues came up:
   - In Settings under Recipes, pressing Enter on a paid snapshot build button (**Build snapshot**, **Rebuild
     snapshot**, or **Retry**) removes that button while the build runs and moves keyboard focus to a neighboring
     control — potentially another recipe's paid build button — whereas the New sandbox form keeps the button drawn and
     marked busy so focus stays put.
   - In Settings under Tensorlake, leftover sandbox cleanups stay stale in the same way after 20 seconds (and cloud
     sandbox cleanups can take minutes): even though Farhelm already tracks whether a background sandbox cleanup
     finished or failed, the open list does not update on its own until you press Refresh.
   - Also in Settings under Tensorlake, right after a slow leftover sandbox deletion hits the 20-second timeout, Farhelm
     runs an automatic check of the Tensorlake account while keeping the timeout message on screen so you have time to
     read it. If the sandbox is already gone by that automatic check (for example, showing "None found"), the older
     "still cleaning up" message stays visible right beside it until you press Refresh again — and even after a manual
     Refresh shows that Farhelm's background cleanup for that sandbox failed, the older "still cleaning up" message
     stays visible beside that failure.

## As the user

1. I am in Settings under Recipes (or in the New sandbox form) about to click Build snapshot. A warning line appears in
   a recipe row above, shifting the buttons below down slightly. The only click at issue is one made in the tiny
   fraction of a second before the screen shows the move; if I click right after the screen updates while I am still
   reacting — which is far more likely — a one-frame pause cannot stop it anyway, and pausing on every changing status
   or progress line would get in the way of deliberate clicks and keyboard use.
2. I built a cloud sandbox snapshot for a recipe, then switched that recipe to a container-only base so I can run it on
   my own machine while keeping all its packages, credentials, and settings — partly to stop paying Tensorlake. The
   recipe still shows the old snapshot, and Farhelm warns me that snapshot storage is billed, yet offers no button to
   remove it. Worse, if an earlier replaced snapshot still has a pending cleanup, the note promises to retry "on the
   next build". To stop paying through Farhelm, I would have to delete my whole recipe and type it in again (switching
   back and rebuilding would only leave me paying for another snapshot). At the same time, I would not want Save to
   delete the snapshot automatically, because I might only be trying containers temporarily and do not want to pay to
   rebuild it if I switch back.
3. In Settings under Containers, I delete a large leftover container. After 20 seconds Farhelm tells me the host did not
   answer in time and cleanup is continuing. I leave Settings open and watch the list. Minutes later, the container is
   still there with an active Delete button and the same "still cleaning up" message. I cannot tell whether cleanup
   finished long ago, is still running, or failed — nothing tells me to press Refresh beside the Container hosts
   heading, and if the cleanup failed after 20 seconds, even pressing Refresh cannot tell me why.
4. In Settings under Recipes, I tab to a paid snapshot build button (such as Build snapshot) and press Enter. The button
   disappears immediately and keyboard focus jumps to a neighboring control; if I press Enter a second time because I am
   unsure whether the first press worked, I can start a paid build for another recipe I never wanted. Separately, in
   Settings under Tensorlake, I delete a leftover sandbox and it takes longer than 20 seconds. Even after cleanup
   finishes, the list waits for manual Refresh instead of updating on its own — and worse, right after the timeout,
   Farhelm's automatic check of the Tensorlake account can show the sandbox is gone (such as "None found") — or a later
   Refresh can show that Farhelm's background cleanup failed — right beside an older message claiming cleanup is still
   running, leaving me wondering which message to trust.

## Decision

1. **Text changes inside a recipe row shifting paid snapshot build buttons below it without pausing them — confident:**
   Leave paid snapshot build button protection as it is, keeping the existing one-frame guard for recipe-list changes
   (added, removed, or reordered recipes) and build-button changes without adding vertical position tracking for text
   changes inside other rows. Tracking exact button positions across both scrolling lists was turned down because a
   one-frame pause only stops a click arriving before the screen updates — it does nothing for clicks during normal
   human reaction time right after a shift appears, while a longer pause would make buttons feel unresponsive — and
   measuring vertical shifts across both lists adds disproportionate complexity for a narrow single-frame window that
   loses no user work. The simpler alternative of pausing clicks on every text update in a recipe row was turned down
   because routine progress and elapsed-time updates would repeatedly interrupt deliberate clicks and keyboard presses.
   - _Limits:_ A click arriving in the single frame before the screen updates after a text-only height change inside a
     recipe row above can still trigger a paid snapshot build on another recipe, and that build charge cannot be undone
     (avoidable by tracking each button's vertical position on screen; small, because common structural and button
     changes are already guarded, a single extra line rarely shifts one recipe's build button onto another's, the timing
     window is a tiny fraction of a second, and no user work is lost).
2. **Switching a recipe from a cloud sandbox base to a container-only base leaving a billed Tensorlake snapshot behind —
   confident:** Schedule a follow-up so that on a container-only recipe with a leftover Tensorlake snapshot, Farhelm
   explains that the snapshot is left over from a previous base, is unused, and may still incur storage charges; fixes
   the impossible "on the next build" cleanup text; and offers a confirmed **Delete snapshot** action on the recipe row
   that removes the unused snapshot — and retries any unfinished cleanup of an older snapshot — without deleting the
   recipe. Automatically deleting the snapshot when switching the base on Save was turned down because someone trying
   containers temporarily may switch back and should not be forced to pay for a rebuild. Leaving the issue as is or
   deferring it for later was turned down because Farhelm created a billed resource with no way to remove it short of
   destroying the recipe and shows an impossible "on the next build" promise.
   - _Limits:_ The unused snapshot continues to incur storage charges until you choose Delete snapshot and confirm
     (avoidable by deleting automatically or prompting during Save; small, because the recipe row now clearly warns that
     it is unused and may still bill, while keeping it protects temporary base switches). If Tensorlake refuses deletion
     or your saved Tensorlake account key no longer matches the owning account, Farhelm cannot confirm deletion and must
     explain the problem and keep the pending cleanup visible (necessary, because Tensorlake requires the owning
     account's key). Removing the snapshot also means paying for a new build if you later switch back to a cloud sandbox
     base (necessary).
3. **A leftover container deletion taking longer than 20 seconds staying listed until you press Refresh — confident:**
   Schedule a follow-up so Farhelm tracks and reports the eventual completion or failure of slow leftover container
   deletions — for both containers with an entry in Farhelm's Hosts list and unregistered leftover containers — updating
   the open Containers list automatically when deletion completes (clearing the container and its message) and reporting
   late failures with their reason (in the open Containers list, or in Farhelm's notices if you have left Settings)
   instead of silently logging them, while keeping manual Refresh available (and making clear it refreshes leftovers
   too). Leaving manual Refresh as is or deferring this for later was turned down because large containers legitimately
   take over 20 seconds to delete, leaving an already-deleted container on screen with a working Delete button misleads
   the user into thinking cleanup is still running or failed, and manual Refresh can never surface a silently logged
   late failure reason. Re-reading the list only when a Hosts entry changes was turned down because removing an
   unregistered leftover container changes no entry in Hosts, so unregistered leftovers would still never clear on their
   own, and querying every container host on unrelated host changes would be wasteful.
   - _Limits:_ If the container host becomes unreachable while cleanup is running, Farhelm cannot confirm whether the
     container is gone until the host answers again, and must distinguish that uncertainty from a confirmed failure
     while keeping manual Refresh available (necessary, because only the container host knows whether the container was
     removed).
4. **Anything else needed after these recipe and container settings changes — confident:** Include three concrete
   additions in the follow-ups:
   - Keep Settings' paid snapshot build button (**Build snapshot**, **Rebuild snapshot**, or **Retry**) drawn and marked
     busy while a build is running (matching the New sandbox form) so keyboard focus stays with that build and never
     jumps to another recipe's paid build button on a second Enter press.
   - Apply item 3's automatic slow-cleanup completion and failure reporting to leftover Tensorlake sandboxes as well, so
     both leftover cleanup lists in Settings update automatically when slow cleanups end and report late failures
     consistently.
   - Clear or replace a stale "still cleaning up" timeout message on leftover sandboxes whenever a newer check of the
     Tensorlake account confirms that the deleted sandbox is gone (such as "None found") or shows that background
     cleanup failed, so Farhelm never displays contradictory messages (keeping the warning only while cleanup is still
     running or when checking the Tensorlake account itself failed and could not establish what remains).

   Leaving these out was turned down because losing keyboard focus on a paid button undermines the stray-click
   protection this work just added without needing unlucky timing, fixing slow cleanup only for containers leaves an
   inexplicable split with the slower sandbox list right next to it, and showing "None found" or a failure beside "still
   cleaning up" directly contradicts the current state. Nothing else from these changes needs a follow-up.
   - _Limits:_ If Tensorlake cannot be reached when a slow sandbox cleanup ends or during a check of the Tensorlake
     account, Farhelm cannot confirm whether the sandbox is gone and must keep the last reliable information and warning
     until a later check of the Tensorlake account succeeds (necessary, because only Tensorlake can confirm the
     sandbox's state).

## Why

1. `ShownBuilds` (`crates/gui/farhelm-gui/src/settings/recipes/build.rs`) already guards the realistic races: recipes
   added, removed, or reordered, and build buttons starting, finishing, failing, or changing meaning. The remaining gap
   is a non-button text line above changing wrapped height in the ~16 ms frame before paint and moving a lower paid
   button under the pointer. Because GPUI computes wrapped-text layout after `render()`, guarding only buttons whose
   painted vertical position actually moved requires new prepaint bounds-tracking across two scrolling views (Settings
   and Launcher), while comparing all row text would break deliberate input on elapsed-time and step updates. A
   one-frame guard does not protect human reaction time after the shift is drawn anyway, so the complexity outweighs the
   narrow race, consistent with `R-5NHH8` and `RowMenu::header_drawn`.
2. Farhelm created the billed Tensorlake snapshot and already has safe snapshot-deletion and cleanup-sweep machinery for
   recipe deletion, including retries and mismatched-key handling. Keeping the snapshot on Save preserves `R-8T4SM` for
   temporary base switches while an explicit confirmed **Delete snapshot** button on the recipe row rescues both newly
   switched and already-switched container-only recipes, fixes the impossible "on the next build" cleanup wording, and
   closes `review_feedback_queue/container-recipe-told-to-rebuild-snapshot.md` (alongside the closely related
   `leftover-build-cleanup-no-retry.md`).
3. Checking `crates/farhelm-helm/src/environment/podman.rs:1335-1342` and `ui_channel.rs:829-858` confirmed that
   `delete_leftover` calls `events.bump()` on success, which only diffs subscribed collections (`Hosts`, `Sessions`,
   `Recipes`, `RecipePlaces`). An unregistered leftover container changes none of those collections, so watching host
   updates in `Containers::follow` would silently miss unregistered leftovers — and a late failure after 20 seconds is
   only logged, violating both the maintainer's 2026-12-24 ruling that screen state should catch up once a situation is
   over and `product-council/decisions/2026-12-24-no-silent-failures.md` (which specifically called out silent late
   Delete failures). Having the helm track and push completion/failure for slow leftover deletions (following existing
   helm completion/notice patterns) lets the GUI re-read once when a deletion finishes without polling every container
   host on unrelated updates, surfaces late failure reasons even after leaving Settings, and closes
   `review_feedback_queue/leftover-cleanup-message-never-clears.md`.
4. All three additions are verified, small, and sit directly on what just landed:
   - `crates/gui/farhelm-gui/src/settings/recipes/build.rs:350-358` omits the button while building in
     `Surface::Settings` while keeping it drawn and busy in `Surface::Launcher`
     (`review_feedback_queue/build-snapshot-button-loses-focus.md`), creating a real keyboard double-Enter trap on a
     paid build that takes ~10 lines to align with the launcher.
   - Leftover Tensorlake sandboxes (`OrphanCleanup`) are the direct twin of leftover containers — and often slower — so
     reusing Q7's slow-cleanup completion signal keeps both Settings cleanup lists consistent without polling the
     Tensorlake account on unrelated updates.
   - `tensorlake_sandbox_tests.rs:671-682` confirms that preserving a 504 timeout note across the follow-up read leaves
     "still cleaning up" visible right beside "None found" or "Cleanup failed"; clearing or rewriting the earlier
     timeout note when newer authoritative state contradicts it removes the contradiction cleanly (and stands even
     independently of Q7).

## Where the members differed

- **Q5:** Round 1 split 2–1: Members A and C chose Option A (confident, leave as is), while Member B chose Option B
  (`unsure`, proposing to track vertical button movement without interrupting deliberate keyboard use on text updates
  that leave buttons in place). In round 2, Member B was persuaded by A's distinction between a one-frame pre-paint
  guard and human reaction time after a move is drawn, reinforced by C's account of the prepaint bounds-tracking
  complexity across two scrolling views, and switched to Option A (confident), making Q5 unanimously `confident`. The
  best argument against Option A is Member B's point that paid builds start without confirmation and cannot be undone,
  so an unlucky press during a layout shift still incurs a real charge.
- **Q6:** All three members agreed unanimously and confidently on Option C from round 1 (no debate), agreeing to keep
  the snapshot by default on Save rather than auto-deleting it, label it unused and potentially billed, fix the
  impossible "on the next build" cleanup text, and offer a confirmed Delete snapshot action (plus cleanup retry) on the
  recipe row.
- **Q7:** Round 1 split three ways: Member A chose Option C (confident, auto-update on completion and report late
  failures, while doubting whether the existing signal reached the app), Member B chose `other` (confident, noting
  watching host updates misses unregistered leftovers and proposing dedicated helm completion/failure reporting for both
  row-backed and unregistered containers), and Member C chose Option A (confident, also verifying that
  `podman.rs:1340`'s `events.bump()` pushes no diff for unregistered leftovers and initially judging new push machinery
  disproportionate). In round 2, after confirming the `events.bump()` gap and weighing that manual Refresh can never
  surface a silently logged late failure reason, both Member A and Member C moved to `other` (confident), adopting
  Member B's exact design. **Correction to the script's tally:** because all three members wrote `Option: other` (with
  `Confidence: confident` and `Limits: necessary`), `scripts/product-council.ts` reports
  `no majority (compare the 'other' answers yourself)`, since it never counts `other` as agreement. Comparing all three
  final answers confirms unanimous, confident agreement on the exact same decision, so Q7 is `confident`. The best
  argument against building completion reporting is that it adds new helm-to-GUI signaling beyond host diffs for a rare
  > 20-second deletion where nothing is lost on success — though without it, late failures remain silently logged.
- **Q8:** All three members chose Option B (confident) in round 1 with different items: Member A proposed extending Q7's
  slow-cleanup completion reporting to leftover Tensorlake sandboxes; Member B proposed keeping Settings' Build snapshot
  button busy so keyboard focus stays put (`review_feedback_queue/build-snapshot-button-loses-focus.md`), clearing
  contradictory stale "still cleaning up" messages on leftover sandboxes, and sandbox parity with Q7; Member C proposed
  suppressing `disk_shortfall_words` ("Rebuild before starting new sandboxes" / "Until you choose Rebuild snapshot…") on
  container-only recipes in `settings/recipes.rs:370-376` and `settings/recipes/editor.rs:473-490`. In round 2, all
  three members unanimously and confidently agreed on the three concrete additions: (1) keeping Settings' Build snapshot
  button drawn and busy while building, (2) applying Q7's slow-cleanup completion reporting to leftover Tensorlake
  sandboxes too, and (3) clearing or replacing stale "still cleaning up" messages on leftover sandboxes when newer state
  reports "None found" or a failure (with Member A treating this as resolved by completion reporting and Members B and C
  also keeping the contradiction fix independent of Q7). On Member C's fourth proposal (suppressing disk-shortfall
  rebuild warnings on container-only recipes), Members A and B and the chair verified against the code that those
  warnings cannot occur: `RecipeView::disk_shortfall` requires an applicable sandbox size, which a container-only base
  lacks, and `editor.rs:1274,1345` renders `disk_note` only inside the Size section, which is hidden whenever
  `base.requires_size()` is false. Excluding that impossible case leaves unanimous, confident agreement on the three
  real additions, so Q8 is `confident`.

## Members' answers

### Q5: A, first answer

#### As the user

I'm in Settings about to press Build snapshot. A warning appears in the recipe above, the buttons move down a line, and
I hit the wrong one. I'd be annoyed to pay for a build I didn't want. But the case in question is only a click in the
instant before the screen shows the move, a small fraction of a second. If I click just after it has moved, which is far
likelier, neither option helps me.

#### Decision

Leave it as it is.

#### Why

- **Little gained:** the pause lasts one screen refresh. People need much longer than that to react to something moving,
  so most real misclicks of this kind would still happen. A pause long enough to help would make the buttons feel
  unresponsive.
- **Small harm:** one extra build costs a little money. No work is lost, and the old snapshot is deleted only once the
  new one is recorded.
- **Precedent:** the maintainer has accepted input in this window. The later decision to guard these buttons was about a
  button that changes meaning or a list that changes, and that is done.
- **Cost:** many things can move a button, including errors, other places' lines and wrapped text. Covering them all
  means tracking positions on screen, which is a new kind of guard.

#### What the user would still run into

A click at the very moment a line appears can start another recipe's build. Nothing fundamental requires it. Removing it
would take position tracking, and few users would ever meet it.

#### Doubts

The maintainer dislikes such races in principle. If a build became expensive, a way to cancel it would help more than
this guard.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I click Build snapshot just as something above it changes. If I hit the wrong button, I'd be annoyed. But the only click
this protects is one made before the screen shows the move, a small fraction of a second. If I click just after the
move, which is much likelier, I still hit the wrong button.

#### Decision

Leave it as it is.

#### Why

- **Little gained:** nobody reacts to a moving button within one screen refresh, so most real misclicks would remain.
- **Narrower than described:** Member B is right that one extra line needn't move one recipe's button onto another's.
  That makes the wrong build less likely still.
- **Small harm:** the cost is one build. The old snapshot goes only after the new one is recorded.
- **Real cost:** protecting only buttons that truly moved means tracking their positions on screen in two scrolling
  places. Comparing the text instead would drop deliberate presses whenever progress text changes.

If we want fewer accidental paid builds, the keyboard focus problem in Q8 is likelier and cheaper to fix.

#### What the user would still run into

A click at the very moment something above changes height can start a build I didn't mean. Position tracking would
remove that. It is small, because the timing is so narrow and no work is lost.

#### Doubts

The maintainer dislikes such races in principle, and paid builds start without a question.

#### What changed

Nothing. Member B's strongest point is that the older acceptance permits this gap without showing it is worth keeping. I
agree, and it is the poor protection for real complexity that decides it for me.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I'm working through a list of recipes. A build finishes or a warning appears just as I click. I wouldn't expect that to
authorize a paid build for a different recipe, even if the screen catches up immediately afterward.

I would much rather have to click again.

#### Decision

Extend the protection to paid build buttons that move before their new positions have been shown, in both Settings and
New sandbox. Keep ordinary presses working when a text update leaves the button in the same place.

#### Why

The December decision specifically protects paid builds against unintended input. The older acceptance of very early
input permits leaving gaps, but doesn't establish that this particular gap is worth keeping.

A single warning line needn't move one recipe's build button all the way onto another's. That part of the brief
overstates the example. A longer warning, several changed lines, or a disappearing host entry can move things farther. A
paid button landing where an unrelated control was is also a problem.

I'd protect the actual position of the button, or the layout changes that determine it, rather than compare every piece
of changing text. Elapsed times and progress updates shouldn't repeatedly interrupt deliberate keyboard use.

#### What the user would still run into

A click made just as a button moves may do nothing. Farhelm cannot reliably distinguish an intentional click on the new
position from one aimed at what was there previously. Another click works once the new position is visible.

#### Doubts

The timing window is narrow and the wrong-recipe click hasn't been demonstrated. The cost of tracking actual positions
could make a narrower safeguard preferable.

Option: B Confidence: unsure Limits: necessary

### Q5: B, final answer

#### As the user

I'm about to click a recipe's Build snapshot button when an unrelated warning appears and the list moves. I'd be annoyed
if I paid for a different build. I'd also be annoyed if buttons frequently ignored deliberate clicks while progress
messages were changing.

#### Decision

Keep the existing protection for recipe-list and build-button changes. Don't add position tracking solely for
text-induced movement.

#### Why

A one-frame safeguard prevents a particular kind of mistake, where Farhelm has already changed what a press reaches
before showing the change. It does little for someone who presses immediately after seeing the layout move but before
they can react.

The remaining case requires an independent text change that alters the layout enough to move a paid button under the
pointer, together with input in that narrow interval. A single extra line usually won't move one recipe's build button
onto another's.

Determining the actual movement requires observing layout after text wrapping and accounting for scrolling in both
views. Comparing all displayed text instead would interrupt presses during unrelated progress and age updates.

The existing safeguards cover the more direct changes in what a build button authorizes.

#### What the user would still run into

An unlucky press during a text-induced movement could start an unintended paid build. That charge cannot be undone.
Tracking the buttons' positions would reduce this risk, but the remaining coincidence is narrow and the guard would
cover only part of the moving-target problem.

#### Doubts

I'd reconsider if evidence showed frequent movement between actionable controls during ordinary builds.

#### What changed

A's distinction between the single-frame gap and ordinary human reaction time changed my assessment. C's explanation of
the extra layout state reinforced it. I disagree that the expense is reversible, but the limited protection no longer
seems worth the complexity.

Option: A Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

I am in Settings → Recipes or New sandbox with several recipes. Just as I click near a paid snapshot build button, a
status or warning line inside a recipe row above changes height by a line, shifting the buttons below. If my click lands
in the fraction of a second before the screen updates, it could start a paid snapshot build on another recipe I did not
aim at.

#### Decision

Leave paid snapshot build button protection as is: keep pausing presses for one frame when recipes are added, removed,
or reordered or when any build button changes, without adding vertical layout-shift tracking for text changes in other
rows.

#### Why

The realistic races—a build finishing, failing, or changing from Build to Rebuild/Retry, or a recipe row appearing,
disappearing, or moving—are already blocked by `ShownBuilds`. The remaining gap requires a non-button text line above
(such as a container check warning) to change row height in the exact ~16 ms frame before paint and move a paid button
under the pointer. Because GPUI lays out wrapped text after `render()`, catching vertical shifts reliably requires
prepaint bounds-tracking across two scrolling views (Settings and Launcher), or snapshotting all row text (which would
cause false pauses on age ticks and step updates). That complexity outweighs a rare sub-second race with small,
reversible cost, consistent with `R-5NHH8` and `RowMenu::header_drawn`.

#### What the user would still run into

A text-only height change inside a recipe row above can shift a lower paid build button during a single frame without
pausing clicks. Tracking each button's painted vertical position relative to its list in prepaint would avoid this, so
it is avoidable, but small because the common triggers are already guarded, the remaining single-frame coincidence is
rare, and no user work is lost.

#### Doubts

Because paid snapshot builds start immediately without a confirmation dialog, a strict reading of stray-click protection
could favor tracking button positions in prepaint, though the cost/complexity tradeoff favors stopping here.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

I am in Settings → Recipes or New sandbox with several recipes. Just as I click, a status or warning line inside a
recipe row above changes height and pushes a paid build button below down by a line. Only a click landing in the
fraction of a second before the screen redraws is at issue here; a click right after the screen redraws would still hit
the moved button either way.

#### Decision

Leave paid snapshot build button protection as is: keep pausing clicks for one frame when recipes are added, removed, or
reordered or when any build button changes, without adding vertical position tracking for text changes inside other
rows.

#### Why

Member A sharpened the key user tradeoff: a one-frame (~16 ms) pause only stops input arriving before paint, not clicks
during human reaction time after a layout shift appears, while a longer pause would make buttons feel sluggish. All
common structural changes—builds starting, finishing, or failing, buttons changing meaning, and recipes being added,
removed, or reordered—are already guarded by `ShownBuilds`. Closing the remaining text-only height-shift gap across two
scrolling views (Settings and New sandbox) requires new prepaint bounds-tracking machinery in GPUI (as Member B
acknowledged in doubting its cost), which is disproportionate for a narrow ~16 ms race that loses no work and matches
`R-5NHH8`.

#### What the user would still run into

A text-only height change inside a recipe row above can shift a lower paid build button during a single frame without
pausing clicks. Tracking each button's painted vertical position relative to its list in prepaint would avoid this, so
it is avoidable, but small because the common triggers are already guarded, the remaining single-frame window is rare,
and no user work is lost.

#### Doubts

None.

#### What changed

Kept Option A. Member B's best point—that longer warnings or disappearing host lines can shift a paid button into
another control's spot—still hits the same two constraints Member A and I noted: a one-frame pause does not protect
human reaction time after the shift is drawn, and prepaint position tracking across two scrolling surfaces is high
complexity for an unverified 16 ms edge case.

Option: A Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

I built a sandbox snapshot for a recipe, then decided to run it in containers on my own machine, partly to stop paying
Tensorlake. The recipe still says "Snapshot built", and I'm told that snapshot storage bills. I look for a way to delete
it and find none. My choices are to delete the recipe and type it in again, or to pay for another build. That would
irritate me out of proportion to the money.

#### Decision

On a recipe whose base runs only in containers, say that the snapshot is left from the previous base and isn't used, and
offer **Delete snapshot** with a confirmation. The same button retries any old cleanup that is still pending, and the
text no longer promises a retry "on the next build".

#### Why

Farhelm created something that costs money, so it should offer a way to remove it. The missing button is an oversight,
not a limit.

I'd not delete it automatically when the base changes. Someone trying out containers may switch back, and rebuilding
costs money. A written rule keeps the snapshot for that reason or a similar one, and an explicit button respects it.

Deleting a recipe already removes its snapshots safely, including retries and key problems, so most of the hard part
exists. `leftover-build-cleanup-no-retry.md` asks for nearly the same button and should be handled together.

#### What the user would still run into

The snapshot keeps billing until I press the button. Automatic deletion would avoid that at the risk of an unwanted paid
rebuild. It is small, because the row now says so.

#### Doubts

The switch is uncommon and the storage cost probably low, so ordinary triage would also be defensible. That the snapshot
bills rests on Farhelm's own texts.

Option: C Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I've moved a recipe to a container so I can run it on my own machine. I want to keep the packages, credentials and other
settings I put into it. I don't expect to have to delete and recreate that recipe to stop paying for its old cloud
snapshots.

I might also be trying containers temporarily and want the snapshots available if I switch back.

#### Decision

Keep the snapshots by default, explain that they're unused and may still incur charges, and offer a confirmed action to
remove the recipe's unused Tensorlake resources without deleting the recipe. Give unfinished cleanup its own retry
action.

#### Why

Changing a recipe shouldn't implicitly destroy something that took time and money to build. Equally, keeping a recipe
shouldn't oblige me to keep paying for storage I no longer use.

Switching back and rebuilding isn't a satisfactory workaround. It replaces one snapshot with another. There can also be
a second snapshot prepared for launching sessions, and older resources awaiting deletion.

Farhelm already records these resources and has cleanup machinery for recipe deletion. A separate cleanup action needs
to preserve the recipe, protect running work, identify what will be removed, and retain records of anything it cannot
confirm was deleted. That's worthwhile complexity for giving users control over continuing charges.

#### What the user would still run into

Tensorlake may refuse deletion or the saved account key may no longer reach the resources. Farhelm must then explain the
problem and keep the outstanding cleanup visible. Removing a snapshot also means paying for a new build if I later need
it again.

#### Doubts

I haven't established the actual storage charge. The decision rests on Farhelm's own billing warnings and the lack of an
independent removal action.

Option: C Confidence: confident Limits: necessary

### Q6: C, first answer

#### As the user

I built a Tensorlake snapshot for a recipe, then later switched that recipe to a container-only image. Farhelm warns me
that Tensorlake snapshot storage is billed, and the recipe row still lists my old snapshot—but offers no button to
delete it. If an earlier cleanup failed, the row also promises Farhelm will retry "on the next build," which can never
happen for a container-only base. To stop paying for the unused snapshot through Farhelm, I would have to delete my
whole recipe and re-enter it, or switch back and pay for another build.

#### Decision

Plan a follow-up to label any leftover Tensorlake snapshot on a container-only recipe as unused, fix the impossible "on
the next build" cleanup text, and provide a confirmed Delete snapshot action on the recipe row that removes the unused
snapshot and retries any pending cleanup without deleting the recipe.

#### Why

Trapping users with an ongoing billed cloud resource they can only remove by destroying their recipe—while showing a
false "on the next build" promise—violates reliability and truthful messaging. Unlike Q2, this queue item stands on its
own and does not wait on a broader finding, so sending it back to triage adds a round without changing the answer.
Keeping the snapshot on Save (`R-8T4SM`) while offering an explicit confirmed delete on the row protects accidental or
temporary base switches, rescues already-switched recipes, and reuses the helm's existing Tensorlake snapshot deletion
and cleanup sweep.

#### What the user would still run into

Users still need to click Delete snapshot rather than having Save auto-delete it; prompting during Save would avoid
forgetting, which is small and arguably worse when someone is only trying a base change. Without a matching saved
Tensorlake API key, Farhelm cannot confirm deletion on Tensorlake, which is necessary because Tensorlake requires the
owning account's key.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q7: A, first answer

#### As the user

I delete a big leftover container in Settings. After 20 seconds Farhelm says that it is still working on it. I wait and
watch the list. The container stays there, with a Delete button that works, so I assume it's still busy or has failed.
Only if I think of pressing Refresh, which stands beside another heading, do I learn that it was gone long ago.

#### Decision

Update the list by itself once a slow deletion ends. The container and its message go when it is gone. If the deletion
fails after all, the message says so.

#### Why

The maintainer has decided that what's on screen should catch up once the situation is over, and that a Delete that
fails late must not go unreported. This is both. The previous version of the app cleared the row by itself, so it is
also a step backwards.

Large containers are what people clean up here, so passing 20 seconds isn't exotic. The deletion already continues in
the helm, which signals when it succeeds.

The list shouldn't be read again on every update, because each reading asks every container host. It should be read
once, when that deletion ends.

#### What the user would still run into

If the host becomes unreachable meanwhile, Farhelm can't say whether the container is gone. That is necessary, because
only the host knows.

#### Doubts

The helm's present signal doesn't say which deletion ended and is given only on success. Reporting a late failure
therefore needs a small addition there. I also couldn't confirm that the signal reaches the app when nothing else on
screen changes. If the failure part grows large, automatic removal alone is still worth doing.

Option: C Confidence: confident Limits: necessary

### Q7: A, final answer

#### As the user

I delete a leftover container and am told after 20 seconds that the cleanup carries on. I keep Settings open and wait.
The container stays listed with a working Delete, so I assume it's still busy or has failed. Nothing tells me that I
have to press Refresh, which stands beside another heading.

#### Decision

Have Farhelm report how a slow deletion ended. On success the container and its message go by themselves. On failure I'm
told why.

#### Why

Watching host updates doesn't work, because a leftover without an entry in Hosts changes nothing the app is sent. So the
part that does the deleting must say when it is done. The app already receives other completions this way, such as
finished sign-ins, and notices from the helm. This follows an existing pattern, although it is new work.

It also covers the late failure, which today reaches only the log. The maintainer named a Delete that fails unmentioned
after 20 seconds as one of the silent failures to fix.

Nothing is lost today, and that is the argument for leaving it. But someone cleaning up is asking exactly one question,
"is it gone?", and Farhelm knows the answer and shows the wrong one.

#### What the user would still run into

If the host can't be reached, Farhelm can't say whether the container is gone. That is necessary, because only the host
knows.

#### Doubts

I haven't measured the size. If it grows beyond a small signal, naming Refresh in the message is a fair minimum.

#### What changed

My first answer suspected that the signal might not reach the app, and that is now confirmed. I move from C to Member
B's decision. Member C is right about the mechanism, but overstates the cost, since such completions already have a
pattern.

Option: other Confidence: confident Limits: necessary

### Q7: B, first answer

#### As the user

I confirm Delete, wait 20 seconds, and learn that cleanup is continuing. I leave Settings open. Minutes later the
container is still there with a working Delete button. I can't tell whether it's still being removed, removal failed, or
the list is simply old.

I'd expect the list to catch up and tell me if anything went wrong.

#### Decision

Have the helm report the eventual outcome of a slow deletion. Update the affected list automatically, keep the pending
action identifiable, and show the reason if deletion fails.

#### Why

The proposed host-update approach misses an important case. An unregistered leftover can disappear without changing a
single host. Its successful removal wakes the helm's update machinery, but the desktop receives only changes to the
collections it subscribes to. Leftover containers aren't one of them. A late failure can reach only the log.

I'd give cleanup completion a signal of its own, covering both containers with host entries and those without. That
avoids repeatedly querying every container host on unrelated updates. The existing checks for a newer successful listing
that actually covered the relevant host are worth keeping.

Manual Refresh should remain available, with wording that makes clear it also refreshes leftovers.

#### What the user would still run into

An unreachable host can prevent Farhelm from confirming the result. The last known information should remain, clearly
marked as such. After closing and reopening Settings, a fresh listing should establish what remains.

#### Doubts

The simplest implementation might depend on how the helm reports other long-running operations. I wouldn't rely on
ordinary host changes alone.

Option: other Confidence: confident Limits: necessary

### Q7: B, final answer

#### As the user

I delete a leftover container, wait 20 seconds and learn that cleanup continues. I leave Settings open. Several minutes
later the same container still offers Delete. I can't tell whether cleanup succeeded, failed or is still running.

Pressing Refresh can tell me whether the container remains. It can't tell me why a cleanup failed.

#### Decision

Have the helm report the eventual outcome of slow cleanup for both registered and unregistered containers. Update the
affected list automatically and report late failures even if I've left Settings.

#### Why

Watching host changes alone cannot deliver this. Removing an unregistered container can leave every collection the
desktop subscribes to unchanged.

The more important reason to establish completion reporting is that a late failure otherwise reaches only the log. A
fresh listing cannot recover that explanation. Farhelm already has a precedent for retaining late session-operation
failures in notices, although cleanup needs its own identification and handling.

Report completion for the particular cleanup. Avoid repeatedly checking every container host because unrelated activity
occurred. While cleanup is known to be running, show that on the affected row and withhold another Delete there.

#### What the user would still run into

A host that stops answering may leave the outcome uncertain. Farhelm should distinguish that from a confirmed failure
and keep Refresh available. Only fresh evidence from the host can settle the uncertainty.

#### Doubts

None about the desired outcome. The implementation requires more work than the original option C suggests.

#### What changed

C correctly identifies the extra machinery required. I still favor building it because manual Refresh cannot retrieve a
late failure's reason. The same need arises for sandbox cleanup, which makes shared completion reporting more
worthwhile.

Option: other Confidence: confident Limits: necessary

### Q7: C, first answer

#### As the user

In Settings → Containers, I delete a leftover container and the host takes more than 20 seconds to respond. Farhelm
tells me the host did not answer within 20 seconds, cleanup carries on, and the list will show whether it is gone when
read again. A few seconds later the deletion finishes in the background, but the container stays listed with its Delete
button and message until I press Refresh.

#### Decision

Leave leftover container listing as manual Refresh after a slow deletion rather than planning a follow-up to re-read
automatically on host updates.

#### Why

Checking `crates/farhelm-helm/src/environment/podman.rs:1340` and `ui_channel.rs:829-858` shows that Option C's premise
does not actually work for unregistered leftover containers: when `delete_leftover` succeeds after 20 seconds and calls
`events.bump()`, `Channel::changes()` only diffs pushed collections (`Hosts`, `Sessions`, `Recipes`, `RecipePlaces`),
finds no diff for an unregistered container, and pushes nothing to the GUI. Watching host updates in
`Containers::follow` would only catch row-backed leftovers (whose host leaves `Hosts`), not unregistered leftovers.
Truly auto-clearing unregistered leftovers would require either new helm/UI-channel push machinery or SSH polling of
every container host—high complexity for a rare >20-second deletion where nothing is lost, the message is honest, and
Tensorlake leftover sandboxes likewise wait for Refresh.

#### What the user would still run into

After a slow (>20-second) deletion finishes in the background, the container and timeout message stay visible until the
user presses Refresh—and Refresh sits beside "Container hosts" while the timeout text says "when it is read again"
rather than naming Refresh. Pushing leftover cleanup completions (or polling) and naming Refresh in the message would
avoid this, so it is avoidable, but small because >20-second leftover deletions are rare, nothing is lost, and Refresh
clears both.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q7: C, final answer

#### As the user

In Settings → Containers, I delete a large leftover container. After 20 seconds Farhelm tells me cleanup is still
running and will show when the list is read again. I leave Settings open. Minutes later the container is still listed
with a working Delete button and the same message, so I cannot tell whether cleanup is still running, finished long ago,
or failed silently—and even pressing Refresh after a late failure leaves the container sitting there claiming cleanup is
still carrying on.

#### Decision

Plan a follow-up so the helm tracks and reports the eventual completion or failure of a slow leftover container
deletion, updating the open Containers list automatically once it ends and showing the failure reason if it fails, while
keeping manual Refresh clearly available.

#### Why

In Round 1 I verified that `podman.rs:1340`'s `events.bump()` produces no UI-channel diff for unregistered leftovers, so
Option C as written would not work—and stopped there. Members A and B convinced me I underweighted two real user
problems: (1) large leftover containers legitimately exceed 20 seconds, and leaving a finished deletion on screen with
an active Delete button regresses from the old app; (2) worse, if the slow deletion _fails_ after 20 seconds, the helm
only logs it, so even pressing Refresh leaves the container listed under the false "cleanup carries on" message
forever—violating the maintainer's ruling against silent late delete failures (`2026-12-24-no-silent-failures.md`).
Adding a lightweight helm cleanup-status/completion push for slow leftover deletions (covering both row-backed and
unregistered leftovers) lets the GUI re-read once when cleanup finishes without polling every container host on
unrelated updates, and surfaces late failures cleanly.

#### What the user would still run into

If the container host becomes unreachable while cleanup runs, Farhelm cannot confirm whether the container is gone until
the host can be reached again. That is necessary because only the container host knows.

#### Doubts

The cleanest wire shape (a small pushed cleanup-status collection like Tensorlake's or a lightweight completion
counter/event) should be checked against existing UI-channel conventions when planning.

#### What changed

Changed from Option A to `other` (aligned with Member B, and fulfilling Member A's user goal without Option C's broken
host-update mechanism), and Limits from `small` to `necessary`. I realized that leaving manual Refresh as is does not
merely delay clearing a finished container—it also leaves a late failure silently logged while the UI keeps claiming
cleanup is still running even after Refresh.

Option: other Confidence: confident Limits: necessary

### Q8: A, first answer

#### As the user

I delete a leftover sandbox in Settings, and it takes longer than 20 seconds. The row says "Cleaning up…". The cleanup
finishes, but the row and the message stay until I press Refresh. This is the container case from Q7 in the list next
door, and I'd expect both to behave alike.

#### Decision

Include the leftover sandboxes list in the Q7 follow-up, so that it too updates when a slow cleanup ends. Nothing else
is needed.

#### Why

The report mentions this only as the cost of keeping the message readable, and Q7 asks only about containers. Fixing one
list and not its twin would leave a difference no user could explain.

The app avoids reading this list on every change because each reading goes through the whole Tensorlake account. One
reading when a cleanup ends respects that. The helm already records how each cleanup stands, so the list can show
success or failure without new bookkeeping.

I looked at the rest of the plan. The compact-row wording, the "Preparing…" order, credentials on offer in an open
editor, keyboard focus, and the paid-build guard all match what the maintainer decided. The report notes that nobody
tried these by hand. The automated tests cover them, and nothing here is risky enough to ask for more.

#### What the user would still run into

If Tensorlake can't be reached when the cleanup ends, the list may stay old until the next Refresh. That is necessary,
because the answer has to come from Tensorlake.

#### Doubts

I read this in the code and didn't see it running. If the maintainer turns down Q7, this should be left alone too.

Option: B Confidence: confident Limits: necessary

### Q8: A, final answer

#### As the user

I tab to Build snapshot in Settings and press Enter. The button vanishes and focus jumps to a neighbor, possibly another
recipe's Build. Unsure whether it worked, I press Enter again and may pay for a second build.

Separately, a leftover sandbox still says "Cleaning up…" long after it is gone.

#### Decision

- **(2a) Include:** in Settings, keep the button in place and busy while its build runs, as New sandbox does.
- **(3) Include if Q7 is built:** leftover sandboxes update when a slow cleanup ends.
- **(2b) Only as part of (3):** when the cleanup's result arrives, the "still running" message goes.
- **(1) Leave out:** the warning can't appear.

#### Why

**(2a)** This plan set out to prevent paid builds nobody chose. This one needs no unlucky timing, only a second Enter.
The other form already has the right behavior, so the fix is small.

**(3)** The two lists stand for the same thing, and sandbox cleanup is the slower one: it can take minutes. If Q7 isn't
built, this can stay, because its message at least tells me to press Refresh.

**(2b)** The contradiction needs the cleanup to end just after the timeout, or to fail later. Reporting the end resolves
both, so separate wording work isn't needed.

**(1)** Member C's disk warning depends on the recipe having a sandbox size. A container-only base has none, so the row
gives no warning, and the editor hides the whole Size section.

#### What the user would still run into

If Tensorlake can't be reached when the cleanup ends, the list may stay old until Refresh. That is necessary.

#### Doubts

Which control gets focus after Enter wasn't measured. It may not always be another Build button.

#### What changed

I add (2a), which I had missed. I checked (1) against the code and it doesn't hold.

Option: B Confidence: confident Limits: necessary

### Q8: B, first answer

#### As the user

I tab to Build snapshot in Settings and press Enter. The button disappears. If I press Enter again because I'm unsure
whether the first press worked, I don't want to start a paid build for another recipe.

Elsewhere in Settings, I might see “None found” under leftover sandboxes alongside a message saying cleanup is still
running. Those two messages leave me wondering which to believe.

#### Decision

Keep keyboard focus safely on the build I started, as New sandbox already does. Also distinguish an earlier cleanup
timeout from the current state of a leftover sandbox, and apply Q7's completion reporting to sandbox cleanup.

#### Why

The new protection against an unseen button doesn't help once a neighboring button has appeared and inherited focus.
Settings removes the running build's button, while New sandbox keeps it busy. The existing queue item
`build-snapshot-button-loses-focus.md` identifies this distinction. I'd settle it alongside Q5.

The sandbox tests explicitly preserve the timeout message even after the immediate follow-up read reports no leftovers,
and even when a later read reports failed cleanup. Keeping a refusal readable is sensible. Keeping a statement that
cleanup is still running after newer evidence contradicts it isn't. Describe the earlier delay in the past tense, then
give the current outcome.

The failed-deletion card heading mentioned in the report was already corrected at landing. I found no reason to reopen
that decision.

#### What the user would still run into

A failed account read cannot establish that a sandbox has gone. The warning should remain until Farhelm has better
information.

#### Doubts

Which control actually inherits focus depends on the layout. I couldn't establish that it would be another paid button
in every layout.

Option: B Confidence: confident Limits: necessary

### Q8: B, final answer

#### As the user

I start a paid build in Settings and press Enter again because I'm unsure the first press worked. I'd expect focus to
stay with that build.

When cleaning up a sandbox, I also shouldn't see both “None found” and a warning saying cleanup is still running, or a
failure beside a message suggesting I keep waiting.

#### Decision

Include **2a and 2b** independently. Keep focus safely with a running snapshot build and correct outdated sandbox
cleanup messages. Include **3** with Q7's completion reporting. Exclude **1**, because the proposed disk warnings are
already withheld.

#### Why

Settings removes the running build's button, whereas New sandbox keeps it busy. Keeping it in place avoids handing a
subsequent Enter to a neighboring control after the new screen has appeared.

For sandbox cleanup, preserve a genuine refusal long enough to read it, but replace a timeout's claim about continuing
work when newer information contradicts it. This correction stands even if automatic reporting is declined. With Q7,
report completion for both lists without polling.

I checked C's disk example through its callers. `RecipeView::disk_shortfall` requires an applicable size, which a
container-only base lacks. The editor constructs the warning inside the size section, but displays that entire section
only when `base.requires_size()` is true. Neither warning reaches the user in that case.

#### What the user would still run into

An unsuccessful account read can leave the cleanup outcome uncertain. Preserve the last reliable information and explain
that uncertainty.

#### Doubts

I couldn't establish which neighboring control receives focus in every layout. Keeping the running button avoids that
uncertainty.

#### What changed

C's example prompted a closer check of both display conditions. The surrounding code rules it out. A's argument for
applying Q7 consistently reinforces my earlier recommendation.

Option: B Confidence: confident Limits: necessary

### Q8: C, first answer

#### As the user

I have a recipe with an existing 20 GB Tensorlake snapshot. I edit the recipe to switch to a container-only base and
lower its disk size to 10 GB. Both the recipe editor before I save and the recipe row afterward warn me that the disk is
smaller than the snapshot and tell me to rebuild the snapshot before starting new sandboxes—even though a container-only
base cannot start sandboxes and has no Rebuild snapshot button.

#### Decision

Fold one missed pair of impossible "Rebuild" warnings into Q6's follow-up: stop showing the snapshot disk-shortfall
rebuild advice on the recipe row and in the recipe editor when the recipe's base cannot run on Tensorlake.

#### Why

Commit `d2e33cd67` removed `; rebuild it to apply` from the base and packages warnings in `settings/recipes.rs` when
`!rebuildable`, and `prepared.rs` already omits rebuild/retry promises when `!runs`. However,
`settings/recipes.rs:370-376` still emits `disk_shortfall_words.row` ("Rebuild before starting new sandboxes") on a
container-only recipe, and `settings/recipes/editor.rs:473-490` still emits `before_save` ("Until you choose Rebuild
snapshot...") regardless of the edited base. Fixing both is a few lines in the exact same code Q6's follow-up will edit.
Everything else in `recipes-and-containers-settings` is clean: the `R-DNXMR` and `R-2D97P` rule updates match maintainer
decisions, and keeping "Deleting…" / "Delete failed" on compact rows keeps terminology consistent with normal rows and
Hosts.

#### What the user would still run into

On compact rows, a screen reader hears "Deleting…" or "Delete failed" on the clock mark (with sandbox or container in
the hover help) rather than "Deleting sandbox…" / "Sandbox delete failed." Changing the mark's accessible name would
avoid that, and is small because normal rows and Hosts use the same short words.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q8: C, final answer

#### As the user

In Settings → Recipes, I tab to Build snapshot and press Enter; the button vanishes and focus jumps to a neighboring
recipe's Build button, where a second Enter starts a paid build I did not want. If I switch a recipe with a larger
Tensorlake snapshot to a container-only base with a smaller disk, both the editor and recipe row still tell me to
rebuild a snapshot that cannot be rebuilt. In Settings → Tensorlake, a slow leftover sandbox deletion can sit beside
"None found" while still claiming cleanup is running, and stays stale after cleanup ends until I press Refresh.

#### Decision

Plan follow-ups (folded into Q6 and Q7 where they overlap) for all four concrete gaps: (1) suppress impossible
disk-shortfall "Rebuild" advice on container-only recipes in the recipe row and editor (fold into Q6); (2) keep
Settings' Build snapshot button drawn and busy while building so keyboard focus never jumps to another recipe's paid
build button; (3) stop a timed-out sandbox deletion's "still cleaning up" message from contradicting a newer "None
found" or "Cleanup failed" state; and (4) apply Q7's automatic slow-cleanup completion update to leftover Tensorlake
sandboxes too so both cleanup lists behave alike.

#### Why

All four are verified in code and small:

- (1) `settings/recipes.rs:370-376` and `settings/recipes/editor.rs:473-490` still emit `disk_shortfall_words` ("Rebuild
  before starting new sandboxes" / "Until you choose Rebuild snapshot…") when the base cannot run on Tensorlake—a
  few-line fix inside Q6.
- (2a) `settings/recipes/build.rs:350-358` removes the button in `Surface::Settings` while keeping it busy in
  `Surface::Launcher` (`review_feedback_queue/build-snapshot-button-loses-focus.md`), creating a real keyboard trap on a
  paid action that is fixed in ~10 lines by matching the launcher.
- (2b) `tensorlake_sandbox_tests.rs:671-682` confirms that ignoring the immediate follow-up read leaves a 504 "still
  cleaning up" message visible right beside "None found" or a "Cleanup failed" row; distinguishing a 504 timeout from an
  ordinary refusal removes the contradiction.
- (3) Since Q7 adds automatic slow-cleanup completion updates for leftover containers, extending the same signal to
  leftover Tensorlake sandboxes (where the helm already tracks `OrphanCleanup`) keeps both Settings lists consistent; if
  Q7 is not taken, (3) drops with it while (1), (2a), and (2b) still stand.

#### What the user would still run into

If Tensorlake is unreachable when a slow sandbox cleanup ends, the list must wait for the next successful account
read—necessary because only Tensorlake can confirm the state.

#### Doubts

None.

#### What changed

Kept Option B and adopted Member B's verified findings (2a) and (2b) plus Members A and B's sandbox parity item (3)
alongside my Round 1 disk-shortfall finding (1), updating Limits to `necessary`. Checking `build.rs:350` confirmed that
Settings drops keyboard focus from Build snapshot onto a neighboring control while New sandbox already prevents this,
and checking `tensorlake_sandbox_tests.rs:671` confirmed the contradictory "None found" + "still cleaning up" state.

Option: B Confidence: confident Limits: necessary
