# Follow-ups after screen-reader and keyboard access fixes

- Outcome: confident
- Reserved: yes, Q1 concerns dialog input-isolation security for input-method text behind an open modal dialog or
  sign-in prompt, though the council recommends closing the gap rather than accepting it
- Asked by: landed-plan review of screen-readers-reach-controls
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent accessibility work made long launch failure messages, the session notification bell list, the sidebar
notifications panel, and the Open-Source Notices window scrollable from the keyboard; added a visible focus outline on
unavailable menu commands; exposed unavailable states, menu hover help, and the quick-launch template sequence bar to
screen readers; dismissed hover help opened by keyboard focus when clicking empty space; and kept screen-reader focus
from escaping open dialogs, menus, and confirmation questions. Reviewing those changes raised seven follow-up questions:

1. **Input-method text reaching a terminal behind an open dialog:** While a modal dialog, menu, or confirmation question
   (such as an SSH sign-in prompt) is open, Farhelm now pulls keyboard focus back if a screen reader tries to move focus
   onto a terminal or control behind it, and swallows ordinary keypresses until the next screen update. However, text
   entered through an input method (such as Chinese, Japanese, or accented compose sequences) can bypass that keypress
   check and land in a terminal behind the dialog during the split second before focus returns—including when the input
   method intercepts real key presses. Should Farhelm accept this narrow timing gap in its focus guarantee, schedule a
   follow-up to block a screen reader's focus request from placing keyboard focus behind an open modal dialog at all, or
   leave the gap marked unaccepted without scheduling work?
2. **No keyboard shortcut closes the Open-Source Notices window on a Mac:** On a Mac, Open-Source Notices opens in a
   secondary window where neither **Escape** nor **Cmd+W** closes it (and **Escape** does not close it on Linux either),
   leaving only the mouse close button—and on a Mac, pressing **Cmd+Q** quits all of Farhelm. (Farhelm omits a Close
   Window item from the Mac menu bar so **Cmd+W** stays reserved for closing tabs or sessions in the main window.)
   Should Farhelm leave this as is for good, leave it unscheduled for later review, or schedule a follow-up so
   **Escape** and **Cmd+W** close the active Open-Source Notices window without touching the Mac menu bar or any session
   in the main window?
3. **Pressing Enter on a focused button in the session launcher's message area after scrolling it out of view:** In the
   session launcher's scrollable message area, if keyboard focus is on an ordinary button inside a message (the
   **Settings** button shown on a refused launch) and you scroll that button out of view with **Page Up** or **Page
   Down**, pressing **Enter** or **Space** still activates it. Only confirmation questions block **Enter** and **Space**
   when their focused answer button is scrolled out of view. Activating **Settings** here preserves your launcher draft.
   Should Farhelm leave ordinary focused buttons activating after scrolling, or schedule a follow-up to block **Enter**
   and **Space** on scrolled-out-of-view buttons across scrolling dialog message areas?
4. **Message areas beside buttons cannot be scrolled by keyboard in five other dialogs:** Keyboard users can now scroll
   long messages in the session launcher, both notification lists, and Open-Source Notices, but five other dialogs—the
   Settings editors for recipes, credentials, and custom agents; the recipe editor inside Add host; and refusal messages
   in Checkout Trash—do not enable keyboard scrolling for message areas beside their buttons. Overflow has not been
   observed in those five dialogs so far, though long host errors or a long list of hosts blocking recipe deletion could
   clip behind the area's height limit. Should Farhelm wait until overflow is observed there, or schedule a small
   follow-up to enable keyboard scrolling in those five dialogs so all dialogs follow the same rule?
5. **Quick-launch template sequence updates are not announced automatically as you type:** When you start a quick-launch
   template sequence, a screen reader can now read the sequence bar's queued items and matching templates if you
   navigate to it, but updates are not announced automatically as you arm the sequence, type a template name, queue
   templates, or press an unbound key. Should Farhelm leave the sequence bar readable only on demand, or schedule a
   follow-up to announce meaningful sequence updates without interrupting current speech and without repeating the
   static key hint on every keystroke?
6. **Waiting buttons repeat their waiting reason in both their spoken name and spoken description:** When buttons such
   as **Sign in**, **Update all**, **Always update**, **Update**, **Remove**, or waiting confirmation answers are
   temporarily waiting on another operation, their spoken name includes the waiting reason and their spoken description
   (from hover help) repeats that same reason, so a screen reader can speak the same sentence twice in a row. Waiting
   host menu commands already avoid repeating themselves. Should Farhelm leave waiting buttons as they are, or schedule
   a small follow-up to omit the duplicate spoken description whenever a waiting button's spoken name already includes
   that reason?
7. **Anything else needed after these screen-reader and keyboard access fixes:** Beyond items 1–6, does anything else in
   these changes need a fix, follow-up, or decision? In particular, although the session notification bell list, the
   sidebar notifications panel, and the Open-Source Notices window can now be reached and scrolled by keyboard, their
   actual notification message text, **New** and **Resolved** labels, sidebar failure details and advice, and
   Open-Source Notices license lines are not exposed as readable text to screen readers. Should Farhelm do nothing
   further beyond items 1–6, or schedule a follow-up to fix what was missed?

## As the user

1. I use a screen reader and type with an input method (such as Chinese or Japanese) while an SSH sign-in prompt is open
   over a live terminal on another host. My screen reader moves toward the terminal behind the prompt right as I finish
   composing a word. Even though focus returns on the next screen update, that finished word lands in the terminal
   behind the prompt—potentially disclosing part of a password or running unexpected input on another machine, with no
   way to take it back.
2. On my Mac, I open Open-Source Notices from the menu bar, scroll through the licenses with the keyboard, and want to
   close the window. I press **Cmd+W** and nothing happens. I press **Escape** and still nothing happens. If I reach for
   **Cmd+Q** next, all of Farhelm quits. I feel stuck in a secondary window that just gained keyboard scrolling but
   cannot be closed from the keyboard.
3. My session launch is refused with a long message that includes a **Settings** button. I move keyboard focus onto
   **Settings**, then press **Page Up** or **Page Down** to read the rest of the refusal until **Settings** scrolls out
   of view. If I press **Enter**—either deliberately because I know focus is still on **Settings**, or after forgetting
   where focus rested—**Settings** opens while keeping my launch draft intact. If it surprised me, one press of
   **Escape** puts me right back in the launcher with nothing lost.
4. I am editing a recipe, credential, or custom agent in Settings, editing a recipe in Add host, or looking at a refusal
   in Checkout Trash in a short window. A long error from the host—or a recipe-deletion refusal listing all the hosts
   using that recipe—appears beside the buttons and gets cut off by the message area's height limit. Because other
   Farhelm dialogs let me scroll long messages with the keyboard, I try to scroll it and nothing moves, leaving me stuck
   on the exact text that tells me what to fix.
5. I use a screen reader and press the shortcut to start a quick-launch template sequence. Farhelm begins capturing my
   typing without moving focus, yet I hear nothing—I do not know whether sequence mode armed, whether a number key had
   nothing assigned, whether **Tab** completed a name, or which templates matched. Trying to navigate away to inspect
   the sequence bar is awkward because clicks and ordinary navigation keys cancel the sequence, leaving me launching
   blind or giving up on quick launch.
6. While a session launch is in progress, I use a screen reader to move through host controls such as **Update all**,
   **Always update**, **Sign in**, or **Remove**. On each waiting button, my screen reader reads the button name with
   the waiting reason ("wait for the pending launch to finish") and then immediately reads that exact same reason a
   second time as the button's description. Hearing every waiting button repeat itself makes moving through the controls
   needlessly slow compared with waiting host menu commands, which speak the reason once.
7. My session bell tells me I have an unread notification. I open the list with my screen reader and hear the list's
   name and timestamps ("Sent 2 minutes ago"), but I cannot read the notification message itself or whether it is
   **New** or **Resolved**—and closing the list can mark unread entries as read. In the sidebar notifications panel, I
   hear titles and times but miss failure details and advice. In Open-Source Notices, I can scroll the window with
   **Page Down** and **End**, yet my screen reader hears an empty region instead of the license lines.

## Decision

