# Follow-ups after making menus and waiting launch forms act on what you chose

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of menus-act-on-what-you-chose
- Commit: a037856b0a330c935b6144b3f9923afa0ddf9cc5
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Sidebar and host menus now close whenever their items or header change underneath the pointer, bulk actions on marked
sessions (when acting on several sessions at once) check that they act on the sessions shown, held terminal keys are
dropped when focus moves, and each session keeps its own unfinished Replace, Restart, or Clone launch form waiting
behind a notice even while another launch is starting. Five follow-up questions came out of reviewing these changes:

1. **Open session's sidebar menu closing on its own output:** While you are watching an active session, activity updates
   arrive roughly once a minute and whenever a turn starts or ends. Each update briefly marks the session unread before
   Farhelm automatically marks it read again because you are looking at it. That momentary flip switches the menu line
   between "Mark unread" and "Mark read" and back, closing the open sidebar menu while you are trying to pick an item.
   Should Farhelm leave it closing, keep the menu open across that label flip, or keep the currently open session read
   while Farhelm finishes recording its new output?
2. **Stray Escape or Enter after a menu closes by itself:** When a menu closes automatically because its items changed,
   keyboard focus returns straight to the session. Pressing Escape to dismiss the menu in that same instant can
   interrupt a working agent, and pressing Enter to choose a menu item can send unfinished text or run a half-typed
   command. Farhelm already ignores Escape for half a second after you press Escape to close a menu or cancel dictation,
   but not after a menu closes on its own. Should Farhelm leave this as is, start the half-second Escape guard after an
   automatic close, or guard both Escape and Enter whenever any menu closes by itself and returns focus to a session?
3. **"Move to group" submenu when groups change:** Top-level session and group menus now close if their items change
   underneath the pointer. Should the "Move to group" submenu inside a session menu also close when groups are added,
   removed, or renamed (raised on the concern that its entries could shift under the pointer and move a session into the
   wrong group), or stay as it is?
4. **Waiting launch form with a pending confirmation while another launch is busy:** When a session launch stops to ask
   for confirmation — either to run without permission checks or to create a billed sandbox — and you switch away, the
   unfinished form waits behind a notice. If you reopen that waiting form while another launch is already starting, its
   confirmation card opens with clickable buttons; clicking one discards your answer, shows a wait message without
   launching, and forces you to answer the same confirmation again once the other launch ends. Should Farhelm leave this
   as is, check whether another launch is busy before asking for confirmation, or handle busy-launch waiting uniformly
   on reopened waiting forms?
5. **Anything else needed after these changes:** Beyond those four questions, does anything else in these changes need a
   fix or follow-up?

## As the user

1. I am watching an active agent work and open its sidebar menu to rename, move, or stop it. Before I pick anything, the
   agent sends routine output or finishes a turn, and the menu snaps shut under my pointer. Nothing I was looking at
   changed — I am already viewing this session, so its output is not unread to me — and the menu feels flaky.
2. I open a menu while an agent is working or while I have an unfinished message or shell command typed in the session.
   I press Escape to dismiss the menu, or Enter to pick a menu item, a split second after the menu closes on its own
   because an agent exited or a background launch finished. Focus jumped straight back to the session without warning:
   my Escape interrupts the agent mid-turn, or my Enter sends my half-written message or runs an incomplete command.
3. I open a session's menu and hover "Move to group" to file the session into a group. While the submenu is open,
   another window adds, renames, or deletes a group. In practice, the list stays completely still while the submenu is
   open, and clicking a group moves the session to the exact group I clicked (or shows an error if that group was just
   deleted), so my click never lands on the wrong group.
4. I start a session that needs my confirmation — to run without permission checks or to create a billed sandbox — and
   switch away before the prompt appears, leaving the form behind a notice. Later, while a slow sandbox or container
   launch is underway, I open that notice to see why the first launch stopped. The confirmation card is on screen with
   clickable confirm buttons. I read the warning and agree, only for the confirmation to disappear and Farhelm to tell
   me to wait for the other launch to finish — and once it finishes, I have to answer the same warning all over again.
