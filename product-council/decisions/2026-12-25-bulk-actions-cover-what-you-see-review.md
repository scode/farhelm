# Follow-ups after making bulk session actions match what you see

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of bulk-actions-cover-what-you-see
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent session-list changes made bulk actions report skipped sessions, made bulk Delete confirmations list every marked
session sharing a sandbox or container, kept moving a group of sessions from skipping sessions hidden by a filter, and
made marking clicks respect whether Shift or Command/Control was held when you clicked. Five follow-up questions came
out of reviewing what landed:

1. **Asking before Replace when a session's status is permanently lost:** With **Skip session confirmations** turned on,
   Delete now always asks before acting on a session whose status Farhelm can no longer read (for example, because it
   lost contact with the agent's host process or cannot read an agent restarted from a restored backup—leaving no status
   mark in the sidebar even though the agent may still be working). Replace—both on one session and through the combined
   bulk Restart/Replace action when it replaces a session—still skips asking and ends the agent on one click. Should
   Farhelm leave Replace as is, make single and bulk Replace ask too and update the setting's help text, or plan a
   broader unification across all destructive session actions?
2. **Session rows shifting under the pointer during a Shift-drag:** When you Shift-drag down the sidebar to mark a
   range, reaching a sandbox or container session adds extra action buttons to the marked-sessions bar above the list,
   which can wrap the bar onto a second line and push the rows downward under your pointer. To stop the highlight from
   flickering near a row edge or jumping on release, Farhelm currently freezes the highlight while the pointer rests, so
   it can sit one session short of your pointer until you move or scroll (and moving slowly across that edge can still
   make it flash). Should Farhelm keep that anti-flicker freeze, hold the bar's height steady during the drag so rows do
   not move under the pointer, or adjust the selection when you let go so it always marks the row under your pointer's
   final position even if that changes what was highlighted on screen?
3. **Bulk Delete title saying "whole environments":** When deleting marked sessions that include a whole unreachable
   sandbox or container, the confirmation rows name the sandbox or container, but the dialog title still asks **Delete
   marked sessions and whole environments?** and its confirm button says **Delete sessions and environments**. Should
   Farhelm leave "environments" as a compact label, or name sandboxes, containers, or sandboxes and containers
   specifically to match the rest of the app?
4. **Stale "try again" message after overlapping marked-Suspend checks finish:** When you start Suspend on marked
   sessions, Farhelm first runs a brief activity check on their sandbox or container. If you mark another session in
   that same sandbox or container plus a session in a second one (because Suspend stays disabled if only the
   already-checking one is marked) and press Suspend again while the first activity check is still running, the second
   press reports that an earlier activity check was still running and tells you to try again. If the first Suspend then
   succeeds, that "try again" line stays on the newly marked session even though the sandbox or container now shows as
   suspended. Should Farhelm leave it as is, clear that line once suspension finishes, or combine overlapping Suspend
   checks?
5. **Anything else needed now that these changes have landed:** Beyond the four questions above, does anything else in
   what landed need a fix or follow-up?

## As the user

1. I turned on **Skip session confirmations** because I want one-click actions when I can see a session's state on
   screen. One session has no status mark because Farhelm can no longer read its status. Delete would warn me before
   acting, so when I click Replace—or use bulk Restart/Replace—I do not expect a single click to kill a still-working
   agent and discard its conversation without asking.
2. I hold Shift and drag down the sidebar over a mix of sessions. As my pointer reaches a sandbox session, extra sandbox
   action buttons appear in the bar above the list, wrapping it onto a second line and pushing every session row down
   under my hand while I am still dragging. My pointer stops over the sandbox session's name, yet the highlight stops
   one row short (or flashes as I move slowly across that edge). I cannot click those buttons while dragging anyway; I
   expect the list to stay still under my pointer until I let go.
3. I mark finished sessions in an unreachable sandbox and click Delete. The dialog warns that the entire sandbox—and
   everything in it—will be destroyed. When scanning a high-stakes confirmation, the title and red button are the first
   things I read, and seeing "whole environments" makes me pause to translate a word Farhelm does not normally use for
   my sandboxes and containers.
4. I start suspending one sandbox, immediately mark another session in it along with a session in a second sandbox, and
   click Suspend again before the first activity check finishes. The newly marked session gets a red line saying an
   earlier activity check was still running and to try again. A moment later the sandbox shows as **Suspended** with a
   **Resume** button, while that earlier "try again" line stays until my next action on the session. The suspended badge
   makes the outcome clear, even though the leftover instruction looks slightly out of date.
5. With these changes and the fixes above addressed, bulk actions behave predictably. What still worries me when
   deleting an entire unreachable sandbox or container—an existing gap outside this change—is that the confirmation
   dialog does not list other known unmarked sessions that will also be destroyed, and if a reconnecting sandbox comes
   back while I am reading that dialog, Farhelm still offers only to destroy the entire sandbox instead of deleting just
   the session I marked.

## Decision

1. **Asking before Replace on permanently lost status — confident:** Fix this in a small follow-up so both
   single-session Replace everywhere and bulk Restart/Replace (whenever any marked session would be replaced) ask before
   acting on a session whose status Farhelm has permanently lost, even when **Skip session confirmations** is turned on,
   and update the setting's help text to match. A broader unification plan was turned down because Delete and Replace
   will already agree everywhere once they share this rule.
   - _Limits:_ Right after a host's background service restarts, a session whose status was previously unreadable
     briefly counts as waiting for its first status until Farhelm fails to read it again, so Delete and Replace skip
     asking during that short window (avoidable by remembering the unreadable state across restarts; small because the
     gap is brief, and asking on every temporary unknown would bring confirmations back after every update). Restart
     also does not ask about an unreadable status and could interrupt a working agent whose activity Farhelm cannot read
     (avoidable by adding the same check to Restart; small because Restart preserves the conversation and refuses
     whenever it knows the agent is running). The session row still shows no status mark in the list until you act
     (avoidable by adding an unknown-status indicator; small, and already weighed and skipped).
2. **Preventing row shifts during a Shift-drag — confident:** Fix this in a small follow-up by holding the header above
   the session list at its pre-drag height throughout a Shift-drag. If no sessions were marked beforehand, show only the
   live marked count in the sidebar heading's existing height; if sessions were already marked, keep the visible bar as
   drawn and update only its count so it neither grows nor shrinks mid-drag. Show the full wrapping marked-sessions
   action bar only after you release the mouse button, keep the exact selection last highlighted on screen, and continue
   updating the highlighted range when you scroll or when the list changes. Adjusting the selection on release was
   turned down because letting go must act on what was highlighted on screen; letting the bar grow but not shrink
   mid-drag was turned down because it still pushes rows away under the pointer.
   - _Limits:_ After you release the drag, the full wrapping action bar appears and can shift the session rows down once
     (avoidable only by permanently reserving empty space above the list or overlaying controls on top of sessions;
     small because your selection is already settled and the buttons appear right when you can click them). New action
     buttons do not appear while you drag—if you start with no sessions marked, only the live marked count is shown
     until release (avoidable the same way; small because you cannot click those buttons mid-drag). An unrelated live
     update during a drag, such as sessions appearing or disappearing or a host warning banner appearing above the list,
     can still move the list once (necessary to reflect real changes; small).
