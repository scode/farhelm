# What is left to do about link and file preview refusal advice?

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of link-preview-refusal-advice
- Commit: 90e39036849b454319f1f45a09af1f333d07e955
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Clicking a web link before its preview was fully shown, or with no preview open, now tells you to move the pointer away
and hover again instead of falsely advising you to enlarge the window. Three questions came out of reviewing what
landed:

1. **Fitting previews getting stuck closed.** Normally a link's preview stays closed only after a refused click or when
   the preview is too large for the window. In two cases where the preview actually fits and the user has not clicked
   yet—after pressing Escape, moving along the link, and having an approval dialog open and close, or when a preview
   that takes a moment to load (such as a wrapped remote file path or remote localhost link) opens right under the moved
   pointer—the preview gets stuck closed until you move completely off the link. Leave both alone, add the late-opening
   case to the existing review-queue entry, or plan a follow-up now?
2. **File-path click refusals still giving false window-size advice.** Dismissing a file preview with Escape and
   clicking without moving still tells you to enlarge the window even when it fits. Leave file paths alone, plan a small
   follow-up, or fix now?
3. **Anything else in the report.** Does anything else in this plan's report or landing notes need action?

## As the user

1. I hover a long wrapped remote file path or link in a conversation and slide my pointer down to the second line while
   Farhelm checks it. The preview flashes under my pointer and disappears, and clicking refuses until I move completely
   off the link and hover again (and for file paths, falsely blames the window size).
2. I press Escape to get a file preview out of my way while reading, then click the path without moving. Farhelm tells
   me to enlarge a window that easily showed the preview a moment ago, and clicking again can clear the explanation
   silently.
3. On a Linux laptop with 125% or 150% display scaling, a link preview near the right edge is completely visible inside
   the window, yet every click is refused and hovering again fails the same way every time until I resize the window.

## Decision

1. **Fitting previews getting stuck closed (tentative — recommend planning a follow-up now):** two members recommend
   planning a follow-up now (paired with Q2) so newly opening previews anchor at the current pointer position and
   already-dismissed previews never count as covering the pointer, noting that the late-opening bug hits wrapped remote
   file paths on every platform, not just wrapped remote localhost links on a Mac. The third member prefers adding the
   late-opening cases to the existing review-queue entry because moving off the link recovers immediately with no lost
   work. Genuinely oversized previews still stay hidden until you move off the link (necessary to avoid covering the
   link and flickering).
2. **File-path click refusals (confident): plan a small follow-up** (covering download, open, and copy in terminals and
   conversations) so file paths advise hovering again when no preview was open, advise enlarging the window only when
   the preview truly does not fit, and keep repeat clicks on refused file previews from clearing the explanation
   silently. A small plan was chosen over an immediate patch because remembering the refusal reason across repeat clicks
   and settling exact wording and rules needs care. Early clicks before a file preview first appears stay silent (an
   intentional choice so ordinary text does not trigger noisy refusals, small).
3. **Anything else (confident): plan a follow-up now to verify and fix the Linux fractional-scaling preview bug**, ahead
   of the other link polish, so visibly whole previews touching the window edge are never refused repeatedly. Leave rare
   one-hover advice quirks (such as enlarging the window with the keyboard while resting on an oversized link, or a
   terminal swapping link text under a stationary pointer) alone, since hovering again recovers right away (avoidable by
   rechecking closed previews on resize or text changes, small).

## Why

- On Q1, `direct_agent/links.rs` (`hover_to` + `place_disclosure`) anchors late-opening previews where the pointer first
  entered the link rather than where it currently sits, affecting wrapped remote file paths whenever the remote check
  finishes as the user moves down a line, while `TranscriptLinks::left` and `AttachedTerminal::display_covers_pointer`
  treat dismissed previews as still covering the pointer.
- On Q2, `Hidden::Absent` in `terminal/disclosure.rs` already distinguishes "no preview open" from "doesn't fit", and
  combining the wording fix with the related queued silent repeat-click bug fixes file-path refusal explanations in one
  pass.
