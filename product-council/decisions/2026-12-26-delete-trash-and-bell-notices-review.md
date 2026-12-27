# Checkout Trash retry failures and follow-ups after cleanup, notification, and copy-ID updates

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of delete-trash-and-bell-notices
- Commit: 2a5b277b33e1bbf1f302f07a645889a36a908409
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Six updates to cleanup notices, slow deletions, Checkout Trash, and notifications were recently made:

- **Keeping cleanup notices after Dismiss:** Cleanup notices produced when you **Delete** or **Replace** a session (such
  as the path to a code checkout left behind, or a container Farhelm could not confirm had stopped) are now saved in
  **Notifications** even when the action finishes right away or was started by an agent. Clicking **Dismiss** on the
  inline banner marks the saved notification as read instead of losing it.
- **Reporting failed agent-requested launches:** When an agent asks to start a sandbox or container, you approve it, and
  the launch later fails after the session that asked is no longer waiting (for example, because that session was
  deleted, lost its connection, or passed the 30-minute wait limit), **Notifications** now records the sandbox or
  container recipe, target location, and failure reason when cleanup removes the failed environment (when cleanup itself
  fails, the environment stays in **Hosts** instead).
- **Keeping slow sandbox and container Delete status visible:** When deleting a session inside a sandbox or container
  takes more than 20 seconds, Farhelm now keeps a status line visible on the session row, in its menu, and at the top of
  the session (including after a bulk **Delete**) saying deletion may still be happening, until another action starts or
  the session or host changes.
- **Reporting late whole-sandbox and whole-container Delete failures:** When deleting an entire sandbox or container
  under **Hosts** takes more than 20 seconds and then fails, Farhelm now posts the failure reason in **Notifications**
  unless **Hosts** already shows the failed deletion with a **Retry** button.
- **Showing real Checkout Trash errors:** When Farhelm cannot move a discarded checkout folder aside for background
  deletion, **Checkout Trash** (the list of discarded checkouts waiting to be removed) and its **Notifications** entry
  now show the real folder error instead of a generic unavailability message, and update that reason if a later
  **Retry** fails on the folder.
- **Copying IDs from notifications:** Notification entries about a dropped Claude conversation or leftover Podman
  containers now include keyboard-accessible **Copy** buttons so you can copy the conversation ID or container IDs
  without typing them by hand.

Two follow-up questions came up afterward:

1. **What Checkout Trash and Notifications should show when Retry fails before or after checking the folder:** Suppose
   you discard a checkout, Farhelm cannot move or delete that folder (for example, because of a permissions error), and
   both **Checkout Trash** and **Notifications** show that failure reason and time alongside a **Retry** button. Later
   you click **Retry**, and it fails in one of two ways: either _before_ Farhelm checks that folder at all (for example,
   because Farhelm cannot read its saved session records on that host to see which folders are still in use), or _after_
   Farhelm checks the folder (and moves it aside for background deletion if it had not been moved yet) and then cannot
   start deleting it because the background cleanup worker on that host has stopped while Farhelm's service is still
   running. Today, **Retry** shows the new error immediately where you clicked, while the **Checkout Trash** row and its
   saved **Notifications** entry keep showing the earlier folder error in both cases — even though Farhelm's written
   rule says without exception that any later failed **Retry** replaces the stored reason and time. Should Farhelm leave
   both the app and the written rule alone, keep the app as it is and narrow the written rule to match, replace the
   stored reason on every failed **Retry** (including errors before checking the folder), or split the two cases so
   errors before checking the folder keep the earlier folder error while a stopped background cleanup worker replaces
   it?
2. **Anything else needed after these six updates:** Beyond item 1, does anything else across the saved cleanup notices,
   failed agent-requested launch notices, slow sandbox or container **Delete** status lines, late whole-sandbox or
   whole-container **Delete** notices, **Checkout Trash** error reporting, or notification **Copy** buttons need a fix,
   follow-up, or decision?

## As the user

