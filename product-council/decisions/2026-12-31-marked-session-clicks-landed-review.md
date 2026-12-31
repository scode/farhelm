# Leftovers from requiring fresh clicks on changed marked-session actions

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of marked-session-clicks
- Commit: 6f9eeb97b4edaed58d427e797ed1a08e5be6ccb7
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

After guarding held clicks on marked-session actions against mid-click changes, three questions remained:

- **Q1 (Restart/Replace while already restarting):** When every eligible marked session is already restarting or being
  replaced, the Restart/Replace button in the marked bar and the right-click menu for marked sessions stay enabled, and
  clicking them silently does nothing (closing the menu if opened from there). Should Farhelm disable Restart/Replace
  with an explanation, or leave it as is?
- **Q2 (Two edge cases when checking whether a session started a new run):** During a queued bulk Restart/Replace,
  filtering out a waiting row in the sidebar lets Farhelm still send the queued restart if someone else restarted and
  exited that hidden session meanwhile; separately, if a failed Restart finishes on a marked session while you hold the
  mouse button down on a marked action (or while a bulk confirmation dialog is open), you have to click once more or
  retry that session. Should either change, or stay as is?
- **Q3 (Anything else):** Does anything else from this held-click protection need follow-up?

## As the user

- **Q1:** I mark one or more ended sessions after a reboot and click Restart/Replace. For the first two seconds on a
  single session or sessions on separate hosts, no row shows progress yet, and Restart/Replace still looks ready to
  click. Clicking it again does nothing, and picking it from the right-click menu closes the menu as if it accepted
  another request. I want the control disabled with a clear note that those sessions are already restarting, and
  re-enabled as soon as any marked session is free to start.
- **Q2:** Hiding a waiting session with a sidebar filter while someone else restarts and exits it again in the same few
  seconds is extremely unlikely and only resumes the same ended conversation. Needing one extra click (or retrying a
  skipped row in an open bulk confirmation dialog) when a restart happens to fail right then feels safe rather than
  frustrating.
- **Q3:** Holding Stop, Delete, Restart/Replace, or a host action now ignores clicks whose targets or consequences
  changed mid-press, and nothing else in the change leaves me stuck.

## Decision

- **Q1 — Confident:** Disable Restart/Replace in both the marked bar and the right-click menu for marked sessions
  whenever every otherwise eligible marked session is already restarting, being replaced, or waiting its turn, with
  hover help explaining why (including when some marked sessions are unavailable for other reasons). Re-enable it as
  soon as any marked session is free to start.
  - _Limits:_ None.
- **Q2 — Confident:** Leave both edge cases as is, with no follow-up.
  - _Limits:_ A filter-hidden queued restart can restart a session that was restarted and ended again meanwhile
    (avoidable by having the host verify the expected run before restarting), and a failed restart finishing during a
    mouse press or open bulk confirmation dialog can cost one extra click or retry (avoidable if the host reported that
    a failed restart restored the previous run). Both are small because the coincidences are rare and nothing is lost.
- **Q3 — Confident:** Nothing else needs to happen beyond Q1; leave everything else as is.
  - _Limits:_ A harmless session rename during a mouse press can still cost one extra click; this is avoidable by
    excluding titles from the held-click check, already accepted, and small.

## Why

- **Q1:** Unlike a rare timing race, this happens during ordinary bulk restarts and replacements (especially during the
  first two seconds before row progress appears, and throughout batch replacements). The existing availability contract
  already promises a disabled control with a reason when no marked session can start, matching single-session menus and
  marked host activity checks. `DrawnStart` already captures `already_starting`, both surfaces share
  `DrawnStart::unavailable`, and no new state is needed, so a small direct PR with mixed-selection wording, its wording
  review, and test updates suffices.
