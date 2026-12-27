# Follow-ups after keeping launcher, quick switcher, and template lists steady

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of launcher-lists-stay-steady
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent work fixed thirteen bugs across the lists that start or switch sessions — recent setups beside the session
launcher, the quick switcher, and the template launcher (opened with Cmd+J on macOS) — so clicks and Enter act on the
row you chose, when an action cannot run the reason is shown right there in the list, searches match displayed folder
paths, and held Enter repeats are ignored. Three follow-up questions came out of reviewing these changes:

1. **Quick switcher's "New session named …" hover help saying "title" instead of "name":** Hovering over the "New
   session named …" row in the quick switcher displays "Open the session launcher with this title (won't start yet)",
   using "title" while the row itself, the search field, the hint below it, and the session launcher all say "name".
   This wording mismatch is already logged for later review (and a separate logged issue covers what happens when an
   earlier failed new-session launch form is still waiting behind a notice and choosing this row reopens that old form
   instead of using the newly typed name). Should Farhelm leave the wording as is for good, leave it logged for later
   review, or fix it now by changing "title" to "name"?
2. **Highlight jumping after a deleted session is dropped in the quick switcher:** When you press Enter in the quick
   switcher on a session that has just been deleted elsewhere, Farhelm refuses, removes that row, and displays "That
   session is no longer available." When other sessions remain listed, the highlight moves to a neighboring session;
   when the deleted session was the only session listed, the highlight moves immediately onto the Quick launch row (when
   the search box is empty) or "New session named …" (when text is typed). Holding Enter down is already ignored, so
   auto-repeat does nothing, but a quick second separate Enter press can immediately launch the template you marked for
   Quick launch, open the session launcher, or switch into a neighboring session. Should Farhelm leave this as is, leave
   nothing highlighted only when the last matching session disappears, or leave nothing highlighted whenever the
   currently highlighted session disappears?
3. **Anything else needed after these list fixes:** Beyond those two questions, does anything else in these changes need
   a fix, follow-up, or decision?

## As the user

1. I open the quick switcher, type a name for a new session, and hover over "New session named …" to check whether
   choosing it starts a session right away. The help answers that question, though calling it a "title" instead of a
   "name" briefly makes me wonder whether those are different fields. Separately, if an earlier new-session launch
   failed and its unfinished form is still waiting behind a notice so I can fix and retry it, choosing this row reopens
   that waiting form with its old name instead of using the name I just typed, without warning me first.
2. I open the quick switcher, highlight the session I want (either the only one listed or one among several), and press
   Enter. Nothing opens because the session was just deleted from another window or by an agent, so I tap Enter a second
   time out of reflex before I finish reading "That session is no longer available." That second press was still meant
   for the session I chose. Instead, if the search box was empty and that was the only session, Farhelm immediately
   starts the template I marked for Quick launch — spinning up a command or agent I never asked for. If text was typed,
   it opens the session launcher; if another session was next in the list, it switches me into a different terminal just
   as I am about to type.
3. Two separate issues come up after these fixes. First, I create a launch template with no folder set and check the
   Launch templates user guide to know where pressing its quick-launch shortcut will start the agent. The guide says
   Farhelm uses "that host's last-used folder", but when I press the shortcut while viewing a session on that same host,
   Farhelm actually starts the agent in my open session's folder — potentially putting an agent to work in the wrong
   project if I trusted the guide. Second, I open the template launcher, type part of a name so one template is
   highlighted, and reach for Enter; if another window happens to create a template whose exact name matches what I
   typed right then, the highlight jumps to that new template and pressing Enter immediately runs a command I never saw
   highlighted.

## Decision

1. **Quick switcher's "New session named …" hover help — tentative (recommendation):** Change "title" to "name" now in a
   tiny follow-up so the hover help reads "Open the session launcher with this name (won't start yet)", and close its
   open issue. Leave the separate behavior when an earlier failed new-session launch form is waiting behind a notice
   (reopening that waiting form and dropping the newly typed name) to its own separate logged issue rather than bundling
   a larger design change into a one-word fix. Leaving this wording fix for later review was turned down because the
   right word is unambiguous and reviewing it again later costs more effort than fixing it now.
   - _Limits:_ When an earlier failed new-session launch form is waiting behind a notice, the quick switcher's "New
     session named …" row and hover help still promise a new named session, then reopen the earlier waiting form instead
     and discard the newly typed name (avoidable by changing the row's label and help when a waiting form exists and
     retaining the newly typed name; treated as an avoidable limit that matters, which is why this item is tentative
     even though all three council members agreed to fix the wording now and keep the waiting-form work in its separate
     issue).
2. **Dropping a disappeared session in the quick switcher — confident:** Make a small follow-up change so that whenever
   the currently highlighted session disappears in the quick switcher — whether other sessions remain listed or not —
   Farhelm leaves nothing highlighted until the user presses an arrow key, edits the search box, or clicks a row,
   keeping the search text and error message visible. If a different, non-highlighted session disappears, keep the
   highlight where it is; on ordinary searches that never matched any session, keep the normal default highlight on "New
   session named …" or Quick launch. Leaving it as is was turned down because a fast reflex second Enter can immediately
   start the Quick launch template or open the wrong session; clearing the highlight only when no sessions remain was
   turned down because jumping to a neighboring session carries the same reflex-Enter risk of typing into the wrong
   terminal, and clearing whenever the highlighted session vanishes is one simpler, uniform rule.
   - _Limits:_ After the highlighted session disappears, opening another listed session, Quick launch, or "New session
     named …" requires one arrow press, search edit, or click before Enter acts again (necessary, because Farhelm cannot
     distinguish a reflex second tap aimed at the vanished session from a deliberate choice; small, because it happens
     only when the highlighted session disappears while the switcher is open).
