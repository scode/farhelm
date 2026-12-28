# Can keyboard users see where they landed and mark the next session?

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of session-list-keys
- Commit: 8f7cccd6c04df585b25d59d866ff18f6f9befc27
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Can keyboard users see where they landed and mark the next session?

## As the user

Open a host from the attention list or choose Replace near the bottom of an idle window. The host or YOLO answers might
stay out of sight. On Mac, marking one session with M works but Tab may skip the next name.

## Decision

**Follow-up — test both jumps in idle windows (confident).** Check whether Replace hides the YOLO answers or the
attention list fails to reveal the chosen host without another input. Fix only reproduced failures. Tall questions and
diagnostics will still require scrolling.

**Change — explain how to reach another name (confident).** Today Keyboard shortcuts describes M without saying how to
reach the next session. Mention Tab and, on Mac with Keyboard navigation off, Option+Tab. Keys stay unchanged. Passing
row menus costs extra presses, and Hosts still requires switching back to Sessions.

## Why

Another redraw can hide the problem in tests. Check first, then use the existing fix for the same pattern. A short hint
avoids a new navigation mode.

## Where the members differed

All favored testing. C accepted that neither failure was proven. A and C joined B on the hint despite the possibility
that keyboard users already know Option+Tab.

## Members' answers

### Q1: A, first answer

#### As the user

My agents are quiet. I pick a host in the attention list to see what's wrong. Hosts opens, but the host I chose is below
the fold until I nudge the mouse. Or I press Replace on a session near the bottom of the list, and the question appears
with its answers cut off. I'd scroll and carry on, but the app would feel broken. On the keyboard it could be worse: my
next key might cancel the jump to that host.

#### Decision

Fix both now, as one small follow-up. Farhelm should finish bringing the chosen host or question into view by itself.

#### Why

The user asked to be taken somewhere, so stopping halfway is a visible failure.

The code supports the report. Both places ask for another redraw while the window is already drawing. The bundled UI
library doesn't schedule a frame for such a request, and Farhelm's own rules list this as a known trap. The shortcut
work just fixed the same mistake in the same list by asking after the draw.

The cost is about one line per place, reusing that fix, plus an idle-window test for each. Write the tests first. If one
already passes without the fix, drop that half. This doesn't need a plan.

#### What the user would still run into

None.

#### Doubts

I read the code but didn't run it. Something else, such as a focus change, may usually trigger the missing redraw. That
would make the problem rarer, but the fix is cheap enough either way.

Option: B Confidence: confident Limits: none

### Q1: A, final answer

#### As the user

I open a host from the attention list, or press Replace on a session low in the list. The host I chose is below the
fold, or the answer buttons are cut off. If nothing else in the window is changing, it stays that way until something
redraws it. I'd notice, and I'd expect Farhelm to finish taking me there.

#### Decision

Test both cases in an idle window and fix each one that fails, in one small follow-up now. No plan or wider scrolling
project is needed.

#### Why

The code makes both failures likely. Each place asks for its next redraw while drawing, and the bundled UI library
doesn't schedule a frame for that. The session list already has a working fix for the same mistake.

Neither failure has been reproduced, so the tests come first. They must check what is on screen before anything that
forces a redraw, or they would hide the problem. If a case passes without a change, leave its code alone.

#### What the user would still run into

A question or host report taller than the space still needs scrolling. That is necessary. The answers, or the host's
heading, should be in view straight away.

#### Doubts

Something else may usually cause the missing redraw, which would make this rarer than the code suggests. I'm confident
about testing and conditionally fixing, not that both failures happen.

#### What changed

The decision is the same. B is right that a very tall question is a limit I left out. I don't accept C's description of
these as confirmed bugs, because nobody has seen either happen.

Option: B Confidence: confident Limits: necessary

### Q1: B, first answer

#### As the user

I choose Replace on a session near the bottom of the list. Farhelm asks whether to start it with YOLO permissions, but I
can’t see the answer buttons. I’d hesitate to press Enter.

Or I open Details on a host warning and get a list of hosts with the one I asked about somewhere below the window. I’d
wonder whether I’d opened the right thing.

#### Decision

Check both cases in idle windows now and fix whichever ones fail. The question’s answers and the requested host should
come into view without another action from me.

#### Why

Both actions have an obvious destination. Making someone scroll to find it is particularly poor when they’re trying to
understand a warning.

The code gives the suspicion some weight. Both paths need another frame after measuring the new content. Both request it
in a way the GUI framework can ignore during drawing. The session shortcut already needed a correction for this.

