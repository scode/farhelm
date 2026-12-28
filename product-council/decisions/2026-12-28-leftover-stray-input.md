# When a click or key lands on something the user didn't aim at, which of nine remaining cases should be fixed?

- Outcome: tentative
- Reserved: yes, some cases can lose a session, a shell or a recording
- Asked by: triage of nine findings about stray clicks and keys
- Commit: 18aa078e2f2dc8613d75801b7d21501c6e4a89ee
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

The user clicks or presses a key just as the screen changes, and Farhelm does something else. Nine such cases were left
after earlier fixes. They were found by reading the code, and nobody has reported one.

1. A button such as Allow, Stop turn or a tab's close button becomes unavailable while the user presses it, so nothing
   happens. The button still remembers that press. If the user later drags something else and lets go over the button,
   it acts as if clicked.
2. On Linux, the app stalls between the two clicks of a double-click on a tab's close button. The second click then
   counts as a new one and closes the tab that moved into its place.
3. The menu for several marked sessions shrinks just as the user clicks Pin, and the click hits Delete.
4. The user clicks Discard on a voice recording just as an earlier one, whose upload failed, takes its place. The
   earlier one is deleted.
5. The user replaces two sessions with new agents ("Replace with"), and both launches fail. The notice about the first
   changes to the second just as the user clicks its "Open launcher" button. The launcher opens for the second session,
   which it would delete, and doesn't name it if it has no title.
6. The user marks sessions, collapses their group in the sidebar and clicks Delete a few milliseconds later. The
   sessions in the group are deleted too, although they are no longer listed.
7. A new recording fails and an earlier one takes its place, both within a few milliseconds and while the user is
   already holding Send down. The earlier one is sent unasked.
8. The user scrolls a permission question out of view and presses Enter twice within a few milliseconds. The first
   brings it back and the second answers it before it is visible.
9. The menu of slash commands above the prompt ignores clicks for a moment after it moves, so that nobody hits the wrong
   command. If it moves and returns within a few milliseconds, it takes the click right away. No harmful result was
   found.

The choices were to fix all nine, only 1 to 5, only 1 and 2, or none.

## As the user

I double-click a tab's close button on a busy machine and lose the shell next to it. Or I discard a short recording I
got wrong, and the longer one I still wanted to send is gone. I'd stop trusting buttons I use every day.

## Decision

Fix cases 1 to 5 and drop 6 to 9. Two of the council's three members wanted this. In case 4, the recording on screen
stays until the user deals with it, and an earlier one that failed waits its turn. In case 5, the launcher always says
which session it would delete, by folder and host if it has no title.

So the user could still run into cases 6 to 9. Each is avoidable with a check of its own, and all were considered small.
Fixing them too was turned down: 6 to 8 need several things to happen within a few milliseconds, and 9 does no known
harm.

## Why

Cases 1 to 5 can approve, close or delete something the user didn't choose. Cases 1 and 2 are faults in shared parts
that many buttons rely on, and 3 to 5 are small local changes. The maintainer ruled on 2026-12-24 that stray input is
ignored everywhere unless the consequence is tiny and the fix is complex.

## Where the members differed

A and C chose 1 to 5 from the start. B first wanted all nine, then dropped 6 and 9 but kept 7 and 8. That is the best
argument against the decision: sending a recording the user meant to keep to themselves is as bad as deleting one, and
case 8 can save a lasting permission for a host. A and C answered that both need timing a typical user won't meet.

They also differed on case 5. A thinks that naming the session in the form is enough. B and C also want Open launcher to
open only the launch its notice showed when it was pressed.

A and C first suggested the same double-click fix for X11 and withdrew it, because Farhelm's Linux app uses only
Wayland.

After the council answered, the triage page added B's choice (1 to 5, 7 and 8) as an option for the maintainer.

## Members' answers

### A, first answer

#### As the user

I press Stop turn just as the turn ends, and nothing happens. Minutes later I drag to select text, let go over that
button, and it stops a turn. I'd call that a bug.