5. I try to replace two sessions working in the same project, or I come back minutes later to a failed "Replace with…"
   or "Restart with…" attempt. Both wait behind one generic "Session didn't start" notice that always opens the newest
   waiting form (while an older one has to be reopened from its own session's menu). The dialog says "Replace session"
   or "Restart session" with a destructive Replace button, but neither the notice nor the form tells me which existing
   session I am about to delete and replace (or restart) — and if I press Escape because I am unsure whether it is the
   right one, that waiting form is discarded.

## Decision

1. **Open session's sidebar menu closing on its own output — confident:** Fix this so new output on the currently open
   session is treated as read right away on screen while Farhelm finishes recording the automatic read mark, keeping the
   open session from briefly flipping to unread and keeping its sidebar menu open (along with its header status text and
   unread dot). An explicit "Mark unread" still keeps the session unread until you leave and return to it or new output
   arrives, as today. Freezing the "Mark read" / "Mark unread" menu line alone was turned down because it leaves the
   open session's transient unread state intact — flashing the unread dot and potentially rewrapping the menu's header
   status text at turn end — and can freeze a wrong "Mark read" label on the session you are already watching.
   - _Limits:_ If recording the automatic read mark fails on a broken connection, the session reverts to unread and an
     open menu closes (necessary, because the helm is the source of truth for read state; small, because it requires a
     failed update during the brief window a menu is open). A background session's sidebar menu can still close when its
     first new output arrives and genuinely turns it unread (avoidable by freezing the menu line on open, turned down
     because it can leave an unread session without a "Mark read" command; small, because it happens at most once until
     you read the session again and costs one click). If a turn ending makes the menu's header status text wrap onto a
     different number of lines — mostly for sandbox or container sessions with long names — the menu still closes
     (avoidable by reserving header height; small, because it is uncommon and costs one click).
2. **Stray Escape or Enter after a menu closes by itself — confident:** Fix this in a follow-up so that whenever any
   menu closes by itself and returns keyboard focus to a session, Farhelm ignores unmodified Escape and Enter presses
   for half a second unless another key or click happens first — across all auto-closing menus on both Mac and Linux.
   Guarding only Escape was turned down because an accidental Enter can send an unfinished prompt or run a half-typed
   command. Keeping an outdated menu on screen with disabled choices was also turned down to avoid maintaining expired
   menus.
   - _Limits:_ A stray Escape or Enter pressed more than half a second after the menu disappears still reaches the
     session, and a deliberate Escape or Enter pressed within that half second must be pressed again (necessary, because
     Farhelm cannot tell an accidental reaction from deliberate input by timing alone; small). Pressing Space to
     activate a menu item that just vanished can still type a space into the session or prompt box (avoidable by
     guarding Space too; small, because a typed space is harmless and immediately visible).
3. **"Move to group" submenu when groups change — confident:** Leave the "Move to group" submenu as it is — do not close
   it when groups change — because it already keeps its list frozen from the moment it opens and binds each entry to its
   specific group, so clicks never land on the wrong group. Remove the inaccurate note in the written product rules
   claiming its entries can shift.
   - _Limits:_ While the submenu stays open during a concurrent group change from elsewhere, a newly created group does
     not appear until you reopen the submenu, a renamed group shows its previous name, and clicking a just-deleted group
     fails with an error instead of moving the session (avoidable by closing the submenu when the group list changes,
     turned down because interrupting a safe choice is worse; small, because concurrent group changes during a brief
     menu interaction are rare and cause no wrong move).
4. **Waiting launch form with a pending confirmation while another launch is busy — confident:** Fix this so a reopened
   waiting form's pending confirmation (for running without permission checks or creating a billed sandbox) stays
   visible while another launch is starting — letting you see why the first launch stopped — while its launch-starting
   buttons are disabled with the same wait message as the Launch button until the other launch finishes. Keep Cancel
   active; once the busy launch ends, the confirm buttons turn back on so one click starts the session. Hiding the
   confirmation until the other launch ends was turned down because it hides why the first launch stopped; saving or
   queuing your approval to run automatically later was turned down because consent to skip safety checks or create a
   billed sandbox should apply to launching right now under the settings you are looking at.
   - _Limits:_ You still wait for the busy launch to finish before confirming, which can take minutes when starting a
     new container or sandbox (avoidable by supporting simultaneous launches, a much larger separate change; small here
     because the overlap is uncommon and the wait reason is shown). Editing the form while waiting clears the pending
     confirmation so Launch asks again (necessary, because the earlier approval was for different settings; small).
5. **Anything else — tentative (recommendation):** Plan a small follow-up so "Replace session" and "Restart session"
   forms — and the shared waiting notice that reopens them — clearly name the original session they will replace or
   restart (and remove the inaccurate "Move to group" note if not already done under item 3). Leave the remaining minor
   leftovers alone: reversible bulk actions on marked sessions (Pin, Mute, Mark read, and Move to group) do not re-check
   the exact list of rows on screen as strictly as destructive bulk actions do; a menu header wrapping onto an extra
   line still leaves a brief moment where items shift under the pointer before the menu closes; the Rename item can grow
   slightly taller when its session becomes the open one and shows its keyboard shortcut (shifting items below it by a
   tiny amount); a dismissed waiting form for a deleted session lingers harmlessly with no visible effect until
   reconnect; and the "Start a session" docs page stays slightly outdated about the new-session shortcut until the next
   docs update.
   - _Limits:_ Waiting launch forms — including any long starting prompt you typed — are still lost if the app closes or
     loses its connection to the helm (avoidable by saving waiting forms locally without preserving approvals or
     auto-launching; not small, because it loses text the user wrote, though changing it would reverse Farhelm's current
     design that unfinished launch forms live only in memory and needs the maintainer's decision). Multiple waiting
     forms still share one notice rather than listing each waiting form separately — older ones must still be reopened
     from their own session's menu, and pressing Escape still discards an open waiting form (avoidable by giving each
     waiting form its own entry in the notice; left for the maintainer to weigh). The "Start a session" docs page still
     implies the new-session shortcut reopens any waiting form until the next docs update (avoidable by editing it now;
     small, because the notice still opens the form). A wrapping menu header still leaves a brief misclick window before
     closing, showing a keyboard shortcut on Rename can shift items below it slightly, and reversible bulk actions skip
     the stricter visible-list check (avoidable by freezing the menu header, reserving shortcut space, and using the
     stricter check; small, because all are rare and either tiny or immediately reversible).

## Why

1. Closing menus on item changes was accepted on 2026-12-24 on the premise that reopening would be rare. On an active
   session, output arrives roughly every minute and at turn boundaries, breaking that premise and supplying the main
   trigger for Q2. Treating new output on the open session as locally seen in `SessionList` as soon as
   `selection::seen_due` dispatches the automatic seen mark — until the helm confirms or refuses it, clearing
   immediately on manual "Mark unread" — fixes the root cause across the menu line, header status text
   (`Idle — new output`), and sidebar unread dot together, while keeping the helm authoritative and keeping `R-2805S`
   free of per-item exceptions. Freezing the menu line alone leaves the transient unread state intact and can freeze a
   wrong "Mark read" label or let the header rewrap at turn end; a background session flips to unread at most once per
   visit, so closing there stays rare and accurate. The local cover must update synchronously on the store push before
   redraw so no single-frame flicker closes the menu.
2. Even after Q1 removes the most frequent trigger, menus still auto-close on agent exits, finished background launches,
   and host changes. The brief framed this as a Mac sidebar-menu issue, but Linux right-click menus (`R-WRNKE`,
   `R-DK175`), host menus (`hosts/menu.rs`), and marked-session menus (`session_list/marking.rs`) return keyboard focus
   straight to the terminal the same way. Guarding only Escape leaves the worse hazard of stray Enter sending an
   incomplete prompt or running a half-typed command. Extending `focus.rs`'s existing 500 ms `Closing` guard (already
   cleared by any other key or click) to cover automatic closes for both Escape and Enter is small and keeps the
   deliberate-close rule intact with an exception for automatic closes.
3. The brief's premise was factually wrong. `components/submenu.rs` calls `entries(cx)` once on open and keeps
   `items: Vec<(MenuItem, FocusHandle)>` frozen for the submenu's lifetime without rebuilding from the store on redraw,
   and `session_list/groups.rs` (`groups::move_menu`) binds each choice by immutable `group.id`, which the helm never
   reuses after deletion and refuses if missing. Nothing can shift under the pointer, so closing on group changes would
   interrupt a safe choice. `CONTRACT/keyboard-focus.md` (`R-2805S`) wrongly states that destinations in "a session or
   group menu's Move to group submenu can still shift" (group menus have no "Move to group" submenu) and should be
   corrected. (Also, moving the last session out of a group deletes the empty group, so not every move is trivially
   one-click reversible.)
4. The brief misstated two facts: pressing Launch on a waiting form while another launch is busy already checks
   `launch::another_busy` first in `Launcher::refusal` and refuses without opening any confirmation, and
   `sandbox_question` asks about creating a billed sandbox rather than running without a sandbox. The real bug occurs
   when a waiting form reopened from its notice already holds a pending YOLO or billed-sandbox confirmation (`show()`
   calls `ask_pending_yolo` / `ask_pending_sandbox`) with active buttons: clicking one discards the confirmation, shows
   `LAUNCH_PENDING`, and "Start guarded session instead" even mutates the draft to guarded before failing. Slow
   container and sandbox launches keep that window open for minutes, and asking security or billing confirmations twice
   trains click-through habits. Keeping the question visible and gating its launch-starting answers with the existing
   `prompt::Answer::disabled_while` (checking `another_busy` and `host_change_in_flight`, as the uninstall prompt
   already does, while keeping submission-time checks) takes only a few lines and never queues consent for later.