- On Q3, `layers.rs` clamps a popover inside `content_area` (`popover_origin`) before `PlacedPopover::prepaint` rounds
  to whole logical pixels (`round()`), which can push the right edge past `content_area.right()` by a fraction of a
  pixel under 125%/150% scaling and fail `disclosure::fits`'s strict `<=` check
  (`review_feedback_queue/fractional-scaling-refuses-links-at-edge.md`). Verifying reproduction under fractional scaling
  first ensures the inward clamp fixes the real device-pixel geometry.

## Where the members differed

- **Q1:** In round 1, Members A and B favored adding the second case to the review queue (Option B), while Member C
  favored planning a follow-up now (Option C) after finding wrapped remote file paths hit the same code path. In round
  2, A and B moved to C based on C's finding, while C moved to B on proportionality (since one extra hover recovers
  immediately).
- **Q2:** Member C initially favored an immediate wording PR (Option C); in round 2 C joined A and B on planning a small
  follow-up (Option B) so the related silent repeat-click bug and rule updates are handled together.
- **Q3:** All three independently picked the Linux fractional-scaling bug in round 1 (with A `unsure` pending live
  reproduction); in round 2 all three converged confidently on planning a verify-first follow-up.

## Members' answers

### Q1: A, first answer

#### As the user

I'm reading a conversation and want to follow a long, wrapped link. The preview doesn't come up, I click, and Farhelm
says: "Move the pointer away and hover again." I do, and it works. I'd shrug and forget it. The first case needs Escape,
a move along the same link and a dialog in just the right place. The second needs a wrapped localhost address and a
preview that arrives late while I'm moving down it. I might hit either once in a long while.

#### Decision

Fix both together when that part of the app is next worked on. For now, add the second case to the existing queue entry
so it isn't forgotten.

#### Why

The harm is one extra hover. Nothing opens unseen, nothing is lost, and the message now gives the right remedy, so this
doesn't justify its own plan.

Leaving both alone for good would be wrong, since they are real mistakes with a shared cause. Farhelm decides "the
preview covers the pointer" from where the preview was drawn, without asking whether it is still open or why the pointer
is under it. The first fix is a small check already written down in the queue entry. The second needs a little more
thought, because the preview really is over the pointer.

Whoever fixes it should include file paths. The same mistake holds them back too, and they then wrongly say to enlarge
the window.

#### What the user would still run into

Until it is fixed, a fitting preview occasionally stays closed until I move off the link. Nothing fundamental requires
this. A typical user would rarely meet it, and the message says how to get past it. Removing it takes the small fix
above.

#### Doubts

I read the code but did not reproduce either case.

Option: B Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I'm reading a conversation with an agent on a remote host. I slide the pointer onto a long file path that wraps over two
lines and on down to the second line. A moment later the preview flashes up under my pointer and vanishes. I click, and
Farhelm refuses and tells me to enlarge the window. The window is fine, and enlarging it doesn't help. I'd think
downloading files was flaky.

#### Decision

Plan a small follow-up now. A preview that arrives late opens where the pointer is, not where it first touched the link.
A preview I already put away no longer counts as covering the pointer.

#### Why

I first thought the late preview affected only wrapped localhost links on a Mac. It also affects wrapped file paths in
conversations. Those previews always wait for the host to confirm the file, so a slow connection makes this more likely,
and no unusual keys or dialogs are needed.

Terminals already open the preview at the pointer's current position, so conversations only need to do the same. The
Escape case is a small check already written down in the review queue. One plan should cover this and Q2, since they
touch the same behavior. It should also cover the same Escape mistake in terminals.

#### What the user would still run into

A preview too tall to fit above or below the pointer stays closed until I move off the link. That is necessary: it would
otherwise cover the link and flicker open and closed.

#### Doubts

I confirmed this by reading the code, not by reproducing it.

#### What changed

Member C's finding changed my mind. I checked it, and it is correct. My earlier answer rested on the late preview being
a rare Mac-only case. B's point that moving away recovers is true, but with file paths the message also names the wrong
remedy first.

Option: C Confidence: confident Limits: necessary

### Q1: B, first answer

#### As the user