On a busy Linux machine, I double-click a tab's close button and lose two shells. That one is realistic, because stalls
happen when many agents are running.

I'd be angry if Discard deleted a dictation I hadn't delivered. Most of the others I'd never meet.

#### Decision

Fix cases 1 to 5 and drop 6 to 9.

- **Case 4:** the recording on screen stays there until I deal with it.
- **Case 5:** the form always says which session it will delete, using its folder and host when it has no title. No
  timing guard is needed.

#### Why

- **Cases 1 and 2** undermine protections that many buttons rely on, and both look small. The Linux click event carries
  its own time, which the code ignores. X11 has the same kind of timer and should be checked too.
- **Case 3** can copy what the single-session menu already does.
- **Case 4** needs only the ordinary moment between seeing and clicking, not a single frame, and it destroys work. The
  existing guard covers only a swap while the button is held down.
- **Case 5** is really unclear wording. The form is the confirmation, so it must name its target.
- **Case 6** acts on what was on screen, so it isn't a stray click.
- **Cases 7 to 9** are nearly impossible or harmless.

#### What the user would still run into

- **Open launcher may show the other failed launch.** This is avoidable with a guard on the notice, but the form says
  which session it is and nothing has happened yet.
- **An earlier recording could be sent unasked (case 7).** This is avoidable, but it needs two events to coincide during
  one press.

#### Doubts

Nobody measured how often long stalls happen. Case 3 is worth fixing only if it stays tiny.

Option: B Confidence: confident Limits: small

### A, final answer

#### As the user

If Farhelm stutters while I double-click a tab's close button, I could lose the shell next to it. If I press Discard, I
expect to lose only the recording I was looking at. Both would make me distrust everyday controls.

I can't picture hitting cases 6, 7 or 9. For case 8, I'd have to press Enter twice on a question I had already read, and
I'd get that question's answer.

#### Decision

Fix cases 1 to 5 and drop 6 to 9.

- **Case 4:** the recording on screen stays until I deal with it.
- **Case 5:** the form always names the session it will delete, by folder and host if it has no title. The notice's
  button needs no extra guard.

#### Why

- **Cases 1 to 4** can close a shell, approve something or destroy work. Their fixes are small and mostly repair shared
  behavior.
- **Case 5** does nothing until I confirm in the form. A clear form also helps when I open the wrong notice by myself,
  which a guard on the button wouldn't.
- **Case 6** does what the screen showed.
- **Case 7** needs a pending microphone choice, a failed new recording and a held mouse button to meet within one frame.
- **Case 8** acts on the question I had read.
- **Case 9** has no known harm.

#### What the user would still run into

- **The other failed launch may open.** This is avoidable with a guard, but the form names it and nothing has happened
  yet.
- **An earlier recording could be sent unasked (case 7).** This is avoidable with another guard, but a typical user
  won't meet that timing.
- **A quick second Enter could answer a question before it's back in view (case 8).** This is avoidable too, but it's
  the same question I had read.

#### Doubts

A stutter could make case 8 slightly likelier than "one frame" suggests, because an impatient second Enter would queue
up. Nobody measured how often long stutters happen.

#### What changed

My choice is the same, but I withdraw my suggestion to check X11, since Farhelm doesn't use that code. B's best point is
that case 8 can save a lasting permission. That raises the stakes, but it is still the question I read and pressed Enter
on twice. B is also right that sending a recording unasked matters as much as deleting one. The difference is
likelihood: case 4 needs only my normal reaction time, while case 7 needs several events in one frame.

Option: B Confidence: confident Limits: small

### B, first answer

#### As the user

I double-click a tab’s close button out of habit and lose the shell next to it. Or I discard a short voice prompt I got
wrong and discover that the longer one I was trying to send has disappeared. Either would make me distrust controls I
use every day.

I can barely picture clicking Delete fast enough after collapsing a group to hit the last moment before it disappears. I
would still expect the collapse to take effect first.

#### Decision

Fix all nine. Keep the recording I’m looking at in place until I deal with it. If a press loses its original target, let
me try again.