- **Q2:** The maintainer already accepted the hidden-session case for failed runs on 2026-12-28, and a normal exit is no
  worse because the supervisor still refuses running sessions and Restart resumes the same conversation. Avoiding the
  extra click safely would require distinguishing restored runs from fresh runs on the supervisor because error IDs can
  linger briefly after a successful Restart. Neither warrants the extra protocol or state complexity.
- **Q3:** The landed commit covers both surfaces and all six marked actions, keeps existing confirmation and
  busy-exclusion guards intact, and passes targeted tests. Unrelated Markdown formatting warnings on other files are
  outside this change.

## Where the members differed

- **Q1:** In Round 1, A chose to leave it as landed (mild impact and brief duration), B chose a direct fix, and C chose
  a follow-up plan. In Round 2, A moved to C after weighing the existing availability rule, the two-second silent
  window, and silent menu dismissal, and C moved from B to C because `DrawnStart` already carries the state and one
  sentence covers mixed selections. Best argument against fixing: on a fast multi-row restart, the button disappears as
  soon as the first restarted session lists as running.
- **Q2 and Q3:** All three members agreed unanimously from Round 1.

## Members' answers

### Q1: A, first answer

#### As the user

My host rebooted. I mark six ended sessions and press **Restart/Replace**. Rows waiting their turn immediately say
"Waiting to restart". A row whose request has been sent says "Restarting on …" once it has taken two seconds. If I press
again out of impatience, nothing more happens. I wouldn't mind, because my sessions are restarting as I asked.

#### Decision

Leave it as landed. A second press while everything is already restarting changes nothing, and the rows show the
progress.

#### Why

- **Nothing is lost or misreported.** The second press asks for something already under way. A failed restart still puts
  its reason on the row.
- **It is short-lived.** The button disappears once a restarted session is listed as running.
- **The silence is deliberate.** The written rule leaves out sessions already restarting without a message, and a test
  protects double-clicks from producing a false "another operation was in progress" line.

B is reasonable and small. A single session's menu already disables its actions while a request runs. But B needs new
wording, including for mixed selections, plus tests and a wording review. The button would also flash disabled during
quick restarts. That is a lot for a harmless extra click.

#### What the user would still run into

- **The button looks usable when pressing it would do nothing.** For up to two seconds a lone restarting session may
  show no progress either. Nothing fundamental requires this. Removing it means disabling the button with a reason. A
  typical user might see it, but would hardly be bothered.

#### Doubts

Another written rule says the button is unavailable, with a reason, "while no marked session could start". Read
literally, that favors B. If this code is being changed anyway, adding the disabled state would be fine.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

My host rebooted. I mark a few ended sessions and press **Restart/Replace**. One is slow to come back, and for the first
two seconds its row may say nothing. The button still looks ready, so I wonder whether my press registered and try
again. From the right-click menu, the menu closes as though it had accepted something. Nothing is harmed, but I'd rather
be told that the restart is already under way.

#### Decision

Disable **Restart/Replace** in the marked bar and the right-click menu while every marked session that could start is
already restarting, being replaced or waiting its turn, and say so. It becomes available again as soon as one is free to
start, for example after a failed restart.

#### Why

- **It matches what Farhelm already promises.** The written rule says the button is unavailable, with a reason, while no
  marked session could start. Suspend and Resume on marked sessions already do this during an activity check, and so
  does a single session's menu during a request.
- **It is small.** The app already records which rows are starting, both surfaces share one availability check, and the
  list already redraws when a request finishes. It needs no new state.
- **Mixed selections need only one sentence.** For example: "The marked sessions that can start are already restarting
  or being replaced." That stays true when other marked sessions are blocked, and the first press already put their
  reasons on their rows.

I'd do it directly. The wording review and tests fit in one small change, and the existing rule already covers the
behavior.

#### What the user would still run into

None. During a quick restart the button may be disabled briefly before it disappears, which is accurate.

#### Doubts

The problem is mild, so leaving it would also be defensible. If the fix turns out to need more than the shared check and
one sentence, it should be dropped or planned instead.