I'm following a long address an agent printed. I move down to the next line while waiting for the preview, and it
disappears almost as soon as it arrives. Clicking tells me to move away and hover again. That's mildly annoying, but I
know how to get unstuck.

After deliberately dismissing a preview with Escape, I'd be less surprised that it stays closed.

#### Decision

Add the late-opening preview to the existing review finding. Fix both together when that finding comes up for triage.

#### Why

Both cases mistake a preview covering the pointer for a preview that cannot fit. Neither opens anything unseen, and
moving away and back restores normal behavior.

The first requires a particular sequence involving Escape, movement within one link and another panel appearing in the
right place. The second requires a wrapped address, a delayed tunnel lookup and movement into the eventual preview.
Neither warrants scheduling work ahead of more consequential problems.

The eventual fix should disregard closed previews and position a newly opening preview relative to the pointer's current
location. Check delayed file previews too, since they share the placement mechanism. Preserve the protection against a
genuinely oversized preview repeatedly opening and closing over the pointer.

#### What the user would still run into

Until then, either sequence can require another hover. That's avoidable with the placement and dismissal fixes above,
but the combinations are narrow and recovery is immediate.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

An agent gives me a long file path on a remote host. I move down its wrapped lines while Farhelm checks whether I can
download it. The preview briefly appears, disappears, and clicking tells me to enlarge the window. I have no reason to
connect that failure with how I moved the pointer.

I'd expect the preview to appear beside wherever my pointer has settled.

#### Decision

Plan a follow-up now covering both cases, including delayed file previews. A fitting preview should appear beside the
current pointer without requiring another hover.

#### Why

File paths change the calculation. Checking a remote file takes time on every fresh hover, and moving along a wrapped
path during that wait is an ordinary gesture. This can happen on either desktop platform.

The fixes address two distinct assumptions in the same machinery. A dismissed preview's old position says nothing about
what currently covers the pointer. The position where a hover began is also a poor place to anchor a preview that opens
later.

Use the current pointer position when opening a preview, without making an already visible preview chase the pointer.
Preserve the existing protection against a genuinely oversized preview repeatedly opening and closing.

#### What the user would still run into

None attributable to these mistakes. A genuinely oversized preview still needs more room, and deliberately dismissing a
preview still keeps it away during the same uninterrupted hover.

#### Doubts

None.

#### What changed

I previously treated delayed file previews as something to check during eventual triage. C identified why they follow
the same path, and the asynchronous file check makes the problematic gesture considerably more ordinary than the Mac
tunnel example suggested. That warrants moving the combined fix forward.

Option: C Confidence: confident Limits: none

### Q1: C, first answer

#### As the user

I'm reading a long wrapped link or file path in a conversation on a remote host. I move my mouse onto the top line and
down to the second line to click it while Farhelm is still checking the link. Suddenly the preview opens right under my
pointer, disappears, and refuses my click until I move completely off the link and hover again. In a rarer case, I
dismiss a preview with Escape, move along the link, an approval dialog opens and closes over my pointer, and the link is
stuck closed the same way. Moving off and back works around it, but the wrapped-link case feels broken.

#### Decision

Plan a follow-up now to fix both cases so a preview that fits never gets stuck closed when no click was refused.

#### Why

Checking the code showed the second case is broader than the brief says: in `direct_agent/links.rs`, `hover_to` keeps
the pointer's original entry point while moving within the same link, and `place_disclosure` anchors any late-opening
preview there. That hits wrapped remote file paths whenever the remote check finishes after the user moves down a
line—not just wrapped remote `localhost` links on a Mac—and on file paths it also triggers the wrong enlarge-window
error.

Both bugs have tiny root-cause fixes in the same files: check that a preview is actually open (`!dismissed` and
`layers::is_open`) in `TranscriptLinks::left` and `AttachedTerminal::display_covers_pointer`, anchor late-opening
previews at the current pointer position, and only hold back previews that truly don't fit beside the pointer. Fixing
both removes fragile workarounds rather than letting them sit in the backlog.

#### What the user would still run into