#### Why

Sending the wrong recording deserves as much protection as discarding it. I may have deliberately stopped short of
sharing what I said. And the scrolled-away question in case 8 can grant permission to launch agents without asking again
on that host.

The command menu is the weakest case. Its existing checks already reject a press that spans a change of position. But
the separate pause protects someone aiming just before pressing, and the menu already tracks intervening moves. Honoring
that pause consistently looks inexpensive.

These are mostly local corrections to safeguards Farhelm already has. The maintainer’s December decision makes sense
here. I see no case where getting the behavior right requires substantial new coordination.

#### What the user would still run into

An interrupted click sometimes needs repeating. That is necessary when Farhelm cannot tell whether I meant the
replacement control. A failed upload may wait behind the recording I’m handling, with the count showing another
recording waits.

#### Doubts

The Linux stall frequency is unknown. The potential loss and the shared fix justify it anyway.

Option: A Confidence: confident Limits: necessary

### B, final answer

#### As the user

I discard a short recording I got wrong and discover that the longer one I was trying to send has disappeared. Or I
press Send and an earlier recording goes to the agent instead. I care about both mistakes. I might have had good reason
to keep the earlier recording to myself.

If I click Open launcher on a failed launch, I expect to get that launch back. Finding another session’s form would be
confusing even if I caught the mistake before confirming.

#### Decision

Fix cases 1–5, 7 and 8. Keep the displayed recording in place until I handle it. Open only the launch the notice showed
when pressed, and identify the session in the form even when it has no title. Leave cases 6 and 9.

#### Why

Cases 1–4 have straightforward fixes for serious consequences. Naming the session in case 5 helps me catch a mistake
Farhelm can prevent outright.

Case 7 is extraordinarily unlikely, but tying Send and Cancel to the recording they appeared on is a simple rule. Case 8
can permanently change whether a host asks permission. Waiting until the answer reappears is worth the small cost.

#### What the user would still run into

An immediate Delete after collapsing a group can include sessions still visibly marked. A command menu that jumps back
can skip its pause. Both are avoidable with additional checks, but neither shows a convincing mismatch between the
action and what the user saw. An older failed upload may wait its turn behind the displayed recording.

#### Doubts

None.

#### What changed

The others persuaded me that case 6 respects the displayed selection. For case 9, the existing checks protect a press
spanning a move, and no harmful fresh click was established. I still think the consequences of 7 and 8 justify their
small guards.

Option: other Confidence: confident Limits: small

### C, first answer

#### As the user

I click a button like Allow, Stop turn, or a tab's close button right as it goes unavailable, then release. Later I
finish a drag over that button after it works again, and it fires—approving a request or closing my shell without a
click. Or on Linux, the app hiccups while I double-click a tab's close button and closes the next tab too. Or I click
Pin in the marked-sessions menu right as an item disappears, the menu shrinks downward, and I hit Delete instead. Or an
earlier voice upload fails and replaces the recording I am about to Discard, permanently deleting the one I wanted to
keep. Or two "Replace with" launches fail back-to-back, and the wrong session's form opens saying only "delete the
current one." In all five cases, Farhelm does something irreversible I did not choose, and I would stop trusting its
buttons.

#### Decision

Fix cases 1 to 5 so stray releases, stalled Linux double-clicks, shrinking marked menus, preempted voice recordings, and
swapped or ambiguous Replace-with notices cannot trigger the wrong action. Keep the displayed voice recording in place
until the user handles it, and drop cases 6 to 9.

#### Why

Cases 1 to 5 carry irreversible harm: unasked approvals, closed shells, unconfirmed deletions, lost voice recordings,
and misleading Replace-with prompts. Cases 1 and 2 are shared bugs in the vendored UI layer
(`vendor/gpui/src/elements/div.rs` leaves `pending_mouse_down` stuck when click listeners disappear on disabled/busy
buttons, and Linux's `wayland/client.rs`—plus `x11/client.rs`, which has the same bug and should be fixed too—times
double-clicks with `Instant::now()` instead of event timestamps). Cases 3 to 5 are small, local fixes matching existing
patterns (drawing nothing on the marked menu's closing frame like the single-session menu, pinning the shown recording,
tying launch notices to a specific form, and clarifying untitled Replace-with wording).