5. Commit `06452fca3` (`#6178`) kept multiple waiting forms behind a single generic `"Session didn't start"` /
   `"Open launcher"` notice (opening newest first), sharpening a hazard: `command_title` shows only `"Replace session"`
   or `"Restart session"`, `replace::launcher_warning` omits the session name, `RestartWith` hides Name, `ReplaceWith`'s
   Name field is the editable _new_ session name, and pressing Escape to back out discards the waiting form. `Launcher`
   already reads the source `SessionRow`, so naming the original session in the form and the notice is cheap. While
   `review_feedback_queue/` already tracks `restart-with-form-names-no-session.md` and
   `launch-notice-calls-question-a-failure.md`, neither covers an unnamed `ReplaceWith` form (which deletes the original
   session) or the multi-form notice ambiguity `#6178` introduced. Separately, waiting launcher drafts are lost on app
   close or helm reconnect; because in-memory-only launcher drafts are an existing product rule (`R-J76YW`, `R-KD04V`)
   rather than a regression here, saving drafts locally is a broader storage decision for the maintainer. The remaining
   report leftovers (reversible bulk actions' `shown` check, 1-frame `RowMenu` header wrap, 6 px Rename shortcut chip,
   orphaned dismissed forms in memory until reconnect, rule exceptions `R-PZA4M`/`R-KR9GC`/`R-V4P1S`, and the
   `Start a session` docs page) do not warrant extra work here.

## Where the members differed

- **Q1:** In round 1, B and C chose Option C (treat the open session's new output as locally read while recording the
  automatic mark), while A chose `other` (freeze the open menu's "Mark read" / "Mark unread" line for every session,
  including background sessions). In round 2, A moved to Option C after seeing that freezing the menu line leaves the
  turn-end status text (`Idle — new output`) and unread dot flickering — which can still rewrap the header and close the
  menu — making Option C unanimous and confident. The best argument against C is A's round-1 point that a background
  session's menu can still close once when its first new output arrives, though B and C noted that happens at most once
  per visit and reflects a genuine state change.
- **Q2:** All three members agreed unanimously and confidently on Option C from round 1, and all three independently
  pointed out that the same gap applies to Linux right-click menus (and C noted host and marked-session menus too), not
  only Mac sidebar menus.
- **Q3:** All three members agreed unanimously and confidently on Option A from round 1. B and C independently verified
  in code that the brief's premise was wrong because the submenu already freezes its entries on open and binds by group
  ID, and recommended removing the inaccurate known-gap note in the written rules; A reached Option A on low likelihood
  and reversibility.
- **Q4:** In round 1, B and C chose Option C (with C specifying keeping the confirmation visible and disabling its
  launch-starting answers with `disabled_while`, while B initially proposed withholding confirmations until the other
  launch finishes) and A chose Option A (leave it as is, noting the brief's Launch-press premise was wrong and warning
  against queuing consent). All three independently discovered that pressing Launch already checks for another busy
  launch, and B and C corrected the second prompt to a billed-sandbox confirmation. In round 2, both A and B converged
  on C's exact design (keep the confirmation visible, disable launch-starting answers with the wait message, keep Cancel
  working, never queue consent), making Option C unanimous and confident. The best argument against fixing it is A's
  round-1 point that the overlapping sequence is uncommon and loses no work.
- **Q5:** In round 1, A chose Option A (nothing else needed, noting unnamed forms and generic notices were already in
  the review queue), while B and C both chose Option B (`unsure`) — both independently flagging that multiple waiting
  Replace and Restart forms behind one generic notice do not name which session they will replace or restart, with B
  also proposing persistent draft recovery across reconnect or app close (`Limits: avoidable`) and a wider set of menu
  and marked-session fixes. In round 2, A moved to Option B (confident, marking `Limits: avoidable` because waiting
  forms with typed text are lost on app close or helm reconnect), while B (unsure, dropping the wider menu fixes after
  A's pushback but still proposing persistent draft recovery as a separate storage decision) and C (unsure, noting that
  existing queue findings cover unnamed Restart forms and generic notices, and treating in-memory-only drafts as an
  existing product rule outside this plan) remained on Option B. That leaves Q5 tentative.

## Members' answers

### Q1: A, first answer

#### As the user

My agent is working and I'm watching it. I open its sidebar menu to rename or stop it, and the menu vanishes before I
pick anything. I open it again. If a turn happens to be ending, it can vanish again. Nothing tells me why. It costs one
click each time, but I would call the menu flaky.

I want the menu to stay open unless something I could hit has moved or changed meaning in a way that matters.

#### Decision

The menu keeps the "Mark read" or "Mark unread" line it opened with, for every session and not only the open one. New
output alone no longer closes it, and choosing that line does what it says. The menu still closes when items appear, go
or move.

#### Why

New output moves nothing and makes no item dangerous, so closing protects the user from nothing. The maintainer accepted
closing because reopening is "rare". For a busy session it isn't.

This goes slightly beyond B. A background session's menu also closes, when its first new output arrives, and a fix for
the open session alone would leave that unexplained.

It is also simple. The clicked line already sends what it said when drawn, and the helm never moves a read mark
backwards. C reaches the same place for the open session, but changes how read state is worked out in more places.

#### What the user would still run into

- The line can be out of date while the menu is open. Choosing it then still gives the result it names. Small.
- The status text above the items can wrap differently as a turn ends, mostly for sandbox or container sessions with
  long names, and that still closes the menu. Reserving the height would remove it. A typical user would rarely meet it,
  and it costs one click.

#### Doubts

Nobody has measured how often the menu closes. The approved plan said this name change closes the menu, so its rule
needs an edit.

Option: other Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I'm watching my agent work and open its sidebar menu to rename it. The menu vanishes, though nothing I can see has
changed. I reopen it and it may happen again when the turn ends. I'm looking at this session, so its output isn't
"unread" to me, and I'd call the menu flaky.

#### Decision

A session I have open stays "read" while Farhelm records its new output as read, so its menu stays open. If I marked it
unread myself, it stays unread until I come back to it or new output arrives, as now.

#### Why

The open session was never unread to the user, so the brief unread state is the mistake and the closing menu only a
symptom. The maintainer accepted closing because it would be rare, and for a busy session it isn't.

The app already remembers which activity it marked for the open session. A session the user marked unread has no read
record at all, so the two cases are easy to tell apart. Read state stays shared through the helm.

#### What the user would still run into

- A background session's menu can still close when its first new output arrives, because that session really does become
  unread. Keeping the line as it was when the menu opened would remove this. It happens at most once until the session
  is read again and costs one click. Small.
- If a turn's end makes the status text wrap differently, the menu still closes. Reserving the height would remove it.
  This mostly affects sandboxes and containers with long names. Small.

#### Doubts

The steady state must be in place before the menu redraws. How often the menu closes today was never measured.

#### What changed

I moved from freezing the menu line to C. My version left the cause in place: at a turn's end the menu's status text
also flips to "Idle — new output" and back. That can rewrap the header and close the menu even with the line frozen. C
fixes the line, the status text and the dot together. My background-session case is real, but too small to justify a
second mechanism.

Option: C Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I'm watching an agent work and open its menu to move the session into a group. Just as I find the right command, the
menu disappears. The agent is still working, and when I reopen the menu everything looks exactly as it did before. I'd
assume Farhelm had a bug.

#### Decision

Keep the session visibly read while I'm watching it and Farhelm is recording its new output as read. Keep the menu open
unless something genuinely changes.

#### Why

The menu disappearing is a symptom. The unread indicator and the command for changing it should agree about whether I've
seen the output.