1. **Input-method text reaching a terminal behind an open dialog — confident:** Schedule a follow-up to block a screen
   reader's focus request from placing keyboard focus behind an open modal dialog, menu, or confirmation question at all
   (and close the same split-second focus escape on Linux when clicking the button that opened a menu briefly lets focus
   slip behind the open menu), so composed input-method text—with or without an accompanying keypress—cannot leak into a
   terminal behind the dialog. Accepting the gap was turned down because leaking typed characters such as part of a
   password into a live terminal behind a sign-in prompt breaks a fundamental safety boundary and cannot be undone once
   sent; leaving it unaccepted without scheduling work was turned down because stopping the invalid focus move at its
   source looks small and straightforward.
   - _Limits:_ A screen reader can still browse and read text on the page behind an open dialog (though it cannot focus,
     click, or type into it), while agent approval cards that appear above a dialog remain usable. Hiding the entire
     background page from screen readers while keeping those approval cards reachable over dialogs would avoid that, so
     this limit is avoidable; it is small because reading background text is harmless (and can be helpful for reference)
     and hiding the whole background page adds noticeably higher complexity.
2. **No keyboard shortcut closes the Open-Source Notices window on a Mac — confident:** Schedule a follow-up so
   **Escape** (on both Mac and Linux) and **Cmd+W** (on Mac) close the active Open-Source Notices window without adding
   a Close Window item to the Mac menu bar or affecting any tab or session in the main window (including if the shortcut
   is held down as focus returns to the main window). Leaving it as is was turned down because a keyboard-scrollable
   window should close from the keyboard rather than leaving users to reach for **Cmd+Q** and quit all of Farhelm;
   deferring the decision for later was turned down because the desired behavior is clear and the fix is tiny and
   isolated.
   - _Limits:_ **Cmd+W** closes the Open-Source Notices window when that window is in front, whereas in the main window
     it closes a tab or asks to delete a session. This difference is necessary to normal Mac behavior—**Cmd+W** acts on
     the active window—and small, matching what Mac users expect.
3. **Pressing Enter on a focused button in the session launcher's message area after scrolling it out of view —
   confident:** Leave it as is for good: keep **Enter** and **Space** activating a focused ordinary button even when
   scrolled out of view, and keep out-of-view key blocking limited to confirmation questions. Blocking **Enter** and
   **Space** on scrolled-out-of-view ordinary buttons—or having the first press only scroll a hidden button back into
   view before a second press activates it—was turned down because scrolling does not move focus, keyboard and
   screen-reader users who knowingly left focus on a harmless button expect **Enter** to work without a silent failure
   or extra press, the only ordinary button in this area opens **Settings** while preserving the launch draft, and
   changing dialog message areas alone would create an arbitrary difference from ordinary scrolling dialogs. (Every
   risky confirmation in this area—such as sandbox creation, looser permissions, or restart setup—already blocks keys
   while its answer is out of view.)
   - _Limits:_ Someone who focuses **Settings** inside an overflowing launcher refusal, scrolls it out of view, forgets
     where focus rests, and presses **Enter** will unexpectedly open **Settings**. This limit is avoidable (a first
     press could bring a hidden button into view before activating it) and small because the sequence is unusual,
     nothing is lost, and a single **Escape** returns to the draft. If a destructive or paid ordinary button outside a
     confirmation question is ever added to such an area later, it should follow the confirmation-question rule.
4. **Message areas beside buttons cannot be scrolled by keyboard in five other dialogs — confident:** Schedule a small
   follow-up to enable keyboard scrolling for message areas beside buttons in those five dialogs and make dialog message
   areas support keyboard scrolling by default so future dialogs cannot miss it (checking the smallest supported window,
   nested scrollable lists so both the list and surrounding explanation remain reachable, and whether short fixed
   refusals like Checkout Trash need an extra **Tab** stop when they cannot overflow). Waiting until overflow is
   reported was turned down because the message area is capped at roughly a quarter of the window height, host errors
   and recipe-in-use host lists can be arbitrarily long, and making keyboard scrolling standard across dialogs costs
   less than chasing individual overflow bugs later.
   - _Limits:_ When a short error message with no buttons appears in one of these dialogs, pressing **Tab** can visit
     the message area as one extra stop while the message is shown (matching the session launcher and other dialogs).
     Showing that stop only when text actually overflows would avoid the extra stop, so this limit is avoidable; it is
     small because these areas appear only during errors and the single stop is barely noticeable.
5. **Quick-launch template sequence updates are not announced automatically as you type — confident:** Schedule a
   follow-up to announce meaningful quick-launch sequence updates without interrupting current speech—entering sequence
   mode, each queued or completed template, unbound keys, and concise or paced match changes while typing—without
   repeating the static key hint on every keystroke, while keeping the full current sequence (including distinguishing
   an unfinished editable word from an already-queued template) readable on demand. Leaving the bar readable only on
   demand was turned down because a temporary mode that captures typing without moving focus and cancels on clicks or
   unrelated keys is largely unusable for a screen-reader user without live spoken feedback. Announcing the entire
   status label on every keystroke was turned down because repeating key hints and flooding speech on every letter makes
   typing unusable.
   - _Limits:_ Exact speech delivery and timing depend on each screen reader and its settings, and fast typists may
     finish before every intermediate match is spoken because match updates are paced or combined rather than read on
     every letter (necessary: speech cannot keep up with typing, and stale intermediate matches would mislead the user).
     In addition, because no live screen reader has been tested yet, phrasing or pacing may need minor adjustment in
     real use (avoidable with live screen-reader testing, and small because pacing is easy to tune—and if match pacing
     proves fiddly, match announcements can be dropped while keeping arming, queueing, completion, and unbound-key
     announcements).
6. **Waiting buttons repeat their waiting reason in both their spoken name and spoken description — confident:**
   Schedule a small follow-up so that whenever any waiting button's spoken name already includes its hover help text,
   Farhelm omits that duplicate text from its spoken description, matching waiting host menu commands while preserving
   visual hover help, unavailable states, and any genuinely distinct spoken descriptions. Leaving the repetition as is
   was turned down because it hits many waiting controls across the app, slows down screen-reader navigation across
   them, and takes only one small change covering all waiting buttons at once. Removing the waiting reason from the
   spoken name instead was turned down because screen readers that omit descriptions by default would then hide why the
   button is unavailable.
   - _Limits:_ Moving through several different waiting buttons in succession still announces the waiting reason once
     per button; this is necessary and small because every button must stay self-explanatory regardless of which one a
     user reaches first. Screen readers that do not speak descriptions by default also would not have heard the
     repetition, though fixing the duplicate spoken text remains clean and cheap.
7. **Anything else needed after these screen-reader and keyboard access fixes — confident:** Schedule a follow-up to
   expose the actual notification message text, **New** and **Resolved** labels, sidebar failure details and advice, and
   the visible Open-Source Notices license lines to screen readers, while keeping links and buttons inside entries
   separately operable and verifying that screen readers receive the text before and after scrolling. Doing nothing
   further was turned down because making those lists keyboard-reachable and scrollable while leaving their text silent
   to screen readers leaves the work half done—especially for notifications, whose failure explanations and advice are
   why users open the list and which closing can mark as read. Handing all roughly 16,600 lines of Open-Source Notices
   to the screen reader at once was turned down to keep scrolling and screen-reader performance lightweight. No separate
   work is needed for the other minor items found alongside these changes: four menu commands (**Move to group**, group
   **Move up** and **Move down**, and **Welcome**) dropping brief spoken subtitles whose remaining help still explains
   the action, minor punctuation before "unavailable" on multi-sentence Linux waiting reasons, or a manual live
   screen-reader test pass.
   - _Limits:_
     - In Open-Source Notices, exposing only the currently visible lines means a screen-reader user pages through and
       reads in turns rather than reading all roughly 16,600 lines in one flat sweep; this limit is avoidable (at the
       cost of handing all 16,600 lines to the screen reader at once) and small because the window is rarely opened and
       the same text can be printed from the command line.
     - Closing a notification list still marks its displayed entries as read even if you did not read every one; this is
       established behavior affecting all users (avoidable only through a separate decision about read marks, and small
       in this scope).
     - The four menu commands keep slightly shorter spoken explanations without their brief subtitles, and
       multi-sentence waiting reasons on Linux keep slightly awkward punctuation before "unavailable"; both are
       avoidable with minor wording tweaks and small because the remaining spoken text stays clear.
     - None of these spoken outputs have been heard through a real screen reader yet, so live use may surface
       presentation quirks (avoidable with manual screen-reader testing, and small given existing checks of what Farhelm
       sends to screen readers).

## Why