#### What changed

I had put the written rule under Doubts and treated the wording and tests as the main cost. B is right that the rule
already requires an explanation, and that the maintainer has agreed that a menu closing with nothing happening is worth
fixing. C's comparison with the marked host actions also persuaded me. I checked the mixed-selection wording that
worried me, and one sentence covers it.

C overstates how long this lasts. The button disappears once the first restarted session is listed as running, not when
the whole batch ends. It therefore matters mostly for slow or single restarts, which is another reason to prefer a small
direct fix to a plan.

Option: C Confidence: confident Limits: none

### Q1: B, first answer

#### As the user

After a host reboot, I mark several sessions and click Restart/Replace. They're taking a while to come back. The button
still looks ready, so I wonder whether my click registered. I try again. Nothing changes. If I try from the right-click
menu, it closes as though it accepted another request.

I'd like to know that Farhelm already has everything it needs from me.

#### Decision

Disable Restart/Replace on both surfaces while every otherwise eligible session is already restarting, being replaced or
waiting its turn. Explain why, and keep the action available whenever another eligible session can start.

#### Why

The rows already show progress, which makes this a modest problem. But the button invites an action it cannot perform.
The maintainer previously agreed that unavailable actions should explain themselves, including when choosing one would
simply close a menu.

The product specification already requires an explanation when no marked session can start. Silently leaving busy rows
out of a batch is compatible with that requirement.

The landed change already records which rows are starting. Both surfaces share the availability check. Using that
information there is a small direct fix requiring no new state. Include mixed selections in the fix so the explanation
remains accurate when some sessions are unavailable for other reasons.

#### What the user would still run into

None.

#### Doubts

None.

Option: C Confidence: confident Limits: none

### Q1: B, final answer

#### As the user

I mark several sessions after a host reboot and click Restart/Replace. The button still looks ready. Some rows say
they're waiting, but if I've marked just one session, I may see no progress for the first two seconds. Did my click
register?

I'd expect the button to tell me that everything it could start is already underway. If I mark another eligible session,
I want to start that one immediately.

#### Decision

Disable Restart/Replace on both the marked bar and combined menu while every otherwise eligible marked session is
already restarting, being replaced or waiting its turn. Explain why and restore availability when another eligible
session can start.

#### Why

An immediate change to the button confirms that Farhelm accepted the request, even before progress appears on the rows.
A second click should still leave the original requests, marks and progress messages alone.

The existing availability rule already says the button should be unavailable with a reason when no marked session could
start. Silently excluding busy rows from a batch remains consistent with that rule.

Both surfaces share the availability check and already know which rows are starting. Mixed selections need accurate
wording, but require no additional state or scheduling machinery.

#### What the user would still run into

None.

#### Doubts

None.

#### What changed

A's observation that progress can take two seconds to appear strengthens my preference for immediate feedback. A brief
disabled state during a quick restart is useful acknowledgment.

C makes a reasonable case for planning, but the existing contract already covers this outcome. Wording review and
regression tests are ordinary parts of a small direct fix. I would keep the existing double-click protections and extend
the tests to check availability and mixed selections.

Option: C Confidence: confident Limits: none

### Q1: C, first answer

#### As the user

I mark several ended sessions on a host—for instance after a reboot or after a batch of agents finish—and click
**Restart/Replace**. Because marks stay on until the batch completes, the marked bar stays open right under my cursor
while the sessions restart one by one. **Restart/Replace** still looks enabled with its ordinary hover help. If I click
it again wondering whether my first click registered, or pick it from the right-click menu, nothing happens (the menu
simply closes). That makes Farhelm feel stuck or unresponsive. I would expect **Restart/Replace** to be disabled and say
those sessions are already restarting, then re-enable as soon as I mark another free session or a failed restart is
ready to retry.

#### Decision

