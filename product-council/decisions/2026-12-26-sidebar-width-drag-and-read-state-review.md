# Follow-ups after sidebar resizing, open-session read state, click-safety checks, and Shift-drag heading fixes

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of sidebar-width-drag-and-read-state
- Commit: 2a50e2cfb8e7f3490e3b764b537a19bf9a62632d
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Four desktop app interaction fixes were recently made:

- **Temporary sidebar narrowing in small windows:** When a window is too narrow for your saved sidebar width beside the
  session pane's minimum width, the sidebar now narrows temporarily down to its own minimum so terminals, chats, forms,
  and permission requests fit without horizontal clipping, and restores your saved width automatically when room
  returns. Dragging or pressing arrow keys on the divider starts from the narrowed width, and pushing against the
  window's limit stops there without shrinking a wider saved width. Sideways scrolling still starts only when a window
  is narrower than both minimums combined, while still ensuring permission buttons in the session pane remain visible on
  screen.
- **Steady open-session read state:** New output on the session you currently have open (or opening an unread session)
  now stays marked as read across the sidebar row, any open session menu, the details bar, unreachable-host notices,
  collapsed groups, the quick switcher, and bulk confirmation dialogs while the helm finishes saving the automatic read
  mark — reverting cleanly if the helm refuses it and letting a manual **Mark unread** turn the session unread once
  without flickering.
- **Narrower click-safety checks:** Background updates that do not change a control's target, wording, availability,
  confirmation, or consequences (such as connection attempts or session activity) no longer drop clicks in host menus,
  session menus, and the open session's top bar. The **Remove host** confirmation reads the host's current connection
  status and software build as it opens while keeping the shown target and consequences checked.
- **Steady heading during Shift-drag:** While Shift-dragging across the session list to mark sessions, the list's
  heading holds its pre-drag height — showing only the live marked count when starting unmarked, or holding the existing
  marked-actions bar fixed and inactive while updating only its count — and reveals the full multi-line marked-actions
  bar for the highlighted range after release. (Scrolling or new host notices can still move rows during a drag, and the
  highlight follows them.)

Five follow-up questions came up afterward:

1. **Dragging or arrow-key stepping the sidebar divider left with host names showing in a narrow window can save a
   narrower width without moving the edge:** When the host rail is expanded to show host names beside the session list,
   Farhelm widens the sidebar by adding the host-name width on top of your saved unexpanded width, capping the total so
   the session pane never shrinks below its minimum width. In a narrow window that can fit only part of that extra width
   (for example, an 800-pixel window with the default sidebar width), the sidebar's visible right edge sits pinned at
   the window's limit. Because dragging left or pressing Left arrow starts by shrinking your saved unexpanded width
   underneath that cap rather than starting from the visible edge, the first stretch of leftward travel does not move
   the visible edge at all — yet Farhelm still saves that narrower width, which only shows up later when you collapse
   host names or widen the window. At 720 pixels wide, even the narrowest sidebar plus expanded host names exceeds the
   available room, so the edge cannot move at all while host names show. Should Farhelm leave this set aside for later
   review, leave the behavior as it is for good, plan a follow-up so dragging and arrow-key stepping start from the
   visible edge and move it right away where minimum width allows without saving invisible changes, or keep the current
   starting width and only skip saving gestures that moved nothing on screen?
2. **Host menu's Delete sandbox and Delete container items do not check whether the host's displayed details changed
   before opening the confirmation:** While a host menu is open, Farhelm keeps the menu's header text (which shows the
   host name) fixed so menu items do not jump under the pointer, while the menu items themselves can still update. In
   that menu, **Remove** (for ordinary hosts, which can act without asking when confirmations are skipped) and
   **Re-run** (which re-runs host setup directly) check that the host's identity, name, destination, kind, and
   availability still match what was drawn on screen before accepting a click or Enter press; if any of those changed
   right before your press, the press is ignored. By contrast, **Delete sandbox** and **Delete container** in the same
   menu have no initial drawn-state check and read the host's current state directly to open the deletion confirmation.
   Deleting a disposable sandbox or container always opens a confirmation dialog that names the machine and starts focus
   on **Cancel** (even when removing hosts without asking is turned on), so a stray press cannot destroy a machine on
   its own — but if the host's name, destination, or availability changed right before your press, the confirmation
   opens for the newer state instead of ignoring the press. Should Farhelm leave this as it is for good, plan a
   follow-up to add the same drawn-state press check that **Remove** uses, or set it aside for later review?
3. **Open quick switcher can flip the open session back to unread after its automatic read mark finishes saving:** When
   you open the quick switcher, it fetches a one-time snapshot of all sessions across every host so it can search beyond
   the sidebar's current filter. If new output arrives on the open session while that snapshot is still loading, the
   open session initially looks read in the switcher while Farhelm's temporary read-mark cover holds it as read. Once
   the helm confirms the automatic read mark and that temporary cover ends, the next redraw falls back to the switcher's
   older snapshot and flips the open session back to unread — even though the sidebar and every other place show it as
   read — until you reopen the switcher. Should Farhelm leave this as it is for good, plan a follow-up so an open quick
   switcher uses Farhelm's live read state for sessions already loaded in the app while keeping its snapshot list and
   search order steady, or set it aside for later review?
4. **Hover help that is already open (or about to open) keeps its old words when the control's state changes:** If you
   rest the pointer (or keyboard focus) on a control whose hover help describes live state — such as a session's status
   dot while a refused read mark flips it back to unread, or the **Launch** button in New session while sandbox recipes
   finish loading — the control updates on screen, but the visible tooltip keeps its old words until you move away and
   back. Farhelm currently refreshes a control's stored help on redraw only for future hovers, leaving any waiting or
   showing tooltip unchanged (a rule originally meant to avoid rebuilding rich hover cards from scratch on every screen
   update). Should Farhelm leave this set aside for later review, leave the behavior as it is for good, or plan a
   follow-up so waiting or showing plain-text hover help updates its words in place while keeping rich hover cards built
   once as today?
5. **Anything else needed after these four updates:** Beyond items 1–4, does anything else in the temporary sidebar
   narrowing, open-session read state, narrower click-safety checks, or Shift-drag heading changes need a fix,
   follow-up, or decision?

## As the user

1. I tile Farhelm to half my laptop screen with host names showing beside the session list. The terminal is cramped, so
   I drag the sidebar divider 50 pixels to the left (or focus it and press Left arrow). Nothing moves at all, so I
   assume the sidebar is as narrow as it goes and let go. Later, when I hide host names or widen the window, my session
   list is mysteriously narrower than I left it because Farhelm silently saved a drag that never moved the visible edge.