3. **Anything else — tentative (recommendation):** Correct the Launch templates user guide (either directly in a small
   documentation change or by leaving a note for the next documentation update) so it states that a quick-launched
   template without a folder uses the currently open session's folder when that session is on the target host, falling
   back to that host's last-used folder and then the home folder. Two of the three council members (with one unsure)
   also recommend a small follow-up so that in the template launcher, a newly arrived exact-name match created in the
   background does not steal the highlight from a template that is already highlighted — keeping exact-name preference
   only when the user opens the list or edits the search text. Leave the remaining minor maintenance items alone.
   - _Limits:_ From the quick-switcher deleted-session changes overall: to detect a just-deleted session without waiting
     on the helm, the quick switcher checks against the sidebar's live session list. When the sidebar is showing only a
     filtered subset of sessions, hit its maximum display limit, or failed to load, the app cannot tell locally that a
     picked session was deleted moments earlier — so it closes the switcher, clears the sidebar filter to try to reveal
     that session, and leaves another session open without saying the picked session was gone (avoidable by asking the
     helm before closing when the local list is incomplete, turned down because querying the helm first would slow every
     filtered pick for a rare timing overlap; small, because it requires a deletion during the brief moment the switcher
     is open and loses nothing unless you type without looking at the open session). Under the majority recommendation
     for the template launcher, a user who deliberately types a template's full name right before another window creates
     that exact template would need to edit the search or press an arrow key to select it rather than having it take
     over automatically (avoidable by keeping the current background exact-match takeover; small, and the maintainer's
     call since it changes existing intended behavior).

## Why

1. Changing `"title"` to `"name"` in `NEW_ROW_HELP` (`crates/gui/farhelm-gui/src/session_list/quick_switcher.rs`, line
   193) is a one-word constant edit with zero test churn (tests reference the constant rather than quoting it), aligns
   with the row label, search hint, and launcher field, and retires
   `review_feedback_queue/switcher-field-says-name-starts-session.md`. By contrast, restoring a waiting failed New form
   while dropping a freshly typed name is already tracked separately in
   `review_feedback_queue/switcher-new-row-drops-typed-name.md` and involves real design choices across `+`, quick
   switcher New, and `tl:` entry points (what the row should promise, where to retain the newly typed name, and how long
   to keep it). All three members agreed not to delay a trivial one-word fix behind that open design question, though
   Member B kept an `avoidable` limit flag because the row still overpromises whenever a waiting New form exists.
2. A reflex second Enter tap happens naturally when the first press does not open the chosen session, and held-key
   repeat suppression does not stop a separate second keypress. On an empty query with one session listed, landing on
   Quick launch can immediately launch a saved command whose side effects deleting the session does not undo; when other
   sessions remain, landing on a neighbor can drop the user straight into the wrong live terminal. Checking
   `crates/gui/farhelm-gui/src/session_list/quick_switcher.rs` showed that a "nothing highlighted" state already exists:
   `selection()` returns `Option<Selected>`, `pick_selected()` ignores `None`, and the template list in the same dialog
   already clears selection when a held choice vanishes. Changing `position()` to return `Option<usize>` without a
   fallback branch is simpler than conditional fallback, unifies session and template behavior, and also covers a pushed
   host rename dropping the highlighted match. Pressing an arrow key afterward should continue from where the missing
   row stood rather than jumping back to the top.
3. All three members verified that `website/src/content/docs/docs/using/launch-templates.mdx` (lines 138–141)
   contradicts `R-FB2G4` and `launcher/entry.rs` by claiming a template without a folder uses "that host's last-used
   folder" rather than the open session's folder on the target host first (then last-used folder, then home). Unlike the
   outdated screenshot script (`scripts/docs-shots/start-a-session.py`), which already has a reminder in
   `website/docs-notes.d/launcher-recent-row-ids.md`, nothing outside this plan's report records the guide error, so it
   would stay wrong indefinitely without a direct docs fix or a `website/docs-notes.d/` note. On the `Cmd+J` template
   launcher, `quick_switcher.rs:chosen` (`R-WN9TW`) currently lets a newly arriving exact template name override an
   already-highlighted template until an arrow key is pressed; restricting exact-match preference (`R-PZRJ5`) to fresh
   choices (`self.choice.is_none()`, on open, query edit, or initial load) prevents a background push from redirecting
   an immediate Enter launch and simplifies `quick_switcher.rs` by removing `self.arrowed`. Because `R-WN9TW` is an
   existing written promise preserved by a test, Member A preferred leaving it alone (as the scenario requires a
   concurrent template creation matching the exact typed text within seconds) and Member B remained unsure whether a
   user typing a full name might welcome a late exact match. On the filtered-sidebar deleted-session gap, all three
   ended up rating it small in round 2 because `Cmd+K` refreshes on open and asking the helm first would slow every
   filtered pick.