Plan a follow-up to disable **Restart/Replace** in both the marked bar and the right-click menu whenever every eligible
marked session is already restarting or being replaced, with hover help explaining why. Re-enable it as soon as any
marked session is free to start.

#### Why

Unlike a rare timing race, this shows up on every ordinary bulk restart while the batch is in flight or queued. An
enabled control that silently does nothing violates basic user expectations and gives no feedback. Bulk host actions
already follow this pattern by disabling themselves with an explanation while every eligible host is checking activity,
and keyboard focus already moves to the mark count before an unasked batch runs, so disabling the button won't drop
focus.

The data is already captured on each drawn start target (`already_starting` in `DrawnStart`), and both surfaces share
`DrawnStart::unavailable`. This still fits a small follow-up plan better than a direct edit because it adds user-facing
wording (including mixed selections where some rows are already starting and others cannot start), updates the
availability contract, and adjusts the existing second-press test.

#### What the user would still run into

None. A click arriving in the single frame before the button redraws is still safely ignored, and marking a free session
or having a restart fail re-enables the control immediately.

#### Doubts

A direct change (Option C) could also work if the wording stays simple; a small plan is mainly cleaner for the wording
review and contract/test updates.

Option: B Confidence: confident Limits: none

### Q1: C, final answer

#### As the user

I mark one or more ended sessions—say after a host reboot or after several agents finish—and click **Restart/Replace**.
Because marks stay until the batch completes, **Restart/Replace** stays on screen looking enabled with its ordinary
hover help. For a single session or sessions on separate hosts, no row shows progress for the first two seconds, and for
a batch of replacements the button remains visible until the last session finishes. Clicking it again does nothing, and
choosing it from the right-click menu closes the menu with no effect. I want it disabled with an explanation that those
sessions are already restarting.

#### Decision

Fix this directly now: disable **Restart/Replace** on both the marked bar and the right-click menu whenever every
otherwise eligible marked session is already restarting, being replaced, or waiting its turn, with hover help explaining
why (including mixed selections). Re-enable it as soon as any marked session is free to start.

#### Why

This happens during ordinary bulk restarts and replacements, not rare timing races. Member A is right that queued rows
on one host show "Waiting to restart" and that the button disappears once a restarted session lists as running, which
limits the harm. Even so, single-session and multi-host restarts show no progress for two seconds, batch replacements
keep the button visible until the end (since replaced rows are removed rather than becoming running), and an enabled
menu item that closes silently breaks Farhelm's no-silent-failures rule and existing availability promise.

The fix needs no new state: `DrawnStart` already captures `already_starting`, both surfaces share
`DrawnStart::unavailable()`, `ActionFrame` already tracks availability changes, and keyboard focus already moves to the
mark count before a batch runs. A brief disabled state during quick restarts is normal feedback, matching single-session
menus and bulk host checks.

#### What the user would still run into

None. A click arriving before the next frame redraws is still safely ignored, and marking a free session or having a
restart fail re-enables the control immediately.

#### Doubts

None.

#### What changed

Changed from B (follow-up plan) to C (direct fix). Member B rightly pointed out that `DrawnStart` already holds the
starting state and both surfaces share one availability check, so adding the disabled state, mixed-selection wording
(with its normal wording review), and test updates fits a direct PR without plan overhead. Member A's argument for
leaving it did not persuade me because of the two-second silent window, batch replacements, and silent menu dismissal.

Option: C Confidence: confident Limits: none

### Q2: A, first answer

#### As the user

**Hidden session:** I restart several ended sessions, then filter the list so one waiting its turn is hidden. Meanwhile
a script or another window restarts that session, and its agent exits again. Farhelm then restarts it once more. I asked
for it to be running, so I'd be content.

**Extra click:** A restart fails at the moment I'm holding the mouse button on a marked action. My click doesn't count,
and I click again. I'd barely notice.

#### Decision

Leave both as landed. A hidden session that has ended again is still restarted, and a click that overlaps a failed
restart may need repeating.

