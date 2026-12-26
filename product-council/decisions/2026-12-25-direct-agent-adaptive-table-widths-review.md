# Follow-ups after adaptive reply table widths in Farhelm's agent interface

- Outcome: tentative
- Reserved: yes, the first question changes an explicit width-protection rule the maintainer approved
- Asked by: landed-plan review of direct-agent-adaptive-table-widths
- Commit: b13e90639aa833865f2b3c8af45a1d47fcafc23c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Reply tables in Farhelm's own agent interface now widen columns as later rows arrive instead of freezing on the first
three rows. Three follow-up questions came out of reviewing what landed:

1. **Narrow-window weighting of the first three rows:** Farhelm treats column widths seen in the first three rows as if
   at least two rows needed them. In narrower panes (such as 920 px wide), one wordy value among the first three rows
   keeps full space even when four later long values in another column wrap badly (20 lines instead of 13 on a
   four-column worker status table). Should Farhelm keep the current rule, plan a small comparison follow-up testing
   requiring two real rows before switching, or switch now?
2. **Real Mac trackpad swipe momentum:** Holding columns still for 0.2 seconds after the last sideways scroll step was
   tested only with simulated scroll events on Linux, not on a physical Mac trackpad. Should Farhelm leave it alone
   unless ordinary Mac use shows a jump, schedule a Mac trackpad check, or change the timing now?
3. **Anything else needed now that this has landed:** Does anything else in what landed need a follow-up or fix?

## As the user

1. Reading an agent's status table in a half-screen window beside my editor, four worker names wrap onto three lines
   each while one early elapsed-time phrase keeps a wide column to itself. I would want the shorter, cleaner table—as
   long as a table with many long explanations and only two unusually long keys does not get squeezed to make room for
   those two keys.
2. On a Mac, I swipe sideways across a wide table while the agent is still adding rows and let inertia glide to a stop.
   As long as columns stay aligned while gliding and settle afterwards, I never notice the internal timer; even a rare
   slight shift right as motion ends loses nothing.
3. Wide tables adapt cleanly as rows arrive, stay still while selecting or panning, look the same when reopened, and now
   scroll smoothly even when long.

## Decision

1. **Narrow-window weighting — tentative:** Recommend planning a small follow-up that tests requiring two actual rows to
   protect a column width—evaluated as an extra layout option alongside today's layout so a finished table is never
   taller than today—across a representative set of real tables (including tables with many short keys and long
   explanations followed by two long keys) before deciding whether to switch.
   - _Limits:_ Until that comparison lands, a single long cell in the first three rows can still waste noticeable
     vertical space in ordinary narrower panes (avoidable, temporary until the follow-up decides). Even after switching,
     narrow windows fundamentally trade wrapping between columns, so a lone early value can wrap when repeated values
     elsewhere save more lines overall (necessary).
   - _Why not switch immediately:_ The current evidence is an estimate on one table, and this modifies a rule the
     maintainer explicitly approved.
2. **Real Mac trackpad swipe momentum — confident:** Leave the 0.2-second post-swipe pause unchanged and do not schedule
   a dedicated Mac trackpad check; revisit only if ordinary Mac use actually shows a column jump.
   - _Limits:_ If a trackpad glide pauses for more than 0.2 seconds between events—or a user rests fingers still on the
     trackpad for over 0.2 seconds—at the exact moment new rows trigger a live column move, columns can adjust slightly
     early (avoidable by tracking when fingers leave the trackpad or lengthening the pause; rare and small).
3. **Anything else — confident:** Nothing else needs to happen beyond item 1.
   - _Limits:_ Very long tables past 128 rows or 64 KiB wait until completion to redistribute space between columns
     (avoidable, small); switching windows mid-drag cancels an unfinished drag selection or link press so column
     resizing cannot stay frozen indefinitely (necessary, completed selections stay); a link moving under a press in a
     short conversation needs a second click (avoidable, small).

## Why