The existing tests establish that scrolling eventually works, but asking which control has focus redraws the window.
Check the displayed result before doing that. The fixtures and a working example of this check already exist. This looks
like a small, focused follow-up, with no need for a standing redraw timer or a larger scrolling project.

#### What the user would still run into

A question or diagnostic taller than the available space still needs scrolling to read in full. That’s unavoidable. Its
answers or the host’s heading should be visible immediately.

#### Doubts

Neither failure has been demonstrated. Another part of the window may already request the required redraw. That’s why
I’d establish each failure independently before changing anything.

Option: B Confidence: confident Limits: necessary

### Q1: B, final answer

#### As the user

I open a host warning to find out what went wrong, but the relevant host is nowhere in sight. Or I choose Replace and
the YOLO question opens with its answers below the edge of the list. I expect Farhelm to finish bringing either into
view without another keypress.

#### Decision

Check both cases now in idle windows. Fix each confirmed failure in the same small follow-up.

#### Why

Both paths request another redraw while drawing, which the GUI framework can ignore. The session shortcut already needed
a fix for that pattern.

Existing tests inspect the result using helpers that can themselves redraw the window. Check the displayed result before
calling those helpers. The fixtures and an example of that check already exist, so the cost is modest.

#### What the user would still run into

A question or diagnostic taller than the available space necessarily requires scrolling to read in full.

#### Doubts

Another event may already supply the required redraw in one or both cases. Neither failure has been reproduced.

#### What changed

A and C reinforce the case for checking both now. I disagree with C that both failures are confirmed. The suspect redraw
requests are established, but their visible consequences remain unverified. My confidence is in the proposed
investigation and conditional fixes.

Option: B Confidence: confident Limits: necessary

### Q1: C, first answer

#### As the user

I'm replacing a session on a host that asks before YOLO launches, or opening a failed host from the attention list.
Nothing else in the window is moving — no terminal output, no spinner, and I'm on the keyboard so the pointer is still.
In the first case, the bottom of the YOLO question, where the answer buttons sit, stays hidden below the list's edge
until something else redraws the window. In the second, Hosts opens at its old scroll position without revealing or
focusing that host's row; worse, if I press a key to move on, Farhelm assumes I've moved elsewhere and never completes
the jump at all.

#### Decision

Reproduce both with idle-window tests and fix both missing redraws together now, in one small change.

#### Why

Both are confirmed bugs, not speculation, and keyboard users routinely operate in idle windows. GPUI drops `cx.notify()`
calls made during drawing (`vendor/gpui/src/window.rs`), the exact `R-6A4K7` trap `SessionList::render` already avoids
with `window.defer(cx, |window, _| window.refresh())` for row sync. Right below that line,
`SessionList::reveal_yolo_question` still calls `cx.notify()` during render to request the second pass that measures the
taller row and scrolls its bottom into view. `HostsPanel::take_reveal` does the same inside `HostsPanel::render` while
waiting for the second frame that focuses the row's menu button and reveals its failure; any key press in between marks
the user as moved on and cancels the jump permanently. Cost is tiny — replacing `cx.notify()` with a deferred refresh in
two render paths plus two idle-window tests checking before any forced redraw, with zero contract change or added
complexity — so fix now rather than planning separately.

#### What the user would still run into

None.

#### Doubts

I verified both paths statically without running tests; the new idle-window tests should confirm both reproduce before
fixing.

Option: B Confidence: confident Limits: none

### Q1: C, final answer

#### As the user

My agents are quiet and my pointer is still. I open a failed host from the attention list, and Hosts opens at its old
scroll position without revealing or focusing that host — and if I press a key, the jump is cancelled completely. Or I
choose Replace on a session near the bottom of the list, and the YOLO question appears with its answer buttons hidden
below the edge until something else redraws the window.

#### Decision

Write idle-window tests first for both cases, and fix whichever ones fail together now in one small follow-up so the
requested host and the question's answers appear without another action.

#### Why

Both actions have an obvious destination, and stopping halfway in an idle window — especially on the keyboard — feels
broken. Static inspection confirms the risk: GPUI's `invalidate_view` drops `cx.notify()` during drawing
(`vendor/gpui/src/window.rs`), the exact `R-6A4K7` trap already fixed for row sync in `SessionList::render`. Both
`SessionList::reveal_yolo_question` and `HostsPanel::take_reveal` still call `cx.notify()` during render to schedule
their second frame. Writing the idle-window tests first (inspecting rendered bounds and focus before any forced redraw)
keeps us honest if another event already triggers a frame; if either already passes, drop that half. Each confirmed fix
is a one-line deferred `window.refresh()`, with zero contract change or added complexity.

#### What the user would still run into