Farhelm already knows when new activity calls for an automatic mark. Use that knowledge to keep the local display steady
until the helm responds. Keep the existing shared record authoritative, and give an explicit Mark unread precedence over
an earlier automatic mark.

This preserves the maintainer's decision that a menu closes when its choices change. It also avoids special rules for
individual menu items.

The reported frequency is an estimate. Activity updates are throttled, and the menu only closes if Farhelm draws the
intermediate state.

#### What the user would still run into

If recording the automatic mark fails, the session can revert to unread and the menu can close. Retrying the write could
reduce this. It requires a failed update during the short time the menu is open, so I consider it small.

A deliberate Mark unread still survives reopening the app, until new output arrives or I leave the session and return.

#### Doubts

None.

Option: C\
Confidence: confident\
Limits: small

### Q1: B, final answer

#### As the user

I'm watching an agent work and open its menu to move it into a group. The menu disappears before I finish choosing. When
I reopen it, everything looks the same. I'd assume Farhelm had a bug.

If I'm working in another session and this agent finishes, however, I want to know it has produced something I haven't
read.

#### Decision

Treat new output in the session I'm viewing as read immediately, while Farhelm finishes recording that fact. Keep its
menu open unless a choice genuinely changes.

#### Why

The important distinction is whether I've seen the output. For the open session, the unread indication is temporary
bookkeeping. For a background session, it's useful information that changes what I might want to do.

Farhelm already determines when an automatic mark is due. Use that decision to keep the local display steady until the
write succeeds or fails. Preserve deliberate Mark unread actions and the existing rules for reconnecting.

This also fixes the temporary disagreement between what I'm looking at and what the sidebar says.

#### What the user would still run into

A background session's menu can close when it genuinely becomes unread. Keeping its original command would avoid that
interruption, but could leave me looking at an unread indicator without a Mark read command. Reopening costs one click,
and subsequent output won't repeatedly change an already unread session.

A failed automatic mark can also close the menu. Retrying could reduce that uncommon interruption.

#### Doubts

Nobody has measured how often the transient state actually reaches the screen.

#### What changed

A's proposal is simpler, but the background-session example persuaded me that freezing the command would sometimes make
the menu less useful. I still favor C.

Option: C Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I am watching an active agent work and open its sidebar menu to rename, clone, move, or stop it. Before I click an item,
the agent produces routine output—which happens every minute and at every turn boundary—and the menu suddenly snaps shut
under my pointer. Nothing I was looking at actually changed; I am already looking at this session, so its output isn't
unread to me. That feels broken and makes working with an active session's menu frustrating.

#### Decision

Treat new output on the currently open session as already read right away while Farhelm finishes recording it, so the
open session never briefly flips to unread and its sidebar menu stays open.

#### Why

Closing the menu was accepted in the 2026-12-24 ruling because reopening a changed menu was expected to be rare.
Happening every minute on the active session violates that premise and is also the main trigger of Q2.

Option B fixes only the symptom: the menu item would still visibly flicker between "Mark unread" and "Mark read",
clicking it mid-flicker would send the wrong toggle, and the sidebar dot at turn end would still flash unread. Option C
fixes the cause (principle 13) in the component responsible for knowing which session is open: when `SessionList`
dispatches the automatic seen mark (`selection::seen_due`), the desktop app can treat that `(session, activity)` as seen
locally until the helm confirms or refuses it (clearing that cover immediately on manual "Mark unread"). A
manually-marked-unread open session receiving new output still genuinely flips to read (`R-91S3P`), and a genuinely
exiting agent still removes the item and closes the menu.

#### What the user would still run into

If the helm rejects or drops the automatic seen request on a failing connection, the session genuinely reverts to unread
and an open menu closes. That is necessary because the helm is the source of truth for seen state.

#### Doubts

The in-flight automatic seen state must update synchronously on the store push before the menu redraws, or a
single-frame flicker would still close the menu.

Option: C Confidence: confident Limits: necessary

### Q1: C, final answer

#### As the user

I am watching an active agent work and open its sidebar menu to rename, clone, move, or stop it. Before I pick an item,
the agent prints routine output—roughly once a minute and at every turn start or end—and the menu suddenly snaps shut
under my pointer. Nothing I was looking at actually changed; I am already viewing this session, so its output is not
unread to me.

#### Decision

Treat new output on the currently open session as already read right away while Farhelm finishes recording it, so the
open session never briefly flips to unread and its sidebar menu stays open.

#### Why

Closing the menu when its items change was accepted on 2026-12-24 because reopening was expected to be rare. Repeating
roughly every minute on an active session breaks that assumption and is also the main trigger of Q2.

Option C fixes the cause in the component responsible for knowing which session is open (principle 13): when
`SessionList` sends the automatic seen mark (`selection::seen_due`), the app keeps that `(session, activity)` reading as
seen locally until the helm confirms or refuses it, clearing that cover immediately on a manual "Mark unread".

Freezing the menu's "Mark read"/"Mark unread" item for every session (Member A's proposal) treats only the symptom: at
turn end the open session's sidebar dot still flashes unread (`Idle — new output`), opening the menu during that
round-trip freezes a bogus "Mark read" item on the session you are looking at, and it adds a special-case carve-out to
`R-2805S`. By contrast, a background session flips from read to unread at most once per visit (further output keeps
"Mark read"), so closing there is genuinely rare and accurate.

#### What the user would still run into

If the helm rejects or drops the automatic seen request, the session genuinely reverts to unread and an open menu
closes. That is necessary because the helm is the source of truth for seen state.

#### Doubts

The in-flight automatic seen state must update synchronously on the store push before the menu redraws, or a
single-frame flicker would still close it.

#### What changed

Kept Option C, `confident`, and `Limits: necessary`. Member A's strongest argument—that freezing the item is simpler and
also prevents a background session's menu from closing on its first new output—didn't change my mind because freezing
leaves the open session's transient unread state intact, can freeze a wrong "Mark read" label if the menu opens
mid-round-trip, and adds a menu exception where background flips already happen at most once per visit.

Option: C Confidence: confident Limits: necessary

### Q2: A, first answer

#### As the user

I open a menu, change my mind and press Escape. The menu had closed by itself a moment earlier, so my agent is
interrupted mid-turn. Or I press Enter on a menu item, and my half-written message is sent. I would think I had pressed
something twice, or that Farhelm was broken. It would happen very seldom, but I couldn't have avoided it.

#### Decision

When a menu closes by itself and the keyboard returns to a session, Farhelm ignores Escape and Enter for half a second.
This applies to every menu that can close this way, on Mac and Linux.

#### Why

A key pressed in that instant was meant for the menu. The maintainer agreed that keys count only for what they were
aimed at. That decision also cites their view that nobody should have to watch for such races unless the fix is
exceedingly complex.

Q1 removes the most common trigger. Others remain: a background session's agent exits, a launch ends, or the host list
changes.

The brief says this is a Mac problem. On Linux, a right-click menu also returns the keyboard to the terminal, so it has
the same gap.

B covers only Escape, but a stray Enter can send text or answer a prompt in the terminal. Covering both extends the
existing Escape guard. The rule that Enter goes straight through after a close was written with the user's own closes in
mind, so it needs an exception.