## Where the members differed

- **Q6:** In round 1, A and C chose Option C (fix `"title"` → `"name"` now and leave the waiting-form behavior to its
  own queue item), while B chose `other` (`unsure`), proposing to also make the row announce a waiting failed New form
  and preserve the newly typed name. In round 2, B moved to Option C so the one-word fix is not coupled to the separate
  design question, making Option C unanimous; however, B kept `Limits: avoidable` on the waiting-form mismatch, making
  Q6 tentative.
- **Q7:** In round 1, the three members split three ways: A chose Option A (leave as is, assuming a "nothing
  highlighted" state was subtle new machinery), C chose Option B (clear highlight only when the last matching session
  disappears), and B chose `other` (clear highlight whenever the highlighted session disappears, even when other
  sessions remain). After verifying that `selection()` already returns `Option<Selected>` and the template list already
  uses empty selection, both A and C moved to B's position in round 2, making the broader rule unanimous and confident.
  Note on script comparison: the script's letter-comparison reported `no majority` on Q7 because all three final answers
  used `Option: other`, whereas in substance all three converged on the exact same decision. The best argument against
  clearing on all vanished rows is that a user who sees the refusal and wants the next session needs one extra arrow
  press.
- **Q8:** All three members chose Option B in both rounds and agreed unanimously on correcting the Launch templates docs
  page (and on leaving the filtered-sidebar deleted-session gap alone after B downgraded it from `avoidable` to `small`
  in round 2). They split 2–1 on the `Cmd+J` template launcher's background exact-match takeover: B raised it in round 1
  (while `unsure`) and C adopted it in round 2 (confident), whereas A stayed opposed because preferring an exact name is
  an existing written rule and the race requires a template with the exact typed name to be created while the list is
  open. Because of that 2–1 split and B's uncertainty, Q8 is tentative.

## Members' answers

### Q6: A, first answer

#### As the user

I type a name in the quick switcher, see "New session named …", and rest the pointer on it to check whether it starts
something right away. The help says "Open the session launcher with this title (won't start yet)". I get the answer I
wanted. "Title" instead of "name" might make me wonder for a second whether it's a different field, but I wouldn't be
stuck.

#### Decision

Fix it now, so the help says "name" like the row and the session launcher do.

#### Why

It is a one-word change. The tests refer to the sentence without quoting it, so none has to change. The right word isn't
in doubt either, because the row and the launcher already use it.

Keeping it in the queue means another round of reading and deciding, which costs more than the fix. It should go in the
same small wording change as Q1, Q3 and Q4, and its queue item should be removed there.

#### What the user would still run into

None.

#### Doubts

None.

Option: C Confidence: confident Limits: none

### Q6: A, final answer

#### As the user

I type a name, see "New session named …", and the help calls it a "title". I understand it, and it looks slightly
careless.

B describes something worse. If an earlier launch failed and its form is still waiting, choosing this row brings that
form back, and the name I just typed isn't used. I would care about that, but it's a different problem and changing this
word neither helps nor hurts it.

#### Decision

Change "title" to "name" now. Leave the waiting form to its own item in the review queue.

#### Why

The word is wrong in every case, and the right one is known. It's a single word, and no test has to change.

The waiting form needs real choices: what the row should say, where the typed name is kept, and what happens to it if
the old form is launched or discarded. B is unsure about part of that too. Tying a finished one-word fix to an open
design question would only delay the fix. The waiting form is already recorded, so nothing is lost by keeping them
apart.

#### What the user would still run into

None from this decision. The waiting-form problem exists today and stays in the queue, where it should be judged on its
own.

#### Doubts

None.

#### What changed

Nothing. B's point is a good one and deserves an answer, but in the item that already covers it. It isn't a reason to
hold back or enlarge this fix.

Option: C Confidence: confident Limits: none

### Q6: B, first answer

#### As the user

I type a new task's name in the switcher. The row says “New session named …” and the help calls that same value a title.
I'd guess they mean the same thing.

I'd care considerably more if I had an earlier failed launch waiting and selecting this row brought back that old task
with its old name, without explaining what happened to the new name I just typed.

#### Decision

Use “name” in the normal hover help. When an earlier launch is waiting, make the row and its help say that choosing it
returns to that launch, and preserve the name I typed so I can use it after dealing with the earlier draft.

#### Why

Changing the one word is worthwhile, but the existing help also makes a promise that Farhelm sometimes doesn't keep.