3. **Naming sandboxes and containers in bulk Delete — confident:** Fix this in a small follow-up (alongside item 1) so
   the bulk Delete confirmation title, confirm button, and the disabled-button hover help on the marked bar while
   sandboxes or containers are being deleted name sandboxes, containers, or sandboxes and containers specifically based
   on what the action will destroy outright—using singular or plural as appropriate, wrapping cleanly in small windows,
   and updating the wording if a session drops out of the confirmation while the dialog is open. Leaving "whole
   environments" was turned down because an irreversible confirmation's most prominent text should use the same concrete
   words users see everywhere else in Farhelm.
   - _Limits:_ A few non-destructive places in the app still use the word "environment," such as the launcher's "New
     environment" heading, a stopped-sandbox note, and hover help for Stop and suspend (avoidable with a separate
     wording pass; small because nothing is being destroyed there). For a connected sandbox or container, deleting its
     last session can still remove the whole sandbox or container, so those rows keep a conditional warning (necessary,
     because Farhelm cannot always know beforehand whether another session will remain when deletion runs; small).
4. **Stale "try again" message after overlapping marked Suspend — tentative:** Recommendation: leave overlapping-Suspend
   handling as it is, and address stale per-session error lines together through a general fix for dismissing or
   clearing leftover error lines rather than adding a special-case rule for this one message. Combining overlapping
   Suspend checks was turned down because sharing in-flight checks across different selections and confirmations adds
   heavy complexity for a rare sequence; targeted auto-clearing was turned down as a one-off rule for a broader
   stale-line problem.
   - _Minority view (one council member):_ Leave check handling and automatic clearing alone, but reword the skip
     message to say "An earlier activity check was still running. Try again if the sandbox stays active." (with matching
     container wording) so it never gives contradicted advice after suspension succeeds.
   - _Limits:_ When that overlapping multi-sandbox sequence hits an idle sandbox or container, the newly marked session
     keeps its "try again" line beside the **Suspended** badge and **Resume** button until the next action on that
     session (avoidable by making error lines dismissible, clearing this message on suspension, or rewording the retry
     advice; small because triggering it requires an unlikely sequence across two sandboxes or containers during a brief
     activity check, the suspended state is already clear, and nothing is lost). Under either approach, a second
     overlapping press still reports that it skipped the busy sandbox or container while the first check is running
     (avoidable only by combining checks; small because the notice is accurate while the outcome is unsettled).
5. **Anything else needed after landing — tentative:** Recommendation: do not open new follow-up work from this review
   beyond the four questions above. Keep the two pre-existing whole-sandbox and whole-container Delete issues—naming
   known unmarked sessions that will also be destroyed, and offering narrower deletion with a fresh confirmation if a
   reconnecting sandbox or container comes back while the dialog is open—in their existing separate tracking (where they
   cover single-session Delete as well), and let the Settings and session user guides pick up the updated confirmation
   exceptions during the regular documentation refresh.
   - _Limits:_ Until those two pre-existing Delete issues are settled, a whole-sandbox or whole-container Delete prompt
     still omits the names of known unmarked sessions that will disappear and does not narrow itself if a reconnecting
     sandbox or container returns while the dialog is open (avoidable by listing known additional sessions separately
     and offering the narrower deletion with a fresh confirmation after reconnection; **not small**—two council members
     flagged this as an avoidable limit that matters because users can lose work in other sessions they would have kept,
     making this item tentative even though both issues predate this work; note that unknown sessions Farhelm never
     heard about while disconnected still cannot be named, so the general warning remains necessary). The Settings and
     session guides lag behind the in-app Settings help until the next regular documentation refresh (avoidable only by
     bypassing the normal docs refresh; small). The marking and dragging changes have not yet been tried by hand on a
     Mac (avoidable with a short manual check before release; small because automated tests cover the logic and
     Shift-drag is also being updated under item 2).

## Why