#### What the user would still run into

- A key pressed more than half a second later reaches the agent. This is necessary, because it looks like deliberate
  input.
- A deliberate Escape or Enter within that half second must be pressed again. This is necessary too, because Farhelm
  can't tell the two apart.

#### Doubts

With Q1 fixed this is very rare, so leaving it would be defensible if the guard proved intricate. Nobody has reproduced
it.

Option: C Confidence: confident Limits: necessary

### Q2: B, first answer

#### As the user

I've typed a command but haven't decided whether to run it. I open another session's menu, move down to a command and
press Enter. The menu disappears just before the press, and my unfinished command runs in the original session.

I'd be alarmed. I never chose to return to the terminal.

#### Decision

Briefly guard both Escape and Enter when a menu disappears by itself and returns focus to an agent. Apply this wherever
that happens, including right-click menus on other platforms.

#### Why

An unintended Enter can have worse consequences than an unintended Escape. Fixing only Escape leaves the more
consequential case open.

The earlier decision to honor a fresh Enter after deliberately answering a question still makes sense. Here I haven't
dismissed anything. Farhelm changed where my input would go without my involvement.

The existing protection against held keys misses this case because the first press can arrive after the menu disappears.
Extend the focus handling to distinguish automatic closure from deliberate dismissal. End the brief guard when I
deliberately click or start typing elsewhere.

Q1 removes a frequent opportunity for this to happen. Genuine changes to menu choices still create others.

#### What the user would still run into

An intentional immediate Escape or Enter may require another press. A sufficiently late accidental press can still reach
the agent. Farhelm cannot reliably distinguish those two intentions from the key and its timing alone.

Keeping an obsolete menu on screen with disabled choices would avoid the handoff altogether, at the cost of maintaining
menus whose choices have expired.

#### Doubts

None.

Option: C\
Confidence: confident\
Limits: necessary

### Q2: C, first answer

#### As the user

I open a session's menu (clicking its button on a Mac, or right-clicking it on Mac or Linux) while my agent is running
or while I have a half-typed prompt or shell command waiting in the terminal. I press Escape to dismiss the menu, or
Enter to pick a highlighted menu item. A split second before my key lands, the menu closes by itself because something
changed—an agent exited, or a background launch finished. Focus jumps straight back to the terminal: my Escape
interrupts the agent's turn, or my Enter submits my unfinished prompt or runs an incomplete shell command.

#### Decision

Whenever any menu closes by itself and returns focus to the page or an agent, ignore bare Escape and Enter presses for
half a second (unless another key or click happens first), on both Mac and Linux.

#### Why

The brief narrows this to Mac sidebar menus, but right-click context menus on Linux also return focus straight to the
terminal (`R-WRNKE`, `R-DK175`), and host menus (`hosts/menu.rs`) and marked-session menus (`session_list/marking.rs`)
auto-close the same way. Even after Q1 removes the most frequent trigger, menus still auto-close on exits, finished
background launches, and host runs.

Guarding only Escape (Option B) leaves the arguably worse hazard: stray Enter executing a half-typed command or sending
an incomplete prompt. Unlike deliberate dismissal—where the user knows the menu closed—an unexpected auto-close gives no
warning, so an immediate bare Escape or Enter is almost certainly aimed at the vanished menu. Extending `focus.rs`'s
existing 500 ms `Closing` guard (already cleared by any other key or click) to cover auto-close for Escape and Enter is
small and fixes the pattern everywhere.

#### What the user would still run into

- A key press slower than 500 ms can still reach the agent, and a deliberate immediate Escape or Enter right after
  noticing the menu vanished requires a second press after 500 ms. Both are necessary tradeoffs of any reaction-time
  guard.
- Space aimed at a menu item can still type a space into the terminal or prompt box. That is avoidable by guarding Space
  too, but harmless and immediately visible, so it is small.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I open "Move to group" and go to click a group. For the list to shift under me, a group has to appear, vanish or be
renamed in that same instant. I can't cause that myself while I'm in the menu. It takes another device, an agent, or a
group losing its last session. My session would land in the wrong group, and I would move it back.

I can hardly picture this happening to me, and I would shrug if it did.

#### Decision

Leave it as it is.

#### Why

It needs two unlikely things at once, and the result is harmless and undone with the same menu. Nothing is deleted,
stopped or sent.

The top-level menus are different because there a shift could put Delete under a click meant for Stop. Here every entry
only files a session somewhere.

Closing the menu on any group change isn't free either. Done the simple way, it would close session menus whose group
list isn't even open, and Q1 shows how annoying unexplained closing is.

#### What the user would still run into

- Very rarely, a click files a session into a neighboring group. Nothing fundamental requires this. Removing it would
  take comparing the group list while it is open and closing that list when it changes. A typical user wouldn't run into
  it, because the groups must change within a fraction of a second of the click, and no work is lost.

#### Doubts

If agents start creating and removing groups often, this would be worth revisiting.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I'm moving a session into Review. While I'm choosing, another window adds a group above Review. I want my click to keep
meaning Review. I wouldn't mind reopening the submenu to see the new group.

#### Decision

Keep the current submenu behavior. Correct the written description of the supposed problem.

#### Why

The premise is wrong. Farhelm already holds the list of destinations steady for the lifetime of the open submenu.

`components/submenu.rs` builds the entries when the submenu opens and draws those same entries thereafter.
`session_list/groups.rs` binds each choice to the group's identity. The helm refuses a missing group and deliberately
never reuses a deleted group's identity for a new one.

That applies both to moving one session and to moving marked sessions. Opening the submenu again gets the latest
choices.

Closing it whenever the roster changes would interrupt a choice that is already safe from the reported movement.

I'd also correct the claim that every move is immediately reversible. Moving the last member out of a group removes the
empty group.

#### What the user would still run into

A newly created group won't appear until I reopen the submenu. A deleted destination can produce a refusal, and a
renamed group can appear under its previous name until I reopen it.

Farhelm could close the submenu when those changes arrive. They require a concurrent change to the group list during a
short interaction. The chosen group retains its identity, so I wouldn't add that interruption.

#### Doubts

None.

Option: A\
Confidence: confident\
Limits: small

### Q3: C, first answer

#### As the user

I open a session's menu and hover "Move to group" to pick a group. While that submenu is open, a group is added,
renamed, or deleted somewhere else. If the list shifted under my pointer, I could move the session into the wrong group.
In reality, however, the list stays completely still while the submenu is open, and clicking a group moves the session
to the exact group I clicked.

#### Decision

Leave the "Move to group" submenu as it is (do not make it close when groups change), and remove the inaccurate note in
the rules claiming its entries can shift.

#### Why

The brief's premise is factually wrong. In `crates/gui/farhelm-gui/src/components/submenu.rs`, `Submenu` calls
`entries(cx)` once on open and keeps `items: Vec<(MenuItem, FocusHandle)>` frozen for the lifetime of the open submenu;
`render` never rebuilds items from the store. Each entry in `groups::move_menu` binds its target by immutable
`group.id`, not by position.