1. I discarded a checkout, Farhelm could not remove it because of folder permissions, and both **Checkout Trash** and
   **Notifications** tell me why with a **Retry** button. I fix the permissions and click **Retry**. If a temporary
   problem reading saved session records on the host stops **Retry** before Farhelm even looks at the folder, I see that
   new error right under the button I clicked, and I want the row and **Notifications** to keep showing the earlier
   permissions error so I know Farhelm has not rechecked the folder yet. On the other hand, if Farhelm checks the folder
   and moves it aside for background deletion, and then fails because its background cleanup worker on that host has
   stopped, leaving "permission denied" on the row and in **Notifications** is misleading — it sends me back to check
   folder permissions when no **Retry** can succeed until Farhelm's service on that host restarts.
2. I delete sessions and sandboxes, dismiss inline banners to keep working, and later check **Notifications** to find a
   leftover checkout path or a late deletion failure. When a sandbox **Delete** runs slowly, the row tells me it may
   still be happening instead of going quiet, and when a notification mentions a dropped Claude conversation ID or
   leftover Podman container IDs, I can copy them with a button instead of typing long IDs by hand. Nothing in these six
   updates leaves me stuck in ordinary use.

## Decision

1. **Keep the earlier folder error when Retry fails before checking the folder, replace it when the background cleanup
   worker has stopped, and update the written rule for both — confident:** When **Retry** on a failed **Checkout Trash**
   entry fails before Farhelm checks that folder (for example, because Farhelm cannot read its saved session records on
   that host), keep the earlier folder error and time on the **Checkout Trash** row and in **Notifications** while
   continuing to show the new **Retry** error immediately where you clicked, and update Farhelm's written rule to state
   this exception. When **Retry** gets past checking or moving the folder and then fails because the host's background
   cleanup worker has stopped, replace the stale folder error and time on the **Checkout Trash** row and in
   **Notifications** with the stopped-worker reason so you see what is actually blocking removal now.
   - _Why alternatives were turned down:_ Overwriting the folder's stored reason when **Retry** fails before checking
     the folder was turned down because a temporary host error would erase a real, actionable folder diagnosis even
     though Farhelm never checked the folder. Leaving the written rule contradicting the app was turned down because
     Farhelm's written rules are expected to match what the app does. Leaving the stopped-worker case unfixed alongside
     earlier failures was turned down because once Farhelm has checked or moved the folder and hit a stopped background
     worker, continuing to blame an old folder error sends you looking in the wrong place when fixing the folder will
     not unblock removal until Farhelm's service on that host restarts. Saving temporary **Retry** failures separately
     on the host alongside the folder's earlier error was turned down because it adds a second stored failure history
     for a rare error that is already shown right where you clicked and reappears if you click **Retry** again.
   - _Limits:_
     - If **Retry** fails before Farhelm checks the folder, reopening Farhelm or opening it in another window drops that
       temporary **Retry** error, leaving only the folder's earlier reason and time. Saving those failed **Retry**
       errors separately on the host would avoid this, so it is avoidable; it is small because it requires a host error
       during **Retry** on an already-failed folder, the earlier folder diagnosis remains accurate, and **Retry** stays
       available and shows the current error if pressed again.
     - While the host's background cleanup worker has stopped, **Retry** still cannot finish deleting the folder until
       Farhelm's service on that host restarts (necessary because that stopped background worker is what performs
       deletion).