1. **Replace on lost status:** Skipping confirmations rests on the user being able to see the session's state on screen;
   when status is permanently lost, the row is blank and Replace destroys both the running agent and its conversation,
   matching Delete's risk and fitting the maintainer's 2026-12-24 allowance for rare, justified exceptions. The cost is
   minimal: single and bulk Delete and Replace already share `delete::asks_despite_skipping(row)` in
   `crates/gui/farhelm-gui/src/session_list/delete.rs`, which PR 10 (`ea14b601d`, #6318) split off from
   `always_asks(row)` solely to leave `status_lost_for_good(row)` on Delete. Folding `status_lost_for_good(row)` back
   into `asks_despite_skipping(row)` aligns single and bulk Delete and Replace everywhere, and Replace's existing dialog
   already has unknown-status wording.
2. **Steady header during Shift-drag:** You cannot press bulk action buttons while holding down the mouse button to
   sweep a range, so wrapping buttons mid-drag pushes rows away for zero benefit. Layout verification established that
   even at the default 396 px sidebar width (340 px list column), marking a running ordinary session and a sandbox
   session already wraps the marked bar onto a second line—making the shifted strip as tall as the bar's growth rather
   than a rare narrow-sidebar pixel edge. Moreover, slow pointer movement across that strip clears `Sweep::tried` on
   each `moved` event, so the current freeze can still flash. Holding the pre-drag header height during the drag (and
   preserving existing buttons if marks already exist so keyboard focus is not dropped) fixes the root cause without
   clipping wrapped bars and lets Farhelm drop `Sweep::tried` and the accepted gap in `CONTRACT/session-list.md`
   (`R-AE8SZ`).
3. **Bulk Delete wording:** Whole-sandbox and whole-container deletion is the highest-stakes prompt in the session list,
   and single-session Delete already says **Delete session and sandbox** / **Delete session and container** (just as
   bulk Suspend says **Suspend sandboxes or containers?**). Every whole-deleted target in
   `crates/gui/farhelm-gui/src/session_list/bulk.rs` already carries its `ProviderUi`, so an exhaustive helper in
   `environment_ui.rs` (matching the provider-wording rule) can supply the exact sandbox, container, and mixed titles,
   button labels, and marked-bar deleting tooltip—using the same outright-vs.-single-session distinction the rows
   already make—at very low cost alongside item 1.
4. **Overlapping marked Suspend:** Triggering the stale line requires a narrow chain at once: two active sandboxes (with
   at least two sessions in the first), a helm-local `GET /api/sessions?host=<id>` check stalling long enough for three
   clicks (marking a second session in sandbox 1, marking a session in sandbox 2 because marking only sandbox 1 keeps
   Suspend busy, and clicking Suspend again), and sandbox 1 being completely idle so `focus::has_moved_on` does not
   abort the first Suspend. Coalescing in-flight checks across differing selections, verbs, and focus marks adds heavy
   state complexity, and adding host-scoped clearing in `Operations` solely for `EARLIER_CHECK` builds one-off plumbing
   for a rare case of a much broader issue already tracked in
   `review_feedback_queue/action-error-line-cannot-be-dismissed.md` (which covers common timeouts, refusals,
   auto-suspend, and Hosts-panel suspend). The minority view avoids clearing state altogether by tweaking one sentence
   so the skip notice says to try again only if the sandbox stays active.
5. **Anything else:** All twelve outcomes in `bulk-actions-cover-what-you-see` landed cleanly across commits
   `20e74dede`–`ea14b601d` with tests, spec updates, and changelog fragments. Both non-Q1–Q4 leftovers in the report are
   already fixed on `main` (`stop-confirm-silent-when-filter-hides-row.md` in `177da8037` / #6604, and the
   `keep-dictated-speech` rule citation). The outdated docs (`settings.md` and `stop-restart-resume.mdx`) follow the
   release-time docs refresh from `releasing/changelog.d/` (which should also note Replace once item 1 lands). The two
   whole-Delete hazards raised during debate (`review_feedback_queue/whole-environment-delete-hides-known-siblings.md`
   and `review_feedback_queue/bulk-delete-keeps-stale-sandbox-delete.md`) are real and affect single-session Delete too,
   so they belong in queue triage rather than duplicate follow-ups here—though they remain a genuine risk until triaged.

## Where the members differed

- **Q1:** All three agreed unanimously and confidently on Option B from round 1.
- **Q2:** In round 1, B and C chose Option B (hold header height during Shift-drag and expand the action bar on release)
  while A chose Option A, treating it as a rare narrow-sidebar edge case not worth temporary layout state. After debate
  round 2 confirmed that an ordinary mixed selection already wraps at the default 396 px sidebar width and that a
  count-only drag header is simpler than a grow-only bar (and can retire the freeze workaround), A moved to Option B,
  making it unanimous and confident. The best argument against changing it is that the current freeze already preserves
  "you get what you see" on release and avoids any new drag-time layout state.
- **Q3:** All three agreed unanimously and confidently on Option B from round 1 (with A noting that "environment" still
  appears in a few non-destructive places and suggesting updating the marked-bar deleting tooltip and singular wording,
  and B noting mixed outright-vs.-single-session batches and button wrapping).
- **Q4:** In round 1, A and C chose Option A (leave as is and handle with stale session error lines generally) while B
  chose Option B (clear overlapping Suspend retry advice once the sandbox suspends). In round 2, A and C held
  confidently on Option A, while B agreed that automatic clearing adds disproportionate complexity and moved to `other`
  (confident), proposing instead to reword the skip line ("Try again if the sandbox stays active."). The script flags
  `other` for manual review; it stands as a distinct minority recommendation against A and C's leave-as-is majority,
  making Q4 tentative (2–1). The best argument against leaving it alone is that a one-line rewording eliminates a
  contradicted instruction on screen without adding clearing state.
- **Q5:** In round 1, A and C chose Option A (nothing else needed beyond Q1–Q4) while B chose Option B to act on the two
  pre-existing Delete review-queue findings and the docs updates. In round 2, B moved to Option A after agreeing that
  separately tracked issues spanning single and bulk Delete should not spawn duplicate work under this plan and that
  docs follow the regular refresh—making Option A unanimous. However, B persuaded A that those two remaining Delete gaps
  are serious enough to mark as an avoidable limit that matters (both A and B marked `Limits: avoidable`, while C kept
  `Limits: small` because they predate this plan). That avoidable limit makes Q5—and therefore the record overall—
  tentative. The best argument against waiting on triage is that deleting an unlisted sibling session or a reconnected
  sandbox can lose real work right away.

## Members' answers

### Q1: A, first answer

#### As the user

I turned confirmations off because I'm tired of being asked about things I can see. One session has no status mark, and
I can't tell why. I press Replace for a fresh start. The agent was halfway through a long task, and one click ended it
and dropped its conversation. Delete on the same session would have warned me, so I'd expect Replace to do the same.

#### Decision

Replace asks first when Farhelm has permanently lost a session's status, even with confirmations skipped. That holds
wherever Replace is pressed, including on marked sessions. The setting's help says so.

#### Why

Skipping questions should cover what I can see, and here the screen shows nothing. Replace ends the same agent as Delete
and also discards the conversation. The maintainer accepted such exceptions when they are rare and justified, and this
one is both.

It is a small change. Replace already asks about open tabs through a check that single and marked Replace share, and its
question already has wording for an unknown status. C's broader unification isn't needed, because after this Delete and
Replace agree everywhere.

#### What the user would still run into

- Restart doesn't ask about a lost status, so it can interrupt a working agent. Nothing fundamental requires that;
  removing it means adding the same check to Restart. Restart is meant to continue the conversation, and Farhelm already
  accepts that it may interrupt an agent whose activity it can't read. Few people would meet this.
- Just after Farhelm's service on a host restarts, such a session briefly counts as waiting for its status, so Replace
  won't ask. Delete has the same gap. Closing it would bring questions back for ordinary sessions after every update.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I come back to a session that shows no activity and choose Replace to start fresh. I know that means giving up the
conversation. What I don't know is that the agent might still be halfway through the work I gave it. I'd want to know
that before I go ahead, especially if Farhelm picked Replace for me when I pressed Restart/Replace on several sessions.

#### Decision

Make Replace ask about permanently lost status wherever it's offered, including one question for the whole marked batch
if any session would be replaced under those circumstances. Update the setting's help accordingly.

#### Why

The maintainer's reason for allowing exceptions fits here. There's a potentially expensive consequence the user can't
see, and the exception requires something considerably more unusual than an ordinary reconnect.

The existing Replace question already explains both the uncertainty and the loss of the conversation. Single and bulk
Replace already share Delete's check for open tabs. They can share its lost-status check too. I'd do that in the small
follow-up, without waiting for a broader redesign.

#### What the user would still run into

Immediately after a host's background service restarts, a previously unreadable agent can briefly look like one still
awaiting its first status. Keep the warning where Farhelm remembers the earlier loss until it has fresh evidence.
Without that history, it can't distinguish the two yet. Asking about every temporary unknown would bring questions back
during ordinary updates.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q1: C, first answer

#### As the user

I turned on **Skip session confirmations** so I can quickly clear or replace sessions whose state I can see at a glance.
On a session whose status Farhelm has permanently lost, the sidebar shows no status mark at all. If I click Delete,
Farhelm asks first because the agent might still be working. If I click Replace instead—whether on one session or
through bulk Restart/Replace—a single click kills whatever is running and wipes its conversation without warning.
Replace destroys the same running work as Delete, so I would expect it to ask too.

#### Decision

Make Replace—both single-session Replace everywhere and bulk Restart/Replace when it would replace a session—ask before
acting on a session whose status Farhelm has permanently lost, even with **Skip session confirmations** on, and update
that setting's help text to match.

#### Why

The maintainer's 2026-12-24 principle allows narrow exceptions when confirmations are off if they are rare and prevent
hidden loss. Permanently lost status is rare and shows nothing on screen; Replace kills the agent and discards its
conversation just as Delete does. Unlike Stop (which preserves the session and never asks without tabs even when
confirmations are on) or Restart (which preserves the conversation and refuses if running), Replace carries the same
hidden-loss risk as Delete.

Implementation is trivial and needs no separate plan: single Delete, bulk Delete, single Replace, and bulk Replace
already share `delete::asks_despite_skipping(row)`, which PR 10 split only to exclude Replace. Folding
`status_lost_for_good` back into that one predicate unifies all four in a small follow-up.

#### What the user would still run into

- Immediately after a host's background service restarts, a previously refused session briefly counts as waiting for its
  first status until refused again, so Delete and Replace skip asking during that short gap. Persisting the refusal
  across restarts would avoid it, but the window is brief.
- The row still shows no status mark until you act. Adding an unknown-status badge everywhere was already weighed and
  skipped.
- Stop still acts on one click without tabs, matching its behavior when confirmations are on.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I hold Shift and drag down a narrow sidebar. Reaching a sandbox session adds buttons to the bar above, and the list
slides down a little. My pointer is near the top edge of that session, but the highlight stops one above it. I see that
and drag slightly further. I'd be annoyed if the highlight flickered, or changed as I let go. A highlight one short,
which I can see, barely registers.

#### Decision

Leave it as it is. What is highlighted when you let go is what gets marked.

#### Why

The important promise holds: you act on what was on screen. C breaks that promise and brings back the original
complaint.

B is the better design in principle. The simplest form I can see is letting the bar grow during a drag but not shrink
until release, so the highlight can settle on the row under the pointer. That adds another temporary layout state, for a
small visible effect that needs a Shift+drag, a bar that wraps, and a stop near a row's edge. It isn't worth its own
plan. If someone reworks this bar, they should consider it.

#### What the user would still run into

- The highlight can stop one session short of the pointer near a row's edge. Nothing fundamental requires it, and
  holding the bar's height during the drag would remove it. A typical user would rarely see it, and moving a little
  further fixes it.
- Rows still slide when the bar changes height during a drag. The same change would reduce that.

#### Doubts

From reading the code, each small pointer movement in that strip tries the longer range again, so the highlight might
flash while moving slowly. Nobody has tried this by hand. If it looks bad in practice, B becomes worthwhile.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I Shift-drag down the sidebar over a mix of sessions. When I reach a sandbox session, a second line of buttons appears
above the list and everything slides down under my hand. I stop over that session's name, but the highlight ends one
short. I can fix it by dragging further, but the list shouldn't move away from what I'm pointing at, least of all for
buttons I can't press while dragging.

#### Decision

Keep the sessions still while you Shift-drag. The area above the list keeps the height it had when the drag began, and
only the marked count updates. When you let go, the full set of buttons appears and the marks stay exactly as last
highlighted.

#### Why

The movement gives the user nothing: nobody can press those buttons mid-drag. Removing it fixes the cause, while the
current behavior only stops the flicker that the movement creates.

The earlier objection to a steady height was that it would clip buttons that wrap. Holding it only during the drag
avoids that. It also need not add much lasting complexity, because the rule that currently stops the flicker may then
become unnecessary. This is a small follow-up, not a large plan. C would still change marks on release, which was the
original complaint.

If marks already exist when the drag begins, the bar should stay as drawn, with only its count changing. That keeps the
height steady and doesn't remove a button that holds keyboard focus.

#### What the user would still run into

- The list can shift once after release, when the buttons appear. They need room, and avoiding the shift would mean
  permanently wasted space or covered sessions. The marks are settled by then, so a typical user wouldn't be bothered.
- Sessions appearing or disappearing during a drag can still move the list. That reflects real changes.

#### Doubts

Nobody has tried this by hand, on a Mac or elsewhere.

#### What changed

I had treated this as a narrow-sidebar problem at the very edge of a row. The verified fact is that an ordinary mix
wraps the bar at the default width. The mismatch can also cover a strip as tall as the bar's growth, not just a pixel or
two. The other members' simpler design, showing only the count during the drag, also removes my cost objection.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I keep the sidebar narrow to leave room for my terminal. I Shift-drag down to include one last sandbox session, stop
over its name, and see the highlight end one row short. Moving a little farther might work, but I shouldn't have to
figure out where to aim to include a row I'm already pointing at.

#### Decision

Keep the rows steady throughout the drag. Show the live marked count and highlights, let the full set of actions take
its space after release, and keep exactly the marks last shown.

#### Why

The problem can start when the first mark replaces the heading, or later when a sandbox adds another line of buttons.
The existing tests demonstrate both with actual text layout. It isn't necessarily a matter of landing on a single
unlucky pixel.

The current fix sensibly favors the visible selection over changing it on release. But the action buttons don't need to
rearrange themselves while I'm holding down the mouse to select their targets. Keeping the heading's original footprint
during the gesture avoids that feedback loop without permanently reserving space or clipping controls. Still follow
actual scrolling and changes to the list.

#### What the user would still run into

The full bar can move the rows after release. Showing it immediately without moving them would require reserving space
beforehand or covering some of the list. The selection is settled by then, and the buttons are available when I'd use
them. I wouldn't expect that movement to bother most users.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

I Shift-drag through several sessions, including one in a sandbox. As I reach it, extra buttons appear above the list
and the session moves out from under my pointer. I stop over its name, but the highlight ends one session short. I can
correct that by dragging farther, but I'd expect the rows to stay put while I'm selecting them.

#### Decision

Keep the header at its pre-drag height throughout the gesture, showing the live marked count. Show the full action bar
on release, keeping exactly the highlighted selection.

#### Why

The current behavior protects the most important promise, that releasing the mouse keeps what I saw highlighted. But the
movement itself is unnecessary. The action buttons can wait until I finish selecting their targets.

Holding the existing height also works when I start dragging with sessions already marked and the bar already wrapped.
Let genuine scrolling and changes to the list continue to update the range.

#### What the user would still run into

The list can shift once after release, and the full set of actions isn't visible during the drag. Reserving permanent
space or overlaying controls could avoid those limits, but neither seems worth the cost when the selection is already
settled and the buttons become available as soon as I'd use them.

#### Doubts

None.

#### What changed

The default-width finding strengthens my original decision. A's argument depends partly on an unusually narrow sidebar.
Ordinary mixed selections can already move the list at the default width. Preventing that movement is worthwhile even
for users who never encounter the exact oscillation.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I Shift-drag down the sidebar to mark several sessions—including a sandbox session—for a bulk action. Even at the
default sidebar width, adding sandbox buttons makes the marked-sessions bar wrap onto a second line, shifting the entire
list downward right under my mouse while I am still dragging. If my pointer stops near a row boundary, the list shifts
away and freezes the highlight one session short of where my cursor is visibly resting, so letting go marks fewer
sessions than my pointer sits on. I expect the list I am dragging across to stay still under my hand.

#### Decision

Keep the header height steady while a Shift-drag is in progress—for example, showing only the live marked count at the
pre-drag heading height until you release the mouse button, then showing the full wrapping marked-sessions bar—so rows
do not shift under the pointer during a drag.

#### Why

While holding the mouse button to sweep a range, you cannot click any button on the marked bar anyway. Wrapping action
buttons into view mid-drag creates the self-inflicted feedback loop that shifts rows under your cursor and forces the
anti-flicker freeze (`Sweep::tried`) and its accepted spec gap (`R-AE8SZ`). This is not limited to an ultra-narrow
sidebar: at the default 396 px sidebar (340 px list column), marking a running ordinary session and a sandbox session
already wraps the bar. Option C would make marks jump on release, violating what you saw on screen. Fixing the cause in
a small follow-up removes both the mid-drag list jump and the resting-pointer mismatch without clipping wrapped bars.

#### What the user would still run into

- When you release the drag, the full wrapping marked bar appears and can shift rows down once, after your selection is
  already finalized. That is necessary to let the bar wrap without clipping or permanently wasting vertical space.
- Action buttons are not visible during the drag itself (only the count updates live), which is small because you cannot
  click them mid-drag.
- An unrelated server update (such as a Hosts attention banner) can still shift rows once during a drag, which is
  necessary and resamples without oscillating.

#### Doubts

Holding the pre-drag height cleanly when a drag starts from an already-wrapped marked bar needs a small layout check so
the bar does not shrink mid-drag either.

Option: B Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I Shift-drag down the sidebar to mark several sessions, including a sandbox session, for a bulk action. Even at the
default sidebar width, adding sandbox buttons wraps the marked-sessions bar onto a second line and pushes the entire
list downward right under my mouse while I am still dragging. Near a row boundary, the list slides away and freezes the
highlight one session short of where my cursor sits—or flashes back and forth as I move slowly across that edge. I
expect the list I am dragging across to stay still under my hand.

#### Decision

Keep the header height steady while a Shift-drag is in progress—showing the live marked count at the pre-drag heading
height until you release the mouse button, then showing the full wrapping marked-sessions bar—so rows never shift under
the pointer mid-drag.

#### Why

While holding the mouse button to sweep a range, you cannot click any button on the marked bar anyway. Wrapping action
buttons into view mid-drag creates the feedback loop that shifts rows under your cursor, forces the anti-flicker freeze
(`Sweep::tried`), and adds the accepted gap in `R-AE8SZ`. As verified, this happens even at the default 396 px sidebar
width (340 px list column) whenever a sweep crosses a sandbox session.

Member A's "grow-only" alternative would still push rows down under your hand during the drag, and leaving it as-is
still flashes when moving slowly across the strip because `moved` clears `Sweep::tried`. Holding the pre-drag heading
footprint during the sweep avoids both the jump and the mismatch without clipping wrapped bars.

#### What the user would still run into

- On release, the full wrapping marked bar appears and can shift rows down once after the selection is already
  finalized. That is necessary to let the bar wrap without clipping or permanently reserving extra space.
- Action buttons are hidden during the drag itself (only the count updates live), which is small since you cannot click
  them mid-drag.
- An unrelated server update (such as a Hosts attention banner) can still shift rows once mid-drag, which is necessary
  and resamples without oscillating.

#### Doubts

None beyond ensuring a sweep started from an already-wrapped bar preserves that pre-drag height cleanly so it never
shrinks mid-drag either.

#### What changed

I held Option B. Member A's strongest argument—that the anti-flicker freeze preserves "you get what you see" and isn't
worth temporary layout state—is outweighed by two facts: the wrap occurs at the default sidebar width (not just narrow
ones), and slow pointer movement across the boundary clears `Sweep::tried` and can still flash. Member B's matching
design confirms that holding the pre-drag header height until release fixes the root cause cleanly.

Option: B Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I mark several sessions and press Delete. The title asks whether to delete "whole environments". I have sandboxes, and
I've never called them environments. This is the moment I most need to know what I'm about to destroy. The rows below do
say that the entire sandbox goes, so I'd work it out, but the title and the red button should say it too.

#### Decision

Name what will be destroyed in the title and on the button: sandboxes, containers, or both. For example, "Delete marked
sessions and whole sandboxes?" with "Delete sessions and sandboxes".

#### Why

This question covers permanent loss, possibly including sessions that weren't marked, so its most prominent words should
be the plainest. Deleting a single session already says "Delete session and sandbox" or "Delete session and container",
so the marked version is the odd one out.

The cost is a few fixed texts and their tests, with no new behavior. It fits well in the same small change as Q1. The
wording should use the singular when only one sandbox or container is affected.

The brief overstates one thing: "environment" isn't gone from the rest of the app. It still appears in the help for Stop
and suspend, in the line about a stopped sandbox, in the launcher's "New environment" heading, and in the marked bar's
help while sandboxes are being deleted. The last one belongs in this change, since it concerns the same action.

#### What the user would still run into

- "Environment" remains in those few other places. Nothing fundamental requires it, and removing it is a wording pass. A
  typical user would hardly be bothered, because nothing is being destroyed there.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I'm clearing out some finished sessions. I recognize the names of my sandbox and container, but “whole environments”
makes me stop and translate what Farhelm is about to destroy. If I'm scanning a long confirmation, the title and the
button are the two things I'm most likely to read.

#### Decision

Name sandboxes, containers, or both in the title and confirming button according to which ones the action will delete
outright. Keep the warning that everything inside goes too.

#### Why

This is an irreversible decision. The words I already know from creating, suspending and resuming these things are the
most useful words here. The individual rows and button help already use them, and single-session Delete even names the
kind of resource on its button.

The distinction matters in a mixed selection. If a whole sandbox is going but a connected container is only losing one
session, the title shouldn't imply both are definitely being destroyed. Use the same distinction the question already
makes in its rows, and update the labels if the question changes.

The extra wording and three variants are a modest cost. Allow the longer version to wrap in a small window.

#### What the user would still run into

For a connected sandbox or container, deleting its last session can also remove it. Keep that conditional warning on the
relevant rows. Farhelm can't always know in advance whether another session will still be there when the deletion runs.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: C, first answer

#### As the user

I mark a couple of sessions in an unreachable sandbox and click Delete. A high-stakes confirmation dialog opens warning
that my whole sandbox will be destroyed. Every session row in the dialog says it will be deleted with the entire
sandbox, and the button's hover help says sandboxes or containers—yet the bold title asks **Delete marked sessions and
whole environments?** and the danger button says **Delete sessions and environments**. Seeing "environments" makes me
pause for a second because Farhelm normally calls these sandboxes and containers.

#### Decision

Update the bulk Delete confirmation title and confirm button in a small follow-up to name sandboxes, containers, or
sandboxes and containers specifically based on what the batch actually deletes.

#### Why

A whole-resource Delete is the most destructive prompt in the session list, and naming the concrete thing being
destroyed makes the risk immediately obvious. The dialog's own rows and hover help already name sandboxes and
containers, single-session Delete buttons already say **Delete session and sandbox** / **Delete session and container**,
and bulk Suspend already says **Suspend sandboxes or containers?**.

Implementation adds no inherent complexity: each whole-deleted target in `bulk.rs` already carries its `ProviderUi`, so
a small exhaustive helper in `environment_ui.rs` (matching the repo's provider-wording rule) can supply the tailored
title and button text for sandboxes only, containers only, and mixed batches, easily bundled alongside Q1.

#### What the user would still run into

A few other UI places still use the generic word "environment" (for example, the launcher's "New environment" picker, a
disabled bulk-action tooltip when environments are being deleted, and a Stop-and-suspend hover tooltip). Avoiding those
would take a small wording pass elsewhere, but none is a destructive confirmation title or button, so typical users are
unlikely to be bothered.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I suspend some marked sessions, then quickly mark more and press Suspend again before the first check finishes. One
session says an earlier check was still running and to try again. A moment later its sandbox is suspended. The red line
is still there, but the session also shows as suspended, so I'd shrug. I'd want the line gone, but I wouldn't lose
anything.

#### Decision

Leave this case as it is. Stale messages on sessions should be handled together, not with a special rule for this one.

#### Why

It is rarer than the brief suggests. While the first check runs, and its session stays marked, Suspend is unavailable if
every marked sandbox is already being checked. To get the message you must also mark a session in another sandbox, then
press again within that short check.

The message was true when written, and following it does no harm. C would add shared waiting and shared consent between
two presses that may cover different sessions, which is a lot of subtlety for this. B would add a rule for clearing one
particular message.

The wider problem is already in the review queue as `action-error-line-cannot-be-dismissed.md`: red lines outlive their
cause and can't be dismissed. Fixing that would cover this case too.

#### What the user would still run into

- A stale "try again" line stays on a suspended session until the next action on it. Nothing fundamental requires it.
  Removing it takes either a way to dismiss such lines or clearing them once the sandbox is suspended. A typical user
  would almost never see it, and nothing is lost.

#### Doubts

I established when the message can appear by reading the code, not by trying it.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I suspend some sessions, then within moments mark another in the same sandbox and one in a different sandbox, and press
Suspend again. One session keeps a red "try again" line after its sandbox is suspended. I might glance at it twice, but
the session also shows as suspended, so I'd know I'm not still paying for it to run.

#### Decision

Leave this case as it is. Handle it with the wider problem of red lines that outlive their cause.

#### Why

It takes a second selection that spans another sandbox and a second press before a short check ends. The result is a
leftover line that contradicts nothing important: the suspended state is visible, and no work or money is lost.

Clearing it is possible at modest cost, but it would treat one message specially. The same complaint applies to timeouts
and refusals that users will meet far more often. That finding is already in the review queue, and its proposed way to
dismiss a line would cover this one too.

#### What the user would still run into

- The stale line stays until the next action on that session. Nothing fundamental requires it. Removing it takes either
  a way to dismiss lines or tying this message to its sandbox so that it clears on suspension. A typical user would
  almost never see it.

#### Doubts

If the wider finding is rejected, this leftover stays. I'd still accept that.

#### What changed

My decision didn't. B's best argument is that the line could make someone wonder whether they are still paying. The
visible suspended state answers that.

I did check B's cost claim. Farhelm already clears some other messages when a sandbox is suspended, so B's fix is
narrower than I had assumed. It still adds a case to that mechanism for a very rare sequence, and the general fix is the
better place for the effort.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I start suspending some sandboxes, notice I missed a couple of sessions, and add them while Farhelm is still checking.
Later one session says to try again even though its sandbox is suspended. I'd wonder whether I'm still paying for it or
whether part of my request failed.

#### Decision

Clear the overlapping Suspend's retry advice for that sandbox or container once suspension succeeds or Farhelm sees it
suspended. Keep genuine failures and messages about work that still hasn't happened.

#### Why

The brief overstates how easily this happens. If the only marked sandbox is already being checked and its original
session stays marked, the button is unavailable. Adding another eligible sandbox lets the second press go ahead,
skipping the busy one. A newly marked session there can keep the skip message because the first request reports back
only to its own targets.

That's a fairly specific sequence, but the advice is misleading and the correction can be narrow. A check finishing
alone isn't enough to clear it. The user might still need to confirm, or the suspension might fail.

Sharing checks adds questions about which selection and whose confirmation apply. It buys little here.

#### What the user would still run into

A second batch can still report that it skipped a sandbox while the first check runs. Sharing the outstanding check
could avoid that message. Most users won't encounter it because it takes overlapping selections across hosts, and the
explanation is useful while the outcome is unsettled.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: B, final answer

#### As the user

I start suspending some sessions, quickly add more and press Suspend again. One session tells me an earlier check was
running and to try again. Its sandbox then shows as suspended. The conflicting advice is distracting, although the
Resume button makes the outcome reasonably clear.

#### Decision

Leave the handling of overlapping checks alone. Change the message to explain why the second request skipped that
sandbox without unconditionally telling me to try again.

#### Why

The second request really did skip those sessions. That remains true after the first request succeeds. What becomes
misleading is the instruction to repeat the action.

For plain Suspend, something like “An earlier activity check was still running. Try again if the sandbox stays active.”
would remain useful whichever way the first check ends. Use the corresponding container wording.

That avoids tracking which later result should clear which earlier message. It also avoids inadvertently erasing a
genuine failure or implying that suspending a sandbox accomplished a separate request to stop particular agents.

#### What the user would still run into

A historical skip message can remain beside a suspended session. Automatically clearing it or allowing dismissal would
remove that clutter. Few users should encounter it because the second press needs another eligible sandbox or container
while the first check is still underway, and the first check must subsequently succeed.

#### Doubts

None.

#### What changed

A and C persuaded me that automatic clearing adds disproportionate complexity for this particular sequence. I still
think there's a simpler correction than leaving an instruction on screen that can become wrong.

Option: other Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I have two active sandboxes, with two idle sessions in the first one. I mark one session in the first sandbox and click
Suspend. In the brief moment before Farhelm's local check finishes, I mark a second session in that same sandbox and a
session in the second sandbox, and click Suspend again. The second click tells me an earlier check was still running and
to try again. A moment later the first sandbox suspends, showing its **Suspended** badge and **Resume** button, while
that second session still carries the earlier "try again" line until my next action on it. I can hardly imagine
triggering this sequence in ordinary use, and even if I did, the **Suspended** badge makes it obvious the sandbox is
already suspended.

#### Decision

Leave this as it is.

#### Why

Triggering this requires an unlikely chain at once: two active sandboxes (with at least two sessions on the first), a
helm-local read (`GET /api/sessions?host=<id>`) stalling long enough for three clicks (marking a second session on
sandbox 1, marking a session on sandbox 2—since marking only sandbox 1 keeps Suspend busy—and clicking Suspend again),
and sandbox 1 being completely idle so the first check does not abort on `focus::has_moved_on`. Even then, the message
was accurate when written, the sandbox clearly shows **Suspended**, and the line clears on the next action—matching how
other per-session operation lines behave.

Option C (coalescing overlapping checks across differing verbs, targets, and focus marks) adds substantial state
complexity for an almost unreachable race. Option B would either add host-scoped clearing state to the core `Operations`
store or scan sibling failure lines when a host suspends—modest code, but unnecessary plumbing for a rare cosmetic
remnant.

#### What the user would still run into

If that overlapping sequence happens on an idle sandbox, the unheld sibling keeps the "try again" line beside its
**Suspended** badge until the next action on that session. Clearing it is avoidable by making Suspend-skipped lines
host-scoped in the operation store so `forget_settled_notices` drops them on suspension, but a typical user will not
plausibly hit this or be misled by it.

#### Doubts

If Farhelm later makes all Suspend-skipped lines auto-clear when a host suspends (covering auto-suspend or Hosts-panel
suspend too), this case would disappear for free as part of that broader cleanup.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I have two active sandboxes, with two idle sessions in the first one. I mark one session in the first sandbox and click
Suspend. In the brief moment before Farhelm's local check finishes, I mark a second session in that same sandbox plus a
session in the second sandbox, and click Suspend again. The second click tells me an earlier check was still running and
to try again. A moment later the first sandbox suspends—showing its **Suspended** badge and **Resume** button—while that
newly marked session still shows the "try again" line until my next action on it. I would almost never hit this
sequence, and the **Suspended** badge makes it obvious the sandbox is suspended.

#### Decision

Leave this case as it is, and address stale per-session error lines together rather than adding a special rule for this
one message.

#### Why

Triggering this requires an unlikely chain at once: two active sandboxes (with at least two sessions on the first), a
millisecond-scale helm-local read (`GET /api/sessions?host=<id>`) stalling through three clicks (marking the second
session on sandbox 1, marking sandbox 2 so Suspend isn't busy, and clicking Suspend again), and sandbox 1 being
completely idle so the first check does not abort on `focus::has_moved_on`. Even then, the message was true when
written, the row clearly shows **Suspended**, and the line clears on the next action.

More importantly, as Member A noted, this is one obscure instance of a broader pattern already queued in
`action-error-line-cannot-be-dismissed.md`: ordinary session operation lines outlive their cause (including after
auto-suspend or Hosts-panel suspend) and cannot be dismissed. Fixing that pattern solves this cleanly; adding one-off
host-scoped clearing in `Operations` solely for `EARLIER_CHECK` is unnecessary plumbing for an almost unreachable race.

#### What the user would still run into

If that overlapping sequence happens on an idle sandbox, the unheld sibling keeps the "try again" line beside its
**Suspended** badge until the next action on that session. Clearing it is avoidable via dismissible lines or host-scoped
clearing on suspension, but a typical user will not plausibly hit this or be misled by it.

#### Doubts

None.

#### What changed

I held Option A. Member B's best point—that the retry advice is misleading once suspended and a narrow clearing rule is
much simpler than coalescing checks—is fair, but the race is even narrower than it sounds (needing an idle sandbox so
`focus::has_moved_on` doesn't abort the first Suspend), and Member A's citation of
`action-error-line-cannot-be-dismissed.md` confirms this belongs in the broader fix for stale session lines rather than
a one-off rule.

Option: A Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

I mark sessions, act on them, and either get what I confirmed or am told what was skipped. That is what I'd want from
this work. Beyond Q1–Q4, I can't come up with an ordinary situation where what landed would leave me stuck or misled.

#### Decision

Nothing else needs to happen beyond Q1–Q4.

#### Why

I looked through the report's remaining points, and each is settled or harmless:

- **The documentation** doesn't yet say that Delete asks about a lost status. The change has a release note, which the
  next docs refresh reads. If Q1 is accepted, its release note should mention Replace so that both arrive together.
- **A lost status still shows as nothing in the list.** Showing "status unknown" would address the cause more directly.
  The approved plan considered that and chose to ask instead. The situation is rare, and with Q1 both actions that
  discard the session ask first.
- **A hidden session can be suspended along with its sandbox without being mentioned.** The user did mark it and asked
  for it to be suspended, and it can be resumed.
- **Stop on a session hidden by a filter** has since been fixed.

#### What the user would still run into

- A session with a lost status looks blank, with no explanation in the list. Nothing fundamental requires that. Removing
  it means adding a visible status that doesn't flash after ordinary restarts. A typical user is unlikely to meet it.

#### Doubts

Nobody has tried the marking and dragging changes by hand, and nothing ran on a Mac. Key and mouse handling differs
there, so a short manual try is worthwhile, but it isn't a reason for a new plan.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

After this work, I mark sessions, confirm, and either get what I confirmed or am told what was skipped. B describes a
real worry: I confirm deleting a whole sandbox without seeing which other sessions go with it, or after it has
reconnected and that is no longer necessary. I'd want both fixed. But this work neither caused them nor made them worse,
and both are already waiting for a decision.

#### Decision

Nothing else needs to happen because of this work, beyond Q1–Q4. The two findings B raised should be decided where they
already are, in the review queue.

#### Why

Both findings are in the queue with a description, a proposed fix and the existing rules they would change. The one
about reconnecting is indexed among the more serious items. Another follow-up from this review would duplicate them, as
B also notes. They cover deleting a single session too, so they deserve a decision of their own.

They do matter, since other sessions' work can be lost. My answer is about whether this review needs to start something,
not whether they should be fixed.

The guides still omit two exceptions: deleting a session with a lost status, and replacing one with open tabs. Release
notes exist for both, and the next docs refresh reads those.

#### What the user would still run into

- Until the queued findings are settled, the question for a whole sandbox warns that all its sessions go but doesn't
  name unmarked ones. It also doesn't change if the sandbox reconnects. Nothing fundamental requires either. Removing
  them means naming the known sessions and offering the narrower deletion, with a fresh answer. This can cost someone
  work, so it isn't small, though it predates what landed.
- The guides lag until the next refresh. Few people would be bothered.

#### Doubts

If the queue won't be triaged soon, the reconnecting case deserves to be moved up.

#### What changed

My option didn't change, because B's findings are already recorded and predate this work. B did persuade me that they
are serious enough to name here, so I now rate the remaining limit as avoidable instead of small.

Option: A Confidence: confident Limits: avoidable

### Q5: B, first answer

#### As the user

I wake my laptop and mark a finished session for deletion while its sandbox reconnects. The question says the entire
sandbox has to go. While I'm reading it, the sandbox comes back. I'd want Farhelm to tell me I can now delete just that
session. I'd also want to see the names of the two other sessions I'd lose if I went ahead with deleting everything.

#### Decision

Follow through on the existing review findings about naming known unmarked sessions and reconsidering whole-sandbox or
whole-container deletion after reconnection, for single and marked Delete alike. Correct the confirmation exceptions in
the next docs refresh.

#### Why

The landed work now lists every marked target. The question still draws only those targets, even when Farhelm knows
about other sessions that will disappear. And it preserves the original decision to destroy the whole sandbox even when
the reason it gives has gone away. I checked both against the current code. These are existing issues already in the
review queue, so they don't need duplicate reports.

Show the known additional sessions separately. If the connection returns, offer the narrower deletion and require a
fresh answer. The potential loss of unrelated work justifies revisiting the existing rule.

The Settings and session guides also omit the lost-status exception and give outdated advice about replacing sessions
with open tabs.

#### What the user would still run into

Farhelm can't enumerate sessions it never heard about while disconnected. Keep the explicit warning that those go too,
even when every known session is named.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q5: B, final answer

#### As the user

I mark a finished session for deletion while its sandbox is reconnecting. The question warns that everything in the
sandbox will disappear. I'd want to know which other sessions that includes, and whether I can delete just the finished
one when the sandbox comes back.

#### Decision

No additional work needs to be commissioned under this plan beyond Q1–Q4. Keep the two existing Delete findings open for
their own review, and include the confirmation exceptions in the routine documentation refresh.

#### Why

The landed change fulfills its specific promise to name every marked session sharing a whole-sandbox or whole-container
deletion. Naming known unmarked sessions and revisiting the scope after reconnection are both worthwhile improvements,
but they affect single-session Delete as well and already have separate review findings.

The other members also correctly distinguish routine documentation work from an additional product follow-up. The
release note records the new Delete exception. The confirmed Stop problem has been fixed separately.

#### What the user would still run into

The documentation temporarily omits the new exception. Updating it during the next refresh is sufficient given that
Settings already explains it.

The two existing Delete issues still matter. Farhelm could name known additional sessions and offer a fresh, narrower
confirmation after reconnection. Until those findings are addressed, users can lose work they would have chosen to keep.
The general warning helps, but doesn't eliminate that risk.

#### Doubts

None.

#### What changed

I've changed my answer on scope. The others persuaded me that the plan doesn't need another assignment for issues
already tracked independently. I still disagree that the current Delete question covers every affected session by name.

Option: A Confidence: confident Limits: avoidable

### Q5: C, first answer

#### As the user

With the twelve fixes from this plan landed—plus the follow-ups in Q1, Q2, and Q3—bulk actions report skipped sessions,
shared Delete dialogs and refusals cover every affected session, group moves don't drop hidden rows, confirmed actions
that hit busy sessions say so, single Suspend doesn't vanish when you move on, and marking clicks honor the modifier
keys held when you pressed. Nothing else in what landed stands out as broken or missing.

#### Decision

No further fixes or follow-up plans are needed beyond Q1–Q4.

#### Why

Reviewing the plan, report, and all ten landed commits (`20e74dede` through `ea14b601d`) shows all twelve outcomes were
implemented cleanly with tests, changelog fragments, and spec updates. Both non-Q1–Q4 issues mentioned in the report are
already resolved on `main` (confirmed single Stop when a filter hides the row was fixed in `#6604`, and
`keep-dictated-speech`'s rule citation was fixed when it landed).

The remaining items noted in the report are routine process steps rather than new follow-ups: the user docs
(`settings.md` and `stop-restart-resume.mdx`) intentionally update during the release-time docs refresh from the
changelog fragments already in `releasing/changelog.d/`, and PR 8/9's marking gestures will naturally get manual Mac
verification before release (with Shift-drag also revisited under Q2).

#### What the user would still run into

- The Settings and Stop/Restart docs pages do not yet list permanently lost status under **Skip session confirmations**
  until the routine docs refresh runs. Updating them now is avoidable only by breaking the repo's docs-refresh process,
  and the in-app Settings help is already updated.
- None of the marking or dragging changes have been exercised on a Mac yet; testing Cmd/Shift clicks and Shift-drag on
  macOS before release is still worth doing, though automated tests cover the logic.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

With the twelve fixes from this plan landed—plus the follow-ups in Q1, Q2, and Q3—bulk actions report skipped sessions,
shared Delete dialogs and refusals cover every marked session, group moves don't drop hidden rows, confirmed actions
that hit busy sessions say so, single Suspend doesn't vanish when you move on, and marking clicks honor the keys held at
press. Nothing else in what landed leaves me stuck or misled.

#### Decision

No further fixes or follow-up plans are needed for this landed plan beyond Q1–Q4.

#### Why

All twelve outcomes in `bulk-actions-cover-what-you-see` landed cleanly with tests, rule updates, and changelog
fragments, and the two non-Q1–Q4 leftovers in the report (`stop-confirm-silent-when-filter-hides-row.md` and
`keep-dictated-speech`'s rule citation) are already fixed on `main`. The Settings and session docs pages intentionally
update during the routine release-time docs refresh from `releasing/changelog.d/` (which will also include Q1 once it
lands).

The two issues Member B raised—naming known unmarked siblings in whole-sandbox/container Delete
(`whole-environment-delete-hides-known-siblings.md`) and narrowing an open Delete question when a reconnecting sandbox
comes back (`bulk-delete-keeps-stale-sandbox-delete.md`)—are genuine, pre-existing hazards that affect single-session
Delete as well as bulk Delete. Both are already filed in `review_feedback_queue/` alongside other pre-existing
bulk-Delete findings and should be decided through normal queue triage, not bolted onto this landed plan's review.

#### What the user would still run into

- The Settings and Stop/Restart docs pages lag behind the in-app help until the routine docs refresh runs (avoidable
  only by bypassing the repo's docs-refresh process; small).
- Marking clicks and Shift-drag have not been tried by hand on a Mac yet; a quick manual check before release is still
  worth doing, and Q2 revisits Shift-drag directly (small).
- The pre-existing whole-Delete queue findings remain until triaged and planned separately.

#### Doubts

None.

#### What changed

I held Option A. Member B's strongest point is that destroying a reconnected sandbox or unlisted sibling sessions can
lose real work—I agree both findings are worth fixing, especially `bulk-delete-keeps-stale-sandbox-delete.md`. They did
not change my answer for Q5 because neither was introduced or missed by `bulk-actions-cover-what-you-see`; both span
single and bulk Delete and are already properly tracked in `review_feedback_queue/` for triage.

Option: A Confidence: confident Limits: small