Nothing can shift under the pointer. If another client adds or removes a group while the submenu is open, the existing
items stay put and still target the groups they were labeled with. If the clicked group was deleted elsewhere in the
meantime, the helm refuses the move and reports the failure rather than moving the session to a different group. Keeping
the snapshot frozen is actually better UX than closing the submenu whenever an unrelated group changes. Also,
`CONTRACT/keyboard-focus.md` (`R-2805S`) erroneously states that destinations in "a session or group menu's Move to
group submenu can still shift" (group menus have no "Move to group" submenu at all) and should be corrected.

#### What the user would still run into

If another client adds, renames, or deletes a group in the few seconds the submenu is open, the submenu shows the list
from when it opened: a new group appears only after reopening, a renamed group shows its old name, and clicking a
just-deleted group fails with an error. Closing on group changes would avoid that staleness, but concurrent multi-client
group edits during an open submenu are rare and cause no wrong move.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I start a session without permission checks and move on before the host asks me to confirm. I then start another session
that takes a while. Meanwhile I open the first form from its notice, and its question is already there. I answer it, and
Farhelm says "Wait for the pending launch to finish". Later I press Launch and have to answer again.

That is mildly silly, but Farhelm told me what was happening and my form is intact.

#### Decision

Leave it as it is.

#### Why

The brief describes a different problem. Pressing Launch on a waiting form while another launch is starting already
shows the wait message straight away, with no question first. So B's check already exists for that press, and a test
covers it.

What remains is a question that was already waiting in the form when it was opened. Reaching it means moving on before
the host asks, starting a second launch, reopening the first form and answering, all before the second launch ends. The
cost is one repeated answer. Nothing starts wrongly and nothing is lost.

Holding on to an approval until later would be worse. Consent to run without checks should apply to a launch that
happens now.

#### What the user would still run into

- In that sequence they answer the same question twice. Nothing fundamental requires it. Removing it would take keeping
  the question open, with its answers waiting, until the other launch ends. A typical user would rarely meet it, and
  they are told why.

#### Doubts

A first launch into a new container can take many minutes, which widens the window. The bigger annoyance there is that
all other launches are blocked, and that is already in the review queue.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

A launch needed my confirmation, but I had moved on. While another session is starting, I open the first form from its
notice. It asks whether to run without approval prompts. I think about it and agree. The question disappears, Farhelm
tells me to wait, and later it asks me the same thing again. I'd wonder why it offered me a button that couldn't work.

#### Decision

Keep the question visible, but grey out the answers that would start a session and show "Wait for the pending launch to
finish". They become available when the other launch ends, and one click then starts the session. Cancel keeps working.

#### Why

Farhelm shouldn't ask for a serious decision and then throw the answer away. That teaches people to click through
warnings. The Launch button on the same form already waits this way, so the question should too.

The fix is very small. Questions can already grey out an answer with a reason and recheck it when clicked, and the
uninstall question does exactly this for a pending launch. No approval is stored for later.

#### What the user would still run into

- They still wait for the other launch, which can take minutes for a new container. Allowing several launches at once
  would remove that. It is a separate, much larger change, already in the review queue. For this question it is small,
  since the overlap is uncommon and the reason is shown.
- Editing the form while waiting removes the question, so Launch asks again. This is necessary, because the approval was
  for different settings.

#### Doubts

None.

#### What changed

I moved from A to C. I had argued against holding on to an approval for later, but neither member proposed that: the
user answers once, when the answer can take effect. I had also assumed the fix would cost more than it does. The case is
still rare, but the principles allow fixing a rare, minor problem when the fix is extremely simple.

Option: C Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I open a notice about an earlier launch while another session starts. Farhelm asks whether I'm willing to let the agent
run without approval prompts. I consider the risk and agree. It tells me to wait, then asks me the same question again.

I'd wonder whether my first answer had changed anything.

#### Decision

Let me reopen and edit the form, but show why it must wait and withhold launch confirmations until it can proceed.
Require my answer for the settings I actually launch.

#### Why

A consequential question deserves an answer Farhelm can use. Repeatedly asking it encourages people to click through
warnings.

The ordinary Launch button already checks for another pending launch. The problem is that reopening a form through its
notice can immediately restore an outstanding question. Those answers can submit independently of the button. The
sandbox question I found concerns creating a billed sandbox.

Use the same availability check for the restored question and its answers, including any choice that changes future
permission settings. Keep checking when submitting, since circumstances can change while the question is visible.

I wouldn't queue consent for later execution. The form remains editable and the user may have moved on.

#### What the user would still run into

The second launch still waits for the first. Supporting simultaneous launches would remove that restriction but require
tracking independent progress, results and outstanding questions. For this problem, the overlap requires both an earlier
unanswered launch and another launch still underway. A clearly explained wait is a reasonable cost.

#### Doubts

None.

Option: C\
Confidence: confident\
Limits: small

### Q4: B, final answer

#### As the user

I return to an earlier launch through its notice while a new container is still starting. Farhelm asks whether to run
the first agent without permission checks. I agree, only to be told to wait. Later I have to answer again.

I'd rather read the question now and answer once, when the answer can take effect.

#### Decision

Keep the pending question visible, explain the wait, and disable every answer that would start the launch until the
other launch finishes. Leave Cancel available.

#### Why

The ordinary Launch button already checks whether another launch is underway. The problem is confined to questions
restored through a notice, including permission checks and creating a billed sandbox.

An enabled confirmation should mean Farhelm is ready to act on the answer. The guarded alternative can even change the
draft before discovering that launching is unavailable.

The existing confirmation controls support disabling individual answers, explaining why and checking again when pressed.
Use that facility for all launch-starting answers. Keep the existing checks at submission too.

#### What the user would still run into

The user still waits for the other launch. Running launches concurrently would remove that restriction but requires
independent tracking of their progress and results. Queuing approval would introduce the possibility of starting
something later under changed circumstances.

This particular inconvenience requires an outstanding question and a second overlapping launch, so I consider it small.

#### Doubts

None.

#### What changed

A correctly emphasizes how specific the sequence is. C identified an existing way to disable answers and a consequence
beyond repeating the question. Those points strengthen the case for fixing it, and I agree with C that the question
should remain visible.

Option: C Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I tried launching a session that needed my confirmation—either to run without permission checks or to create a billed
sandbox—and switched away before the prompt came back, leaving it behind a notice. Later, while another launch (like a
slow sandbox) is starting, I click "Open launcher" on that notice to check why the first launch stopped. The form opens
showing the confirmation card with active "Start anyway" / "Create and launch" buttons. I click to confirm, and instead
of launching, the confirmation disappears, Farhelm tells me to wait for the other launch to finish, and once it finishes
I have to click Launch and answer the exact same confirmation all over again.

#### Decision

Keep the pending confirmation visible when you open a waiting form while another launch is busy so you can see why it
stopped, but disable its launch-starting buttons with the same wait message as Launch until the other launch finishes,
preserving the confirmation for a single click afterward.

#### Why

The brief misstates two facts. First, pressing Launch on a waiting form while another launch is busy already checks
`launch::another_busy` first in `Launcher::refusal` and refuses immediately without opening any confirmation. Second,
`sandbox_question` asks about creating a billed sandbox, not running without a sandbox.