#### Why

The maintainer agreed to the first case on 2026-12-28 ("After the user confirms, what if something changes…", case 2).
The reasoning was that the session is still ended, its conversation continues, and a second restart does little harm.
That case concerned a run that failed again. This one exited, which is no worse. The host still refuses a marked Restart
if the agent is running again or the session no longer qualifies.

A version bump is no reason to avoid B. The reason is that it guards against several coincidences with almost no
consequence.

In the second case, the extra click is the safe result. The app can't reliably tell a restored run from a new one, and
guessing wrong could apply an old click to a new run.

#### What the user would still run into

- **A hidden session may be restarted a second time.** This is avoidable by sending the expected run with the request.
  It needs a filter or failed listing, someone else's restart and another exit, all during a short queue.
- **An occasional extra click, or retrying a skipped row.** This is avoidable if the host reported that the old run was
  restored. It needs a failure to land during a press or an open question.

A typical user would be unlikely to meet either, or be bothered.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I restart a group of sessions and filter the sidebar to concentrate on something else. I expect the restarts to
continue. If a script also restarts one of those sessions and it exits before Farhelm reaches it, I could be surprised
to see it start again.

If a restart fails just as I click another action, I'd much prefer having to click again to accidentally stopping a
different run.

#### Decision

Leave both cases as landed. Keep checking for a changed run whenever Farhelm can see it, and require a fresh click when
a failed restart makes the run's identity uncertain.

#### Why

The maintainer agreed on December 28 to accept the hidden-session case for a session that failed again. A normal exit
makes the extra restart somewhat more surprising, but the same considerations largely apply. Another restart and exit
must both happen while the session waits, with its row unavailable. The supervisor still checks eligibility, and Restart
resumes the conversation.

Protecting that case completely requires carrying the expected run to the supervisor. Avoiding the extra click safely
would also require reliable evidence that the previous run was restored. An earlier error can remain visible briefly
after a successful restart.

Neither improvement warrants that work on the evidence available.

#### What the user would still run into

An unintended additional restart can consume resources or stop leftover background jobs. It requires overlapping
restarts and an intervening exit while the row is unavailable. A host-side run check could prevent it.

A failed restart can cost another click or leave a session to retry. Distinguishing a restored run explicitly could
avoid that inconvenience.

#### Doubts

I'd reconsider if automated restarts commonly overlap long batches.

Option: A Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

In the filter case, I start a bulk **Restart/Replace** on several ended sessions and then filter the sidebar while the
queue runs, hiding one session waiting its turn. In those seconds, another window or script restarts that hidden session
and it ends again before its turn arrives. My queued restart then restarts it once more, continuing the same
conversation without closing tabs or discarding output. That coincidence is very unlikely and loses nothing.

In the failed-restart case, a restart fails at the exact moment I am holding down a click on a marked action or viewing
a bulk confirmation dialog, so Farhelm ignores the release or asks me to retry that session. Needing one extra click
when a session just failed feels safe rather than frustrating.

#### Decision

Leave both edge cases as landed with no follow-up. Keep checking visible rows locally before sending a queued restart,
and keep requiring a fresh click or retry when a failed restart finishes mid-action.

#### Why

The council and maintainer already accepted the filter-hidden queued-restart gap on 2026-12-28 for failed runs, and the
same reasoning holds for normally exited runs: the host still refuses a bulk restart if the session is running, so at
worst an ended session is restarted into the same conversation. Addressing (1) would require adding a run-generation
precondition across the wire protocol, helm, and supervisor, and addressing (2) would require exposing a separate run
identity on the supervisor distinct from the launch-attempt generation. Neither is justified for rare coincidences with
minor consequences.

#### What the user would still run into

- A filter-hidden queued restart can restart a session that was restarted and ended again meanwhile. Nothing fundamental
  requires this; sending a generation guard on the Restart request would prevent it. It is small because it takes four
  coincidences in a short window and resumes the same conversation.