I checked the separate queued finding about dropped names. The launcher deliberately restores a waiting New form before
using the newly prepared draft. That protects the earlier work and its error. The switcher still advertises a new named
session, even after the earlier notice was dismissed.

The ordinary wording correction is trivial. Handling the waiting form needs a little more work, because the switcher
must know when its offer changes and retain the user's new input. That is justified by the risk of continuing the wrong
task.

#### What the user would still run into

The earlier draft still needs attention before starting the new one through this route. Supporting two independently
accessible New drafts would remove that inconvenience. It seems small given that it requires a previously unresolved
launch.

#### Doubts

I'm unsure whether retaining the new name across the earlier launch is worth the additional draft handling. Making the
actual offer explicit is clearly worthwhile.

Option: other Confidence: unsure Limits: small

### Q6: B, final answer

#### As the user

I type a name for a new session and hover over the matching action to see whether pressing Enter starts it immediately.
The help answers that question, although calling the name a title briefly makes me wonder whether those are different
things.

I'd expect the same word throughout the process.

#### Decision

Change the help to “Open the session launcher with this name (won't start yet)” now. Handle the separate problem of
reopening an earlier failed launch through its existing review item.

#### Why

The correct word is unambiguous. The row, the search hint and the launcher's Name field already agree. The correction is
straightforward and settles the wording item completely.

Restoring a waiting launch involves a different decision. Farhelm deliberately protects the earlier draft and its error.
Keeping a newly typed name available as well requires deciding where and for how long to retain it. That deserves
consideration independently of the vocabulary correction.

#### What the user would still run into

When an earlier failed launch is waiting, the row can still promise a new named session and reopen the old draft
instead, losing the newly typed name. This is avoidable. The separate fix should explain the actual offer and preserve
the new input. I would keep that finding open.

#### Doubts

None about correcting the wording separately.

#### What changed

A and C persuaded me to separate the two decisions. The waiting-form problem already has its own recorded finding, so
correcting the ordinary help now won't cause it to be forgotten. My concern about that behavior stands, but making the
wording correction depend on resolving it would unnecessarily couple the work.

Option: C Confidence: confident Limits: avoidable

### Q6: C, first answer

#### As the user

I open the quick switcher, type a name for a new session, and hover over "New session named …". The tooltip says "Open
the session launcher with this title (won't start yet)", even though the row itself, the search field placeholder, the
hint below it, and the session launcher all call it a "name". I would still understand what it does, so it would not
trip me up, though the mismatch looks mildly careless.

#### Decision

Fix the hover help in a tiny follow-up PR so it says "Open the session launcher with this name (won't start yet)".

#### Why

Consistent vocabulary builds trust and aligns with the maintainer's ruling to fix small wording mismatches cleanly. The
change is literally one word in one constant (`NEW_ROW_HELP` in `quick_switcher.rs`) plus removing the open queue file
`review_feedback_queue/switcher-field-says-name-starts-session.md`; existing tests reference the constant rather than
duplicating the string. Leaving a one-word fix sitting in the review queue for another triage pass adds more process
overhead than fixing it now (easily bundled with Q1, Q3, and Q4).

#### What the user would still run into

None.

#### Doubts

None.

Option: C Confidence: confident Limits: none

### Q6: C, final answer

#### As the user

I type a new session's name in the quick switcher and hover over "New session named …" to check whether pressing Enter
starts it right away. The tooltip says "Open the session launcher with this title (won't start yet)", using "title"
where the row, field, hint, and launcher all say "name". It is clear enough not to block me, just mildly inconsistent.

#### Decision

Fix only the wording mismatch now so the hover help says "Open the session launcher with this name (won't start yet)",
and leave the waiting failed-launch behavior to its separate queued item.

#### Why

Changing `"title"` to `"name"` in `NEW_ROW_HELP` (`quick_switcher.rs`) is a one-word constant edit with no test churn
and no design ambiguity, easily bundled with Q1, Q3, and Q4 while clearing
`review_feedback_queue/switcher-field-says-name-starts-session.md`. Member B is right that silently dropping a typed
name when an earlier failed New form returns is a more serious UX issue, but it is already tracked in
`review_feedback_queue/switcher-new-row-drops-typed-name.md` and involves real design choices across multiple entry
points (how to surface a waiting draft vs. a fresh name across `+`, switcher New, and `tl:` picks, and whether
preserving a second draft is worth the complexity). Expanding a one-word wording fix into that redesign mixes unrelated
scope and risks patching only one surface.

#### What the user would still run into

None from this wording fix. (The separate waiting-New-form issue remains until its own queue entry is triaged.)

#### Doubts

None.

#### What changed

Held Option C. Member B's point about waiting failed launches is real, but it is already tracked as its own queued
finding with open design tradeoffs (as B's own `unsure` reflects) and should not be folded into a one-word typo fix.

Option: C Confidence: confident Limits: none

### Q7: A, first answer

#### As the user

I open the quick switcher and type part of a name, and one session matches. While the switcher is open, that session is
deleted from another window or by an agent. I press Enter and read "That session is no longer available". If I press
Enter again, the session launcher opens with my text as the name and nothing starts. I'd close it and move on.

The worse version needs an empty search box and only one session in the whole list. There, a second Enter starts my
marked template. I'd be surprised to get a new session, but I could delete it, and nothing I had is lost.

#### Decision

Leave it as it is.

#### Why

This needs a session to disappear in the few seconds the switcher is open, to be the only one listed, and to be followed
by a second separate press. That's several unlikely things at once with a mild result. Holding Enter is already ignored,
and when other sessions are listed the highlight stays on a session.

The ruling on stray keys favors ignoring input that wasn't aimed at what it hits, but it accepts that a fresh press
looks deliberate. The fix would add a state where nothing is highlighted, which the arrow keys, redrawing and Enter
would all have to respect. That's a subtle addition for something almost nobody will meet.

#### What the user would still run into

- A quick second Enter, perhaps before reading the message, can open the launcher or start the marked template. Nothing
  fundamental requires this. Removing it takes the "nothing highlighted" state described above. A typical user won't run
  into it, and the result is easily undone.

#### Doubts

A fast double-tap could land before the message is read, so the second press isn't always as deliberate as the brief
says.

Option: A Confidence: confident Limits: small

### Q7: A, final answer

#### As the user

I narrow the switcher to the session I want and press Enter. It doesn't open, so I tap Enter again before reading why.
That second tap was still meant for the session I chose. I don't want it to start my marked template, open the launcher,
or put me in the session that happened to be next in the list, where I might start typing to the wrong agent.

#### Decision

When the highlighted session turns out to be gone, highlight nothing until I press an arrow, change the search or click
a row. This applies whether or not other sessions are listed. If a different row disappears, my highlight stays where it
is.

#### Why

The maintainer's ruling on stray keys is that a key counts only for what it was aimed at. A quick second tap here is
still aimed at the vanished session.

The situation is rare, and the harm is usually mild. That was my case for leaving it, together with the cost, which I
had overestimated. The switcher already remembers which session was chosen and already copes with having nothing
highlighted.

C's version fixes the worst outcome but keeps two rules: jump to a neighbor if there is one, otherwise highlight
nothing. The broader version has one rule, matches how the template list in the same dialog treats a vanished choice,
and should be no harder to build. An arrow press should continue from where the missing row was, not from the top.

A search that never matched anything should still highlight "New session named …", as today.

#### What the user would still run into

- After the refusal, I need one arrow press before Enter works again. This is necessary, because Farhelm can't tell a
  reflex tap from a deliberate one.

#### Doubts

The landed change moved the highlight to a neighbor on purpose, and someone might like that convenience. I think it was
chosen to avoid something worse, not because users want it.

#### What changed

I moved from leaving it alone to B's broader fix. I had called "nothing highlighted" a subtle new state, but the chair's
note and the code show that it already exists. I had also treated the second Enter as deliberate, while admitting in my
own doubts that it may come before the message is read.

Option: other Confidence: confident Limits: necessary

### Q7: B, first answer

#### As the user

I type enough of a session's name to narrow the switcher to one result and press Enter. Nothing opens immediately, so I
tap Enter again. I might make that second press before I've taken in the message that the session disappeared.

I'd be surprised to find myself creating a session. With an empty search, I'd be considerably more surprised if my saved
command had already started running.

#### Decision

When the highlighted session disappears, leave nothing highlighted until I use an arrow, edit the search or click a row.
Apply this even when another session remains, and preserve the highlight if a different row disappears.

#### Why

A second tap is an ordinary response to an apparent missed key. Ignoring held repeats doesn't address it. Quick launch
can execute a saved command without showing the launcher first, so the consequence can extend beyond opening an unwanted
dialog.

The same issue exists when another session inherits the highlight. The next Enter can put me in a terminal I never
chose, just as I'm about to type.

The switcher already remembers which session was selected, and its template search already accommodates a missing
choice. An explicit empty selection is simpler to explain than choosing a successor based on its position. Ordinary
searches with no matches should keep their convenient New default.

#### What the user would still run into

Someone who sees the refusal and immediately wants the next row must press an arrow first. Automatically selecting a
successor would save that keystroke but reintroduce the ambiguity. This only affects a choice that disappeared while the
switcher was open.

#### Doubts

None.

Option: other Confidence: confident Limits: small

### Q7: B, final answer

#### As the user

I highlight a session, press Enter and tap Enter again because it hasn't opened. The first press discovers that the
session disappeared.

If the second press starts my marked template, I could have a command running that I never intended to start. If it
opens a neighboring session, I could begin typing into the wrong terminal. I wanted the session I chose.

#### Decision

Clear the highlight whenever the highlighted session disappears. Keep the search and explanation visible, and let an
arrow, query edit or click choose what happens next. Preserve the highlight when a different session disappears.

#### Why

A second press is a real keypress, but Farhelm decides whether there is anything selected for it to act on. It needn't
guess whether I wanted a replacement.

The empty-search case is particularly consequential because deleting an accidentally launched session cannot undo
everything its command might already have done. Opening another session is usually less consequential, but it also hands
the keyboard to an unintended destination.

The switcher already supports an absent selection, and Enter already respects it. Applying that behavior whenever the
selected session disappears gives one predictable rule.

#### What the user would still run into

Someone who wants the neighboring session after a refusal needs an arrow press. Automatically choosing a neighbor would
save that press but restore the ambiguity. The inconvenience is small because it arises only when the selected session
disappears during the interaction.

#### Doubts

None.

#### What changed

A makes a good case that the immediate-launch scenario is uncommon. I disagree that its effects are necessarily
reversible. C establishes that clearing the selection is inexpensive. I would extend that protection to neighboring
sessions because they also receive keyboard input immediately.

Option: other Confidence: confident Limits: small

### Q7: C, first answer

#### As the user

I open the quick switcher and press Enter on the only session listed (or the sole session matching what I typed). That
session was just deleted elsewhere, so Farhelm refuses, removes the row, and shows "That session is no longer
available." Right after that, the highlight immediately jumps onto Quick launch (when nothing is typed) or "New session
named …" (when text is typed). If I double-tapped Enter or hit Enter a second time out of reflex before reading the
message, an empty search box immediately launches my Quick launch template—spinning up a new agent or sandbox I never
asked for while trying to switch to an existing session.

#### Decision

Plan a small follow-up so that when the last matching session disappears in the quick switcher, nothing is highlighted
until the user presses an arrow key, edits the search box, or clicks a row.

#### Why

When two or more sessions match, the switcher already moves the highlight to a neighboring session specifically so a
second Enter never lands on Quick launch or New. Failing to preserve that invariant when only one session was listed
exposes the user to an unchosen immediate launch on an empty query (and an unwanted launcher dialog on a typed query).
Per the maintainer's stray-input ruling, we only skip such guards when consequences are tiny and complexity is high;
here the consequence can be an unchosen session launch, and the fix is roughly 15 lines in `quick_switcher.rs`:
`selection()` already returns `Option<Selected>`, `pick_selected()` already ignores `None`, and the template list in the
same dialog already leaves nothing selected when a held choice vanishes. Changing `position()` to return `Option<usize>`
also protects against a host rename dropping the sole match.

#### What the user would still run into

If I actually want to run Quick launch or open New after the sole matching session vanishes, I need one arrow press, a
query edit, or a click before Enter works. That extra step is necessary so Farhelm can distinguish deliberate intent
from a reflex retry aimed at the vanished session.

#### Doubts

The empty-query Quick launch case requires having only one session in the switcher snapshot plus a concurrent deletion
plus a separate second Enter press, so a sensible person could view it as rare enough to skip; however, the typed-query
sole-match case is common and the fix is tiny.

Option: B Confidence: confident Limits: necessary

### Q7: C, final answer

#### As the user

I open the quick switcher and press Enter on a highlighted session that was just deleted elsewhere. Farhelm refuses,
removes the row, and shows "That session is no longer available." If I double-tapped Enter or hit Enter again out of
reflex before reading the refusal, I do not want Farhelm to immediately switch me into a neighboring session's live
terminal, open the session launcher, or fire my Quick launch template.

#### Decision

Whenever the currently highlighted session disappears in the quick switcher, leave nothing highlighted until the user
presses an arrow key, edits the search box, or clicks a row—even when other matching sessions remain. Keep the highlight
unchanged if a different row disappears, and keep the normal New/Quick launch default on ordinary searches with no
matches.

#### Why

Member B's insight improves on both Option A and Option B. Falling back to a neighboring session still lets a fast
second Enter land me in a different session's terminal I never chose, while falling back to Quick launch on an empty
query can immediately launch an unchosen session. Member A notes that adding a "nothing highlighted" state can be
subtle, but in `quick_switcher.rs` that state already exists: `selection()` already returns `Option<Selected>`,
`pick_selected()` already ignores `None`, and the template list in the same dialog already clears selection when a held
choice vanishes. Making `position()` return `Option<usize>` without a fallback branch is actually _simpler_ than Option
B's conditional fallback, unifies session and template behavior, and also protects against a pushed host rename dropping
the highlighted match.

#### What the user would still run into

After the highlighted session vanishes, if I want to open another listed session or run Quick launch / New, I need one
arrow press, query edit, or click before Enter acts. That extra gesture is necessary so Farhelm can distinguish
deliberate choice from a reflex second Enter aimed at the vanished session.

#### Doubts

None.

#### What changed

Changed from Option B to `other` (adopting Member B's rule). I had focused only on avoiding Quick launch/New when no
matches remain, overlooking that jumping the highlight onto a neighboring session has the same reflex-Enter hazard and
that always clearing the highlight on a vanished held session is actually simpler in code than conditional fallback.

Option: other Confidence: confident Limits: necessary

### Q8: A, first answer

#### As the user

I have a session open in one project and start my marked template with its shortcut. The template names no folder. The
documentation says the session will start in that host's last-used folder. It actually starts in the folder of the
session I'm looking at. If I relied on the page, my agent is now working in a different project than I expected, and I'd
think Farhelm was wrong.

#### Decision

Correct the launch templates page. It should say that the open session's folder is used first when that session is on
the same host, and only otherwise the host's last-used folder.

#### Why

I checked the page and the app, and the page is wrong. The app's behavior is sensible, so only the page should change.
The mistake is older than this plan. It is recorded only in this plan's report, with no note for the next documentation
update and no queue item, so it will probably be lost.

It is about one sentence. Ordinary code changes may not edit these pages, so it needs a small documentation change of
its own. A note for the next refresh would be the fallback.

The other leftovers need nothing:

- The broken "Start a session" screenshot script already has a note.
- The outdated comment on a test misleads nobody about the app.
- Picking a just-deleted session while the sidebar is filtered can still close the switcher and leave another session
  open. That needs a rare coincidence, and checking first would slow every pick.

#### What the user would still run into

- The filtered-sidebar case above. Nothing fundamental requires it, but removing it means asking the helm before opening
  a session. A typical user is unlikely to meet it, and nothing is lost.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q8: A, final answer

#### As the user

I press the shortcut for a template that names no folder. The guide says the session starts in the host's last-used
folder, but it starts in the folder of the session I'm viewing. My agent may be working in the wrong project because I
trusted the page.

For the template list, I'd have to type a template's exact name just as someone creates a template with that name. If it
then became highlighted, I'd probably think that was right, since it's what I typed.

#### Decision

Correct the launch templates page, and nothing more. It should say that the open session's folder comes first when that
session is on the same host, then the most recent folder used there, then the home folder.

#### Why

All three of us agree the page is wrong. Correct it directly as a small documentation change. If that isn't done now,
leave a note for the next documentation update, because nothing else records it.

I'd leave the template list alone. Preferring an exact name is a written promise. The case B describes needs a template
to be created in the few seconds the list is open, with exactly the name I typed. Pressing an arrow key already fixes
the choice in place.

The deleted session in a filtered list was considered in triage, which allowed either accepting the gap or asking the
helm first. The plan accepted it, because asking would slow every pick under a filter.

#### What the user would still run into

- With the sidebar filtered, picking a session deleted moments earlier can close the switcher, reset the filters and
  leave another session open. Nothing fundamental requires this. Removing it means asking the helm before such picks. A
  typical user is unlikely to meet it, because the deletion has to happen while the switcher is open. Nothing is lost
  unless they also type without noticing which session is showing.
- A template created elsewhere with exactly the typed name can take the highlight. This is avoidable too, but rare and
  arguably what the user asked for.

#### Doubts

B's worry about typing to the wrong agent is the most serious part of the filtered case. If people reported it, I'd
reopen it.

#### What changed

My choice is the same. I added the home folder to the correction, which B and C both mentioned. B's two other points
didn't persuade me, because each needs a coincidence within seconds, and one of them would reverse a written promise.

Option: B Confidence: confident Limits: small

### Q8: B, first answer

#### As the user

I use a template that starts an agent without specifying a folder. I have two projects on the same machine. The guide
says the last-used folder wins, but Farhelm starts beside the session I'm viewing. I could send an agent to work on the
wrong project.

I also expect a template I've seen highlighted to stay selected while I reach for Enter.

#### Decision

Correct the launch-template guide and repair the affected screenshot instructions during the next documentation update.
Keep an already highlighted template selected when a new exact match arrives in the template launcher.

#### Why

The guide is demonstrably wrong. The open session's folder on the target installation comes first, followed by the most
recent ordinary folder launch, then home. A direct launch uses the session open at the shortcut press. The screenshot
script also still looks for numbered rows that no longer exist. The existing documentation note covers that script.

The template launcher has a more consequential exception. Typing `build` can highlight `rebuild`. If a template named
`build` then appears, Enter switches to it without another keystroke. A new test explicitly preserves this behavior.
Exact matches should win when the user edits the query, while subsequent background changes should preserve the choice.

#### What the user would still run into

A deleted session can still be picked when a filtered, incomplete or failed listing cannot establish its absence. That
can clear filters or leave another session open. Avoiding this would require checking uncertain picks before completing
the switch. I'd investigate that separately, given the risk of typing into the wrong session.

#### Doubts

The preference for an exact match is an existing written promise. A user deliberately typing the full template name
might welcome a late exact match. I favor keeping the visible choice steady because Enter can immediately run a command.

Option: B Confidence: unsure Limits: avoidable

### Q8: B, final answer

#### As the user

I consult the launch-template guide before starting an agent directly. It tells me to expect the host's last-used
folder, but my session starts in the project I'm currently viewing.

In the template launcher, I type `build` and see `rebuild` highlighted. If a newly added template called `build` takes
its place just as I press Enter, a different command runs.

#### Decision

Correct the guide to describe the open session's folder on the target host as the first choice, followed by the most
recent ordinary folder and then home. Also preserve an existing template highlight across background changes, giving
exact names priority when I edit the search.

#### Why

The guide contradicts the actual folder choice. Record the correction for the next documentation refresh. The screenshot
problem already has a reminder.

Exact-name matching is useful when choosing among the results of my typing. A subsequent background change is a
different event. The current rule and test deliberately allow it to redirect Enter until an arrow has moved. I would
revise both, given that the newly selected template can run immediately.

#### What the user would still run into

With a filtered, incomplete or unreadable sidebar listing, picking a recently deleted session can still reset filters
and leave another session open. A fresh check of uncertain picks could prevent this. It requires a deletion during the
switcher's short lifetime and insufficient information to establish it, so I would leave that tradeoff alone.

#### Doubts

Someone who deliberately typed the full template name might prefer the newly arrived exact match.

#### What changed

I now rate the filtered-listing gap as small. A and C persuaded me that its circumstances make another check difficult
to justify. I retain the template recommendation because a background change redirecting a command has greater
consequences than a failed switch.

Option: B Confidence: unsure Limits: small

### Q8: C, first answer

#### As the user

I create a launch template that picks my agent and model but leaves the folder blank, and I read Farhelm's Launch
templates documentation to be sure where pressing its quick-launch shortcut will start the agent. The page explicitly
tells me Farhelm uses "that host's last-used folder". When I press the shortcut while viewing a session in another
folder on that same host, Farhelm actually starts the agent in my current session's folder instead—the opposite of what
the documentation promised.

#### Decision

Fix the Launch templates documentation page so it accurately states that a quick-launched template without a folder uses
the open session's folder when that session is on the target host, falling back to the host's last-used folder and then
home.

#### Why

Telling users the wrong working directory for a direct quick launch—which starts an agent immediately without showing
the launcher—can send them launching in the wrong project. `website/src/content/docs/docs/using/launch-templates.mdx`
(lines 138–141) contradicts `R-FB2G4` and `launcher/entry.rs`. Unlike the outdated screenshot script
(`scripts/docs-shots/start-a-session.py`), which already has a reminder in
`website/docs-notes.d/launcher-recent-row-ids.md` for the next docs refresh, this documentation error is noted only in
the plan report and nowhere the docs refresh reads, so it will otherwise stay wrong indefinitely. Fixing that one
sentence directly (or, if preferred, adding a docs note for the next refresh) is tiny. Everything else in the seven
landed commits is clean; the outdated test comment has no user effect, and the filtered-switcher deleted-session gap is
already an accepted tradeoff.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q8: C, final answer

#### As the user

First, I set up a launch template without a folder and read Farhelm's Launch templates guide to know where pressing its
quick-launch shortcut will run. The guide says it uses "that host's last-used folder", but Farhelm actually starts in my
currently open session's folder on that host, which could put an agent in the wrong project if I trusted the guide.
Second, I open the template launcher (`Cmd+J`), type a partial name so one template is highlighted, and reach for Enter
to launch it; if another window happens to create a template matching my exact text at that instant, Farhelm steals the
highlight and immediately launches the new template I never saw highlighted.

#### Decision

Make two small follow-ups: (1) correct the Launch templates documentation page so it states that the open session's
folder on the target host comes first before the host's last-used folder and home, and (2) update the template launcher
(`Cmd+J`) so a newly arrived exact match does not steal the highlight from an already-highlighted template.

#### Why

The Launch templates page (`website/src/content/docs/docs/using/launch-templates.mdx:138–141`) contradicts `R-FB2G4` and
is not recorded in `website/docs-notes.d/`, so it will otherwise stay wrong indefinitely (unlike the screenshot script,
which already has a docs note).

Member B also rightly flagged `Cmd+J`'s background exact-match takeover (`quick_switcher.rs:chosen`, `R-WN9TW`).
Preferring an exact match only when choosing afresh (`self.choice.is_none()`—on open, query edit, or initial load)
preserves `R-PZRJ5` in every user-driven case while preventing a background push from hijacking an immediate launch, and
_simplifies_ the code by removing `self.arrowed`.

#### What the user would still run into

Picking a deleted session while the sidebar is filtered (or past the cap / after a failed read) still closes the
switcher, may reset filters, and opens another session without saying the picked session was gone. Removing this is
avoidable (by asking the helm before closing, or adding post-close refusal reporting), but hitting it requires a
deletion during the few seconds after `Cmd+K`'s fresh read while a filter is on, nothing the user made is lost, and
querying the helm first would slow every ordinary filtered pick—so it is small.

#### Doubts

None.

#### What changed

Kept Option B and adopted Member B's `Cmd+J` background-push fix, which eliminates a genuine stray-Enter launch hazard
while simplifying `quick_switcher.rs` by removing `self.arrowed`. Updated `Limits` from `none` to `small` to note the
accepted filtered-sidebar deleted-session gap, while holding against Member B's `avoidable` rating because `Cmd+K`
fetches a fresh list on open and slowing every filtered pick for a brief concurrent-deletion race is the worse tradeoff.

Option: B Confidence: confident Limits: small