A YOLO question or host diagnostic taller than the sidebar still needs scrolling to read in full. That is necessary
given finite viewport height; the answer buttons or host heading should appear immediately.

#### Doubts

Neither failure has been reproduced at runtime yet, though the test-first scope handles that cleanly.

#### What changed

Kept Option B and `confident`. Adopted A and B's test-first scope (drop either half if its idle-window test already
passes) and B's `Limits: necessary` for content taller than the viewport.

Option: B Confidence: confident Limits: necessary

### Q2: A, first answer

#### As the user

I'm typing in a terminal and want to restart three sessions. I press the shortcut, mark one with M, Tab to the others,
mark them and open the menu. Then the same shortcut takes me back to typing. That is what I wanted. To open a single
distant session, I'd use the quick switcher.

#### Decision

No other work for marking, returning or opening Settings. I'd widen where the shortcut works from, and I cover that in
Q3.

#### Why

The change delivers what was asked for. The landing review fixed the two serious problems: getting stuck on the sidebar
divider, and M being typed into the program after a failed jump. Both have tests.

The website doesn't mention the shortcuts yet. The next docs refresh already covers that, and the in-app shortcut list
shows them now. The other Mac menu items are separate requests.

#### What the user would still run into

- Reaching a distant session takes many Tabs, because each row has more than one stop. Nothing fundamental requires
  this. Arrow keys between rows would remove it, but that needs its own navigation design. Filtering shortens the list,
  so I don't expect a typical user to be bothered much.
- Linux programs lose Ctrl+Shift+B. The maintainer accepted that. Some key has to be taken from the terminal, so a cost
  of this kind is necessary.

#### Doubts

Nobody has tried this on a real Mac. The narrow Mac window header also has no test for the shortcut.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

On my Mac I press Command+B, then M, and the first session is marked. I press Tab to reach the next one and it skips the
session names. Keyboard shortcuts says M works when a session's "open button has focus", but not how to get there. I'd
probably decide that marking several sessions doesn't work from the keyboard.

#### Decision

Add a short hint to Keyboard shortcuts on how to reach the next session name, including Option+Tab on a Mac with
Keyboard navigation off. Describe M in terms of the session's name. Cover the whole sequence in the next website
refresh.

#### Why

The feature works, but its second step can fail with nothing to explain it. The in-app list doesn't mention Option+Tab.
The website does, but not in connection with marking.

This is a small wording change plus updated reference pictures and the usual text review. It needs no new keys or
navigation mode. The other Mac menu items were separate requests.

#### What the user would still run into

- Each row has more than one stop, so distant sessions take many presses. Direct row navigation would remove this but
  needs its own design. It's a small cost when marking a few sessions.
- The shortcut does nothing from inside the Hosts panel. It could be allowed there too. This is small, since switching
  to Sessions is one step.
- Linux programs lose Ctrl+Shift+B, which the maintainer accepted.

#### Doubts

Mac users who rely on the keyboard may already know Option+Tab.

#### What changed

B persuaded me. I had treated Tab as enough and missed that it skips session names when Mac Keyboard navigation is off.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I want to mark three sessions for a group action while keeping my terminal open. I find Command+B and M in Keyboard
shortcuts. The first mark works. On my Mac, Tab skips the next session name entirely. Even with full keyboard navigation
enabled, the next stop can be the current row’s menu, where M does nothing.

I’d like to know how to reach the next name without experimenting.

#### Decision

Add a short navigation hint alongside M in Keyboard shortcuts. Cover the complete marking and return sequence, plus
Command+comma, in the next website documentation refresh. Keep the existing keyboard behavior.

#### Why

The shortcut reference explains where M works but leaves out how to get there repeatedly. With Mac Keyboard navigation
off, Option+Tab is the way to reach ordinary buttons. The website describes Option+Tab generally, but its marking
instructions still describe pointer gestures.

This is a small wording and reference update. A separate navigation mode would introduce another set of keyboard rules
for controls that are already reachable. I see no reason to add one or expand this into the other Mac menu suggestions.

#### What the user would still run into

Moving between names takes more than one keystroke because the row menus are reachable too. Direct row navigation could
remove those extra stops, but the inconvenience is small for marking a handful of sessions.

The agreed shortcut conflicts remain. Linux programs lose Ctrl+Shift+B, and affected custom dictation shortcuts need
replacing. Avoiding those conflicts would require different bindings or configurable precedence.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

I find Command+B and M in Keyboard shortcuts and successfully mark my first session. On my Mac, Tab skips the other
session names. Nothing beside the marking shortcut tells me how to reach them.

#### Decision