2. **Nothing else needed beyond item 1 — confident:** Leave the rest of the six updates as they are, with no additional
   follow-up needed once item 1 is handled.
   - _Why alternatives were turned down:_ Automatically clearing a slow session **Delete** row's status line when a late
     failure arrives, adding late-failure **Notifications** entries when removing an ordinary SSH host (as opposed to a
     sandbox or container), merging the two notices from a failed checkout discard, or adding delivery tracking for
     every interrupted agent-requested launch were turned down because those boundaries were already chosen when these
     updates were planned, keeping slow **Delete** consistent with ordinary session deletions and keeping the scope
     focused on sandboxes and containers. Updating user-guide pages immediately was turned down because user-guide pages
     are updated separately rather than as part of individual code fixes.
   - _Limits:_
     - A slow sandbox or container session **Delete** (taking more than 20 seconds) can still say on its row that
       deletion may still be happening even after a late failure arrives in **Notifications**, until you start another
       action or the session or host changes. Clearing the row line on late failure would avoid this, so it is
       avoidable; it is small because it requires a deletion taking over 20 seconds that later fails, **Notifications**
       already gives the failure reason, and it matches how ordinary session deletions behave.
     - Certain narrow failures during an agent-requested sandbox or container launch still produce no notification when
       Farhelm tries to deliver the failure while it still believes the requesting session is waiting — specifically if
       the agent's own command was killed, the agent gave up waiting just before Farhelm's 30-minute limit, or the
       connection dropped while delivering the failure — or if Farhelm quits or crashes. Extra delivery tracking would
       avoid some of these (while an abrupt quit or crash is necessary), and the remaining gap is small because it
       requires those unusual timing or connection failures alongside a failed launch.
     - Late failures when removing an ordinary SSH host (rather than a sandbox or container) still appear only in the
       log rather than in **Notifications** (avoidable by adding notices for ordinary SSH hosts too; small because late
       SSH host removal failures are uncommon and were deliberately left outside these sandbox and container updates).
     - A session **Delete** that tries to discard a checkout and fails can produce two **Notifications** entries — one
       for the session **Delete** outcome and a **Checkout Trash** entry with the folder move error and **Retry**
       (avoidable by merging them; small because each carries distinct information and updating the folder error does
       not trigger a new unread alert).
     - Notification entries saved before this update remain text-only without **Copy** buttons for conversation or
       container IDs (necessary because older entries did not store those IDs separately from the message text, and
       small as a one-time transition).
     - User-guide pages describing which notices stay in **Notifications** and when **Hosts** offers **Retry** are not
       updated yet (avoidable by editing documentation immediately; small because the app shows the notices and
       **Retry** actions directly and documentation updates catch them up separately).

## Why

1. **Splitting pre-check Retry errors from stopped-remover failures (Q1):** For the user, what matters is seeing the
   truth about what blocks folder cleanup right now without erasing a real folder diagnosis when Farhelm never touched
   the folder. In `crates/farhelm-supervisor/src/service/core.rs` (`delete_checkout_trash`), two whole-request database
   reads — `store::session_directory_paths` and `working_copies::all_working_copies` inside
   `crates/farhelm-supervisor/src/checkout_trash.rs` (`delete_with_timing`) — can fail before any per-entry folder check
   or move runs. Keeping the earlier folder failure in those cases preserves the actionable filesystem reason, while the
   GUI already reports the refused Retry reply immediately in both Checkout Trash and Notifications (`kept.notices` in
   `crates/gui/farhelm-gui/src/trash.rs`, rendered under Retry in `rail_notices.rs`), so nothing fails silently. By
   contrast, `remover.enqueue(batch.queued)` runs _after_ `delete_with_timing` has checked or moved the eligible folders
   aside. When the background trash remover has ended (`pending.ended == true`), `remover.enqueue` returns `Err`, the
   queued IDs stay out of `remover.succeeded`, and `Remover::annotate` in
   `crates/farhelm-supervisor/src/service/trash_remover.rs` checks `pending.failures.get(&entry.id)` before
   `entry.removing && pending.ended` — hiding the stopped-remover state behind an outdated permission or move error.
   Clearing or replacing the failure entries for `batch.queued` on that `enqueue` failure uses the existing failure
   mechanism with no new persistent state and costs only a few lines plus a test. Clarifying
   `crates/farhelm-supervisor/src/checkouts/trash/CONTRACT.md` (`R-KVBZ1`) for both outcomes brings the written rule
   into step with the app, matching the maintainer's 2026-12-24 rulings on truthful messages, no silent failures, and
   fixing wrong written rules.