The real bug occurs when a waiting form _already_ holds a pending YOLO or billed-sandbox question and `show()`
immediately opens it via `ask_pending_yolo` / `ask_pending_sandbox` with clickable buttons. Clicking them discards the
confirmation (and "Start guarded session instead" even mutates the draft to guarded before failing) and shows
`LAUNCH_PENDING`. Hiding the question (Option B) would hide why the launch failed; keeping it visible and gating its
launch-starting answers with the existing `prompt::Answer::disabled_while` (checking `another_busy` and
`host_change_in_flight`) is tiny, matches the Launch button's behavior, and lets one click proceed once the busy launch
ends.

#### What the user would still run into

You still have to wait for the busy launch to finish before clicking confirm, rather than confirming immediately and
having Farhelm queue the second launch automatically. Building a launch queue would remove that wait, but waiting a
moment before clicking is minor and avoids launching blindly into state changed by the first launch.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I start a session that needs confirmation—either to run without permission checks or to create a billed sandbox—and
switch away before the prompt appears, leaving it behind a notice. Later, while another launch (such as a slow sandbox
or container) is starting, I click "Open launcher" on that notice to see why the first launch stopped. The confirmation
card is right there with active confirm buttons. I click one, and instead of launching, the confirmation vanishes,
Farhelm tells me to wait for the other launch to finish, and once it ends I have to press Launch and confirm the same
question a second time.

#### Decision

Keep the pending confirmation visible when you open a waiting form while another launch is busy so you can see why it
stopped, but disable its launch-starting buttons with the same wait message as Launch until the other launch finishes.

#### Why

Pressing Launch on a waiting form while another launch is busy already checks `launch::another_busy` first in
`Launcher::refusal` and refuses without opening any confirmation. The real bug is a waiting form reopened from its
notice with an already-pending YOLO or billed-sandbox confirmation (`show()` calls `ask_pending_yolo` /
`ask_pending_sandbox`): clicking confirm discards the confirmation—and "Start guarded session instead" even mutates the
draft to guarded before failing—then shows `LAUNCH_PENDING`.

Member A is right that consent should not be queued for later execution, and this decision does not queue it: disabling
the confirmation's launch answers with the existing `prompt::Answer::disabled_while` (checking `another_busy` and
`host_change_in_flight`) keeps consent tied to launching right now while avoiding a discarded answer. Sandbox and
container launches routinely take minutes, precisely when users check notices, asking security or billing confirmations
twice trains click-through habits, and wiring `disabled_while` is only a few lines.

#### What the user would still run into

You still have to wait for the busy launch to finish before clicking confirm once, rather than confirming immediately
and having Farhelm queue the second launch. Building a launch queue would avoid that wait, but waiting a moment is minor
and avoids launching into state changed by the first launch.

#### Doubts

None.

#### What changed

Kept Option C, `confident`, and `Limits: small`. Member A's argument that the overlap is uncommon and loses nothing
didn't sway me because slow sandbox/container launches make the window minutes long, "Start guarded session instead"
silently mutates the draft before failing, and the fix reuses `prompt::Answer::disabled_while` at negligible complexity
without queuing consent.

Option: C Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

I use the menus, act on several marked sessions, and come back to a failed "Replace with…". Each now acts on what I
picked, and my unfinished form comes back for the right session. Beyond Q1 to Q4, I can't think of an ordinary situation
where this work leaves me stuck.

#### Decision

Nothing else needs to happen beyond Q1 to Q4.

#### Why

I looked at the remaining items in the report:

- **Pin, Mute, Mark read and Move to group on marked sessions** keep a slightly weaker check. All of them are easily
  undone.
- **A dismissed form for a deleted session** stays in memory until the next reconnect. The user can't notice it.
- **The Rename line** can grow by a few pixels when its session becomes the open one. That is too little to misdirect a
  click.
- **The product rules that gained exceptions** follow from the decision that menus close when their items change.

The other rough edges I found nearby are already in the review queue: notices and forms that don't name their session,
typed text lost on a reconnect, and host changes that close session menus.

#### What the user would still run into

- The "Start a session" docs page suggests `Cmd+N` brings back any waiting draft, but now it brings back only a New one.
  Nothing fundamental requires this. The next docs refresh should correct it, since it reads the changelog and the
  changelog describes the new behavior. Few users would be misled, because the notice still opens the form.

#### Doubts

Nobody has tried these five fixes in the running app or on a Mac. I read code, specs and tests, and ran nothing.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

"Replace with…" failed for two sessions in the same project after I had moved on. One notice says a session didn't
start. I open it and see "Replace session", with a button that ends a session, but nothing clearly says which one. If I
press Escape because it might be the wrong one, that form is discarded.

#### Decision

Make the Replace and Restart forms name the session they will act on, and make the notice name the session whose form it
will open. Leave the report's other leftovers alone.

#### Why

This work was meant to make "Replace with…" act on the session the user picked. Opening the form from the session itself
now does that. Opening it from the notice brings up the newest form, whichever session it belongs to.

The title is fixed text and the warning names no session. Replace shows only an editable name for the new session, and
Restart shows no name at all. The form already knows its session, so naming it is cheap.

The review queue describes both gaps but treats them as minor. They matter more now that several forms can wait.

Pin, Mute, Mark read and Move to group mistakes are easily undone. The header and Rename shifts are tiny. The docs
refresh can pick up the `Cmd+N` change from the changelog.

#### What the user would still run into

- Waiting forms, including a long first prompt, are lost when the app closes or reconnects to its helm. Nothing
  fundamental requires this. Removing it would take saving drafts on this computer, without saved approvals. It predates
  this work, and a product rule says the user redoes what was lost. But it is text the user wrote, so I don't call it
  small.
- The docs page stays slightly wrong until the next refresh. Small.

#### Doubts

Saving launcher drafts would change that rule, so it is the maintainer's call. It shouldn't delay naming the session.

#### What changed

I moved from A to B. I had dismissed the unnamed forms because the queue already lists them. B and C are right that this
work made them riskier, and I then noticed that backing out of the wrong form discards it. I still don't support B's
wider list of menu and marked-session fixes, for the reasons above.

Option: B Confidence: confident Limits: avoidable

### Q5: B, first answer

#### As the user

I try to replace two sessions in the same project. Both attempts fail after I've moved on. One notice says a session
didn't start. I open it and get a Replace form with settings I recognize from both sessions.

Before pressing Replace, I need to know which existing session I'll lose. I also want to find the other draft without
guessing which one opened first.

#### Decision

Identify the original session clearly in each waiting notice and reopened Replace or Restart form, and make every
waiting draft independently reachable. Also finish the menu movement and marked-session checks and correct the launch
documentation.

#### Why

Several forms now share a notice that opens the newest one. The editable replacement name doesn't reliably identify the
original session, and the warning doesn't name it. This recreates the possibility of replacing the wrong session through
a different entry point. Two existing review findings cover ambiguous notices and forms whose source disappeared.

Also keep shortcut hints from changing menu item heights, and prevent a changed header from exposing moved commands even
for the first redraw. The host menu already keeps its opening header. Reuse the current displayed-session check for Pin,
Mute, Mark read and Move to group.