2. I open a disposable sandbox or container's menu and click **Delete sandbox** (or press Enter). In that same instant,
   its details update behind the menu (for example, it was renamed from another computer, or the item just flipped from
   disabled to enabled before the screen redrew). Instead of ignoring the press, Farhelm opens the deletion confirmation
   dialog naming the machine with its current details and starting focus on **Cancel**.
3. I open the quick switcher right as new output arrives on the idle session I am already reading. While I pause to type
   and find another session, the session I literally have open looks read for a moment and then suddenly pops an unread
   dot — even though the sidebar right behind the switcher shows it as read — making me wonder whether another message
   just arrived.
4. I fill out **New session** for a sandbox and rest my pointer on the greyed-out **Launch** button to see why it is
   disabled. The hover help says "Loading recipes…", so I keep waiting with the pointer there. A moment later the
   recipes finish loading and **Launch** becomes usable, yet the tooltip still says "Loading recipes…" until I move my
   pointer away and back. Likewise, hovering an open session's status dot when a refused read mark turns it back to
   unread leaves the tooltip describing the old read state.
5. For most visual workflows the four fixes behave as expected, but if I use a screen reader and focus the sidebar
   divider in a narrow 720-pixel window (even with host names hidden), assistive technology announces that the sidebar
   is at 398 pixels (already the widest this window allows) with a maximum of 656 pixels (the full stored preference
   maximum). I press the Right arrow key repeatedly to widen the sidebar and nothing happens — leaving me unable to tell
   whether Farhelm ignored my keys or why I cannot reach the announced maximum.

## Decision

1. **Start drags and arrow-key steps with host names showing from the visible edge, and skip saving when nothing moved —
   confident:** Plan a follow-up so dragging or arrow-key stepping the sidebar divider in a narrow window with host
   names expanded starts from the width matching the visible edge, moves the edge right away wherever the minimum
   sidebar width allows, and saves nothing when the edge ends where it started. Keep the saved width independent of
   whether host names are expanded. Only skipping invisible saves while keeping the old starting width was turned down
   because it leaves a dead drag zone and breaks Left-arrow stepping (every individual step produces no movement and is
   discarded). Allowing the expanded host-name column itself to narrow was turned down because collapsing host names
   takes one click and avoids extra layout complexity. Leaving the issue set aside or as is was turned down because a
   gesture that moves nothing on screen should never silently shrink the sidebar for later.
   - _Limits:_
     - In very narrow windows (roughly 780 pixels wide or narrower, such as 720 pixels), even the minimum sidebar plus
       expanded host names fills the available room, so the divider still cannot move left until host names are
       collapsed — though dragging no longer silently overwrites your saved width. This could be avoided by shrinking
       the host-name column or minimum sidebar width, and is small because collapsing host names takes one click.
     - Dragging a small distance left from the window's limit with host names expanded saves a narrower unexpanded width
       so the visible edge can move right away; collapsing host names later therefore leaves your saved unexpanded width
       narrower than before by the hidden excess plus your drag distance. This is necessary while Farhelm keeps one
       saved width independent of window size and host-name expansion, matching the already accepted behavior when host
       names are collapsed.
2. **Leave host-menu Delete sandbox and Delete container without a drawn-state press check — tentative (two of three
   council members recommend this for the maintainer to confirm):** Recommend leaving **Delete sandbox** and **Delete
   container** in the host menu as they are, opening the mandatory confirmation dialog (which names the machine with its
   current details and starts focus on **Cancel**) directly without adding an initial drawn-state check. Adding the
   check was turned down by the two-member majority because host entries are never reused for a different machine, the
   confirmation always asks by current name starting on **Cancel** (even when removing hosts without asking is turned
   on), and because the host menu keeps its header text fixed while open, a press check could drop a valid click without
   showing the updated host name in the menu header (a tradeoff that makes sense for **Remove** and **Re-run** because
   they can act immediately without a mandatory confirmation dialog, unlike disposable deletion).
   - _Limits:_
     - If a sandbox or container's name or details change in the instant before a click, the confirmation dialog opens
       with the newer details of that same machine (or if the menu item flipped from disabled to enabled just before a
       redraw, the click is accepted instead of ignored) rather than rejecting the press until the menu redraws. This
       could be avoided by adding the same drawn-state press check that **Remove** and **Re-run** use; the two-member
       majority rated it small because the click still targets the same machine and nothing is deleted without
       confirming past the default **Cancel** focus, though the third council member considers accepting a press on a
       just-enabled item worth guarding at tiny cost.
3. **Overlay live read state in an open quick switcher while keeping its list steady — tentative (two of three council
   members recommend this for the maintainer to confirm):** Recommend planning a follow-up so an open quick switcher
   reads Farhelm's live read state for sessions already loaded in the app, while keeping the switcher's snapshot list
   and search order steady so results never jump while you type. Leaving the switcher as a pure snapshot was turned down
   by the two-member majority because it already blends its initial listing with temporary read-mark covers and live
   host details, and dropping the temporary cover back onto an older snapshot makes the session you are currently
   reading contradict the sidebar right behind it.
   - _Limits:_
     - Sessions hidden by the sidebar's current filter are not in Farhelm's live sidebar list, so if another client
       changes one of those hidden sessions while the quick switcher stays open, its row keeps its snapshot read state
       until you reopen the switcher. Avoiding this would require re-fetching or tracking live updates for every session
       across all hosts while the switcher is open; it is small because the open session and every visible sidebar
       session are always loaded, and the switcher is a brief search view.
4. **Update already-showing or waiting plain-text hover help in place — confident:** Plan a follow-up so any
   already-showing or waiting plain-text hover help — whether opened by pointer hover or keyboard focus — updates its
   words in place whenever its control redraws with different text (without restarting the hover delay or bringing back
   help you dismissed), while keeping rich hover cards built once as they are today. Leaving this set aside or keeping
   open tooltips frozen was turned down because people rest on a disabled button or status dot specifically to learn why
   it is in that state, and frozen wording contradicts the live control underneath it.
   - _Limits:_ None for plain-text hover help (the tooltip box may resize when its text changes, as expected). Rich
     hover cards stay built once rather than rebuilt from scratch on every screen update, and the existing rich cards
     (such as session summaries and host progress cards) already pull fresh state each time they repaint while open.
5. **Report the sidebar divider's currently reachable width range to assistive technology, and leave the rest of the
   four fixes as is — confident:** Plan a small addition folded directly into the sidebar resizing follow-up from item 1
   so the sidebar divider reports its currently reachable width range to assistive technology in narrow windows (both
   with host names collapsed and with host names expanded), while still keeping a wider saved width to restore when the
   window widens. Nothing else across the four recent fixes needs follow-up beyond items 1–4. Leaving the announced
   maximum fixed at the full stored preference range was turned down because it tells screen-reader users they can widen
   the sidebar far past the window's limit while Right-arrow presses silently do nothing.
   - _Limits:_
     - _On the divider fix:_ How individual screen readers announce updated range bounds when a window resizes varies by
       screen reader, which is outside Farhelm's control once Farhelm supplies the reachable bounds (necessary).
     - _On leaving the rest of the four fixes as is:_ During a Shift-drag over the session list, a new host alert or
       notice can still shift rows while the highlight follows them (avoidable, already accepted; small because the
       highlight tracks the rows before release), and the user guide will pick up the open-session read state and
       steadier Shift-drag heading in the next routine documentation refresh (avoidable by editing docs sooner; small).