2. **Approving the rest of `delete-trash-and-bell-notices` (Q2):** All six planned commits (`#6816`, `#6820`, `#6825`,
   `#6834`, `#6837`, `#6843`) landed cleanly and are covered by unit, integration, golden, and smoke suites. Because
   `#6820` and `#6834` landed together on `main`, the two-PR schema-step release warning is moot. Every remaining caveat
   (a slow sandbox/container Delete keeping its neutral status line on late failure until another action starts, narrow
   agent-launch delivery gaps, ordinary SSH host removals staying log-only, and two notices for one failed discard) was
   explicitly accepted at planning. Nearby issues (`review_feedback_queue/leftover-container-delete-speaks-of-host.md`
   and `closing-bell-resolves-unseen-notices.md`) are already tracked separately, and updating user-guide pages
   (`session-list.mdx`, `stop-restart-resume.mdx`) belongs to the dedicated docs refresh rather than a code plan.

## Where the members differed

- **Q1 (Checkout Trash Retry failures — chair correction to script readout):** In round 1, Members A and C picked Option
  B (confident: keep the app as is and narrow `R-KVBZ1` for pre-check failures, though A noted in Doubts that a dead
  background remover would keep blaming the earlier cause and C noted the stopped-remover `enqueue` case as an avoidable
  small limit), while Member B picked `other` (confident), separating pre-check database failures from a stopped
  background remover after `delete_with_timing` has already moved or verified the folder. After the chair verified that
  call sequence in `core.rs`, `checkout_trash.rs`, and `trash_remover.rs` for round 2, both Members A and C switched to
  `other` (confident), adopting Member B's split. Member A added that a successful move does not always prove the older
  problem is gone (the earlier failure could have been in deleting files rather than moving), yet the stopped-remover
  reason is still the right one to show because it blocks every further Retry now. Because `scripts/product-council.ts`
  compares option letters only and never treats `other` answers as agreement, it reported "no majority" for round 2;
  reading the final answers corrects that to **3–0 confident** on the exact same split decision. The best argument
  against doing the stopped-remover code fix (and for sticking with Option B's rule-only edit) is that hitting a crashed
  background remover on an already-failed trash entry is very rare and Retry's immediate reply already appears in both
  Checkout Trash and Notifications, so even a few lines of code could be seen as unneeded for such a rare edge case.
- **Q2 (anything else needed):** All three members agreed from the start in round 1 on Option A (confident, with only
  small limits), so Q2 did not need a second round. The best caveat against closing out with no other follow-ups is that
  a slow (>20s) sandbox or container Delete row still keeps its neutral "may still be happening" line after a late
  failure arrives in Notifications, the user-guide pages wait for the next docs refresh, and verification used automated
  Linux tests with stand-ins rather than manual macOS or live cloud sandbox checks.

## Members' answers

### Q1: A, first answer

#### As the user

I press Retry on a checkout Farhelm couldn't remove, and the host has an unrelated hiccup. A new error appears where I
pressed. The row still gives the earlier reason, such as a permission problem, with its original time. I'd read the new
error and try again. The old reason still helps, because it is the last thing known about that folder. I'd mind only if
the new error were hidden, and it isn't.

#### Decision

Keep what the app does. Correct the written rule in one sentence: a Retry that fails before Farhelm tries the folder
keeps the earlier reason, and the new error is shown as Retry's own answer.

#### Why

The brief understates what the user sees. The app keeps the refused Retry's error for that checkout, and Notifications
shows it on the entry too, beside the stored reason. So the failure isn't silent.

Replacing "Permission denied" with a passing database error would hide the reason the user can act on.

The rule says without exception that a later failed Retry replaces the reason, which is false here. The maintainer wrote
that when the spec and the implementation disagree, "we always want to bring it into consistency". One sentence does
that. C would add code for a rare case and make the row less useful.

#### What the user would still run into

- After the app is restarted, or in another window, only the older reason shows, with its time. Nothing fundamental
  requires this. Removing it means storing the second error on the host. A typical user wouldn't meet it, and pressing
  Retry again gives the current error.

#### Doubts

If the background remover has died, every Retry fails the same way while the row blames the older cause. Each Retry
still says so.

Option: B Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

My checkout couldn't be removed because of its permissions. I fix them and press Retry. If the host's database is
briefly unreadable, Farhelm never looks at the folder, so the old reason still stands. But if Farhelm gets past that and
finds that its background remover has stopped, "check ownership and folder permissions" is no longer useful advice. I'd
check permissions again for nothing, when no Retry can work until Farhelm's service on that host restarts.

#### Decision

If Retry fails before Farhelm looks at the folder, keep the earlier reason. If Retry gets as far as background removal
and the remover has stopped, show that as the reason on the row and in Notifications. Correct the written rule to say
both.

#### Why

The user needs to know what blocks removal now. A failed database read says nothing about the folder. A stopped remover
blocks every further Retry, so it is the right reason to show.

Farhelm already shows this reason when the remover stops during a removal, and for a waiting folder with no earlier
failure. Only an earlier failure hides it. The fix records the new failure for the folders that Retry was about to
queue, using the existing mechanism. It is a few lines and a test, with no new state.

It is very rare, and I wouldn't start a project for it. But the rule needs a small edit anyway, and the alternative is
to write down an exception that leaves wrong advice on screen.

#### What the user would still run into

- After reopening the app, a Retry that failed before reaching the folder shows only the older reason and time. Storing
  that error separately would fix it. It is rare, and pressing Retry again gives the current error.

#### Doubts

None.

#### What changed

I had treated both cases as one. B is right that the stopped remover comes later. I'd put the reason slightly
differently: a successful move doesn't always prove that the old obstacle is gone, because the earlier failure may have
been in deleting the files. The new reason is still better, because it is what blocks removal now.

Option: other Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I fixed the permissions on a checkout and clicked Retry. Farhelm says it couldn't read its database. I'd want to know
that it hasn't checked my fix yet. But if it successfully moved the folder and then couldn't start deleting it, telling
me about the old permissions problem would send me looking in the wrong place.

#### Decision

Keep the previous folder error and time when Retry fails before checking that folder. Once Farhelm has successfully
moved or verified the folder but cannot start background deletion, show that new failure in Checkout Trash and
Notifications.

#### Why

The brief groups two different outcomes together. The database reads can fail before Farhelm attempts anything on the
folder. The background remover's `enqueue` runs **after** `resume_retirement` can successfully complete the previously
failed rename.

In the first case the old reason remains useful, and the new refusal already appears where the user acted. Clarify
R-KVBZ1 accordingly. In the second case Farhelm has evidence that the old obstacle is gone. Record the stopped remover
against the affected entries using the existing failure mechanism. Neither case needs a second persistent error history.

#### What the user would still run into

After reopening the app, the user can lose the separate explanation that a Retry couldn't start. Saving request failures
separately would prevent that. It's small because it requires a failed cleanup followed by a whole-request failure, and
the original diagnosis and Retry remain available.

#### Doubts

None.

Option: other Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I fix a permission problem and click Retry. If Farhelm can't even check the folder, I'd want the earlier diagnosis to
stay available. If it successfully moves the folder but can't start deleting it, I'd want to know I've fixed the first
problem and what I'm waiting for now.

#### Decision

Keep the previous folder error and time when Retry fails before checking the folder. Replace them in Checkout Trash and
Notifications when the folder passes its checks but background deletion cannot start.

#### Why

The earlier diagnosis is useful only while it remains the last thing Farhelm established about the folder. A successful
move changes that.

The distinction is straightforward to implement. The database reads happen before the per-folder work. By the time
`enqueue` refuses because the remover stopped, Farhelm has the exact IDs ready for removal. Record the new failure for
those IDs using the existing failure mechanism. Clarify the written rule for both outcomes.

#### What the user would still run into

After reopening the app, the separate explanation that a Retry couldn't get past the database reads can disappear.
Retaining it would require saving request failures separately. This is small because it requires an already-failed
cleanup and another failure before the folder can be checked. The earlier diagnosis and Retry remain available.

#### Doubts

None.

#### What changed

A and C correctly point out that both surfaces already show the immediate refusal. That makes the stopped-remover
problem less serious. I still favor fixing it because a successful move makes the previous diagnosis misleading, and
Farhelm already knows exactly which entries need updating.

Option: other Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I discarded a checkout, Farhelm couldn't move or remove it because of a permission error, and both Checkout Trash and
Notifications show that reason with a Retry button. Later I click Retry, and a broader problem on the host—like a
temporary database error—stops the request before Farhelm even touches the folder. I see the new error immediately right
under the button I clicked. I wouldn't want that temporary hiccup to overwrite "permission denied" on the row and in
Notifications, because the folder itself still has that permission problem and Farhelm never rechecked it.

#### Decision

Keep the current behavior: a Retry that fails before checking the folder reports the new error where you clicked while
leaving the folder's earlier reason on the row and in Notifications. Update Farhelm's written rule in a small follow-up
so it matches this behavior.

#### Why

Preserving the folder's earlier error is better for the user than replacing a specific filesystem diagnosis with a
transient host database failure. Both Checkout Trash and Notifications already display the refused Retry reply
immediately (`kept.notices` in `trash.rs`, rendered under Retry in `rail_notices.rs`), so nothing fails silently.
Changing the code (Option C) would hurt the common transient-DB case. Leaving the written rule contradicting the code
(Option A) goes against the maintainer's 2026-12-24 ruling on wrong written rules: agents treat `CONTRACT.md`
(`R-KVBZ1`) as binding and will keep flagging or "fixing" the mismatch. A two-sentence rule clarification costs almost
nothing.

#### What the user would still run into

If the host's background trash remover dies mid-run, the user fixes the folder's permissions, and Retry moves the folder
aside before failing to enqueue removal, closing and reopening Farhelm still shows the earlier permission error instead
of saying the background remover stopped. Nothing fundamental prevents clearing the stale entry on enqueue failure, so
this is avoidable, but small: it requires an internal worker crash after a prior failure on that folder, and Retry's
immediate reply already tells the user removal will resume on supervisor restart.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I fixed the permissions on a failed Checkout Trash folder and clicked Retry. If a temporary host database error stops
Retry before Farhelm checks the folder, I see that error right where I clicked, and I want the row and Notifications to
keep showing the earlier permission problem until the folder is actually checked. But if Farhelm moves the folder aside
and then fails to start background removal because the background remover stopped, leaving "permission denied" on the
row and in Notifications would lie to me and send me hunting for a permission problem I already fixed.

#### Decision

Keep the earlier folder reason when Retry fails before checking the folder, and clarify the written rule to say so. When
Retry succeeds in moving or verifying the folder and then fails because the background remover has stopped, replace the
stale folder reason on the Checkout Trash row and in Notifications with the stopped-remover reason.

#### Why

Pre-check database reads (`session_directory_paths`, `all_working_copies`) fail before touching the folder; preserving
the folder's diagnosis is better for the user while `kept.notices` reports the Retry refusal immediately in both
Checkout Trash and Notifications, and a one-sentence clarification brings `R-KVBZ1` into consistency. By contrast,
`remover.enqueue(batch.queued)` runs _after_ `delete_with_timing` has moved the folder aside. When `pending.ended` is
true, clearing those IDs from `pending.failures` (a few lines in `trash_remover.rs`) lets `Remover::annotate`'s existing
`entry.removing && pending.ended` branch report the truthful stopped-remover state to both Checkout Trash and
Notifications without adding any new state.

#### What the user would still run into

After a pre-check database failure, reopening Farhelm or checking another window drops the temporary Retry refusal,
leaving only the folder's earlier reason. Persisting request-level Retry errors on the host would avoid this, so it is
avoidable, but small: it requires a host database error during Retry, the folder's original diagnosis remains accurate,
and Retry stays available.

#### Doubts

None.

#### What changed

Changed from Option B to `other`, adopting Member B's split. In round 1 I noted the stale permission error after a
dead-remover `enqueue` failure as an avoidable small limit; Member B rightly pointed out that the folder actually moved
aside, so leaving "permission denied" is actively misleading and the fix is tiny enough to eliminate that limit cleanly.

Option: other Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I delete sessions and sandboxes, and sometimes one is slow or fails. I now see that a slow Delete is still running, find
late failures in Notifications, and can read there where a leftover checkout is. I can copy an ID instead of retyping
it. I can't think of an ordinary situation in this work that leaves me stuck.

#### Decision

Nothing else needs to happen. Approve the plan once Q1's sentence is corrected.

#### Why

I read the plan, the report and its landing section, and checked the Checkout Trash code. I did not review the other
changes line by line. The remaining gaps in the report were put to the maintainer during planning and accepted, and
nothing in the landed work makes them worse than described.

The two notification changes that had to ship together landed together. Nearby problems, such as the message that calls
a container a host, are already in the review queue.

#### What the user would still run into

- A slow Delete that later fails can still say "still running" on its row while Notifications has the reason. Removing
  this means clearing the line when the failure arrives. It needs a Delete that takes over 20 seconds and then fails,
  and the maintainer chose this behavior.
- Some failed agent-requested launches give no notice, for example when the agent's own command was killed. Closing the
  gap needs tracking of whether the answer was received. It is rare, and the maintainer accepted it.
- A slow removal of an ordinary SSH host that fails gives its reason only in the log. The same kind of notice could
  cover it. The maintainer left it out of this plan, and it is uncommon.

#### Doubts

Nobody tried this on a Mac or with a real cloud sandbox. The report also says nothing tracks the documentation this plan
made outdated, so the next docs refresh should be given the report.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I delete several sessions, dismiss the warnings to get back to work, and later need to find a checkout that was left
behind. I'd look in Notifications. If a sandbox takes a while to disappear, I'd want to know whether to wait or try
again.

#### Decision

Approve the plan once Q1 is settled. I found no additional issue that needs a new follow-up from this plan.

#### Why

The cleanup notice survives dismissal and is saved independently of whether anyone was waiting for the answer. The
environment deletion paths distinguish failures that have a Retry in Hosts from those that need a notification.

The actual sandbox and container timeout message says deletion _may_ still happen. That's more accurate after a late
failure than the report's shorthand that it says deletion is still running.

The session bell copies separately supplied, validated IDs. Older messages without those values remain readable.

One related concern already has a finding, `closing-bell-resolves-unseen-notices.md`. Closing Notifications can mark
entries below the visible area read and make them eligible for Clear resolved. The maintainer previously accepted that
behavior, and the existing finding gives a place to reconsider it as more outcomes reach the bell.

#### What the user would still run into

The agreed timeout line can outlive the operation. Clearing it sooner would require matching late outcomes to the right
attempt. The launch notification can also miss a disconnect during delivery. Closing that gap would require stronger
delivery tracking. Both are small given the additional failure or timing conditions involved. Ordinary SSH removal
remains outside this plan.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I delete or replace sessions, leave behind checkouts, wait on slow sandbox or container deletes, let agents launch
sandboxes in the background, retry failed Checkout Trash moves, and copy conversation or container IDs from the session
bell. Everything works as expected, notices stay in Notifications instead of vanishing when dismissed, and I no longer
have to transcribe long IDs by hand.

#### Decision

Do nothing else beyond settling Q1; approve the landed plan.

#### Why

Checking the six landed commits and the landing review confirms every planned item is complete, tested across unit,
integration, golden, and smoke suites, and cleaned up in `TODO.md` and `review_feedback_queue/`. The two-PR schema-step
dependency (`#6820` and `#6834`) is moot because both landed together. The remaining caveats—the agent-launch failure
gap, a slow session Delete keeping its neutral line after a late failure until another action starts, ordinary SSH hosts
staying log-only for late removal failure, and two notices for one failed discard—were explicitly accepted at planning.
Website guides are updated by dedicated docs refreshes, which read `git log`, `CONTRACT/`, and `releasing/changelog.d/`
directly (no code-plan follow-up is needed), and manual Mac or live-cloud checks aren't warranted when automated tests
already cover the behavior.

#### What the user would still run into

- A slow sandbox or container session Delete keeps its "still running" line on the row even if it later fails, until
  another action starts (while Notifications gives the reason). Avoidable by clearing the row line on late failure, but
  small and accepted at planning to match ordinary Deletes.
- Late removal failures for ordinary SSH hosts stay log-only, and certain narrow background agent launch failures (like
  a killed command or mid-delivery disconnect) post no notice. The latter is partly necessary; both are small and
  accepted at planning.
- Pre-upgrade session bell entries remain text-only without Copy buttons (one-time upgrade boundary; small).

#### Doubts

None.

Option: A Confidence: confident Limits: small