The documentation still suggests Cmd+N retrieves any waiting draft. The quick-launch problem itself is fixed. I found no
further issue with abandoning held terminal presses.

#### What the user would still run into

Closing the app or losing the helm connection still destroys waiting drafts, potentially including long instructions.
I'd separately plan private draft recovery, preserving text and choices without restoring consent or automatically
launching anything.

#### Doubts

The maintainer has supported recovery of unfinished chat messages. Extending that decision to launcher drafts deserves
explicit consideration because it changes what the app stores.

Option: B\
Confidence: unsure\
Limits: avoidable

### Q5: B, final answer

#### As the user

Two sessions use the same agent in the same project. I try to replace both, and both attempts fail after I've moved on.
One notice offers to reopen the launcher. I recognize the settings in the form, but which session am I about to delete?

I shouldn't have to remember the order in which the failures arrived.

#### Decision

Name the original session prominently in every Replace and Restart form and identify which draft a notice will reopen.
Keep unfinished drafts individually reachable, including their typed text after a reconnect or app restart.

#### Why

The shared notice opens the newest matching form. Replace's editable name describes the replacement, and Restart has no
name field. The consequences of mistaking the original session warrant a fix even if two simultaneous failures are
uncommon.

Existing review findings cover the missing names and text lost on reconnect. Extend those rather than commission
duplicate work. The reconnect finding concerns open dialogs and doesn't establish recovery of multiple waiting drafts or
recovery after quitting.

The maintainer's agreement to preserve unfinished chat messages is relevant precedent. Recover text and choices
privately, without restoring consent or automatically resubmitting anything.

#### What the user would still run into

The documentation needs its next refresh. The remaining shortcut-height, header-wrapping and reversible bulk-action
cases require unusually timed updates. Reserving space and sharing the stricter visibility check could remove them, but
I wouldn't prioritize them separately.

#### Doubts

Persistent launcher drafts require a broader storage decision than naming the target. I would separate that decision
from the immediate fix.

#### What changed

A convinced me to narrow the menu follow-ups. Existing review findings reduce duplication, but they don't resolve the
problems. C's example reinforces why identifying the original session matters.

Option: B Confidence: unsure Limits: small

### Q5: C, first answer

#### As the user

Two launches fail after I move on—say, "Replace with…" on two different sessions working in the same repository—or I
come back five minutes later to a "Session didn't start" notice from a failed "Replace with…" or "Restart with…". I
click "Open launcher" in the notice. A form titled "Replace session" (or "Restart session") opens with a destructive
Replace button, but nowhere does it name which session it is about to delete and replace (or restart).

#### Decision

Add a small follow-up so "Replace session" and "Restart session" forms clearly name the session they act on (and clean
up the inaccurate "Move to group" note in the written rules if not handled under Q3). Leave the remaining minor
leftovers alone.

#### Why

Now that `#6178` keeps multiple waiting forms behind a single generic "Open launcher" notice (newest first), clicking
that notice can bring back any session's unfinished `ReplaceWith` or `RestartWith` form. Yet `command_title` shows only
`"Replace session"` or `"Restart session"`, `replace::launcher_warning` omits the session name, `RestartWith` hides the
Name field, and `ReplaceWith`'s Name field is the _new_ session's editable name. Showing the source session's title is
tiny (`Launcher` already reads the source `SessionRow`) and prevents replacing or restarting the wrong session from a
shared notice.

The other leftovers in the report do not warrant fixes: the 1-frame header-height wrap gap, the 6 px Rename shortcut
chip, the weaker list check on reversible bulk actions (Pin, Mute, Mark read, Move to group), and orphaned waiting forms
after session deletion plus notice dismissal are all rare with tiny or reversible consequences. The three added rule
exceptions (`R-PZA4M`, `R-KR9GC`, `R-V4P1S`) follow directly from closing changed menus, and the outdated
`Start a session` doc line will be caught by the routine docs refresh (the changelog fragment and `R-G2CDR` already
document the change).

#### What the user would still run into

- The "Start a session" docs page stays slightly outdated until the next docs refresh.
- A header wrapping to a new line count still has a single-frame click window before closing (freezing the session menu
  header on open like `HostMenu` would eliminate it, but it is very rare and guarded for Stop/Delete on title or status
  changes).

#### Doubts

A sensible person could view naming the target session in Replace/Restart forms as polish rather than a necessary
follow-up to this plan, since opening the form from a session's own action already guarantees the right session and
multiple failed forms behind one notice are uncommon.

Option: B Confidence: unsure Limits: small

### Q5: C, final answer

#### As the user

I use "Replace with…" on two sessions working in the same repository (or come back five minutes later to a failed
"Replace with…" or "Restart with…"). Both wait behind one "Session didn't start" notice. When I click "Open launcher", a
dialog titled "Replace session" (or "Restart session") opens with a destructive Replace button, but neither the notice
nor the form tells me which session it is about to delete and replace (or restart).

#### Decision

Add a small follow-up so "Replace session" and "Restart session" forms clearly name the original session they act on
(alongside the existing queue findings on generic launch notices). Leave the remaining minor leftovers alone.

#### Why

`#6178` kept multiple waiting forms behind a single generic "Open launcher" notice (newest first), which sharpens the
hazard: `command_title` shows only `"Replace session"` or `"Restart session"`, `replace::launcher_warning` omits the
session name, `RestartWith` hides Name, and `ReplaceWith`'s Name field is the editable _new_ name. The existing queue
tracks `restart-with-form-names-no-session.md` and `launch-notice-calls-question-a-failure.md`, but neither covers an
unnamed `ReplaceWith` form—the one that deletes the source session—or the new multi-form notice ambiguity `#6178`
introduced. Naming the source session in the form is tiny (`Launcher` already reads the source `SessionRow`).

I would not expand this to Member B's other items: keeping launcher drafts in memory across reconnect is an explicit
existing product rule (`R-J76YW`, `R-KD04V`), not a regression of this plan, and the 1-frame header-height gap, 6 px
Rename chip, reversible bulk-action `shown` check, orphaned dismissed forms, and `Start a session` docs line (handled by
routine docs refresh) do not justify extra work here.

#### What the user would still run into

- The "Start a session" docs page stays slightly outdated until the next docs refresh.
- A wrapping menu header still has a single-frame click window before closing (freezing `RowMenu`'s header on open like
  `HostMenu` would remove it, but it is very rare and guarded for Stop/Delete on title or status changes).

#### Doubts

Because `launch-notice-calls-question-a-failure.md` and `restart-with-form-names-no-session.md` are already in the
review queue, a sensible person could leave this to queue triage (Option A) rather than opening a dedicated follow-up to
this plan.

#### What changed

Kept Option B, `unsure`, and `Limits: small`. Checking the review queue confirmed Member A's point that unnamed Restart
forms and generic notices are already filed, which makes Option A more plausible, but `ReplaceWith` (which deletes the
original session) is not covered there and `#6178`'s multi-form shared notice makes that gap live. I disagreed with
Member B's `Limits: avoidable` on draft loss across reconnect because in-memory-only launcher drafts (`R-J76YW`) are an
existing maintainer decision outside this plan.

Option: B Confidence: unsure Limits: small