## Why

1. **Expanded-rail divider dragging and stepping (Q1):** Users act on the edge they see on screen; a leftward drag or
   Left-arrow step that moves nothing should never silently narrow the saved width and surprise them later when they
   collapse host names or widen the window. In `crates/gui/farhelm-gui/src/sidebar.rs`, `Sidebar::drag` and
   `Sidebar::step` currently start from `shown_width(width, false, viewport)` even while drawing the edge at
   `shown_width(width, expanded, viewport)` — leaving an 82-pixel dead zone at 800 px with default width, where starting
   from the visible edge (`478 - 164 = 314`) still has 18 px of real movement down to the 296 px minimum. Option D
   (skipping invisible saves alone) would still leave the dead drag zone and make every 10-pixel Left-arrow step get
   discarded. Measuring from the drawn edge minus the expanded rail delta and skipping `save_resize` when the drawn edge
   did not move fixes both pointer and keyboard input in one file while keeping the stored preference's unexpanded
   meaning (`R-629FX`, adjusting `R-3WZ1J`'s collapsed-rail starting rule and the corresponding test in
   `session_list/host_rail/expansion/tests.rs`).
2. **Host-menu Delete sandbox and Delete container guard (Q2):** The majority judged that adding an `ActionFrame` check
   to `offered.delete` (`crates/gui/farhelm-gui/src/hosts/menu.rs`, lines 861–887) does not prevent a destructive
   mistake. Unlike `offered.remove` and `Re-run`, which can act immediately when host-remove confirmations are skipped,
   disposable deletions always open a Cancel-focused confirmation naming the machine (`hosts/remove.rs::ask_shown`,
   `R-4PAGG`). Host IDs are never reused and no ordinary operation rebinds a host entry to a different disposable
   machine, so only labels or details can change. Moreover, the host menu deliberately freezes its header when opened to
   prevent menu items from shifting under the pointer, so a drawn-frame guard could drop a press without reliably
   showing the updated name in the menu. Documenting this narrow exception on `R-DT3YT` prevents repeated reviews from
   flagging it again.
3. **Quick switcher live read state (Q3):** Although the timing window is narrower than the brief first described — the
   listing request and automatic read write are ordered, so the race happens when the switcher's
   `GET /api/sessions?sort=activity` starts before new activity arrives and finishes before the read mark settles (as
   seen in `seen_tests.rs`) — `quick_switcher.rs::result_row` already mixes live data with its snapshot: it overlays
   live `PendingSeen` state and already receives `collections: Option<&Collections>` from `HelmStore` for live host
   names and marks. The visible glitch occurs specifically when that live `PendingSeen` cover drops upon helm
   confirmation and exposes the older snapshot row underneath. Looking up the session's live read state in `collections`
   (which always includes the open session per `R-269TH`) closes that broken handoff in a few lines with zero extra
   network traffic and without changing search membership or ranking.