1. **Blocking screen-reader focus requests behind open dialogs (Q1):** Dialog input isolation is a security boundary:
   typed characters such as part of an SSH password sent into a live terminal behind a modal cannot be recalled. Today,
   `vendor/gpui/src/window.rs` (`handle_a11y_action`) unconditionally honors `accesskit::Action::Focus` via
   `Window::focus`, forcing `crates/gui/farhelm-gui/src/focus.rs` (`settle_home` / `undo_stray_focus`) to pull focus
   back on the next frame while `crates/gui/farhelm-gui/src/actions.rs` (`intercept`) swallows `KeyDownEvent`s. The
   terminal's text-input handler commits IME text without passing through that keypress check, leaving both keyless
   commits and IME-intercepted keypresses open (`R-XBPQ5` marks the latter as an unaccepted known gap). Farhelm already
   patches `handle_a11y_action` in `vendor/patches/gpui/accessibility-press` to refuse `Action::Click` on occluded
   controls; adding a window-level check before `Action::Focus` consulting `layers::focus_allowed_on` (plus guarding the
   Linux menu-opener click in `focus::track`) fixes both IME paths at the root with a small patch and avoids asking the
   maintainer to widen an accepted security gap. Hiding the entire occluded page from assistive technology while keeping
   approval cards reachable over dialogs would be a much larger toolkit change for little added benefit.
2. **Closing Open-Source Notices with Escape and Cmd+W (Q2):** A secondary window that opens and scrolls from the
   keyboard should close from the keyboard, especially when a Mac user's next reflex (**Cmd+Q**) quits all of Farhelm.
   `R-W8J6F` omits a Close Window item from the Mac application menu (`crates/gui/farhelm-gui/src/desktop/menu.rs`)
   specifically so **Cmd+W** stays available for tabs and sessions in the main window. That rationale does not apply
   inside Open-Source Notices (`crates/gui/farhelm-gui/src/desktop/licenses.rs`), where `NoticesView` already has its
   own root view and key context separate from `MainView`. Binding a window-local close action for **Escape** (Mac and
   Linux) and **Cmd+W** (Mac) keeps `R-W8J6F` untouched and cannot reach any session in the main window, with tests
   covering reopening, raising an existing window, and holding the shortcut as focus returns to the main window.
3. **Keeping Enter and Space working on scrolled-out-of-view non-question buttons (Q3):** Scrolling through a refusal
   explanation does not move keyboard focus, and keyboard or screen-reader users who deliberately left focus on a button
   expect **Enter** to activate it rather than fail silently or require a second press. Every consequential confirmation
   in the launcher's message area (sandbox creation, YOLO, restart/hook setup) already runs through
   `crates/gui/farhelm-gui/src/prompt.rs`, which blocks **Enter** and **Space** while its focused answer is scrolled out
   of view. The only ordinary button in `DialogFrame::notices` there (`crates/gui/farhelm-gui/src/launcher/view.rs`)
   opens **Settings** while preserving the launch draft, trivially undone with **Escape**. Extending frame-by-frame
   visibility tracking (`ActionFrame<bool>` / `note_in_view`) to generic buttons in `DialogFrame::notices` alone would
   create an arbitrary difference from ordinary scrolling dialogs, and extending it everywhere adds state and an extra
   press across scrolling dialogs for no real protection.