Add a short Mac hint alongside M explaining that Option+Tab reaches session names when Keyboard navigation is off. Cover
the complete sequence during the routine website documentation refresh.

#### Why

The shortcut reference explains which control accepts M. It leaves out how to reach that control repeatedly under the
default Mac keyboard setting. Someone following the advertised workflow can get stuck after the first mark.

A short hint costs little. Keep the existing Tab order, Settings behavior and agreed shortcut reservations.

#### What the user would still run into

Reaching another name can require passing its predecessor’s menu button. Arrow-key navigation could shorten that
journey, but filtering already helps with distant rows. I’d leave this small inconvenience alone.

Linux programs still lose Ctrl+Shift+B, and affected custom dictation bindings need replacing. Different or configurable
bindings could change those accepted tradeoffs.

#### Doubts

None.

#### What changed

A and C persuaded me that the website update needs no separate scheduling. Their strongest argument against additional
work is that the in-app reference already explains M. It still doesn’t explain the Mac navigation step that makes
repeated marking possible. I’d add that one hint.

Option: B Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I'm typing in a terminal and want to mark two sessions without reaching for the mouse. I press Command+B (or
Ctrl+Shift+B on Linux), land on the current session's row, press M, Tab to another session, press M, and press the
shortcut again to return to typing with both marks intact. On a Mac, Command+comma or Farhelm → Settings… opens Settings
directly. It works as expected.

#### Decision

No other work beyond the separate redraw and agent-question fixes in Q1 and Q3.

#### Why

The landed change covers the requested keyboard flow, keeps filters, collapsed groups, and marks intact, handles long
virtualized lists and narrow windows, and reserves the three chords with clear dictation fallback and import refusal.
None of the report's remaining notes justifies extra work: website docs wait for the routine docs refresh; extra Mac
menu items (About, Check for Updates, Help) were outside this request; the internal virtualization note omitting
offscreen focused rows has no user effect; the narrow Mac floating header already attaches `SESSIONS_CONTEXT` in
`sidebar.rs` (untested only because workers run Linux); and the three Clippy warnings are pre-existing and unrelated.
The one real shortcut gap left in the session-list work — typing in a choice question's write-in text box — sits in the
same four-line check as Q3 and belongs with that fix.

#### What the user would still run into

- From inside the Hosts panel, Command+B / Ctrl+Shift+B does nothing until you return to Sessions. Nothing fundamental
  requires this; letting the shortcut return from Hosts too would remove it. Small, since it matches the approved
  Sessions-only scope and switching back takes one press.
- On Linux, Settings still has no direct shortcut, though you can now Tab to the gear from the sidebar. Adding a Linux
  chord would remove it; small, since only Mac Settings was requested.
- Website docs won't describe the shortcuts until the next docs refresh. Small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I'm on a Mac with default settings and want to mark three sessions from the keyboard. I open Keyboard shortcuts, see
Command+B and M ("when its open button has focus"), jump to the list, and mark the first session. Then I press Tab to
reach the next session's name — and Tab skips every session button in the list. Nothing in Keyboard shortcuts tells me I
need Option+Tab when macOS Keyboard navigation is off.

#### Decision

Add a short navigation hint alongside M in Keyboard shortcuts (calling out Option+Tab on Mac when Keyboard navigation is
off), and cover the full marking sequence and Command+comma in the next website docs refresh. Keep the existing keyboard
behavior.

#### Why

On macOS, Keyboard navigation is off by default (`focus.rs`), so plain Tab skips ordinary buttons including session
rows. The plan and report both had to explain Option+Tab, yet `shortcuts.rs` only shows `M` on a focused open button
with no clue how a default Mac user reaches the next button. Adding a concise hint there (plus updating the shortcuts
screenshots) is a tiny, low-risk wording change that prevents users from hitting a dead end. Everything else — website
docs refresh, extra Mac menu items, internal virtualization wording, and unrelated Clippy warnings — needs no separate
work.

#### What the user would still run into

- Stepping between session names still takes extra stops (such as row menus). Arrow-key row navigation would avoid that,
  but needs its own design; small for marking a few rows.
- From Hosts, the shortcut doesn't return until you switch back to Sessions (per approved scope), and Linux has no
  direct Settings chord. Both are small.
- Linux programs lose Ctrl+Shift+B and conflicting Mac dictation shortcuts fall back to Right Option; necessary to claim
  chords from terminals.

#### Doubts

None.

#### What changed

Changed from Option A to Option B. Member B's default-Mac walkthrough exposed a real dead end in `shortcuts.rs` when
Keyboard navigation is off, and a short hint there costs almost nothing. Still decline a new navigation mode or extra
Mac menu items.

Option: B Confidence: confident Limits: small