A preview genuinely too tall to fit above or below the pointer still stays hidden until you move off the link. That is
necessary so it does not cover the link itself or flicker open and closed on every frame.

#### Doubts

None.

Option: C Confidence: confident Limits: none

### Q1: C, final answer

#### As the user

I'm reading a long wrapped link or file path in a conversation on a remote host. I move onto the top line and down to
the second line while Farhelm is still checking the link; the preview flashes over my pointer, disappears, and refuses
my click until I move off the link and hover again. In a rarer case, I dismiss a preview with Escape, move along the
link, an approval dialog opens and closes over my pointer, and the link gets stuck closed the same way. It is mildly
annoying, though moving off and back fixes it right away.

#### Decision

Add the late-opening wrapped-link case—covering both Mac remote `localhost` addresses and wrapped remote file paths—to
the existing review feedback queue entry, and fix both together when triaged.

#### Why

Even though `direct_agent/links.rs` (`hover_to` + `place_disclosure`) triggers the late-opening bug for wrapped remote
file paths too, the worst consequence is one extra hover: nothing opens unseen, no work is lost, and moving off the link
recovers immediately (unlike Q3's persistent block). Spinning up a dedicated plan now isn't proportional to that harm.

Recording both causes together ensures the eventual fix addresses the shared root problem cleanly—ignoring closed
previews in `TranscriptLinks::left` and `AttachedTerminal::display_covers_pointer`, anchoring newly opening previews at
the current pointer, and holding back only previews that genuinely don't fit—including for file paths.

#### What the user would still run into

Until triaged and fixed, either sequence can leave a fitting preview closed until you move off the link and hover again
(and for a wrapped remote file path, clicking it can still show the enlarge-window error until Q2 or this fix lands).
Nothing fundamental requires this, but the sequences are narrow and recovery is immediate.

#### Doubts

None.

#### What changed

I moved from Option C to Option B. Even after accounting for wrapped remote file paths, Members A and B's
proportionality argument is stronger: a one-hover hiccup with no lost work and no safety gap doesn't justify its own
plan ahead of real blockers like Q3, as long as the wrapped-file-path reachability is recorded on the queue entry so
both are fixed together.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I point at a file path, its preview gets in my way, and I press Escape. Then I decide I want the file and click without
moving. Farhelm says the full preview isn't visible and tells me to enlarge the window. The window is already big, so
the advice is silly. The message also says to hover again, which does work. I'd be briefly annoyed, more so because web
links now get this right.

#### Decision

File paths should give the same honest advice as web links: tell me to move the pointer away and hover again, and
mention enlarging the window only when that would help. Do it as a small planned follow-up.

#### Why

Farhelm shouldn't give advice that can't work, and two kinds of link that behave alike should explain themselves alike.

I confirmed the case in the code. File paths use one message both for "too big for the window" and for "no preview
open". Web links already separate the two, so the fix is mostly wording, for downloads and for copies.

It isn't urgent, because the current message contains the working remedy. It also needs agreed sentences and an update
to the written rule, which suits a small plan better than a rushed fix. Clicks made too early on a file path should stay
silent, as the maintainer decided earlier.

An ordinary second click after a successful download isn't affected, because the preview opens again by itself.

#### What the user would still run into

Two rare leftovers. A file preview held closed by the mistake in Q1 would still blame the window until that is fixed. In
a conversation, a second click on a refused path can say nothing, which is already in the review queue. Neither is
fundamental, and a typical user would rarely meet them.

#### Doubts

It is rare enough that leaving it would do little harm. The low cost decides it.

Option: B Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I put a file's preview away with Escape, then click the path without moving. Farhelm tells me to enlarge a window that
is already big enough. A web link in the same place gives me the right advice.

#### Decision

Plan one small follow-up, together with Q1. File paths tell me to move away and hover again, and mention enlarging the
window only when that would help. This covers downloading, opening and copying, in terminals and conversations. A second
click on a refused path repeats the explanation.

#### Why

All three of us want the same result, so only the route is open. If this were just a change of two sentences, an
immediate fix would be fine. But the wrong advice has three sources: the shared wording, the mistaken "too large"
verdict from Q1, and the second click that erases the explanation. Fixing only the first would leave the others in the
same place.

The sentences also need agreeing, and the written rule for file paths needs updating. A small plan handles all of that
once.

#### What the user would still run into

A click made just before the preview first appears still does nothing and says nothing. Nothing fundamental requires
that. The maintainer chose it, and the preview normally appears a moment later, so a typical user wouldn't be bothered.

#### Doubts

None. The choice between B and C is about process, and either gives the user the right result.

#### What changed

I kept B but widened it. B's point about the second click convinced me to include that here instead of leaving it in the
queue. C is right that the wording change alone is tiny, but it doesn't cover all the ways a file path gives wrong
advice.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I dismiss a file preview to read the text underneath, then decide to download the file after all. Farhelm tells me to
enlarge a window that accommodated the preview a moment ago. I might resize it unnecessarily or conclude that
downloading files is broken.

I'd expect the same useful advice I get for a web link.

#### Decision

Plan a small follow-up covering file downloads, opening downloaded files and copying file contents, in both terminals
and conversations. Give accurate advice on repeat clicks too.

#### Why

The distinction between a missing preview and one that doesn't fit already exists. Both kinds of file action currently
give the same enlargement advice in those two cases.

There's also a related finding in the review queue. A second click on a file whose preview was clipped or covered can
erase the explanation and produce no new one. Address that alongside the wording so repeated attempts remain
understandable.

That takes a little more care than substituting two sentences. Farhelm needs to remember why it refused the file action
without treating a previous refusal as permission to transfer anything. A small planned change is appropriate.

#### What the user would still run into

A click before Farhelm has established that the path names a downloadable file can still do nothing. That's sensible for
ordinary text that merely looks like a path.

An otherwise valid file clicked just before its preview first appears also stays silent. Explaining that case would
require changing the existing early-click policy. The preview normally arrives immediately afterward, so I'd leave that
alone here.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

I dismiss a file preview to read something underneath it, then decide to download the file. Farhelm tells me to enlarge
the window that just showed the preview perfectly well. Clicking again can make the explanation disappear altogether.

I'd want a useful explanation each time I try.

#### Decision

Plan a small follow-up for file downloads, opening downloaded files and copying file contents, in terminals and
conversations. Give the correct advice on repeat refusals too.

#### Why

The existing distinction between an absent preview and one that doesn't fit makes the first wording correction
straightforward. The maintainer's chosen web-link wording supplies a good pattern.

The related second-click problem makes this more than a wording substitution. After an ordinary file refusal, Farhelm
can forget that the file was downloadable when it withdraws the preview and its file check. It needs to retain enough
information to explain another refusal without authorizing a transfer or inventing a refusal for an ineligible file.

That's a useful, bounded piece of work to plan alongside Q1. The existing message already includes hovering again, so
there's little urgency to ship the wording separately.

#### What the user would still run into

A click just before a downloadable file's preview first appears remains silent. That's an existing deliberate choice.
Explaining those clicks would require revisiting how Farhelm distinguishes an early attempt from clicking ordinary
path-shaped text. The preview normally follows immediately.

#### Doubts

None.

#### What changed

C convinced me that the first wording correction alone would suit a direct PR. I'd still plan the complete correction
because otherwise the second attempt can immediately undo the benefit of the first explanation.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I hover a file path in a terminal or conversation, press Escape to get the preview out of my way while reading, and then
click the path without moving the pointer. Farhelm refuses to download or copy the file, which is fair because the
preview isn't showing—but it tells me to enlarge the window. My window is already plenty big, and enlarging it won't
help, while a web link right beside it already tells me to move the pointer away and hover again.

#### Decision

Fix file-path click refusals immediately in a small PR so they say to move the pointer away and hover again when no
preview was open, keeping the enlarge-window advice only when the preview actually didn't fit.

#### Why

Telling the user to enlarge the window when the preview fits is a misleading instruction, and leaving file paths
inconsistent with web links right after fixing web links breaks a shared pattern for no product reason.

The implementation cost is minimal and has no design ambiguity: `Hidden::Absent` in `terminal/disclosure.rs` already
separates "no current preview" from "doesn't fit", the maintainer already chose the web-link wording pattern, and silent
early clicks before a preview first appears (`R-M5XPE`) stay unchanged. Updating `Hidden::file_words` (plus any file
hold that wasn't about size, if not already removed by Q1), adding tests, and updating the file-link rule fits cleanly
in one small direct PR without needing a planning cycle.

#### What the user would still run into

Clicking a file path before its preview first appears still does nothing silently; that is an intentional choice to
avoid noisy refusals on ordinary text. After a refused click on a covered or Escape-dismissed file preview, a second
click without moving clears the first message and stays silent instead of repeating it. Nothing fundamental requires
that—keeping the hold refusable for repeat clicks as web links do would fix it—but the first click already gave the
right advice, so it is minor.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I hover a file path in a terminal or conversation, press Escape to get the preview out of my way while reading, and then
click the path without moving the pointer. Farhelm refuses to download or copy the file, which makes sense, but tells me
to enlarge the window even though my window is plenty big. If I click again without moving, the explanation disappears
silently. I want the same clear hover-again advice that web links already give, including on a repeat click.

#### Decision

Plan a small follow-up to give file-path click refusals (download, open, and copy, in terminals and conversations) the
same accurate hover-again advice as web links when no preview was open, and keep repeat clicks on refused file previews
from going silent.

#### Why

Web links and file paths shouldn't contradict each other, and Farhelm shouldn't tell users to enlarge a window when that
cannot help. `Hidden::Absent` in `terminal/disclosure.rs` already separates "no preview open" from "doesn't fit", while
silent early clicks before a preview first appears (`R-M5XPE`) stay unchanged.

Doing this as a small planned follow-up rather than an immediate direct PR is better for two reasons: the current
message already includes "and hover again" so it isn't urgent, and bundling the related silent repeat-click bug requires
remembering refusal reasons carefully without admitting a file transfer, plus confirming the exact download/copy
sentences and updating `R-FAJVX`.

#### What the user would still run into

Clicking a file path before its preview first appears still stays silent; that is intentional so clicking ordinary text
doesn't produce noisy refusals. A file path stuck closed by Q1's bug could still blame the window until Q1 is fixed or
the follow-up checks size on file holds too; that is avoidable and small.

#### Doubts

None.

#### What changed

I moved from Option C to Option B. Members A and B convinced me that because the current message already contains "and
hover again", exact wording and spec updates need agreement, and fixing the related silent repeat-click bug takes
slightly more care around refusal state, a small planned follow-up fits better than a rushed direct PR.

Option: B Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I use Linux with my display at 125% or 150%, which is common on laptops. I point at a link near the right side of the
window and see its whole preview. I click and am told that the preview isn't fully visible and that I should enlarge the
window. I hover again and get the same answer every time, until I happen to resize or maximize. I would think links in
Farhelm are broken.

#### Decision

Plan a follow-up now so that a preview in plain view always counts as visible on scaled Linux displays. Nothing else in
the report needs action.

#### Why

The report mentions this in passing as an old problem outside the plan. For the user it is much worse than Q1 or Q2: it
repeats, hovering again doesn't help, and it blocks file downloads as well as links.

It is already in the review queue, rated high, but I found no plan or TODO entry for it. The code supports the finding.
Farhelm places the preview against the window's edge, rounds its position to a whole pixel, and then demands that it not
cross the edge by any fraction. The fix looks small: keep the preview inside after rounding, or allow one pixel.

The landing review's four other cases of imperfect advice are very narrow. Every click in them is still safely refused,
so I'd leave them.

#### What the user would still run into

Those four narrow cases, where the first message may give the wrong one of two remedies. Nothing fundamental requires
them, but they need unusual timing or a program swapping links under a still pointer. A typical user wouldn't notice.

#### Doubts

Nobody has seen this in a running window. It was worked out from the code, so the follow-up should first confirm it on a
scaled display. Someone could also reasonably say that being in the queue is enough.

Option: B Confidence: unsure Limits: small

### Q3: A, final answer

#### As the user

My Linux display is set to 125%. I see a link's whole preview at the right edge of the window, click, and am told it
isn't fully visible. Hovering again gives the same answer every time. I'd conclude that links are broken.

#### Decision

Plan a follow-up now, ahead of the other link work. First show the problem in a test at a fractional scale or on a real
scaled window, then fix it so that a preview in plain view always counts as visible. Leave the report's other narrow
cases alone.

#### Why

This blocks a basic action repeatedly, on an ordinary setup, with advice that doesn't work. That makes it the most
important item in this report.

The code supports the finding. The preview is placed exactly against the edge and then rounded to a whole pixel, and
nothing pulls it back inside. The click check allows no overshoot at all.

Verifying first is worth it because the exact fix depends on how the window's edge is measured on a real scaled display.
If it can't be reproduced, the follow-up should say so and stop.

#### What the user would still run into

A few unusual sequences still give the wrong one of two remedies once, such as enlarging the window from the keyboard
while resting on a link. Nothing fundamental requires them. Moving the pointer clears them, and a typical user wouldn't
notice.

#### Doubts

Nobody has seen it in a running window. The verification step deals with that.

#### What changed

I moved from unsure to confident. My reservation was about whether the problem is real, not about what to do. All three
of us reached the same decision separately, and checking first makes it right either way.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I'm on Linux with display scaling at 125%. I can see the entire preview against the right edge of my window. Farhelm
says it doesn't fit. I move away and hover again, and it refuses every time.

I'd care considerably more about that than about getting the wrong advice once while a preview is still appearing.

#### Decision

Prioritize verifying the existing Linux fractional-scaling finding and plan a fix if confirmed. Leave the other reported
wording exceptions alone.

#### Why

The placement calculation keeps a preview inside the window, but its position is subsequently rounded and snapped to
display pixels. The visibility check then compares the resulting bounds strictly against the original window edge. The
arithmetic in the queued finding is credible, including for ordinary-sized windows.

That can make repeated attempts fail for the same link. Fix placement so a fitting preview actually stays inside the
available area, preserving the requirement that the full destination be visible.

The remaining cases involve a very early click, changing terminal output, resizing without moving the pointer, or the
dismissal sequence in Q1. Following the advice generally gets the user to the correct result or explanation.

#### What the user would still run into

Some unusual sequences still give stale advice for one hover. Eliminating that would require reassessing preview size
after changes to window geometry or link text, including while the preview is closed. The extra work buys little for
those sequences.

#### Doubts

The fractional-scaling calculation hasn't been confirmed in a running affected window. That's why verification comes
first.

Option: B Confidence: confident Limits: small

### Q3: B, final answer

#### As the user

I'm using Linux at 125% scaling. A link preview appears fully visible against the right edge of my window, yet Farhelm
refuses the click. Moving away and hovering again produces exactly the same result.

I'd probably conclude that something about this link is unsupported. I wouldn't guess that resizing the window slightly
might fix it.

#### Decision

Plan a follow-up now, beginning with verification under fractional scaling. If reproduced, correct preview placement so
a fitting preview remains inside the window after rounding.

#### Why

This deserves priority because it can repeatedly prevent an ordinary action on a supported display configuration. The
other imperfections in the report generally clear on a fresh hover.

The source supports the reported arithmetic. Farhelm first places the preview inside the available area, then rounds its
position, and the drawing system snaps that position to display pixels. The final visibility check permits no overshoot.

Verification should exercise that entire sequence, including the window frame. I'd correct placement and retain the
strict visibility check. Allowing a pixel of actual clipping would weaken a safeguard unnecessarily.

#### What the user would still run into

A very early click or a link changing under a stationary pointer can still produce advice that is inaccurate for one
hover. Removing those exceptions would require reassessing a closed preview when its contents or available room change.
The unusual timing and immediate recovery make that unnecessary.

#### Doubts

The exact window geometry has not been confirmed on a running affected desktop.

#### What changed

A's reservation is a reason to verify before changing placement. It doesn't undermine my confidence that verification
warrants scheduled work. I agree with C about the likely cause, but the shared placement code makes confirming the
correction worthwhile.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I'm using Farhelm on a Linux laptop with 125% or 150% display scaling in a normal, non-maximized window. I hover a long
wrapped link or a link near the right edge of the window. The full preview appears right in front of me, completely
inside the window. I click it, and Farhelm refuses to open it (or download/copy a file path), telling me to enlarge the
window and hover again. Hovering again fails the exact same way every time.

#### Decision

Fix the Linux fractional-scaling preview overshoot in a small PR so visible previews touching the window's edge are no
longer falsely judged off-screen and refused. Leave the other narrow cases from the report alone.

#### Why

Fractional scaling (125% and 150%) is a standard HiDPI Linux setup, and refusing clicks on visibly whole links—including
every maximum-width wrapped link at affected window widths—breaks a core action with false advice.

In `layers.rs`, `popover_origin` clamps the preview inside `content_area`, but `PlacedPopover::prepaint` then rounds the
offset to whole logical pixels (`round()`), which can push the right edge past `content_area.right()` by a fraction of a
pixel under fractional scaling, failing `disclosure::fits`'s strict `<=` check. Clamping inward after rounding (or
flooring when clamped) is a tiny, localized fix, already diagnosed in
`review_feedback_queue/fractional-scaling-refuses-links-at-edge.md`.

The report's other narrow items—resizing from the keyboard while resting on an oversized link, clicking before an
oversized preview first draws, or a terminal rewriting a held link's text in place—all self-correct as soon as you hover
again and aren't worth extra state.

#### What the user would still run into

The narrow self-correcting message quirks above remain (for example, enlarging the window by keyboard while still
resting on an oversized link still says to enlarge and hover again once). Nothing fundamental requires
them—re-evaluating holds on resize or redraw would remove them—but they are rare and moving the pointer clears them
immediately.

#### Doubts

The overshoot math is confirmed in source (`layers.rs` and `disclosure.rs`), though it has not yet been observed live on
a fractional-scaled Linux window; verifying it in a test with fractional scale will confirm the exact fix.

Option: B Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I'm using Farhelm on a Linux laptop with 125% or 150% display scaling in a normal, non-maximized window. I hover a long
wrapped link or a link near the right side of the window and see the entire preview clearly inside the window. I click
it, and Farhelm refuses to open the link (or download/copy a file path), telling me to enlarge the window. Moving away
and hovering again fails the exact same way every time until I resize or maximize.

#### Decision

Plan a small follow-up now to verify the Linux fractional-scaling preview overshoot and fix it so visibly whole previews
touching the window's edge are never refused. Leave the report's other narrow wording edge cases alone.

#### Why

This is far more disruptive than Q1 or Q2: 125% and 150% scaling are common Linux laptop settings, and when hit,
hovering again never recovers. The source confirms the mechanism: `layers.rs` clamps a popover inside `content_area`
(`popover_origin`), then `PlacedPopover::prepaint` rounds the offset to whole logical pixels (`round()`) before GPUI
snaps to device pixels, which can overshoot `content_area.right()` by a fraction of a pixel and fail
`disclosure::fits`'s strict `<=` check.

Planning a small follow-up that reproduces and verifies the bug under fractional scaling first (in a fractional-scale
test or scaled window) addresses the lack of live observation and ensures the inward clamp works on the real
device-pixel grid. The landing review's other narrow quirks all self-correct on one hover.

#### What the user would still run into

The narrow self-correcting message quirks from the landing review remain (such as enlarging the window from the keyboard
while still resting on an oversized link). Nothing fundamental requires them—re-evaluating holds on resize or redraw
would remove them—but they are rare and moving the pointer clears them immediately.

#### Doubts

Because the rounding overshoot hasn't been observed live on a fractional-scaled Linux window yet, verifying reproduction
is the right first step before changing layout clamping.

#### What changed

I kept Option B and `confident`, and converged with Member B on planning a small follow-up with verification first
rather than a direct PR. Verifying on the device-pixel grid directly addresses Member A's reservation while prioritizing
a real, repeating failure for Linux users.

Option: B Confidence: confident Limits: small