4. **Keyboard scrolling for message areas beside buttons in five other dialogs (Q4):** `CONTRACT/keyboard-focus.md`
   (`R-W4PPP`) already requires scrolling regions to work from the keyboard, and the maintainer's 2026-12-24 ruling was
   to fix all such cases. `DialogFrame::notices` caps message areas at roughly 24% of window height (about 134 px in the
   smallest window), and the Settings editors for recipes, credentials, and custom agents (`settings/recipes/editor.rs`,
   `settings/credentials/editor.rs`, `settings/custom_agents/`) plus Add host's recipe editor (`hosts/add.rs`) display
   unbounded helm errors and `Problem::InUse` host lists—where an inner scrollable host list does not guarantee the
   surrounding explanation above it stays reachable. All five dialogs flow through just three or four call sites
   (`settings.rs`, `hosts/add.rs`, `trash/dialog.rs`), and `DialogFrame::notices_stop` already exists;
   requiring/enabling keyboard scrolling by default on `DialogFrame::notices` (while verifying nested lists and whether
   Checkout Trash's short fixed refusals warrant a stop) fixes all five and prevents future dialogs from forgetting for
   ~40–60 lines.
5. **Polite live announcements for the quick-launch sequence pill (Q5):** `SequencePill`
   (`crates/gui/farhelm-gui/src/components/sequence_pill.rs`) never takes focus (`R-CST41`), and `templates/armed.rs`
   captures keys and cancels on clicks or stray keys—so making the pill readable only on navigation leaves screen-reader
   users blind when arming a sequence or typing into it, and was missed only because two plans each assumed the other
   covered live announcements. Farhelm already has polite live-announcement support on both platforms
   (`host_text::announced(..., Live::Polite)`). Emitting concise, separate polite announcements for arming,
   queued/completed templates, unbound keys, and coalesced/paced match changes—while keeping the full readable label
   (with key hints and a clear distinction between an editable prefix and a queued entry) on the pill—avoids keystroke
   chatter at low cost.
6. **Deduplicating waiting-button spoken descriptions (Q6):** Waiting buttons across at least eight sites
   (`session_list/attention.rs`, `hosts.rs`, `hosts/update.rs`, `hosts/refusal.rs`, `sign_in.rs`, `prompt.rs`) build
   their accessible name via `unavailable_name` / `waiting_for_launch` and pass the same waiting reason as hover help,
   while `crates/gui/farhelm-gui/src/components/button.rs` (`Button::render`) unconditionally passes `describe = true`
   to `with_hover_help`. Keeping the reason in the spoken name is necessary because some screen readers omit
   descriptions by default, and waiting host menu commands (`R-95RYK`, `#6654`) already suppress the duplicate spoken
   description while keeping the visual tooltip. Adding one comparison in `Button::render` (omitting `aria_description`
   when `accessible_name` already contains the hover help text, while keeping distinct descriptions like `Update <host>`
   or `Resume conversation`) fixes every current and future waiting button in one place.
7. **Exposing notification text, New/Resolved labels, sidebar details, and Open-Source Notices lines to screen readers
   (Q7):** In GPUI (`vendor/gpui/src/elements/text.rs`, `window/a11y.rs`), plain strings and `host_text::element`
   without an `ElementId` and accessibility role produce no accessibility node at all. Inspection of `notices_bell.rs`
   (lines 807, 815), `rail_notices.rs`, and `desktop/licenses.rs` confirmed that PRs `#6657` and `#6658` exposed named
   scrollable containers and verified painted text movement, but left ordinary notification bodies, text around links,
   **New** and **Resolved** labels, sidebar failure details and advice, and individual license lines invisible to screen
   readers—violating `R-R6TZG` on the very lists that exist to communicate failures and status. Farhelm already has
   accessible text elements (such as `HostSentence` and labelled `Role::Label` elements) used by sidebar titles, so
   exposing these contents in reading order while keeping links and buttons separately operable—and exposing only the
   currently drawn rows of Open-Source Notices' ~16,600-line virtualized list, with accessibility-tree tests before and
   after scrolling—closes a real functional gap at modest cost. The remaining report notes (four slightly shorter menu
   descriptions, Linux's `., unavailable` punctuation, items already in `TODO.md` or the review queue, and no manual
   live screen-reader test) do not warrant separate follow-ups. Note also that the draft release notes for the dialog
   fix and quick-launch status mention the gaps in Q1 and Q5 and should be updated when those follow-ups land.

## Where the members differed

- **Q1 (unanimous and confident from round 1, Option B):** All three members agreed without debate to block
  screen-reader focus from moving behind an open modal dialog at the toolkit/focus boundary rather than accepting the
  IME gap. Member B noted that source evidence showed IME text reaching a terminal rather than activating an ordinary
  button, and Member C also noted guarding the matching Linux menu-opener click in `focus::track`. The best argument
  against Option B is that the single-frame timing overlap between a stray screen-reader focus move and an IME commit is
  rare enough that accepting the gap would avoid touching vendored GPUI code if the hook proved trickier than expected.
- **Q2 (unanimous and confident from round 1, Option C):** All three members agreed without debate to bind **Escape**
  and Mac **Cmd+W** locally on the Open-Source Notices window without changing the Mac menu bar. Member C noted
  **Escape** should also close the window on Linux for consistency with other info dialogs, and Member B highlighted
  testing reopening, raising an existing window, and holding the shortcut through the return to the main window. The
  best argument against Option C is that Open-Source Notices is opened rarely and already has a working mouse close
  button.
- **Q3 (unanimous and confident after round 2, Option A):** In round 1, all three members chose Option A (keep **Enter**
  and **Space** working on focused ordinary buttons after scrolling), with A and C confident and B unsure because a
  first press could alternatively reveal a hidden button before activating it. In round 2, B moved to confident on
  Option A after agreeing with C that applying reveal-on-first-press only to dialog message areas creates an unexplained
  inconsistency with ordinary scrolling dialog bodies, while extending it everywhere costs more than a reversible detour
  to **Settings** warrants. The best argument against Option A is that someone who forgets focus rests on a
  scrolled-away button can unexpectedly open **Settings** when pressing **Enter**.
- **Q4 (unanimous and confident from round 1, Option B):** All three members agreed without debate to enable keyboard
  scrolling for the five dialogs' message areas. Members A and C preferred making keyboard scrolling standard/default on
  `DialogFrame::notices` rather than running a separate overflow study first, while Member B recommended checking all
  five dialogs (including nested scrollable host lists and Checkout Trash's short fixed refusals) so areas that cannot
  overflow do not gain an unnecessary Tab stop. The best argument against Option B is that overflow has not been
  reported in those five dialogs yet and enabling scroll stops unconditionally adds one extra Tab stop while a short
  buttonless error message is shown.
- **Q5 (unanimous and confident from round 1, Option B):** All three members agreed without debate to politely announce
  meaningful quick-launch sequence updates without repeating the static key hint on every keystroke. Members A and B
  emphasized pacing/coalescing match announcements during fast typing (with A suggesting dropping match announcements if
  pacing proves fiddly), and Member B also noted distinguishing an unfinished editable word from an already-queued
  entry. The best argument against Option B is that without live screen-reader testing, automatic announcements risk
  feeling chatty or awkwardly paced while typing a template name.
- **Q6 (unanimous and confident from round 1, Option B):** All three members agreed without debate to deduplicate
  waiting-button spoken descriptions once in the shared `Button` component while preserving visual hover help and
  distinct descriptions. The best argument against Option B is that the repeated reason is merely verbose rather than
  wrong, and screen readers that skip descriptions by default never hear it.
- **Q7 (unanimous and confident after round 2, Option B):** In round 1, Members A and C chose Option A (confident:
  nothing else needed beyond Q1–Q6), while Member B chose Option B (confident) after discovering that `notices_bell.rs`,
  `rail_notices.rs`, and `desktop/licenses.rs` render notification bodies, **New**/**Resolved** labels, sidebar failure
  details, and Open-Source Notices license lines using unnamed drawing elements that GPUI omits from the accessibility
  tree. After the chair verified those code facts for round 2, Members A and C inspected the files themselves and both
  moved to Option B (confident), with Member A noting that plain advice lines in `rail_notices.rs` are silent too. All
  three agreed that the four slightly shorter menu descriptions, Linux's `., unavailable` punctuation, and a manual
  screen-reader pass do not warrant follow-up work. The best argument against including Open-Source Notices alongside
  notifications in Option B is that Open-Source Notices is rarely opened and its text can be printed from the command
  line, so if exposing its virtualized rows proves awkward, the notification lists alone are what matter most.

## Members' answers

### Q1: A, first answer

#### As the user

I use a screen reader and type Chinese. An SSH password question is open. My screen reader wanders onto the terminal
behind it, and in the same split second I finish a word. The word goes to the terminal. I would almost never hit this,
because focus is back within one screen update. If the app had stalled, or I were typing fast, I could. I wouldn't know
why it happened, and part of a password in an agent's terminal can't be taken back.

#### Decision

While a dialog, menu or question is open, Farhelm should refuse a screen reader's request to move the keyboard behind
it. The keyboard then never leaves the dialog, whichever way I type.

#### Why

Today Farhelm lets the keyboard go behind the dialog and then pulls it back. Refusing fixes the cause.

It looks small. A screen reader's focus request arrives at one place in Farhelm's own copy of the interface toolkit.
Farhelm already refuses screen reader presses on covered controls there, and it already has the check for where focus
may be. The work is a hook, a test and the patch bookkeeping. The plan avoided a toolkit change for hiding the whole
page, which is a bigger job.

It also avoids asking the maintainer to accept typed text leaking past a sign-in question. This isn't urgent.

#### What the user would still run into

None from this gap. The page behind a dialog can still be read out, which is harmless.

#### Doubts

The case is extremely rare, so accepting it would be defensible if the hook proves harder than it looks. I read the code
and ran nothing.

Option: B Confidence: confident Limits: none

### Q1: B, first answer

#### As the user

I'm signing in to one host while a terminal on another host is open behind the question. I use a screen reader and an
input method. I'd be alarmed to discover that part of my answer had gone to the other host. I might never notice where
it went.

#### Decision

Schedule a fix that prevents a screen reader from moving keyboard focus behind an open dialog, menu or confirmation
question. Protect composed text whether or not a keypress accompanies it.

#### Why

The timing is narrow, but the consequence could be disclosing a secret to another machine. Restoring focus afterwards
cannot take the text back.

The toolkit accepts accessibility focus requests directly. Farhelm repairs the move after drawing a frame or
intercepting a key. The terminal's separate text-input handler can send committed text to the session without that key
check.

I found evidence for text reaching a terminal, but not for an input-method text commit itself pressing an ordinary
button.

The existing rule accepts commits without a keypress and leaves intercepted keypresses unaccepted. I'd close both gaps
together. Checking the destination before moving focus addresses their common cause and avoids swallowing ordinary
typing during recovery.

#### What the user would still run into

The screen reader could still read the page behind the dialog. That is useful for reference and needn't move keyboard
focus. Approval cards displayed above the dialog should remain usable.

#### Doubts

The source establishes the input path, but not how frequently a real screen reader and input method encounter that
timing.

Option: B Confidence: confident Limits: none

### Q1: C, first answer

#### As the user

I use a screen reader and type with an input method (such as Chinese, Japanese, or accented compose keys). An SSH
sign-in prompt or modal dialog is open over a live terminal. If my screen reader tries to move focus onto that terminal
or a button behind the dialog while I am typing a password or reply, I expect nothing behind the dialog to receive a
single character. Having typed text leak into a live terminal behind a password prompt breaks a basic safety boundary,
even if the window for it is brief.

#### Decision

Plan a follow-up to close the root cause so a screen reader's focus request cannot place focus behind an open modal
dialog, menu, or question at all, and prevent the same brief escape when clicking a menu's own button on Linux.

#### Why

Dialog input isolation is a security boundary: typed passwords or commands must never leak into a live terminal behind a
modal, and rarity does not excuse a boundary gap. Today, the toolkit's `handle_a11y_action` unconditionally honors
`accesskit::Action::Focus` and calls `Window::focus`, forcing Farhelm to undo the move a frame later in `settle_home`
and swallow `KeyDownEvent`s in `actions::intercept`—which IME commits bypass. Yet Farhelm already patches
`handle_a11y_action` in `vendor/patches/gpui/accessibility-press` to block `Action::Click` on occluded controls. Adding
a small window-level check before `Action::Focus` (consulting `layers::focus_allowed_on`, which already allows approval
cards and open menu chains) and guarding the Linux opener press in `focus::track` closes both the key-intercepted and
keyless IME leaks at the source with very little complexity.

#### What the user would still run into

A screen reader can still browse and read text on the page behind an open dialog (though it cannot focus, click, or type
into it). Hiding background content from assistive technology altogether while keeping approval cards reachable over
dialogs would avoid that, at noticeably higher complexity; merely reading background text is harmless and unlikely to
bother users.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

On my Mac I open Open-Source Notices, look, and want it gone. I press Cmd+W, as in every Mac app, and nothing happens.
Escape does nothing either. Then I press Cmd+Q, and all of Farhelm closes. I rarely open this window, but I would be
annoyed, and quitting the whole app by accident is worse than the original problem.

#### Decision

Escape and Cmd+W close the Open-Source Notices window when it is in front. They never touch a session in the main
window.

#### Why

Farhelm is for people who work from the keyboard, and a window that opens ready for the keyboard should close from it.
Cmd+W is kept for sessions and tabs because they live in the main window. This window has neither, so that reason
doesn't apply.

The change is small. The window has its own root and no other controls, so it can handle both keys itself. The Mac menu
can stay without a Close Window item. One test should show that neither key reaches a session.

Leaving it in the queue only means deciding the same small thing again later.

#### What the user would still run into

Cmd+W closes this window but closes a tab or asks to delete a session in the main window. That is what a Mac user
expects, since it always acts on the window in front.

#### Doubts

None. The missing keys were read from the code, not tried on a Mac.

Option: C Confidence: confident Limits: none

### Q2: B, first answer

#### As the user

I open Open-Source Notices from the Mac menu, page through the licenses and press Cmd+W to get back to work. Nothing
happens. Escape doesn't work either. I can switch windows, but I still have an unwanted window open. Quitting Farhelm to
close it would be disproportionate.

#### Decision

Make Escape and Cmd+W close the active Open-Source Notices window. Leave the main window and its sessions alone.

#### Why

A window that opens and scrolls from the keyboard should also close from the keyboard. The fact that people seldom open
it reduces the priority, but the fix looks small.

The missing Close Window menu item deliberately protects the main window's session and tab shortcuts. That rationale
doesn't apply inside the separate notices window. It has its own root view and handles its own scrolling, so it can
handle closing locally without changing the application menu.

Cover reopening the window, bringing an existing one forward, and holding the close shortcut through the return to the
main window. One press must never close the notices and then act on a session.

#### What the user would still run into

Cmd+W would have different effects depending on the active window. That's already how it works for different tabs in the
main window, and closing the thing currently in front is exactly what I'd expect.

#### Doubts

The current behavior follows from the bindings and window handlers. I haven't observed it on a Mac.

Option: C Confidence: confident Limits: none

### Q2: C, first answer

#### As the user

I am on a Mac and open Open-Source Notices from the menu bar. I scroll through the notices using the keyboard, then try
to close the window. I press Cmd+W—nothing happens. I press Escape—still nothing. Reaching for the next shortcut I might
try, Cmd+Q, quits all of Farhelm. As a keyboard user, I feel trapped in a secondary window that just gained keyboard
scrolling but has no keyboard way to leave.

#### Decision

Plan a follow-up so Escape (on both Mac and Linux) and Cmd+W (on Mac) close the Open-Source Notices window when it is
active, without touching the Mac menu bar or any session in the main window.

#### Why

Farhelm is built for keyboard power users, and getting stuck in a secondary window—where the next instinctive shortcut
(Cmd+Q) quits the whole app—is a sharp rough edge, especially right after making that window keyboard-scrollable. On
Linux too, Escape closes other info dialogs like Keyboard Shortcuts, so closing Open-Source Notices with Escape fits
naturally. The fix is tiny and isolated: `NoticesView` already has its own root view and key context
(`desktop/licenses.rs`), separate from `MainView`. Binding a window-local close action for Escape and Mac Cmd+W in a
notices key context inside `actions.rs` leaves `R-W8J6F` (no Mac Close Window menu item) intact and cannot reach any
session in the main window. Scheduling it directly avoids another round of queue triage for an already-analyzed ~40-line
fix.

#### What the user would still run into

None.

#### Doubts

None.

Option: C Confidence: confident Limits: none

### Q3: A, first answer

#### As the user

My launch is refused, and focus is on the Settings button beside the reason. I page through the messages until the
button is out of view, then press Enter. Settings opens. I might be surprised for a second, but I put focus there
myself, my launch form is still there, and I just close Settings.

#### Decision

Leave it. Enter keeps working on the button that has focus, even when I have scrolled it out of view.

#### Why

Nothing is lost or approved. I checked what the launcher's message area can hold. Its only ordinary button is the one
that opens Settings. The questions there (YOLO, paid sandbox, restart setup) already ignore Enter and Space while their
answer is out of view, and those are the presses that matter.

Blocking ordinary buttons would make things worse. Enter would do nothing and give no reason, which is a silent failure.
Keyboard users normally expect the focused button to respond after scrolling. It would also add a rule to every
scrolling dialog for no real gain.

#### What the user would still run into

Enter can open Settings while its button is out of view. Nothing fundamental requires this. A typical user would rarely
meet it and would lose nothing. Removing it would take a rule for every scrolling dialog, or scrolling the button into
view on the first press.

#### Doubts

If a button that deletes or spends something is ever added to such an area outside a question, it should follow the
question rule.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

My launch was refused and focus is on the Settings button beside the reason. I page through the messages until the
button is out of view, then press Enter. Settings opens. At worst I had forgotten where I was. I close Settings and my
launch form is still there.

#### Decision

Leave it. Enter and Space keep working on the ordinary button that has focus, even after I have scrolled it out of view.

#### Why

I put focus on that button myself, and paging through text doesn't change that. The only ordinary button that can appear
in this area opens Settings and keeps the draft. The questions there, which can spend money or loosen permissions,
already refuse a key while their answer is out of view.

A rule for all buttons would cost a second press for people who know exactly where they are, screen reader users among
them, to prevent a detour that loses nothing.

#### What the user would still run into

Enter can open Settings while its button is out of view. Nothing fundamental requires this. It takes a long message, a
button in it, scrolling away and forgetting, so a typical user would rarely meet it and would lose nothing. Removing it
would take a visibility check on ordinary buttons in every scrolling dialog.

#### Doubts

If an ordinary button that deletes, spends or approves something is ever added to such an area, it should follow the
question rule.

#### What changed

Nothing. Member B's alternative, where the first press only brings the button back into view, is the best version of
blocking, because it isn't silent. It still adds a step and a rule for no real protection here. Member B also wouldn't
pay for it, so I remain confident.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I focus Settings after a failed launch, then page back to read the error. I might press Enter because I remember exactly
which button I left focused. I might equally have forgotten and be surprised when Settings opens.

The surprise costs me a detour, but I can close Settings and continue with my draft.

#### Decision

Keep Enter and Space working on the focused ordinary button after scrolling. Keep the stronger protection for
confirmation answers.

#### Why

Scrolling through an explanation doesn't ordinarily change which control I'm operating. Someone using a screen reader
may know exactly which button has focus even when a sighted user can't see it.

I checked what the launcher puts in this area. Its refusal can offer a Settings button that explicitly preserves the
draft. Its consequential questions already use the separate protection that brings an unseen answer back into view
before accepting it.

Extending that protection to every ordinary button would introduce a second press for people who deliberately retained
focus. I'd reserve that inconvenience for actions where an unintended press matters.

#### What the user would still run into

Someone who forgets where focus rests can open Settings unexpectedly. The first press could instead reveal the button
and require another press, using the existing visibility checks. I wouldn't pay that cost here. It takes a refusal with
a remedy button, enough content to scroll it away, and a subsequent press without remembering the target. Recovery is
straightforward.

#### Doubts

A reasonable alternative is to make the first press always reveal an entirely hidden button. I'd reconsider if these
areas gain ordinary buttons that change or discard work immediately.

Option: A Confidence: unsure Limits: small

### Q3: B, final answer

#### As the user

I focus Settings after a failed launch, then page back to read the explanation. I press Enter because I've decided to
change the setting. I'd expect Settings to open, especially if I'm using a screen reader and still know which button has
focus.

If I'd forgotten where focus was, I'd be briefly surprised. Escape takes me back to my draft.

#### Decision

Keep Enter and Space working on focused ordinary buttons after scrolling. Retain the stronger protection for
confirmation answers.

#### Why

Scrolling through an explanation doesn't change which control I chose. The launcher’s only ordinary button in this area
opens Settings and preserves the draft. Its questions about launching, creating a sandbox and configuring restart
already protect against activating unseen answers.

Making the first press reveal Settings would introduce an extra step that depends on window size and scroll position.
Applying that behavior consistently would also change how ordinary buttons work throughout scrolling dialogs.

#### What the user would still run into

Someone who forgets where focus rests can open Settings unexpectedly. Preventing that would require revealing the hidden
button on the first press. The situation requires a sufficiently long refusal with a Settings button, scrolling away
from that focused button, then pressing Enter or Space without remembering the target. Recovery is straightforward.

#### Doubts

None for the actions currently offered.

#### What changed

C's point about consistency settled my reservation. A first press that reveals a button is defensible, but applying it
only to message areas creates an unexplained difference from ordinary dialog bodies. Extending it everywhere costs more
than this reversible surprise warrants.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I am in the session launcher after a failed launch whose refusal message includes a Settings button. If I focus that
Settings button, scroll it out of view with Page Up or Page Down to read the rest of the error, and then press Enter,
Settings opens while keeping my launcher draft intact. Pressing Escape puts me right back in the launcher with nothing
lost.

#### Decision

Leave it as is for good.

#### Why

Every risky or irreversible confirmation in the launcher's messages area (sandbox creation, YOLO, hook setup) already
runs through `Prompt`, which blocks Enter and Space when the focused answer is scrolled out of view. The only
non-question button that appears there is the refusal's Settings button, which is completely reversible and preserves
the launcher draft. Other scrolling dialog bodies throughout Farhelm—and desktop apps and browsers in general—already
allow Enter to activate a focused non-question button even if scrolled out of view. Adding frame-by-frame visibility
tracking (`ActionFrame<bool>` / `note_in_view`) to generic buttons in `DialogFrame::notices` would add state and
complexity to guard an unlikely sequence with zero harm, or create an arbitrary inconsistency between dialog notices and
dialog bodies.

#### What the user would still run into

If a user focuses the Settings button inside an overflowing launcher refusal, scrolls it out of view, and presses Enter,
Settings still opens rather than scrolling the button back into view. Adding out-of-view key blocking to non-question
buttons in scrolling areas would remove this, but hitting it requires an unusual sequence and the consequence is
trivially undone with Escape.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

My launch fails with a long refusal that includes a Settings button. I Tab onto Settings, then use Page Up or Page Down
to read the rest of the message while Settings scrolls out of view. If I press Enter, Settings opens while keeping my
launcher draft intact; one Escape brings me right back.

#### Decision

Leave it as is for good: keep Enter and Space activating a focused ordinary button even when scrolled out of view, and
keep out-of-view key blocking reserved for confirmation questions.

#### Why

Every consequential confirmation in the launcher's message area (sandbox creation, YOLO, hook setup) already runs
through `Prompt`, which blocks Enter and Space when its focused answer is out of view. The only ordinary button there is
the refusal's Settings button, which is completely reversible and preserves the draft. As Members A and B noted,
scrolling does not move focus, and keyboard or screen-reader users who intentionally left focus on a harmless button
expect Enter to work—blocking it forces a second press or looks like a silent failure. Extending visibility tracking
(`ActionFrame<bool>` / `note_in_view`) to non-question buttons in `DialogFrame::notices` or across all scrolling dialogs
adds state and inconsistency for an unlikely sequence with no real harm.

#### What the user would still run into

Someone who forgets focus is on the scrolled-away Settings button and presses Enter will unexpectedly open Settings.
Having the first press reveal an off-screen button before activating it would avoid that surprise, but the sequence is
unusual and trivially undone with Escape.

#### Doubts

If a non-question button that deletes, spends, or discards work is ever added to a scrolling notice area, it should use
the confirmation-question guard.

#### What changed

Nothing changed my mind; I remain on Option A and confident. Member B's hesitation—that a first press could reveal a
hidden button—is outweighed by the downsides Member B and Member A themselves noted: breaking normal keyboard
expectations on harmless focused buttons and adding complexity across scrolling dialogs when recovery is a single
Escape.

Option: A Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I save a recipe or credential in a small window and get a long error from the host. The end is cut off, and no key
scrolls it. With a mouse I could read it. I'd be stuck on exactly the text that tells me what to fix. This won't happen
often, but I would expect it to work, because the same kind of message in the launcher scrolls.

#### Decision

Make message areas beside a dialog's buttons scroll from the keyboard everywhere, as a standard part of the dialog. No
separate study of which messages can overflow is needed.

#### Why

The written rule already says every scrolling area works from the keyboard, and the maintainer chose to fix all such
cases. The area may take only about a quarter of the window's height. In the smallest window that is roughly 134 pixels,
and it can show errors sent by the host, whose length Farhelm doesn't control. So overflow is plausible even if nobody
has reported it.

The behavior already exists in the shared dialog and is switched on dialog by dialog. The five places go through only
four calls. Asking for the area's name wherever a dialog adds messages would fix all of them and stop the next dialog
from forgetting. That costs less than an audit. The stop only appears when the area holds no button.

#### What the user would still run into

One extra Tab stop while such a message is showing, even a short one. This is how the launcher already works, and it is
hardly noticeable.

#### Doubts

None. I didn't reproduce an overflow.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I try to delete a recipe, and Farhelm explains that hosts still use it. I'm working in a short window and need to find
out which hosts and what to do next. If I can scroll the list but can't get back to the explanation above it, I'm stuck
even though the dialog otherwise works from the keyboard.

#### Decision

Check all five dialogs and make every message area that can overflow scrollable from the keyboard. Apply the same rule
to future dialogs.

#### Why

There's a concrete reason to investigate now. The shared dialog frame caps these messages at 24% of the available
height. Recipe deletion can produce an explanation and a list of hosts. The list has its own keyboard scrolling, which
doesn't establish that the surrounding explanation remains reachable. Other editors display failure text supplied by the
helm.

Checkout Trash looks less concerning because its two refusal messages are short and fixed. That's a reason to check
before adding another stop there.

The shared dialog frame already supports keyboard scrolling from an enclosed control or a separately named stop. Reusing
that behavior is inexpensive. Check the smallest supported window, long failures, nested lists and the transition from a
message to a confirmation.

#### What the user would still run into

A separate keyboard stop may be needed for a message with no controls. Avoid adding unnecessary stops for areas that
cannot overflow. Keep the inner list and its surrounding message independently reachable when both scroll.

#### Doubts

I could establish the height cap and variable content from source. I couldn't establish which combinations actually
overflow at supported window sizes. That's what the follow-up should settle.

Option: B Confidence: confident Limits: none

### Q4: C, first answer

#### As the user

I am editing a recipe, credential, or custom agent in Settings, editing a recipe in Add host, or looking at a refusal in
Trash. An error appears beside the buttons—for instance, a long error from the helm, or a recipe-deletion refusal
listing all the hosts using that recipe—and gets cut off by the message area's height limit. Because other Farhelm
dialogs let me scroll long messages with the keyboard, I try to Tab to it or press Page Down, and nothing moves.

#### Decision

Plan a small follow-up to enable keyboard scrolling in those five dialogs' message areas, and make the shared dialog
message area enable keyboard scrolling by default so future dialogs cannot miss it.

#### Why

Checking the five dialogs shows this is not purely hypothetical: Settings' recipe, credential, and custom-agent editors
display arbitrary-length helm errors—and recipe deletion displays a list of every host using the recipe
(`Problem::InUse`)—inside bounded, scrolling `DialogFrame::notices` regions. Add host's recipe editor puts both those
errors and its inline Delete confirmation inside `notices`, where omitting `notices_stop` prevents Page Up/Page Down
from scrolling from its buttons. Moreover, all five dialogs reduce to just three call sites (`settings.rs`,
`hosts/add.rs`, `trash/dialog.rs`), while every other `DialogFrame::notices` caller in the codebase already opts in.
Requiring the scroll-stop label directly on `DialogFrame::notices` fixes the pattern permanently for ~40–60 lines
instead of waiting for individual overflow bugs.

#### What the user would still run into

When a short error message with no buttons is shown in one of these dialogs, Tab will visit it as a scroll stop while
the message is up (matching the launcher, prompt, and host settings dialogs). Making stops appear only when text
actually overflows would avoid that extra Tab stop, though users only see these areas during errors and are unlikely to
be bothered.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

I use a screen reader and press the quick-launch shortcut. Farhelm now takes my typing, but I hear nothing. I don't know
that it started, whether "web" matched a template, or that a number key has nothing assigned. I can look for the status,
but I'd have to leave what I'm doing to find it, and a click or an unrelated key cancels the sequence. I'd launch blind
or give up on the feature.

#### Decision

Announce the useful moments politely: that the sequence started and which keys it takes, each template added, and a key
with nothing assigned. While I type a name, announce the matches only after a short pause. Don't repeat the key hints.

#### Why

A status that lasts a few seconds is of little use if it must be searched for. The maintainer chose to have screen
readers told about warnings and status messages. This one was missed because each of two plans assumed the other covered
it.

The maintainer also called screen reader work best effort, to be done when it is cheap. Farhelm already has a shared way
to announce text. The care needed is in announcing short phrases, not the whole status on every key.

#### What the user would still run into

- Exactly what is spoken, and when, depends on the screen reader and its settings. Farhelm can't control that.
- Matches are heard after a pause, not on each key. That is deliberate, because speech can't keep up with typing.

#### Doubts

Nobody has heard this with a real screen reader, so the pacing is a guess. If the pause proves fiddly, drop the match
announcements and keep the rest.

Option: B Confidence: confident Limits: necessary

### Q5: B, first answer

#### As the user

I start a quick launch, type part of a template name and press Tab. Did it complete the name? Are there two matches? Did
my number key queue the template I expected?

I want those answers before pressing Enter, especially outside the launcher, where Enter can start the session
immediately. I don't want the keyboard instructions repeated after every letter.

#### Decision

Announce entry into sequence mode, meaningful changes to matches, completed or queued names and unbound keys. Keep
announcements brief and polite, with the full sequence and instructions available to read on demand.

#### Why

The sequence takes over typing without moving focus. Tab can silently do nothing, and a queued word is no longer
editable with Backspace. Navigating away to investigate is particularly awkward because several ordinary actions cancel
the sequence.

The current accessible name also uses the same wording for an unfinished word and a queued word when neither has
candidates. Simply announcing that name on every change could miss the distinction that matters while repeating
everything else.

Use a short separate announcement for changes, distinguish typing from queueing, and combine rapid typing updates so
only current matches are described. Farhelm already has support for polite announcements on both platforms.

#### What the user would still run into

A fast typist may finish before the screen reader speaks every intermediate match. That's intentional. Speech takes
time, and stale matches would be misleading. The full current state should remain available, including which word is
still editable.

Screen-reader settings ultimately determine delivery and timing.

#### Doubts

The precise pacing is uncertain. The distinction between an editable word and a queued entry is worth conveying
regardless of pacing.

Option: B Confidence: confident Limits: necessary

### Q5: C, first answer

#### As the user

I use a screen reader and press the shortcut to start a quick-launch template sequence. Nothing is announced, so I do
not even know the sequence is armed. As I type a template name, press a number key, or hit Tab to complete, I hear
nothing about what matched or got queued. Worse, clicking or pressing ordinary navigation keys cancels the sequence, so
having to manually hunt down a status element in the window tree to find out what I queued defeats the speed and purpose
of quick launch.

#### Decision

Plan a follow-up to politely announce quick-launch sequence updates as the user arms a sequence, queues templates,
completes a name, or narrows matches, using concise phrasing that does not repeat the static key hint on every
keystroke.

#### Why

Because `SequencePill` never takes focus (`R-CST41`) and `templates/armed.rs` captures keys and cancels on clicks or
stray keys, a passive readable-only status node is awkward in practice for someone who cannot see the amber pill pop
up—and an accidental prefix press silently swallows typing with no spoken cue. Farhelm already has the polite
live-announcement helper (`host_text::announced(..., Live::Polite)`) used across banners, dictation, and connection
screens. Keeping the full readable name on the pill (including the key hint) while emitting concise polite announcements
for arming, queued chips, completions, and match changes avoids keystroke chatter and is a small, localized change.

#### What the user would still run into

Exact speech pacing during fast typing depends on how each screen reader queues rapid polite updates (fundamental to
assistive technology), and because no live screen reader has been tested yet, phrasing or slight pacing adjustments may
be needed once tried in real use.

#### Doubts

Without testing against VoiceOver and Orca, the exact balance between announcing every typed character versus announcing
completions, queued items, and match-list changes will need care so typing a template name feels helpful rather than
chatty.

Option: B Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

With a screen reader, I land on Update all while a session is launching. I hear "Update all: wait for the pending launch
to finish", and then "Wait for the pending launch to finish" again. I understand it, but the repetition is tiresome, and
I'd hear it every time I pass such a button.

#### Decision

Say the reason once. When a button's spoken name already includes its hover help, leave that text out of the
description.

#### Why

It harms nobody, so it matters little. But it is a very small fix, and waiting menu commands already behave this way, so
the same reason shouldn't be read once in a menu and twice on a button.

The fix belongs in the shared button, not in Sign in and Update all separately. The same naming is used for Always
update, the update buttons on each host, Remove, and unavailable answers in questions. One comparison in the button
covers them all, and any added later. It should drop the description only when the name really contains the help, so
that buttons with different help lose nothing. The hover help on screen stays as it is.

#### What the user would still run into

None.

#### Doubts

Some screen readers may not read descriptions by default, so some people never hear the repeat. That lowers the value,
but the fix is still cheap enough.

Option: B Confidence: confident Limits: none

### Q6: B, first answer

#### As the user

While a launch is pending, I move through the host controls to find out what I can do. Hearing “wait for the pending
launch to finish” twice on Update all, then twice again on the next unavailable command, makes it slower to find the
control I need.

#### Decision

Give each waiting button its reason once in its spoken name. Keep the hover help, the unavailable state and any
additional explanation that conveys something different.

#### Why

The reason belongs in the name because a screen reader may omit descriptions. Removing it from the name would make the
result less reliable.

Sign in and the update controls already use the same reason for their name and hover help. The shared button passes the
help along as a description independently. The menu implementation already has a way to preserve the visual help while
avoiding this repetition.

Use that distinction for waiting buttons too. Make it explicit when the supplied reason accounts for the entire help
text. Suppressing descriptions whenever a button has a custom name would lose useful explanations elsewhere.

This is a small improvement, but it's cheap and helps repeatedly while moving through several affected controls.

#### What the user would still run into

Several different controls may still give the same waiting reason when visited in succession. Each needs to explain its
own availability because the user could reach it first. Skipping reasons based on navigation history would make
individual controls less predictable.

#### Doubts

Actual repetition depends on whether the user's reader speaks descriptions. The duplicate information Farhelm supplies
is clear from the source.

Option: B Confidence: confident Limits: none

### Q6: C, first answer

#### As the user

I use a screen reader while a launch is in flight and Tab to buttons like Update all, Always update, Update, Remove,
Sign in, or a waiting question answer. The screen reader announces the button name including the waiting reason, and
then immediately reads the exact same sentence a second time as its description. Waiting host menu commands already
avoid repeating themselves, so waiting buttons sound needlessly repetitive by comparison.

#### Decision

Plan a small follow-up to omit the duplicate spoken description whenever a waiting button's spoken name already includes
that reason, matching waiting host menu commands.

#### Why

The repetition hits at least eight waiting-button sites (`session_list/attention.rs`, `hosts.rs`, `hosts/update.rs`,
`hosts/refusal.rs`, `sign_in.rs`, and `prompt.rs`), all built through `unavailable_name` / `waiting_for_launch` paired
with the same reason as hover help. Because `Button::render` unconditionally passes `describe = true` to
`with_hover_help`, every one of them speaks the reason twice. Fixing this in one place inside `Button::render`—omitting
`aria_description` when `accessible_name` already contains the hover help text (ignoring case and a trailing period,
while keeping the visual tooltip and keeping genuinely distinct descriptions like `Update <host>` or
`Resume conversation`)—takes only a few lines and cleans up the whole pattern at once.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q7: A, first answer

#### As the user

I went through what changed as someone working without a mouse: long launch errors, notification lists, notices,
greyed-out menu commands, and help that stayed on screen. Those now do what I'd expect. Beyond the six questions, I
found nothing I would run into and be bothered by.

#### Decision

Nothing else needs to happen. The follow-ups chosen above are enough.

#### Why

I checked the remaining points in the report:

- **Four menu commands lose a few spoken words.** For example, Move to group no longer says "Keep related sessions
  together". The help that is read still explains the command.
- **Names in the two other plans** were corrected during landing.
- **Focus after an approval card disappears over a dialog** is already on the to-do list as its own item.
- **Unnamed leftover sandboxes and the Restart button's different spoken name** are already in the review queue. This
  plan didn't cause them.
- **No real screen reader was used.** That is true, but it doesn't justify asking for a manual test. The tests check
  what Farhelm hands to the system.

The draft release notes for the dialog fix and the quick-launch status mention the gaps in Q1 and Q5. Whoever closes
those gaps should update these notes in the same change, which the project's rules already require for unreleased work.

#### What the user would still run into

Slightly shorter spoken help on those four commands. Nothing fundamental requires it, and restoring it means removing
one marker per command. A typical user wouldn't notice.

#### Doubts

Real use with a screen reader may turn up problems that reading the code can't show.

Option: A Confidence: confident Limits: small

### Q7: A, final answer

#### As the user

I use a screen reader, and a session tells me it has a notification. I open the list and hear its name and "Sent" with a
time, but not the message. In the main notifications panel I hear that trash couldn't be cleaned up on a host, but not
why. The list exists to tell me these things, and closing it marks them as read. I would care every time.

Open-Source Notices has the same problem. I can scroll the text but not have it read. I would rarely care.

#### Decision

Plan a follow-up so that screen readers can read everything the notification lists show: the messages, the reasons and
advice, and the New and Resolved labels. Links and buttons stay separate. Make the visible lines of Open-Source Notices
readable in the same change.

#### Why

I checked this in the code. The interface toolkit tells a screen reader only about text that has an identity and a role.
The session list's messages have neither. In the main panel, failure reasons, advice and the Resolved label lack them
too, while titles have them.

The written rules already require warning and status text to reach screen readers, and the maintainer chose to fix such
cases. This plan made the lists reachable without making them readable, so the job is half done.

It looks cheap. Farhelm already has a text element that is both drawn and readable, and the titles in the same panel use
it. A test should check that an entry's words reach the screen reader, with and without a link.

#### What the user would still run into

In Open-Source Notices, only the lines on screen would be readable, so I would scroll and read in turns. This isn't
fundamental. Avoiding it would mean handing over about 16,600 lines at once. A typical user wouldn't be bothered, and
the same text can be printed from the command line.

#### Doubts

This comes from reading the code, not from a screen reader. If the notices window proves awkward, do the notification
lists alone, since they are what matters.

#### What changed

Member B found what I missed. I had looked at whether the lists could be reached and scrolled, not whether their words
could be read. I then confirmed the gap myself, and it is wider than the chair's summary: several plain lines of advice
in the main panel are silent too. The points I checked last time, such as the four shortened menu descriptions, still
need nothing.

Option: B Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

My session bell says I have a new notification. I open it and hear the list's name and when the notification was sent,
but I can't read the message itself. Closing the list can mark it read.

Similarly, I can page through Open-Source Notices without being able to read the license text with my screen reader.

#### Decision

Schedule a follow-up to make the actual notification messages, their New and Resolved labels, and the license text
readable with a screen reader. Preserve separately operable links and buttons.

#### Why

The scrolling changes expose named regions, but important contents still lack accessible text.

In `notices_bell.rs`, ordinary notification bodies and the text around links use `host_text::element`, which explicitly
draws text without an accessible name. New and Resolved are plain strings. In `rail_notices.rs`, some failure details
use the same unnamed element. In `desktop/licenses.rs`, the individual lines are plain strings too. GPUI requires an
identified element with an accessibility role to expose those words.

The new tests establish that scrolling moves painted text. Add checks that the accessibility tree contains the messages
and license lines as users scroll, including an entry without links.

The report's four shortened menu descriptions don't warrant a separate project. The remaining help conveys the ordinary
action sufficiently, and the consequential warnings remain available.

#### What the user would still run into

Closing a notification list still marks its displayed entries read, even if the user hasn't read every one. That
established behavior affects everyone. Changing it would require a separate decision about read marks.

#### Doubts

I identified missing accessible text from the source. I couldn't observe how a particular reader presents the remaining
information.

Option: B Confidence: confident Limits: small

### Q7: B, final answer

#### As the user

My session bell reports an unread notification. I open the list and hear when the notification arrived, but I can't read
what it says. Closing the list can mark it read.

In Open-Source Notices, I can page through the licenses without being able to read their contents. Both windows let me
navigate to information I still can't obtain.

#### Decision

Schedule a follow-up to expose notification bodies, New and Resolved labels, sidebar failure details and license text to
screen readers. Keep links and buttons independently usable.

#### Why

The missing notification text matters most. It can contain the explanation of a failure and what I should do next.

The new scrolling regions have accessible names, but ordinary notification text and license lines still use drawing
elements that supply no accessible text. The existing scrolling tests check that the expected words appear on screen.
They don't establish that those words reach assistive technology.

Expose the contents in reading order, including text surrounding links. Extend automated coverage to check the
accessible text before and after scrolling, including entries without controls. The license window can expose the lines
it draws without loading thousands of lines into the accessibility tree at once.

#### What the user would still run into

Four menu commands retain slightly shorter spoken explanations. Restoring their visible subtitles would take small
changes to how their descriptions are composed. Their remaining help conveys the actions adequately, so I'd leave them
alone.

#### Doubts

None about the missing text. Actual speech varies by reader.

#### What changed

I stand by the follow-up. A and C identified good reasons to leave minor wording differences alone. Their reliance on
existing automated coverage overlooks the distinction between verifying a region's name and verifying its contents. The
chair independently confirmed those missing contents.

Option: B Confidence: confident Limits: small

### Q7: C, first answer

#### As the user

With the nine fixes from this plan landed and Q1–Q6 addressed separately, keyboard scrolling, menu focus rings,
unavailable states, menu help descriptions, empty-click tooltip dismissal, and modal focus containment all work
coherently across the desktop app.

#### Decision

Nothing else needs to happen beyond Q1–Q6.

#### Why

Reviewing the plan, the execution and landing reports, and all nine commits turned up no hidden functional bugs or
unaddressed promises beyond Q1–Q6. The one unreviewed rule update (`R-95RYK`) accurately matches the intended menu-help
deduplication; the sole caller of `MenuItem::accessible_name` (`hosts/menu.rs`) truly repeats its hover help so no
distinct menu help is accidentally dropped; and `focus::root` covers both windows (`MainView` and `NoticesView`) so
removing the per-control tooltip press listener leaves no gaps. Two tiny leftovers noted in the report—four menu
commands (`Move to group`, group `Move up`/`Move down`, and Help's `Welcome`) dropping brief subtitles already covered
by their hover help, and Linux's `announce_unavailable` appending `, unavailable` after a trailing period on
multi-sentence waiting reasons—are too minor to warrant separate follow-up tasks. And per council principles, a manual
screen-reader test pass should not be scheduled when automated tests already verify the accessibility tree payloads.

#### What the user would still run into

Four menu commands omit minor subtitle phrasing in speech, multi-sentence waiting reasons on Linux have slightly awkward
punctuation before "unavailable", and none of the accessibility payloads have been heard through a real screen reader
yet. The wording quirks are small and avoidable with minor string tweaks if anyone cares; any real-screen-reader quirks
can be fixed as they are observed.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q7: C, final answer

#### As the user

I use a screen reader and open the session bell because I have a new notification. I hear "Notification list" and
timestamps like "Sent 2 minutes ago", but I cannot read the actual notification text or whether an entry is New or
Resolved—and closing the list can mark those unread notifications as read. In the sidebar's notifications panel, I hear
titles and timestamps but miss failure details and announcement headings. And when I open Open-Source Notices and press
Page Down or End, my screen reader hears an empty region instead of the license text.

#### Decision

Plan a follow-up to expose the notification message text, New and Resolved labels, sidebar failure details, and
Open-Source Notices license lines to screen readers, while keeping links and buttons inside entries separately operable.

#### Why

Member B caught a real defect in the newly keyboard-scrollable lists from PRs 7 and 8. In GPUI
(`vendor/gpui/src/elements/text.rs`, `window/a11y.rs`), plain text without an `ElementId` and accessibility role
produces no node at all. Checking the code confirms that `notices_bell.rs` renders notification bodies through unnamed
`host_text::element` (and plain strings for New/Resolved), `rail_notices.rs` does the same for late-operation details,
stuck-trash failure reasons, and announcement headings, and `desktop/licenses.rs` renders every license line as an
unlabelled `div`. Exposing these text nodes—using `HostSentence` or labelled `Role::Label` elements around links and on
drawn license rows, with accessibility-tree tests—directly fulfills `R-R6TZG` at modest cost. The remaining minor report
leftovers (four slightly shorter menu descriptions and Linux `., unavailable` punctuation) still do not warrant work,
nor does a manual screen-reader pass.

#### What the user would still run into

If Open-Source Notices exposes only the currently drawn lines of its 16,600-line virtualized list to keep the
accessibility tree lightweight, a screen reader user will need to page through it with keyboard scroll keys rather than
reading all 16,600 lines in one flat sweep (a practical performance tradeoff). Four menu commands still omit minor
subtitle phrasing, and live screen-reader use may still turn up quirks.

#### Doubts

None.

#### What changed

Changed from Option A to Option B (confident). I had missed that GPUI omits unlabelled `host_text::element` and plain
string children from the accessibility tree; verifying `notices_bell.rs`, `rail_notices.rs`, `desktop/licenses.rs`, and
`vendor/gpui/src/elements/text.rs` confirmed Member B's finding that screen readers currently cannot read the actual
content of those newly keyboard-scrollable lists.

Option: B Confidence: confident Limits: small