1. Going from 20 lines down to 13 at an ordinary ~100-character pane width is a meaningful readability improvement.
   Because `columns.rs` already compares candidate allocations by estimated total height and keeps `Choice::FirstRows`
   as the tie-breaking baseline, evaluating true top-two widths as a candidate rather than a replacement preserves the
   guarantee that finished tables never get taller while keeping short columns protected. Testing against the seven
   reference tables and the 40-row stress case first verifies visual scan quality before changing an approved rule.
2. `Pans::PAUSE` (200 ms) is reset on every frame-paced macOS momentum `ScrollEvent` without mistaking momentum for a
   new touch start, so hitting a mid-glide jump requires a rare coincidence and causes at worst one harmless shift.
   Since the combined Mac walkthrough is already marked done, staging a special streaming-table repro is not worth the
   effort compared to watching in ordinary Mac use.
3. The report's main leftover—slow redraws on long tables—is already solved on main by `direct-agent-viewport-rendering`
   (2,000-row table redraws dropped from ~283 ms to ~5 ms).

## Where the members differed

- **Q4:** All three members agreed from round 1 on Option B (compare on the reference tables and stress cases first,
  keeping today's layout as a fallback candidate). Member B marked the interim narrow-pane waste as an avoidable limit
  pending the comparison, and the question is reserved because it changes an explicit rule in the effort brief.
- **Q5:** In round 1, A and C chose Option A (leave it alone until real Mac use shows a jump) while B chose Option B
  (add a short physical trackpad check to the next Mac tryout). In round 2, B moved to A after weighing how specific the
  coincidence would have to be and that no scheduled Mac walkthrough remains.
- **Q6:** All three members agreed unanimously and confidently on Option A from round 1.

## Members' answers

### Q4: A, first answer

#### As the user

I keep Farhelm beside my editor, so its pane is about 100 characters wide. The agent sends a table of workers. Four
names are broken over three lines each, while another column stays wide for one long phrase. I can read it, but it looks
clumsy and takes 20 lines instead of 13. I'd want the shorter table, as long as other tables didn't get worse.

#### Decision

Plan a small follow-up. Farhelm should also try a layout where one long early value gets no special protection, and use
it only when the whole table comes out shorter.

#### Why

A pane this wide is ordinary, and this is the kind of table that prompted the original request.

The choice isn't only between the old rule and a new one. Farhelm already compares three layouts by estimated height and
picks the shortest. The two-row version can be a fourth candidate instead of a replacement. A finished table would then
still never be estimated taller than today, which removes most of the risk of switching.

Height isn't everything, so first compare the results on the approved example tables and on the case with short keys and
long explanations. Changing it now would rest on estimates from one table.

#### What the user would still run into

- Until the follow-up lands, some tables in narrower panes are taller than they need to be. Nothing fundamental requires
  this. They're readable and no taller than before this work, so it's small.
- Afterwards, a typical early value may wrap when that makes the table shorter overall. Limited width makes some
  wrapping necessary.

#### Doubts

A shorter table can still be harder to scan, for example if dates wrap. The comparison should look for that. This
changes a rule the maintainer approved, so it needs their agreement.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I'm scanning a table of workers in a window beside my editor. Four worker names take three lines each, while a single
description of elapsed time gets a generous uninterrupted line. I'd happily let that description wrap once to make the
names easier to compare.

I'd also be disappointed if the opposite happened in a table with dozens of useful explanations and two unusually long
identifiers.

#### Decision

Compare the two rules on the reference tables and difficult cases before changing the approved behavior. Include a
version that keeps today's layout available and chooses the alternative only when it improves the result.

#### Why

The estimated improvement from 20 lines to 13 at a fairly ordinary window width is substantial enough to investigate. It
also persists across several nearby widths. But those estimates come from a model of one table.

The existing allocator already compares alternative layouts by estimated total height, including the heading. Counting
actual repeated widths could supply another candidate while retaining today's winner as a fallback. That would preserve
the existing estimated-height protection and favor the current layout on ties.

Check actual rendered heights, readable identifiers and explanations, and how often columns move while rows arrive.
Include the seven reference tables, the forty short keys followed by two long ones, and different orderings of the same
rows. Measure the extra sizing cost too.

#### What the user would still run into

Until that comparison informs a change, a single early outlier can still waste substantial space in an ordinary narrow
pane. Removing this requires revising the approved width rule. Some wrapping will always be necessary when everything
cannot fit.

#### Doubts

The best-looking table may occasionally be taller. That's why I'd inspect the rendered examples before switching.

Option: B Confidence: confident Limits: avoidable

### Q4: C, first answer

#### As the user

I read an agent's status table in a half-screen or laptop-sized window (around 920 pixels wide). One of the first three
rows happens to have a wordy duration like "about 2 hours and 15 minutes now," while later rows have short durations and
four long worker names. Because that single early cell kept extra width, all four worker names still wrap onto three
lines each, making the table 20 lines tall instead of 13—taking away most of the readability gain at an ordinary window
width.

#### Decision

Plan a small follow-up that compares requiring two real rows against the current rule across the seven approved
reference tables and stress cases, then switch if those checks stay clean.

#### Why

At realistic narrower widths (80–150 characters), giving a single early outlier double weight leaves substantial wasted
height (20 vs. 13 lines at 103 characters; 26 vs. 18 at 80). Checking `columns.rs` shows the downside is smaller than
the report suggests: `Choice::FirstRows` stays candidate 1 and wins ties, so tracking true top-two widths for
`Choice::Repeated` can never increase a finished table's estimated line count over `FirstRows`, and short columns
(`<= 14` cells, like dates and counts) remain protected by `narrowest == natural`.

Still, because this changes an explicit rule from the maintainer's brief and could wrap a lone long value in a small
table or shift streaming moves, testing against the seven reference tables and the 40-short-keys stress case first (B)
is safer than switching blind (C) and better than leaving ordinary split-screen tables bloated (A).

#### What the user would still run into

- Until the follow-up decides, a lone long cell in the first three rows keeps extra width in narrower windows
  (avoidable, temporary).
- Even after switching, narrow windows fundamentally trade one column's wrapping against another's, so a single long
  early cell can wrap when repeated long values elsewhere save more total lines (necessary).

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

I swipe sideways across a wide table on my MacBook while the agent is still adding rows. I expect the columns to stay
put until the table stops gliding. If they shifted once just afterwards, I might notice, but I'd lose nothing.

#### Decision

Leave it. Columns hold still during a swipe and its glide, and nobody needs to schedule a Mac check. Look again if
someone sees a column jump.

#### Why

The code treats the glide as part of the same swipe. Each glide event restarts the 0.2-second wait, and such events
normally arrive every frame or two. The Mac code doesn't mistake them for a new swipe. So the pause has a wide margin,
and I see no reason to change the number without evidence.

A problem would need a wide table still arriving, a swipe at that moment, an unusual gap in the events, and new rows
that justify moving columns. The result would be one visual shift. Ordinary use on a Mac will test this better than a
planned session.

#### What the user would still run into

- If I stop moving but keep my fingers on the trackpad for more than 0.2 seconds, the columns may adjust before I lift
  them. Tracking the fingers separately on a Mac could avoid this. It needs new rows at that moment and loses nothing,
  so it's small.

#### Doubts

I read the code but couldn't test a physical trackpad. The usual spacing of glide events is general knowledge, not
something I measured here.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I swipe sideways across a wide table on my MacBook while the agent is still adding rows. I expect the columns to stay
put until the table stops gliding. If they shifted once just as it stopped, I might notice, but I'd lose nothing.

#### Decision

Leave the timing alone and schedule nothing new. If someone sees a column jump during or just after a swipe, look at it
then.

#### Why

We all agree that the timing shouldn't change without evidence. The only difference is whether to add a trackpad check
to the next Mac tryout.

The notes for this effort already say that sideways trackpad panning still has to be judged on a real Mac, and they
planned a combined Mac walkthrough. Anyone doing that will swipe across tables anyway. B's check fits there, but needs
no separate action.

A dedicated check could also pass without proving much. A jump needs a table that is still arriving, an unusual gap in
the glide, and new rows that justify moving the columns, all at the same moment. The harm would be one visual shift.

#### What the user would still run into

- If I stop moving but keep my fingers on the trackpad for more than 0.2 seconds, the columns may adjust before I lift
  them. Tracking the fingers separately on a Mac could avoid this. It needs new rows at that moment and loses nothing,
  so it's small.
- After the table stops, columns that need to move wait another 0.2 seconds. Some wait is necessary, because Farhelm
  infers the end of a glide from a pause. I doubt anyone would mind.

#### Doubts

I couldn't test a physical trackpad, and I don't know whether the Mac walkthrough has already happened. If it hasn't,
B's description of what to try is useful for it.

#### What changed

My choice is the same, but I now think the disagreement is mostly about bookkeeping. B is right that made-up swipes
can't prove how a real one ends. I looked for whether that check was already expected, and trackpad panning is already
listed as something to judge on a real Mac.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I swipe sideways to read the last few columns while the agent is still filling in the table. My fingers leave the
trackpad and the table keeps gliding. If the columns change width halfway through, I can lose track of which value
belongs to which heading.

I'd expect the columns to settle once the glide stops.

#### Decision

Include a short physical trackpad check in the next Mac tryout. Keep the existing timing unless that check exposes a
problem.

#### Why

The automated test sends two horizontal movements 150 ms apart and checks that the columns stay put until 200 ms after
the second. That's good evidence for how the delay works. It doesn't establish how the end of a real swipe reaches
Farhelm.

The Mac event handling passes along scroll movements and gesture phases, while the table uses a pause to infer when
momentum has ended. A physical check answers something the synthetic test cannot.

Use a table wide enough to pan from its first row, then deliver rows that would visibly change the widths during a long
swipe. Try both a fast flick and a slow glide, including reaching the edge. Check that the columns settle afterward
without another action and that the remaining swipe doesn't move another table or scroll the conversation.

#### What the user would still run into

Columns can remain unchanged for a fifth of a second after motion stops. Shortening that delay or using a reliable
end-of-momentum signal could reduce it. I doubt someone reading a table would be bothered by that pause.

#### Doubts

I couldn't verify physical trackpad behavior. That's the reason for the check, and I see no evidence supporting a timing
adjustment yet.

Option: B Confidence: confident Limits: small

### Q5: B, final answer

#### As the user

I swipe across a wide table to read the rightmost columns while the agent is still adding rows. I want the columns to
stay aligned while the table glides. Once it stops, I expect the layout to catch up.

A small adjustment right at the end would be noticeable but easy to recover from.

#### Decision

Keep the current timing and revisit it if ordinary Mac use reveals a column jump. Don't schedule a separate trackpad
check.

#### Why

Each continuing pan event extends the pause. The existing tests establish that successive events postpone a pending
width adjustment and that the adjustment happens afterward without further input.

A visible failure would require several things together. The table must still be receiving rows, it must be wide enough
to pan, a width change must be pending, and the momentum events must have an unusually long gap before continuing. Even
then, the consequence is a layout shift.

The available evidence gives no reason to lengthen the pause, which would delay legitimate updates after every pan. A
deliberately staged manual check also has limited value for finding an intermittent timing problem.

#### What the user would still run into

A sufficiently long pause during a gesture can allow a pending adjustment before the gesture finishes. More precise
platform-specific gesture tracking could reduce that possibility. Given the combination of circumstances and the limited
consequence, this is small.

#### Doubts

Physical trackpad behavior remains unverified. I don't see evidence that warrants changing the product or scheduling
verification.

#### What changed

I changed from B to A. We agree about leaving the timing alone. The others persuaded me that explicitly arranging a
streaming table and a coincident swipe adds little evidence beyond watching for the problem during ordinary Mac use.

Option: A Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

On a Mac, I swipe sideways on my trackpad to read the right columns of a wide table while the agent is still adding
rows, lift my fingers, and let inertia coast to a stop. As long as columns stay still while the table is visibly moving,
I do not notice or care about the internal timer. Only if columns jumped sideways right under my eyes as the swipe
slowed down would it feel jarring.

#### Decision

Leave the 0.2-second pan-hold timing as it is and revisit it only if real use on a Mac trackpad actually shows a column
jump.

#### Why

`Pans::PAUSE` (200 ms in `pan.rs`) is already what Farhelm uses to keep macOS trackpad momentum bursts bound to one
table—roughly 12 frames at 60 Hz, comfortably wider than normal decelerating momentum intervals. Hitting a visible jump
would require a rare combination: panning a wide, still-streaming table on a Mac trackpad, hitting a gap longer than 200
ms between the final decelerating ticks, and having a rare live column-move threshold fire in that exact instant. Even
then, the worst effect is one harmless width adjustment right as scrolling stops, with stationary-pointer link
protection intact.

Changing the timeout without real-Mac evidence (C) risks making post-pan updates sluggish by guesswork, and scheduling a
dedicated follow-up or manual test task (B) for an unobserved, low-consequence edge case isn't worth the effort.

#### What the user would still run into

If macOS momentum ever delivers a final deceleration tick more than 0.2 seconds after the previous one right as a live
column move triggers, columns could shift right as the coast ends. Tuning the pause or inspecting platform momentum
phases could avoid this, so it is avoidable, but the timing coincidence is rare and the effect is small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

On a Mac, I swipe sideways on my trackpad across a wide table while the agent is still adding rows, lift my fingers, and
let inertia coast to a stop. I expect columns to stay steady while the table is gliding and settle cleanly once it
stops. If an unusual pause near the very end of a glide ever let columns settle a moment early, I might notice the
shift, but I would lose nothing.

#### Decision

Leave the 0.2-second pan-hold timing unchanged and do not schedule a dedicated Mac trackpad verification task; revisit
only if ordinary Mac use reveals a column jump.

#### Why

We all agree not to change `Pans::PAUSE` (200 ms) without evidence. The remaining question is whether to track a manual
physical-trackpad verification step (B) or leave it alone unless someone sees a problem (A).

Option A is better for two reasons. First, the combined Mac walkthrough in `efforts/direct-agent-experience.md` was
already marked done on 2026-12-24, so there is no scheduled "next Mac tryout" to piggyback on; running Member B's
scripted test would require setting up a custom streaming wide table timed to hit a live-move threshold mid-swipe.
Second, `view.rs::table_wheel` already feeds every momentum `ScrollEvent` into `Pans::wheel` (resetting the 200 ms
window on every frame-paced glide event without mistaking momentum for `TouchPhase::Started`), so a mid-glide jump needs
an unusual >200 ms gap coinciding with a rare live column move—and causes at worst one harmless reflow right as motion
stops, with stationary-pointer link protection intact.

#### What the user would still run into

- If macOS momentum ever gaps past 0.2 seconds before a final deceleration tick—or if a user rests fingers still on the
  trackpad for over 0.2 seconds—right as a live column move triggers, columns can adjust slightly early (avoidable with
  a longer pause or platform touch-phase tracking; rare and small).

#### Doubts

None.

#### What changed

Nothing changed my vote. Member B's strongest point is that synthetic Linux events cannot prove real macOS trackpad
deceleration timing; I agree, but with no scheduled Mac walkthrough left and such a narrow, low-impact failure mode,
engineering a manual streaming-table repro does not justify its cost over waiting for ordinary Mac use to surface any
real jump.

Option: A Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

An agent sends a table whose later rows have longer names. The columns widen once or twice, settle, and look the same
when I come back. If I'm selecting text, they wait. That's what I'd expect, and long tables now scroll smoothly too.

#### Decision

Nothing else needs to happen beyond the narrower-window follow-up in Q4.

#### Why

The main complaint is fixed, and the final layout doesn't depend on how the rows arrived. The slow redraws that the
report left open have since been fixed: its follow-up measured a 2,000-row table at about 5 ms per redraw instead of 283
ms.

The landing found one conflict with the new prompt layout. It was in a test's assumption, not in the app, and the test
was corrected. I found no remaining problem that would justify more work.

#### What the user would still run into

- A very long table, past 128 rows or 64 KiB of text, may keep awkward columns until it's complete. Rechecking
  everything as rows arrive would remove this, at a growing cost. It's temporary and uncommon, so small.
- If another window takes focus while I'm dragging a selection, I have to start the selection again. Farhelm could try
  to resume it, but it may never learn that I released the button. It's small, and a finished selection stays.
- Columns can shift a little while I'm reading a table that is still arriving. This is necessary, because later rows
  aren't known in advance.

#### Doubts

This hasn't been tried with a real agent or on a Mac. The timings come from test conversations on Linux.

Option: A Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I scroll back to compare two rows while the agent finishes the table, select some results to copy, then widen the
window. Later I reopen the conversation. I expect the same information, sensible columns for the available room and no
unexpected jump to the newest reply.

If a link moves out from under my pointer while I'm clicking, I'd prefer to click again over opening the wrong
destination.

#### Decision

No further adaptive-width work beyond the narrower-window comparison and Mac check. Keep the existing behavior when a
selection, link press or window switch interrupts a layout change.

#### Why

The important cases are covered unusually well. Completed tables are sized from their retained contents independently of
how the rows arrived. The tests cover cancellation, interrupted output, resizing, selection, copying, links and
reopening.

The interaction with bottom-aligned conversations was caught during landing and has its own regression test. Losing
window focus cancels an unfinished gesture, which prevents a missed release from leaving the table stuck. A completed
selection survives.

The separate rendering work has also substantially reduced ordinary redraw costs. Its remaining performance questions
belong with that work.

#### What the user would still run into

A link that moves during a press in a short conversation needs another click. Avoiding that would require holding the
conversation's position during the press. The overlap between a brief click and incoming output makes this a small
inconvenience.

Very long tables can retain imperfect widths until completion. More incremental sizing work could improve that, but the
current limit keeps incoming rows inexpensive and the final layout still gets reconsidered.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

Wide reply tables now adapt cleanly as rows arrive, stay still while I drag, pan, select, or press a link, settle to the
same layout I would see after reopening the conversation, and scroll smoothly even on very long tables. Beyond the
narrower-window weighting (Q4) and watching Mac trackpad momentum in ordinary use (Q5), nothing else in this change
causes friction.

#### Decision

Do nothing else for `direct-agent-adaptive-table-widths` beyond Q4 and Q5.

#### Why

The one major leftover in the report—slow redraws on long tables—is already solved on main by
`direct-agent-viewport-rendering` (cutting 2,000-row table redraws from ~283 ms to ~4.7 ms). The remaining behaviors
from this stack are sound: cancelling an in-progress selection drag or link press on window focus loss prevents stuck
holds while preserving finished selections; keeping pan-burst state when a table disappears prevents leftover sideways
swipe momentum from scrolling the transcript vertically; and naming `icu_segmenter` directly adds no new crate beyond
what GPUI already pulls in.

#### What the user would still run into

- Past 128 rows or 64 KiB of text, a still-arriving table only grows columns into spare room and waits until the table
  finishes to redistribute width between columns (avoidable by raising the live-rescoring cap, but small since few
  tables grow that large and the final layout still resolves on completion).
- A very wide 512-column table takes ~50 ms longer on new rows and completion (avoidable, small because replies rarely
  have hundreds of columns).
- Switching windows mid-drag cancels the unfinished drag or link press (necessary so another window swallowing mouse-up
  cannot trap table layout holds; completed selections remain).

#### Doubts

None.

Option: A Confidence: confident Limits: small