Cases 6 to 9 are rare leftovers with minimal risk: case 9 has no harmful outcome at all, case 6 acts on sessions still
visibly marked on screen, and cases 7 and 8 need near-impossible timing. Dropping them avoids ~150 to 200 lines of
guards and tests for negligible user benefit.

#### What the user would still run into

- Collapsing a group and clicking Delete within one frame (~16 ms) still includes those sessions; a live recording
  failing right as an earlier one reopens while holding Send sends the earlier one; pressing Enter twice within one
  frame on a scrolled-away sidebar confirmation answers before redraw; a slash menu moving and returning within one
  frame skips its pause. None is fundamental—removing them takes four small guards (~150 to 200 lines with tests)—but
  none is something a typical user would plausibly hit and care about.
- Keeping a displayed recording in place means a newly failed older upload waits behind it until the current one is
  handled; updating the waiting count keeps this visible, so it is minor.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### C, final answer

#### As the user

I click Allow, Stop turn, or a tab's close button right as it becomes unavailable, then release. Later I finish a drag
over that button after it works again, and it fires without a click. On Linux, a brief stall during a double-click
closes the next tab too. In the marked-sessions menu, an item vanishes as I click Pin, shifting Delete under my pointer.
An earlier voice upload fails and replaces the recording I am about to Discard, deleting the wrong one permanently. Two
"Replace with" launches fail back-to-back, and the wrong session's form opens saying only "delete the current one." In
all five cases, Farhelm takes an irreversible action I did not choose.

#### Decision

Fix cases 1 to 5 and drop cases 6 to 9. Keep the displayed voice recording in place until the user deals with it, make
untitled Replace-with forms identify their target session by folder and host, and tie the launch notice's button to the
failed launch it showed.

#### Why

Cases 1 to 5 risk serious irreversible harm: unasked approvals, closed shells, unconfirmed deletions, lost recordings,
and misleading Replace-with prompts. Cases 1 and 2 are shared UI-layer bugs (`vendor/gpui/src/elements/div.rs` retains
`pending_mouse_down` when click listeners vanish on disabled buttons, and
`vendor/gpui_platform_linux/src/linux/wayland/client.rs` ignores Wayland event timestamps). Cases 3 to 5 are small local
fixes; in case 5, identifying untitled sessions in the form prevents wrong deletion, and binding the notice's button to
its launch avoids opening the wrong form cheaply.

Cases 6 to 9 remain rare leftovers with minimal risk. Case 9 has no harmful route. Case 6 acts on sessions still visibly
marked on screen. Case 7 requires four rare events—including a microphone-save completion and a zero-audio
failure—inside a single frame. Case 8 can save a host-wide permission, but only if the user scrolls an already-read,
unchanged prompt off screen without moving focus and presses two distinct Enters inside one frame.

#### What the user would still run into

- Cases 6 to 9 remain. None is fundamental—removing them takes four guards (~150 to 200 lines with tests)—but none is
  something a typical user would plausibly run into and be bothered by.
- Keeping a shown voice recording in place means a newly failed older upload waits behind it until handled, while the
  count updates; this is minor.

#### Doubts

None.

#### What changed

Held Option B, confident, with small limits, and dropped my earlier X11 note now that Linux is confirmed Wayland-only.
Member B's best points—that case 8 can grant standing host permission and case 7 sends speech unasked—don't overturn
Option B given the new facts: case 7 needs a four-event single-frame coincidence, case 8 requires two separate Enters in
one frame on an unchanged prompt already read on screen, and case 9 has no harmful path. On case 5, I agree with Member
A that identifying untitled sessions in the form is the safety-critical fix, while still keeping the small
notice-binding guard so Open launcher opens the launch it advertised.

Option: B Confidence: confident Limits: small