4. **In-place updates for open plain-text hover help (Q4):** Hovering a disabled control or status indicator is when
   state most often changes, and stale wording directly misleads users (contradicting the maintainer's earlier ruling in
   `2026-12-24-screen-catches-up.md` and `R-KYSGE`'s original intent that help follows its subject). The freeze in
   `crates/gui/farhelm-gui/src/layers/tooltip.rs::help_drawn` (lines 628–655) exists to avoid rebuilding rich
   `Help::Card` views on every frame, not to freeze plain text; existing rich cards (`SummaryCard` and host progress
   cards) already read live state when rendered. Updating `Help::Line` and `Help::Paragraphs` in place inside
   `help_drawn` (and letting pending hover/focus timers read the latest text without restarting the delay or reopening
   dismissed help) fixes every control across the app in one localized change and updates `R-KYSGE` cleanly.
5. **Assistive-technology range on the narrowed sidebar divider (Q5):** Commit `02355b13` (#6822) passed the narrowed
   `shown_width(...)` as `Divider::new`'s `value` and clamped keyboard stepping to the window's limit (398 px in a 720
   px window), but left `range` set to the full static stored preference range (`MIN_WIDTH..=MAX_WIDTH`, `296..=656`,
   exposed as `aria-valuemax` by `components/divider.rs`). Even with host names collapsed, screen readers announce room
   that Right-arrow stepping can never reach. Passing the same window-clamped reachable maximum already computed for
   input takes a few lines and fits naturally into Q1's `sidebar.rs` follow-up, matching the maintainer's December 24
   guidance to fix inexpensive screen-reader discrepancies. Across the remaining three commits (#6828, #6832, #6841),
   their integration with `bulk-action-prompts-and-marks`, and the landing edit to `R-Z9VG6` in
   `crates/gui/farhelm-gui/INTERNALS.md`, no further issues were found; `website/docs-notes.d/open-session-read.md`
   already tracks the docs refresh.

## Where the members differed

- **Q1 (expanded-rail sidebar drag):** All three members agreed unanimously and confidently on Option C from round 1, so
  no debate was needed.
- **Q2 (host-menu Delete sandbox/container guard):** In round 1, Member A picked Option A (confident), while Members B
  and C picked Option B (confident). After round 2 debate, Member B switched from Option B to Option A (confident),
  persuaded by Member A's distinction between a permanent non-reused host ID and its changing label, plus the frozen
  host-menu header that weakens the guard's promise of showing an updated name before re-clicking. Member C held Option
  B (confident), making the best argument against the majority: `MenuItem::face` omits disabled state, so without an
  `ActionFrame` a press can still land on a Delete item that was drawn disabled just before becoming enabled, and
  reusing `same_remove_target` and `hosts/remove.rs::start_shown` in `hosts/menu.rs` costs roughly a dozen lines,
  fitting the maintainer's stray-click precedent (`2026-12-24-stray-clicks-and-keys.md`).
- **Q3 (quick switcher read state):** Held 2–1 across both rounds. Members B and C picked Option B (confident) in both
  rounds; Member A held Option A (confident) in both rounds. Member B corrected the timing mechanism in round 1 (the
  race requires the switcher's listing request to start before new activity arrives rather than overtaking an earlier
  read write), which Member A cited as making the bug even rarer and Member C adopted while keeping Option B. Member A's
  best argument against the majority is that the timing window is rare and harmless (one dot on the session you are
  already looking at in a short-lived switcher), and updating only read state while leaving the rest of the row a
  snapshot adds a partial-live exception better solved holistically if stale switcher statuses ever become a broader
  problem.
- **Q4 (stale open hover help):** All three members agreed unanimously and confidently on Option C from round 1, so no
  debate was needed.
- **Q5 (anything else needed):** In round 1, Members A and C picked Option A (confident) while Member B picked Option B
  (confident), surfacing the verified mismatch in `crates/gui/farhelm-gui/src/sidebar.rs` (lines 319–332) where
  `Divider::new` reports the narrowed `value` alongside the unnarrowed `296..=656` range to assistive technology. After
  the chair verified that code fact for round 2, both Members A and C switched to Option B (confident), converging 3–0
  on folding the reachable-range fix into Q1's `sidebar.rs` follow-up and finding nothing else needed.

## Members' answers

### Q1: A, first answer

#### As the user

I've tiled Farhelm to half my laptop screen with host names showing. The terminal is cramped, so I drag the divider left
to give it room. Nothing moves, so I give up. Later I hide the names or go full screen, and my session list is narrower
than I left it. I wouldn't connect the two. It's a small annoyance and one drag fixes it, but Farhelm did something I
never saw.

#### Decision

The divider should follow my hand from where I see it. If a drag or key press doesn't move the edge, it changes nothing
for later. This is a small follow-up.

#### Why

People act on the edge they see, and a drag that looked dead shouldn't have a delayed effect. Dragging right has the
same fault.

The fix looks contained. Drags and steps would start from the drawn edge minus the host-name area, and Farhelm would
skip the save when the drawn edge ends where it began. The saved width still means the sidebar without host names.
Option D alone would leave the dead stretch, for about the same work. An existing test and a written rule describe
today's behavior and would change.

#### What the user would still run into

- At 720 pixels, and up to about 780, the edge still can't move left while names show, because the list is already at
  its minimum. Nothing fundamental requires this. Letting the host-name area shrink would remove it, but hiding the
  names takes one click. Few people would be bothered.

#### Doubts

The maintainer has said that oddities in extremely small windows aren't worth much complexity. If this grows beyond a
small change, leave it.

Option: C Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I have Farhelm beside another window and want more room for the terminal. I drag the divider left. Nothing moves, so I
drag farther. Later, I hide the host names and discover that I’ve made my session titles much harder to read. I’d expect
the divider to follow my pointer until it hits a limit, and a gesture that changes nothing on screen to leave my
preference alone.

#### Decision

Make dragging and arrow keys start from the visible edge and move it immediately wherever the minimum width permits.
Preserve the previous preference if the edge ends where it started.

#### Why

The width worth saving is the one I could see myself choosing. That can still be expressed independently of whether host
names are showing.

At 800 pixels, the visible edge is at 478. Subtracting the expanded rail’s extra 164 gives a starting width of 314,
leaving 18 pixels of movement before the stored minimum of 296. Left should move the edge ten pixels on the first press.

D would leave the keyboard stuck because each individual step would be discarded. C fixes both inputs. It requires
revising the explicit collapsed-rail starting rule in R-3WZ1J, while preserving the meaning of the stored preference.

#### What the user would still run into

At 720 pixels the divider still cannot move with host names expanded. Explain at the divider that hiding names frees
room. Allowing further movement would require shrinking the names column or changing the minimum width. The existing
collapse control makes this a small inconvenience.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I tile Farhelm in a half-screen window on my laptop and expand the host rail so I can see host names. Wanting a bit more
space for my terminal, I drag the sidebar divider 50 pixels to the left. Nothing moves at all, so I assume the sidebar
is already as narrow as it goes and let go. Later, when I hide host names or maximize the window, my session list is
mysteriously 50 pixels narrower than I left it. Dragging an edge should either move the edge right away or leave my
saved width alone.

#### Decision

Plan a follow-up so dragging or keyboard-stepping the sidebar divider in a narrow window with host names expanded starts
from the width matching the visible edge, moves the edge immediately wherever the sidebar can still shrink, and saves
nothing when the edge cannot move past the window's limit.

#### Why

Direct manipulation should match what is on screen. Option D (skipping invisible saves while still starting from the
unexpanded width) leaves a large dead zone during drags and permanently breaks Left-arrow stepping whenever the expanded
sidebar is clamped, because every 10-pixel step produces no visible movement and is discarded. Starting from the drawn
edge's base width matches how collapsed-rail clamping already works in `sidebar.rs` (`shown_width`, `drag`, `step`,
`save_resize`), eliminates both the dead zone and invisible saves, and is a small change confined to one file.

#### What the user would still run into

- Dragging 10 pixels left from a clamped edge with host names expanded saves the narrower underlying width, so
  collapsing host names later reveals a larger drop than 10 pixels. This is necessary while Farhelm keeps one saved
  width independent of window size and rail expansion (the same tradeoff already accepted for a collapsed rail).
- In very narrow windows (under about 782 pixels), even the minimum sidebar plus expanded host names exceeds the
  available room, so the edge still cannot move left until host names are collapsed, though dragging no longer silently
  overwrites your saved width. Allowing the expanded host rail itself to narrow would avoid this, but collapsing host
  names is one click, so this is small.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I open a sandbox's menu and click Delete sandbox. For this to matter, its displayed details would have to change in that
same instant, for example because I renamed it from another computer. I'd then see a question naming the sandbox by its
new name, with Cancel selected. That is what I'd want. Having my click ignored would be worse.

#### Decision

Leave it as it is. Clicking Delete opens the question with the current details, and nothing is deleted until I confirm.

#### Why

The rule that a click counts only for what it was aimed at still holds here. Each host entry has a permanent number that
is never reused, and I found nothing that changes which sandbox or container an entry stands for. So the click can't
move to a different machine. Only its label could have changed, and the question shows the current one.

Remove needs its check because it can act without asking. These deletions always ask. The extra check would be cheap,
but its only visible effect would be an occasional dead click.

To stop reviews from raising this again, the written rule about acting on what was shown should name this exception.

#### What the user would still run into

- The question can show a newer name than the menu did. Nothing fundamental requires this, but it is correct information
  shown before anything happens, so a typical user wouldn't be bothered.

#### Doubts

The maintainer strongly favors closing such gaps when it's cheap, and might prefer one uniform rule. If an entry could
ever come to stand for another machine, I would choose B.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I open a sandbox's menu and click Delete sandbox. For this to matter, its details would have to change in that same
instant, for example because I renamed it from another computer. I'd see a question naming the same sandbox by its new
name, with Cancel selected. That's fine. A click that does nothing would be worse.

#### Decision

Leave it as it is. Clicking Delete opens the question with current details, and nothing is deleted until I confirm.

#### Why

A click should count only for what it was aimed at, and here it does. A host entry's number is never reused, and I found
nothing that changes which sandbox or container an entry stands for. Only its label or details can differ, and the
question shows the current name.

Remove needs its check because it can act without asking. These deletions always ask. The extra check is cheap, but it
would prevent no wrong outcome I can construct.

The written rule about acting on what was shown should name this exception, so reviews stop raising it.

#### What the user would still run into

- The question can show a newer name than the menu did. Nothing fundamental requires this, but it's correct information
  shown before anything happens, so a typical user wouldn't be bothered.

#### Doubts

Uniform behavior has some value, and the maintainer favors closing such gaps when it's cheap. Choosing B would do no
real harm. If an entry could ever stand for another machine, I'd switch.

#### What changed

Nothing. The others' best argument is consistency at tiny cost. But both describe the question opening for something
different from what I aimed at, and I found no way for that to happen.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I open a sandbox’s menu to delete it. While I’m deciding, Farhelm receives updated details about the machine. If those
details change which machine I’m looking at, I want another look before the deletion question opens. If it merely
reconnects, I expect my click to work.

I would be particularly surprised if the more destructive command were less careful about this than removing an ordinary
host.

#### Decision

Apply the same target and availability checks to Delete sandbox and Delete container as to Remove. Keep the mandatory
confirmation, initially focused on Cancel, and show the current connection information when it opens.

#### Why

The confirmation substantially reduces the danger. It also puts the burden on me to notice that the question might
concern a different target from the one I chose.

The existing Remove comparison already checks the installation identity, displayed name, icon, color, host kind and
resolved destination. That destination explicitly accounts for disposable machines. The two menu commands are mutually
exclusive and use the same removal question machinery.

This is a straightforward opportunity to apply the maintainer’s decision about stray clicks consistently. There is no
reason to compare unrelated connection activity or a preference that cannot suppress this confirmation.

#### What the user would still run into

A press coinciding with a genuine target change may need repeating after the updated menu appears. The new target needs
a fresh choice. Ordinary reconnects and build updates should still let the press through.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q2: B, final answer

#### As the user

I open a sandbox’s menu and choose Delete. If someone renamed that sandbox in the meantime, I’d want the question to
show its current name and tell me exactly which machine would be destroyed. I’d find it annoying if my click did nothing
and the menu still looked exactly the same.

#### Decision

Keep opening the mandatory confirmation with the current details of the same disposable machine, with Cancel selected.
Leave the initial menu press alone.

#### Why

The distinction between choosing a machine and confirming its destruction matters here. Host IDs are never reused, and I
found no ordinary operation that substitutes a different disposable machine for the one selected. The confirmation
identifies the resource before authorizing destruction.

There is a further wrinkle. The host menu deliberately freezes its header at opening to prevent commands moving under
the pointer. The proposed guard compares successive drawn action snapshots. After a rename, another frame can therefore
admit the action while the header still shows its original name. Adding the guard would not reliably deliver the
promised opportunity to see the updated name in the menu.

Remove and Re-run can act without a question. Their stronger checks have a practical benefit that is much less apparent
here.

#### What the user would still run into

The confirmation can show a newer name than the menu. Closing the menu whenever its identifying details change would
avoid that discrepancy. Given the stable resource and explicit confirmation, I expect little inconvenience.

#### Doubts

If an existing entry can be rebound to another disposable machine, this decision should change.

#### What changed

A’s distinction between a permanent target and its changing description persuaded me. The frozen menu header further
weakens the case for B.

Option: A Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I open a host's menu to delete a disposable sandbox or container. Just as I click **Delete sandbox** or press Enter, the
host's name, destination, or state updates behind the menu. Instead of ignoring my stale press until I see the updated
menu—as **Remove** and **Re-run** right beside it do—Farhelm opens the deletion confirmation for the newer host state.
The dialog still names the machine and starts on **Cancel**, so one click won't destroy it, but I shouldn't see a
confirmation for something different from what I aimed at.

#### Decision

Plan a follow-up to add the same shown-frame press guard to **Delete sandbox** and **Delete container** in the host menu
that **Remove** already uses, ignoring a press if the host's displayed identity, name, destination, kind, or
availability changed since the menu was drawn.

#### Why

Clicks and keys should act only on what was on screen, and consistency across sibling destructive actions prevents gaps
from spreading. Although the mandatory Cancel-focused confirmation limits the harm of a race, the fix has almost zero
complexity: in `hosts/menu.rs`, `offered.remove` and `offered.delete` are mutually exclusive, `same_remove_target`
already checks `HostKind` and resolved environment destinations, and `hosts/remove.rs::start_shown` already handles
disposable providers while reading live connection phase and build on open. It is roughly a dozen lines plus tests.

#### What the user would still run into

- If the host genuinely changes in the instant before a press, the press is ignored and you click again after seeing the
  updated menu. This is necessary for any shown-frame guard.
- **Uninstall** in the same destructive group also reads live host state without a shown-frame guard. Giving it the same
  guard would avoid this; it is small because Uninstall always asks by name and preserves host data.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I open a disposable sandbox or container's menu to delete it. Right as I click **Delete sandbox** or press Enter, the
item flips from disabled to enabled before the screen updates, or the host's displayed name or destination changes
behind the menu. Even though the confirmation dialog always names the machine and starts on **Cancel**, I shouldn't have
a press accepted on a menu item whose availability or displayed details weren't yet on screen—especially when **Remove**
right beside it enforces that rule.

#### Decision

Plan a follow-up to add the same shown-frame press guard to **Delete sandbox** and **Delete container** in the host menu
that **Remove** already uses, ignoring a press when the host's displayed identity, name, destination, kind, or
availability changed since the menu was drawn, while still reading live connection status when the confirmation opens.

#### Why

Member A's strongest points—that host IDs are never reused and the confirmation always asks on **Cancel**—genuinely
lower the severity, and checking identity can drop one click during first contact. However, `MenuItem::face` does not
include disabled state, so without an `ActionFrame` a press can still land on a `Delete` item that was drawn greyed-out
just before becoming enabled. The maintainer's stray-click precedent says to fix these unless complexity is high; here
`offered.delete` and `offered.remove` are mutually exclusive in `hosts/menu.rs`, and `same_remove_target` and
`hosts/remove.rs::start_shown` already support disposable providers, making the fix roughly a dozen lines.

#### What the user would still run into

- If the host genuinely changes (or finishes first contact) in the instant before a click, that press is ignored and you
  click once more after seeing the updated menu. This is necessary for any shown-frame guard.
- **Uninstall** in the same destructive group also still reads live host state without a shown-frame guard. Guarding it
  too would avoid this; it is small because Uninstall always asks by name and preserves host data.

#### Doubts

None.

#### What changed

Held Option B. Member A's point about non-reused host IDs and the Cancel-focused confirmation shows the risk is low, and
first-contact identity population can cause one ignored press, but checking the code confirmed `MenuItem::face` omits
disabled state and the fix reuses existing machinery in roughly twelve lines, fitting the maintainer's low-complexity
bar.

Option: B Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

My agent finishes, and in that same moment I open the quick switcher to go elsewhere. The session I'm already in might
show a blue unread dot in that list. I'm looking for another session, and I pick one within seconds. I doubt I'd notice,
and nothing I do next depends on it.

#### Decision

Leave it. The quick switcher is a brief snapshot, and reopening it shows the right state.

#### Why

It needs several things at once. The switcher has to be opened during the short moment while the read mark is being
saved, its list has to arrive before the save finishes, and it has to stay open afterwards. The session also has to be
idle, since a working session doesn't show the unread dot. The result is one wrong dot on the session I'm already
looking at.

The fix isn't large, because the switcher already has access to live session data. But it would make some rows partly
live and others not, which adds a subtle rule for almost no benefit. The switcher deliberately keeps its list still
while I search.

If people ever complain that the switcher shows old statuses in general, such as a session that began waiting for them,
that would be worth solving as a whole.

#### What the user would still run into

- Rarely, the open session looks unread in the switcher until it's reopened. Nothing fundamental requires this. Reading
  live state for loaded sessions would remove it. A typical user wouldn't run into it or be bothered.

#### Doubts

The maintainer asked that every place showing a status agree. The plan did record this exception, though.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I open the quick switcher to go to another session. Very rarely, the session I'm already in shows an unread dot there.
I'm looking for a different one and pick it within seconds. I doubt I'd notice, and nothing I do depends on it.

#### Decision

Leave it. The quick switcher is a brief snapshot, and reopening it shows the right state.

#### Why

This needs new output to arrive in the brief moment between the switcher asking for its list and the list arriving. The
list must also come back before the read mark is saved, and the session must then be idle. The result is one wrong dot
on the session I'm already looking at.

The fix is small, but it would update only the read state while the rest of the row stayed a snapshot. The switcher is
deliberately built not to follow changes while open. A rare, harmless glitch isn't a good reason to add an exception.

If old statuses in the switcher ever bother people, such as a session that has started waiting for them, all of it
should be solved together.

#### What the user would still run into

- Rarely, the open session looks unread until the switcher is reopened. Nothing fundamental requires this, and reading
  live state would remove it. A typical user wouldn't run into it or be bothered.

#### Doubts

The maintainer wanted every status display to agree, and the fix is cheap. The plan did record this exception.

#### What changed

B's correction makes me more certain. The read mark and the list request are handled in order, so C's example of opening
an unread session and then the switcher wouldn't ordinarily cause this. Only the rarer order remains.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I’m reading one agent’s answer and open the quick switcher to find another session. The session I’m already reading
suddenly gets the new-output indicator. I hesitate because I think I missed something. Back in the sidebar, there’s
nothing new.

I want the indicator to mean the same thing wherever I see it, without search results moving around while I type.

#### Decision

Keep the switcher’s search results and order steady. Use the latest available read state for each matching session,
including changes that arrive while the switcher is open.

#### Why

The timing in the brief needs a correction. The listing request and automatic read write are ordered. A listing
requested after the write cannot ordinarily overtake it. The existing switcher test demonstrates the opposite order,
where the listing starts first and new activity arrives while it is outstanding. That still permits the reported
disagreement.

The switcher already receives the live collections when drawing each result. It can look up the same session by key and
use the shared status calculation for both the indicator and its explanation. The helm pushes changes before
acknowledging the write. No repeated fleet searches are needed.

This also lets a genuine refusal or subsequent manual Mark unread show correctly.

#### What the user would still run into

A result outside the live listing can retain its original status until reopening. Removing that limitation would require
obtaining updates for additional sessions. It matters little here because the helm normally keeps the open session
available even through a filter, and the switcher is a short-lived search view.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: B, final answer

#### As the user

I open the quick switcher as an agent finishes its answer. While I’m typing, the session I just read suddenly indicates
new output. I wonder whether another message arrived. The sidebar says otherwise.

I want the results to stay where they are while I search, and the indicators to agree about what I’ve read.

#### Decision

Use the latest available read state for sessions Farhelm already has loaded. Keep the switcher’s search results, ranking
and selection steady.

#### Why

The switcher already combines its original listing with temporary read marks and live host information. There is no
longer a simple rule that everything visible comes from one snapshot.

The requests are ordered, so the relevant race starts with the switcher’s listing request, followed by new activity and
an automatic mark while that request is outstanding. The existing test demonstrates this ordering for a refusal.

The result renderer already receives the live collections. Looking up a session by key and using its current read state
for both the indicator and explanation adds no network traffic. Search ranking is independent of that calculation.

#### What the user would still run into

A result absent from the live listing can retain its earlier read state until reopening. Following every session would
require additional updates. The open session normally remains available even through a filter, and someone searching
briefly is unlikely to notice a change elsewhere during that search.

#### Doubts

None.

#### What changed

A is right that the timing and visible consequences are narrow. I still favor B because the switcher already combines
live and saved information. This removes an inconsistency in that existing behavior at little additional cost.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I switch to an unread session (or new output arrives in the session I am reading) and immediately open the quick
switcher to jump elsewhere. While I pause to type, the session I literally have open looks read, and then suddenly pops
an unread dot right in front of me—even though the sidebar behind the switcher shows it as read. I'd wonder if new
output just arrived or if the app lost track of what I already read.

#### Decision

Plan a follow-up so an open quick switcher uses Farhelm's live read state for any session already loaded in the app,
keeping the switcher's snapshot list and search order steady while ensuring the open session stays read after its
automatic read mark finishes saving.

#### Why

Status indicators should agree across surfaces and never regress to an older snapshot once the helm has confirmed newer
state. The fix is tiny and adds no network traffic or row jumping: `quick_switcher.rs::result_row` already receives
`collections: Option<&Collections>` from `HelmStore`, and the helm always keeps the open session in every pushed
listing, so overlaying live read state when `collections` holds the row takes only a few lines and leaves the one-time
snapshot's membership and ranking intact.

#### What the user would still run into

- Sessions outside the sidebar's current filter are not in the live sidebar store, so if another client marks one of
  those filtered-out sessions read while the quick switcher stays open, its row won't update until you reopen the
  switcher. Re-fetching the full fleet listing on every background update would avoid this at disproportionate cost;
  because the open session and every visible sidebar session are always loaded, this is small.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I open the quick switcher right as new output arrives on the idle session I am currently reading. While I pause to pick
another session, the session I literally have open looks read and then suddenly pops an unread dot—even though the
sidebar behind the switcher shows it as read. I hesitate, wondering whether new output just arrived or which indicator
to trust.

#### Decision

Plan a follow-up so an open quick switcher reads Farhelm's live read state for sessions already loaded in the app,
keeping the switcher's snapshot list and search order steady while ensuring the open session stays read once its
automatic read mark finishes saving.

#### Why

Member A argues that the timing window is narrow and that overlaying live read state mixes snapshot and live data. In
fact, `quick_switcher.rs::result_row` already mixes them: it reads live host names and marks from the `collections`
argument it already receives, and overlays live `PendingSeen` state on top of the snapshot row. The bug happens
specifically because that live `PendingSeen` cover drops when the helm confirms the mark (reachable whenever the
switcher's listing request starts before new activity arrives, as `seen_tests.rs` shows), exposing the older snapshot
row underneath. Reading the live session's read state from `collections`—which always includes the open session—fixes
that broken handoff in a few lines without re-fetching or reordering results.

#### What the user would still run into

- Sessions outside the sidebar's current filter are not in the live sidebar store, so if another client changes one of
  those filtered-out sessions while the switcher stays open, it won't update until you reopen the switcher. Re-fetching
  the full fleet on background updates would avoid this at disproportionate cost; because the open session and visible
  sidebar sessions are always loaded, this is small.

#### Doubts

None.

#### What changed

Held Option B and adopted Member B's timing correction. Member A's concern about mixing live and snapshot state did not
sway me because `result_row` already overlays live `PendingSeen` and `collections` host data, and failing to read
confirmed read state from `collections` is what breaks the handoff when the cover ends.

Option: B Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I'm starting a sandbox session and the main button is grey. I rest the pointer on it and read "Loading recipes…". So I
wait, with the pointer still there, because the message told me to. The recipes load and the button becomes usable, but
the message still says it's loading. I trust the words and keep waiting. That would annoy me, and I'd think Farhelm was
slow or stuck.

#### Decision

Hover help that is showing, or about to show, should change its words when the control's own explanation changes. This
should work the same everywhere in the app.

#### Why

Resting on a grey button to learn why it's grey is exactly what hover help is for, and that's when the reason tends to
change. The maintainer has already agreed that messages should catch up once their situation is over, and that a message
goes away with what it is about. This is the same principle.

The fix belongs in one place. Farhelm already notices that the words changed and stores them for next time. It would
also replace the words on screen, without restarting the delay or bringing back help that a click dismissed. The rule
against updating was aimed at rich cards that are costly to rebuild, and those can stay as they are.

I'd plan it rather than leave it queued, because one small change fixes every control.

#### What the user would still run into

None that I know of for plain-text help. The box may change size as its words change, which is what I'd expect.

#### Doubts

I didn't check whether every rich hover card keeps itself current. The host progress card is documented as live.

Option: C Confidence: confident Limits: none

### Q4: B, first answer

#### As the user

I’m waiting for a sandbox recipe to load. I leave the pointer on Launch specifically because its help tells me what I’m
waiting for. If the help keeps saying “Loading recipes…” after the button becomes usable, I may keep waiting.

The status dot is worse. Its help can describe the opposite of what clicking it will now do. Moving away and back is an
easy workaround only once I know the explanation is stale.

#### Decision

Update plain-text help in place whenever its control’s explanation changes, including during the initial delay and when
the keyboard brought up the help. Keep rich cards alive for the duration of their showing.

#### Why

Reading the explanation is exactly what someone does when a control’s state is unclear. That is a particularly bad time
to give them yesterday’s answer.

The shared tooltip layer already receives updated help when a control redraws. It should replace changed text for the
current owner without restarting the delay, stealing ownership or bringing back help the user dismissed.

The reason for keeping rich cards intact still holds. The session summary card reads current session information as it
draws, and host progress cards have their own live views. Rebuilding them on every redraw would add cost without
improving those cases.

This requires changing R-KYSGE’s broader restriction on updating visible help. The maintainer’s earlier decision about
messages following their subject supports that change.

#### What the user would still run into

None.

#### Doubts

None.

Option: C Confidence: confident Limits: none

### Q4: C, first answer

#### As the user

I fill out New session for a sandbox and hover over the greyed-out **Launch** button to see why it's disabled. The
tooltip says "Loading recipes…". A second later the recipes finish loading and the button turns active, yet the tooltip
still says "Loading recipes…" until I wiggle my mouse off and back on. The same thing happens if I hover a session's
status dot or a disabled bulk button while its state changes: the tooltip contradicts the control right underneath it.

#### Decision

Plan a follow-up so any already-showing or waiting plain-text hover help—whether opened by pointer hover or keyboard
focus—updates its words in place when its control redraws with different text, while leaving rich hover cards built once
as they are today.

#### Why

Stale tooltips make users wait unnecessarily or distrust status explanations. The current app-wide freeze in
`layers/tooltip.rs::help_drawn` was designed to prevent rebuilding rich `Help::Card` views on every frame, not to freeze
plain text; both rich cards (`SummaryCard` and host progress cards) already read live state inside their views when
drawn. Updating `Help::Line` and `Help::Paragraphs` in place inside `help_drawn` (and letting pending tooltips read the
latest hint when their timer fires) fixes both pointer and keyboard-focus tooltips across the entire app in one
localized change.

#### What the user would still run into

None.

#### Doubts

None.

Option: C Confidence: confident Limits: none

### Q5: A, first answer

#### As the user

I move to a smaller screen and my terminal stays visible. The session I'm reading doesn't flash as unread. My menu
clicks work even while a host reconnects. When I Shift-drag over sessions, the rows stay put and I see the count, and
the buttons return when I let go. These all behave as I'd hope, and I can't think of an ordinary next step that gets
stuck.

#### Decision

Nothing else needs to happen beyond the questions above.

#### Why

I read the report, the sidebar code, and parts of the read-state, menu and drag changes, looking for ordinary ways to
trip over them. Cancelling a drag restores the earlier marks and heading. A refused read mark brings the unread dot
back. Resizing the window never overwrites the saved width.

The landing edit to the written rule only adds that a small window can narrow the sidebar, which matches the code.

The user guide doesn't yet say that the open session stays read. A note for the next docs refresh covers that. The
steadier heading isn't in a note, but it has a release note, which the refresh also reads, and it needs little
explanation.

#### What the user would still run into

- A new notice or host alert can still move rows during a drag. Nothing fundamental requires it, but the maintainer
  accepted it. The highlight follows the rows and shows what's selected before release, so few people would be bothered.

#### Doubts

I read code and ran nothing. I didn't read every test or every line of the four changes.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

Most people would find nothing missing. But if I use a screen reader in a small window, the sidebar divider says it's at
398 of a possible 656. I press Right and nothing happens, and I can't tell why.

#### Decision

The divider should tell assistive technology how far it can move in the current window. Do this as part of the divider
follow-up in Q1, not as a project of its own. Nothing else is needed.

#### Why

I checked B's claim and it's right. The divider passes the full saved range as its limits, while the keys now stop at
the window's limit. This change created the mismatch, because it introduced that stop.

Few people will meet it, and it's harmless. But the fix is very small, and Q1 already changes how the divider's value
and limits are worked out. Leaving it out would mean finishing that work with a wrong number still in it. The maintainer
has said screen-reader support is best effort but worth fixing when it isn't costly.

I still found nothing else in the read-state, menu or drag changes.

#### What the user would still run into

- A new notice or host alert can still move rows during a Shift-drag. Nothing fundamental requires it, but the
  maintainer accepted it. The highlight follows the rows, so few people would be bothered.

#### Doubts

I checked the values Farhelm supplies, not how any screen reader announces them.

#### What changed

I missed this in the first round. B's finding is correct, comes from this change, and costs almost nothing alongside Q1.

Option: B Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I use a screen reader and move focus to the sidebar divider in a small window. It reports a width of 398 with a maximum
of 656. I press Right several times and nothing changes. I can’t tell whether Farhelm took the keys or why I can’t reach
the advertised maximum.

I’d expect the divider to tell me how far I can move it in this window. I still want my wider preference back when I
enlarge the window.

#### Decision

Make the divider report its currently reachable range to assistive technology, including when host names are expanded.
Keep the wider saved preference available when the window grows.

#### Why

This occurs even with the host names collapsed, independently of Q1. The landed change gives the divider its narrowed
current value but still supplies the entire stored preference range. The divider passes those bounds to the
accessibility system. The new keyboard test establishes that Right does nothing at 398 in a 720-pixel window.

The same calculation that limits input can supply the available range. That keeps the reported value and the keys
consistent, including after a resize. It fits the maintainer’s willingness to address inexpensive screen-reader
problems.

I found no further decision needed on the read-mark ordering, narrower click comparisons, Shift-drag heading or the
landing’s wording change. The temporary heading behavior can be covered in the next session-list documentation refresh.

#### What the user would still run into

None beyond the window-size constraints discussed in Q1.

#### Doubts

I verified the accessibility values Farhelm supplies. How individual screen readers announce them varies.

Option: B Confidence: confident Limits: none

### Q5: B, final answer

#### As the user

I focus the sidebar divider using a screen reader. It reports a width of 398 and a maximum of 656. I press Right,
expecting the sidebar to get wider. Nothing happens, however many times I press it.

I’d expect the announced range to tell me what I can actually adjust in this window. When I widen the window, I’d expect
the available range to grow again.

#### Decision

Report the divider’s currently reachable range to assistive technology. Include this in the sidebar resizing follow-up
from Q1.

#### Why

This problem exists with host names hidden, so fixing the expanded-rail gesture alone would leave it intact.

The new implementation reports the narrowed current width but passes the full stored preference range to the divider.
The underlying accessibility component exposes both bounds. The keyboard test establishes that Right cannot increase the
width beyond 398 in a 720-pixel window.

The calculation used to constrain keyboard input can also supply the reported bounds. This leaves the stored preference
and its permitted range untouched. The maintainer’s December 24 decision on keyboard and screen-reader issues supports
fixing inexpensive discrepancies of this kind.

I found no other follow-up needed for the remaining three changes.

#### What the user would still run into

None beyond the physical sizing constraints discussed in Q1.

#### Doubts

Screen readers differ in how they announce the supplied range. The discrepancy in the values Farhelm exposes is
established.

#### What changed

A and C made a good case that the ordinary visual interactions work. Neither addressed the specific discrepancy between
the reachable and advertised maximum. It warrants a small addition to the already proposed resizing work.

Option: B Confidence: confident Limits: none

### Q5: C, first answer

#### As the user

In a narrow window, my terminal and permission controls stay visible without clipping, and widening the window brings
back my saved sidebar width. New output in my open session no longer flashes unread or closes its menu. Background
reconnects and activity updates stop swallowing clicks in menus and the session header. Shift-dragging to mark sessions
no longer bounces rows out from under my pointer when the marked bar wraps.

#### Decision

Nothing else needs to happen beyond the follow-ups already separated into Q1–Q4.

#### Why

Reviewing all four landed commits (#6822, #6828, #6832, #6841), their integration with `bulk-action-prompts-and-marks`,
and the unreviewed landing spec tweak to `R-Z9VG6` in `crates/gui/farhelm-gui/INTERNALS.md` shows the implementations
match the acceptance criteria and settled planning decisions. `sidebar.rs` preserves wider saved widths at the ceiling;
`PendingSeen` isolates per-UI-session covers cleanly across manual Mark unread and refusals; exhaustive destructuring
predicates in `menu.rs` and `hosts/menu.rs` guard against newly added fields; and Shift-drag header locking cleanly
retires `Sweep::tried` while keeping scroll/notice resampling and inert pre-release controls. Website documentation
updates belong to the dedicated docs refresh flow, and `website/CONTRACT.md` plus
`website/docs-notes.d/open-session-read.md` already cover them.

#### What the user would still run into

None beyond the specific leftovers already weighed in Q1–Q4 and the accepted boundaries (horizontal scrolling below 616
pixels, and host alerts or notices still able to shift rows during a Shift-drag).

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q5: C, final answer

#### As the user

I use a screen reader and move focus to the sidebar divider in a 720-pixel window. Farhelm announces a current width of
398 with a maximum of 656. I press the Right arrow key repeatedly to widen it, and nothing happens—leaving me unable to
tell whether the app ignored my keys or why I cannot reach the announced maximum.

#### Decision

In addition to Q1–Q4, plan a follow-up so the sidebar divider reports its currently reachable width range to assistive
technology in narrow windows (both with host names collapsed and expanded), while still preserving a wider saved
preference for when the window grows.

#### Why

Checking `sidebar.rs` and `components/divider.rs` confirms Member B's finding: commit #6822 updated the divider's
current `value` and clamped keyboard stepping to the window's limit (398 px in a 720 px window), but kept passing the
full static `SIDEBAR_WIDTH_RANGE` (`296..=656`) as `range`, which `Divider` exposes directly as `aria-valuemax`. Even
with host names collapsed, assistive technology advertises room that pressing Right can never reach. Passing the same
window-clamped maximum already computed for input fixes this in a few lines and fits cleanly alongside Q1's `sidebar.rs`
work. No other issues remain across the four landed commits.

#### What the user would still run into

None beyond the leftovers already weighed in Q1–Q4 and the accepted boundaries (horizontal scrolling below 616 pixels,
and host alerts or notices still able to shift rows during a Shift-drag).

#### Doubts

Screen readers vary in how they announce updated range bounds when a window resizes.

#### What changed

Changed from Option A to Option B. Member B spotted a real, verified accessibility bug introduced by #6822
(`aria-valuemax` still advertising 656 when stepping stops at the window's limit) that I missed in Round 1 and that
takes only a few lines to fix alongside Q1.

Option: B Confidence: confident Limits: none