- A failed restart finishing on a direct-agent session during a held click or open bulk dialog costs one extra click or
  retry. Nothing fundamental requires this; a separate supervisor run identity would avoid it. It is small because the
  timing is narrow and nothing is lost.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I press **Stop** on marked sessions just as something changes, and nothing happens. I look, see the updated selection
and click again. That is much better than closing a terminal I had only just opened. I can't think of anything else in
this change that I'd be waiting for.

#### Decision

Nothing else needs to happen. Leave everything else as landed.

#### Why

I read the report and the main code changes in the commit. The original problem is fixed for every marked action, in
both the bar and the right-click menu. The report's only listed follow-up is Q1, and its landing notes raise only the
two cases in Q2.

The other points need no work:

- **A changed title can cost a click.** The maintainer's request accepted this explicitly.
- **The formatting check flagged five Mac test guides and the triage archive.** This change didn't touch them, and users
  never see them.
- **No screenshots or wider test suites were run.** The reported desktop and host tests passed on the combined landing,
  and the change has its own tests for held and fresh clicks. A manual pass isn't warranted.
- **The plan said no release note was needed, but one was added.** It describes the change plainly and should stay.

#### What the user would still run into

- **A harmless change, such as a new title, during a press costs one more click.** Nothing fundamental requires this.
  Removing it means deciding which changes are safe to ignore, which risks accepting a click for something the user
  didn't see. Presses are brief, so a typical user would rarely meet it or mind.

#### Doubts

If agents retitle sessions constantly, lost clicks could become noticeable. I saw no report of that.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I press Stop on several marked sessions. Before I release the mouse, a terminal opens in one of them. I don't want that
new terminal closed by a click I started before it appeared. Likewise, a click intended to resume a conversation
shouldn't suddenly start a fresh one and discard the old session.

If nothing relevant changes, I expect the click to work normally.

#### Decision

Leave the rest as landed. No additional follow-up is needed beyond the availability fix in Q1.

#### Why

The change protects both the marked bar and combined menu. It also preserves the distinction between a changed action
appearing on screen and earlier work finishing before the screen catches up. The latter cannot add another session or
host to the original click.

The regression tests cover changed selections, newly opened terminals, Restart becoming Replace, earlier operations
finishing, and unchanged redraws. They also check that an ignored click leaves the menu open and that a fresh click
works.

The report's unrelated formatting findings and broader checks it skipped give me no reason to request another change.

#### What the user would still run into

A title change alone can make a click appear to have been missed. That is avoidable by distinguishing harmless renames
from changes that affect the user's choice. It would require more rules about which displayed details matter, and the
maintainer explicitly accepted another click here. A rename must also coincide with the press for this to matter.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

When I hold down a marked-session action—**Stop**, **Delete**, **Restart/Replace**, or a host action—any change to the
marked sessions or their consequences before I release makes Farhelm wait for a fresh click. Even a session being
renamed during that tenth of a second costs one extra click, which I would barely notice.

#### Decision

Leave everything else in the landed change as is, with no further follow-up beyond Q1.

#### Why

The landed change covers every requested surface (marked bar and combined right-click menu) and action (Stop, Delete,
Restart/Replace, and the three host actions), preserves drawn busy exclusions before redraw, cleans up its TODO and
review-queue items, and adds a clear changelog entry. The only other notes in the report—a mid-click title change
costing a click, and Markdown formatting warnings on five unrelated Mac guides and the frozen triage archive—are either
an intentional simplicity from the plan or outside this change. Inspecting the diff turned up no other user-facing gap
worth separate work.

#### What the user would still run into

A session renamed while a marked-action button is held down costs one extra click. Nothing fundamental requires
this—Farhelm could exclude titles when comparing held offers—but a rename inside a single click is rare and costs
nothing beyond clicking once more.

#### Doubts

None.

Option: A Confidence: confident Limits: small
