# Follow-ups after keeping session actions, dialogs, and labels in step with session changes

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of replies-match-session-changes
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent fixes brought session actions, dialogs, labels, tunnels, and logs back in step with live changes to the session
list — so deleting, replacing, stopping, renaming, and grouping sessions act on what is currently shown, and sandboxes
and containers show their friendly sidebar label in the quick switcher, the Rename dialog, and the session's waiting
status line. Six follow-up questions came out of reviewing these changes:

1. **Remaining places showing a sandbox or container's generated name instead of the sidebar label:** While the sidebar,
   quick switcher, Rename dialog, and session waiting line now show the friendly label (such as a recipe or environment
   label like "dev sandbox"), other places still show a generated sandbox or container name (or alias) instead —
   including the unreachable-host card, the "From host" heading and tunnel note on a waiting agent approval dialog, the
   session-row hover card, bulk-action confirmations, and Replace's confirmation dialog for running without permission
   prompts. Should Farhelm leave those places as they are, defer them to later review, use the sidebar label on
   session-identifying cards while deciding how approval and confirmation dialogs should identify the host, or use the
   sidebar label everywhere?
2. **Creating a new group from marked sessions clears the marks when creation is refused:** When you mark several
   sessions in the sidebar and choose "New group", Farhelm clears your marks the moment you submit the name. If the
   group name is already taken (or creation is otherwise refused), the dialog stays open so you can type another name,
   but if you cancel out instead, all of your session marks are already gone even though nothing was created. Move to
   group, Mute, and Pin also clear marks immediately on submit. Should Farhelm leave this as is for good, defer it to
   later review alongside those other actions, or keep marks intact until New group (or all non-destructive actions on
   marked sessions) actually succeeds?
3. **Narrow overlap where Replace carries over an earlier pin, mute, or group setting if the original is deleted at the
   same time:** When you replace a session, Farhelm saves a copy of its pin, mute, and group settings before starting
   the replacement so they are not lost if the original session disappears mid-launch. If you unpin, unmute, or ungroup
   the original session during that brief launch window and someone else deletes the original session before the
   replacement finishes starting, the replacement receives the earlier setting instead of your toggle. Should Farhelm
   leave this overlap as is for good, or track live pin, mute, and group edits past a simultaneous Delete?
4. **A Stop that fails after the 20-second wait is only written to the log, not shown in Notifications:** When you stop
   a session and the host takes more than 20 seconds to reply, Farhelm stops waiting. If that late Stop finishes but
   leaves some of the session's terminal tabs unclosed, Farhelm now posts a notice to the Notifications bell — but if
   the late Stop itself fails, the failure is only written to Farhelm's log file, with nothing in Notifications to tell
   you the Stop failed. Late Restart and Rename failures behave the same way. Should Farhelm leave late Stop failures
   log-only for good, defer them to later review, or post late Stop, Restart, and Rename failures to Notifications?
5. **Quick switcher stays on "New session" if the only matching session vanishes and then reappears:** When the quick
   switcher is open and filtered to one matching session, if a change to a host's name or label makes that session stop
   matching your search, the highlight moves to "New session". If a second change makes that session match again while
   the switcher is still open, the highlight stays on "New session" rather than jumping back to the session. Should
   Farhelm leave this as is for good, or jump back to the returning session unless you moved to "New session" yourself?
6. **Anything else needed after these changes:** Beyond those five questions, does anything else in these changes need a
   fix, follow-up, or decision?

## As the user

1. I launch a session in a sandbox from my "dev" recipe. In the sidebar, quick switcher, and Rename dialog, Farhelm
   calls it "dev sandbox". Then I hover over that row — especially in compact view, where the hover card is the only
   place showing the host — or open it when the sandbox is unreachable, and Farhelm suddenly names a long generated
   machine name I do not recognize (and for a container, drops which host it runs on). At the same time, if I have two
   separate "dev sandbox" sessions and an agent asks for permission, or I am about to bulk-delete or run Replace without
   permission prompts on one host, seeing only "dev sandbox" does not tell me which of the two sandboxes I am trusting
   or deleting.
2. I mark eight scattered sessions in the sidebar, choose "New group", type "work", and press Enter. Farhelm tells me a
   group named "work" already exists. The dialog stays open so I can type a different name like "work-2" without
   re-marking anything — but I realize I already have a "work" group and want to move these sessions into it instead (or
   I cancel out after a marked session is deleted while a sidebar filter is on, so I can clear the filter and try
   again). I close the dialog, and all eight marks are already gone even though nothing was created, so I have to hunt
   down and mark all eight sessions again. Separately, if I move eight sessions into a group and then want to mute them
   too, their marks cleared after the move, so I have to mark them again for the second action.
3. I press Replace on a pinned or muted session. During the couple of seconds while the replacement is starting up, I
   unpin, unmute, or ungroup the original session — and in that exact same window, another window or agent deletes the
   original session before the replacement finishes starting. The new session shows up with the earlier pin, mute, or
   group restored, and I click once to toggle it back.
4. My laptop switches networks, or a remote host is slow, and I click Stop on an agent that is doing something I do not
   want. After 20 seconds, Farhelm gives up waiting and tells me the request is still running. I switch away to other
   work. Twenty-five seconds later, the dead connection or the host reports that Stop failed — and Farhelm tells me
   nothing, writing the failure only to a log file. I walk away believing the agent stopped while it may still be
   changing files. Late Restart, Rename, and session-creation failures go silent the same way, and the timeout message
   stays stuck on the session even after the action finishes or fails.
5. I open the quick switcher and type a filter that matches one session. While the switcher is open, a host's name or
   label changes so that session stops matching and the highlight moves to "New session", and a second change makes it
   match again. "New session" stays visibly highlighted the whole time; if I press Enter because I saw "New session"
   highlighted, it opens the New session form rather than jumping unexpectedly to the returning session, and if I want
   the returning session instead, I press Up or adjust my search.
6. I use a screen reader, mark three sessions, open "New group", and start typing a name. While I am typing, one of
   those sessions is deleted in another window. A warning appears on screen saying that session will be left out, while
   Create stays enabled — so when I press Enter from the name box, Farhelm creates a smaller group of two sessions
   without my ever hearing the warning. The same silence happens when a group name is refused, when all marked sessions
   vanish and Create stops working, or in the Rename dialog when the session I am renaming disappears and Save stops
   working. Separately, late Stop, Delete, or Replace notices in the Notifications bell still name my sandbox by its
   generated machine name rather than the sidebar label.

## Decision

1. **Remaining places showing a sandbox or container's generated name — confident:** Fix this in a follow-up to show the
   sidebar's friendly label on session-identifying cards (the session-row hover card and the unreachable-host card's
   main explanation, keeping the exact generated name in the unreachable-host card's troubleshooting line) and to show
   both the friendly label and the exact sandbox or container name (or alias) on approval dialogs (including the "From
   host" heading on a waiting approval, the tunnel note, and the opened approval card with its persistent permission
   choices), bulk-action confirmations, Replace's confirmation dialog for running without permission prompts, and
   Notifications bell notices (folded in from item 6). Keep exact names in diagnostics and destructive confirmations.
   Showing only the friendly label everywhere was turned down because two sandboxes from the same recipe share one
   sidebar label, so omitting the exact name on permission grants, bulk deletes, or Replace dialogs that skip permission
   prompts would hide which specific sandbox is affected and make a per-sandbox permission setting look recipe-wide.
   - _Limits:_ Two sandboxes from the same recipe still look alike on the hover card and unreachable-host card
     (avoidable by adding a short suffix as the Hosts view does; small, because the sidebar already shows the same label
     and each session's title and folder distinguish them). If you gave a sandbox an explicit alias, those two cards
     still show the friendly sidebar label rather than the alias, and the hover card omits the exact generated name
     (avoidable by showing both names there too; small, because it matches the sidebar, while the Hosts view, host
     details, and confirmations still show the alias and exact name). Showing both names makes approval headings,
     confirmations, and bell notices slightly longer, and the unreachable card's troubleshooting line keeps the exact
     name (necessary so two same-recipe sandboxes stay distinguishable for security, deletion, and troubleshooting).
2. **New group clearing session marks on refusal — tentative (recommendation):** Fix this in a follow-up so New group
   clears your session marks only after the group is actually created, leaving your marks intact if creation is refused
   and you cancel. (When a group name is already taken, the dialog already stays open so retrying with another name
   works today; this fixes losing marks when you cancel out.) Leave Move to group, Mute, and Pin unchanged for now
   instead of changing them in this follow-up. Changing Move to group, Mute, and Pin at the same time was turned down
   because they update each session one by one rather than all together — so some can succeed while others fail — and
   adding extra tracking to keep marks only on failed sessions would be wasted work if we later decide to keep marks
   after successful organizing actions anyway.
   - _Limits:_ After a successful Move to group, Mute, or Pin, your marks are still cleared, so chaining two organizing
     actions (such as moving sessions into a group and then muting them) requires marking those sessions again
     (avoidable by keeping marks after harmless organizing actions, with the tradeoff of leaving marks armed for a later
     bulk Stop or Delete; this avoidable limit matters enough in everyday organizing to keep the decision tentative). If
     a single session's Move to group, Mute, or Pin fails, that session also loses its mark (avoidable through a wider
     rule for actions on marked sessions; small here, because the error shows on the row and those actions rarely fail).
3. **Replace carrying over an earlier pin, mute, or group setting when deleted at the same time — confident:** Leave
   this overlap as is for good. Live edits made during Replace already carry over whenever the original session is still
   present when the replacement finishes; only the rare double overlap of toggling a setting off during startup while
   another window or agent deletes the original first restores the pre-edit setting. Tracking live edits past a
   simultaneous Delete was turned down because it adds much more complexity to prevent a harmless glitch that one click
   undoes.
   - _Limits:_ A pin or mute you just removed can return on the replacement, a dissolved group can reappear, or the
     replacement can join a newly created group with the same name — and the same thing can happen if the sidebar's
     session list hits its display limit and drops the original session from view before the replacement finishes
     starting. A restored mute could temporarily suppress completion sounds until you notice, though waiting and
     approval alerts still appear (avoidable by tracking edit history past deletion; small, because it requires two rare
     events during one brief start and takes one click to undo with no lost work).
4. **Late Stop failures only logged instead of shown in Notifications — confident:** Report late failures and
   unconfirmed outcomes for Stop, Restart, Rename, and session creation in Notifications (along with clearing the stuck
   timeout message on the session where you ran the action and covering late failures when closing terminal tabs), so no
   timed-out action fails silently. This work is already on the work list as an existing item, so keep and carry out
   that item rather than adding a duplicate follow-up. Leaving late Stop failures log-only or deferred was turned down
   because believing an agent stopped when it may still be changing files is a serious silent failure, and Farhelm
   already reports late Delete and Replace outcomes in Notifications.
   - _Limits:_ Between the 20-second timeout and when the host replies or the connection is detected dead, Farhelm
     cannot yet report the outcome (necessary: the network has not answered). If the connection drops after a request
     was sent, Farhelm can only say that the outcome could not be confirmed (necessary: nobody knows whether the host
     completed it until it answers again). Quitting Farhelm before a late reply arrives prevents any notification
     (necessary: the app is closed).
5. **Quick switcher staying on "New session" after a sole match vanishes and returns — confident:** Leave this as it is
   for good. Once "New session" is visibly highlighted, it stays highlighted until you press an arrow key or edit your
   search. Jumping the highlight back to a returning match automatically was turned down because moving the highlight
   off a visible "New session" row could hijack Enter from someone who meant to choose it, and the two opposite host
   changes needed to trigger it during one switcher opening are extremely rare.
   - _Limits:_ If a sole matching session vanishes and reappears while the quick switcher stays open, you have to press
     an arrow key or change your search to pick it again, and pressing Enter without checking the highlight opens the
     New session form instead (avoidable by remembering whether "New session" was highlighted automatically; small,
     because two opposite host changes during one brief opening are rare, "New session" stays visibly highlighted, and
     opening the form starts nothing and closes with Escape).
6. **Anything else — confident:** Fix this in a small accessibility follow-up (which can be done together with item 2)
   so the Rename and New group dialogs speak their left-out-session, unavailability, and refusal messages live to screen
   readers as they appear, and fold Notifications bell notices into item 1's sandbox-naming follow-up. Do not add a
   separate follow-up for New group failing when a sidebar filter or display limit hides a deleted session: normally,
   Farhelm sees when a marked session is deleted while you are typing a group name, warns you, and leaves it out, but
   with a filter or display limit hiding other sessions Farhelm cannot tell whether a hidden session was deleted or
   merely hidden, so it still tries to include it and creation fails. Teaching the helm to tell deleted sessions apart
   from hidden ones and report them back requires extra tracking, and once item 2 keeps your marks intact, cancelling
   and retrying recovers cleanly without re-marking. Leave two remaining minor behaviors alone as well: a session whose
   slow Delete fails after the timeout still gets passed over when Farhelm automatically picks the next session to show
   you (clicking it directly still opens it), and if you check "Don't ask again" while replacing a session that has
   already left the sidebar and is not open, saving that host preference without showing a confirmation notice stays as
   previously accepted.
   - _Limits:_ While a sidebar filter or session-list display limit hides some sessions, a session deleted mid-typing
     can still cause New group to fail until you cancel and reopen New group or clear the filter (avoidable by having
     the helm report which specific sessions were deleted; small once item 2 preserves marks, because a simultaneous
     deletion while typing a name is rare and recovery takes a few seconds). Other action results elsewhere in the app
     are still not spoken live to screen readers (avoidable and already tracked separately; small for these changes,
     though meaningful for screen-reader users overall). A session whose slow Delete later fails stays passed over when
     Farhelm automatically picks the next session to open, until you delete it again or reconnect (avoidable by
     resetting that exclusion when the late failure arrives; small, because clicking the session still opens it directly
     and Notifications reports the failure).

## Why

1. Showing two unrelated names on a sidebar row and its own hover card or unreachable-host card makes users distrust
   labels, and compact rows currently drop a container's host machine. Reusing `environment::host_name` in
   `crates/gui/farhelm-gui/src/session_list/summary.rs` (`Summary::of`) and
   `crates/gui/farhelm-gui/src/session_pane/unavailable.rs` (`Notice::of`, keeping the exact name in its diagnostics
   line) is cheap and restores consistency. By contrast, dropping the unique resource name on approval dialogs
   (`approvals/region.rs` `waiting_header`, `approvals/model.rs` `LeadNote::Tunnel`, and the opened approval card with
   its persistent "Always allow on … only" choices), bulk confirmations (`session_list/bulk.rs`), Replace's
   permission-free prompt (`session_list/replace_yolo.rs`), or Notifications bell notices (`rail_notices.rs`, which also
   renders `host.name` raw for slow Delete/Replace/Stop notices) would hide which specific sandbox is affected when two
   sandboxes share a recipe label (`R-3YMM2`, `R-MVW5B`, `CONTRACT/hosts-ui.md`). Showing both names there preserves
   recognition without losing unambiguous identification.
2. Checking `crates/gui/farhelm-gui/src/session_list/rename.rs` (`RenameEditor::save`) and `groups_tests.rs` corrected
   the brief's premise: a refused New group already keeps the dialog open with its target list intact, so retrying with
   another name works today; mark loss happens when cancelling out (for example, to move those sessions into the
   existing group or clear a filter). New group is a modal dialog sending one indivisible local helm write, so moving
   `clear_marks` into `Outcome::Done` is a ~5-line change with no concurrency edge cases (updating one test and written
   rule). Move to group, Mute, and Pin in `session_list/marking.rs` (`apply_metadata`) instead dispatch independent
   fire-and-forget per-row requests; clearing only succeeded rows while retaining failed ones and respecting newer
   selections requires new async completion and mark-revision tracking, and reopens a rule the maintainer confirmed on
   2026-12-20 (`failed-bulk-rows-lose-their-marks`) before ordinary triage of
   `review_feedback_queue/small-marked-actions-clear-the-marks.md` settles whether successful metadata actions should
   keep marks at all (`R-EG5RF`).
3. Inspecting `crates/farhelm-helm/src/sessions.rs` (`OriginalState`, `finish_replacement`) and `store.rs`
   (`inherit_viewer_state`) confirms that live pin, mute, and group edits made during Replace startup already carry over
   whenever the original session is still listed when Replace finishes; `OriginalState` is only a fallback when Delete
   removes the original first. Distinguishing user clears from Delete cleanup would require deletion tombstones or
   causal edit tracking across three tables — heavy state machinery for a double-coincidence overlap that loses no work
   and takes one click to fix.
4. SSH keepalives (~45 s) and chat-view Restart's post-stop spawn window routinely outlast the 20-second reply bound, so
   writing late failures only to logs via `log_late_failure` violates the maintainer's 2026-12-24 no-silent-failures
   ruling (`2026-12-24-no-silent-failures.md`) and leaves users believing an agent stopped while it may still be active.
   Most of the plumbing already landed in commit `00be9a2e7` (`await_reply_or_expiry`, `retain_late_report`, and
   `"Stop failed on "` / `"Could not confirm Stop on "` in `rail_notices.rs`). `TODO.md` already has an entry covering
   late failures and unconfirmed outcomes of Stop, Restart, Rename, and session creation in the Notifications bell
   (covering `review_feedback_queue/timed-out-action-line-never-settles.md` and
   `review_feedback_queue/late-restart-launch-failure-only-logged.md`), so keeping and executing that entry fixes the
   whole timeout-reporting pattern once without duplicating it.
5. `crates/gui/farhelm-gui/src/session_list/quick_switcher.rs` fetches the session list once when opened
   (`Read::Loaded`), so session updates cannot make a match disappear and return; triggering this requires two opposite
   host-registry updates (such as a host alias changing away from the query and back) during one brief switcher opening.
   Leaving "New" selected once drawn honors acting on what is visibly highlighted on screen instead of risking hijacking
   Enter, and avoids hidden state distinguishing automatic from manual selection of "New".
6. In `crates/gui/farhelm-gui/src/session_list/rename.rs`, `rename-left-out`, `rename-unavailable`, and `rename-refusal`
   all render `HostSentence` without `.announced(Live::Polite)`, even though `screen-readers-hear-changes` added that
   helper and `prompt.rs` and `launcher/view.rs` already use it. When one of several marked sessions vanishes during New
   group, Create stays enabled and focus stays in the text box, so a screen-reader user pressing Enter silently creates
   a smaller group; a refused name also leaves Create enabled without announcing the error. Three
   `.announced(Live::Polite)` calls plus tests close a real silent-surprise gap cheaply, matching the maintainer's
   preference for inexpensive accessibility fixes. Folding `rail_notices.rs` into Q1 removes the last raw generated
   sandbox name. By contrast, letting New group drop deleted sessions under a filter or list cap would require
   `groups.rs` (`create_group`) and `sessions.rs` (`viewer_session`) to track host cache completeness and return
   structured proven-gone targets so truncated or disconnected caches never silently shrink a group — disproportionate
   complexity once Q2 keeps marks intact (and a deleted session also leaves a filtered list, so cancelling and reopening
   New group already drops it). The remaining report leftovers (a failed timed-out Delete leaving its session skipped by
   automatic selection, Replace's unnotified "Don't ask again" save when neither listed nor open, and internal
   `put_back`/`take_off` steps) do not warrant follow-ups.

## Where the members differed

- **Q1:** All three members agreed unanimously and confidently on Option C from round 1, each proposing friendly labels
  on the unreachable-host and hover cards and both names on approval dialogs, bulk confirmations, and Replace's
  permission-free question. Member A also caught that Notifications bell notices (`rail_notices.rs`) show raw generated
  sandbox names and belong in Q1, and Member B noted the opened approval card and its persistent permission choices
  should follow the same rule.
- **Q2:** All three members chose Option C from round 1 and independently corrected the brief's premise (the New group
  dialog already stays open on name conflict, so retrying another name works; mark loss happens on cancel). In round 1,
  A and C scoped the fix to New group only (`Limits: small`), while B proposed applying "clear on success / keep marks
  on failed rows" to Move to group, Mute, and Pin too and flagged clearing marks after a _successful_ Move, Mute, or Pin
  as an avoidable limit that matters (`Limits: avoidable`). In round 2, B narrowed its scope to New group only after A
  and C showed that Move, Mute, and Pin are fire-and-forget per-row writes (and A noted the maintainer confirmed on
  2026-12-20 that failed bulk rows lose marks, tracked separately in `failed-bulk-rows-lose-their-marks`), making the
  New-group-only scope unanimous. B kept `Limits: avoidable` because having to re-mark sessions to chain two
  organizational actions (such as Move then Mute) is a plausible everyday annoyance, while A and C treated that as small
  and owned by ordinary triage of `small-marked-actions-clear-the-marks.md`. That `Limits: avoidable` verdict keeps Q2
  tentative. The best argument against keeping Q2 narrow is B's point that chaining organizational actions is ordinary
  work and losing marks on partial failure remains frustrating.
- **Q3:** All three members agreed unanimously and confidently on Option A from round 1.
- **Q4:** All three members agreed unanimously and confidently on Option C from round 1. Member A also spotted that
  `TODO.md` already has an entry covering late failures and unconfirmed outcomes for Stop, Restart, Rename, and session
  creation in Notifications, so the action is to execute that existing entry rather than adding a second one.
- **Q5:** All three members agreed unanimously and confidently on Option A from round 1.
- **Q6:** In round 1, A and C chose Option A (nothing else needed beyond Q1–Q5, with A folding `rail_notices.rs` into
  Q1), while B chose Option B for two items from the report: (1) letting New group drop confirmed-missing sessions even
  under a sidebar filter or list cap, and (2) adding live screen-reader announcements in Rename and New group. In round
  2, A and C both moved to Option B on screen-reader announcements — recognizing that when some targets vanish or a name
  is refused, Create stays enabled and focus stays in the text field, so screen-reader users get no warning — and C
  adopted A's `rail_notices.rs` addition to Q1. Meanwhile, B dropped the filtered-list New group protocol follow-up once
  Q2 preserves marks on cancel, making Option B (live screen-reader announcements in Rename and New group plus bell
  notices in Q1, without a filtered-list New group follow-up) unanimous and confident. The best argument against leaving
  the filtered-list case out is B's round-1 point that filtering to one host is ordinary work and still forces a cancel
  and retry if a session disappears while naming a group.

## Members' answers

### Q1: A, first answer

#### As the user

I hover over a session, and its sandbox is called `farhelm-sess-…`. The row beside it says "dev sandbox". When that
sandbox becomes unreachable, the card names something I've never seen. I'd wonder whether it's the same machine. I want
one name wherever Farhelm tells me about a session. When I approve or delete something and have two "dev sandbox"
sessions, I also want to know which one it is.

#### Decision

Use the sidebar's name on the unreachable-host card and the hover card. On approvals, bulk confirmations and Replace's
question, show the sidebar's name together with the alias or exact name.

#### Why

The sidebar is where I learned the name, so the other places should match it. The title and folder already identify the
session, so this is confusing rather than dangerous.

The label alone isn't enough where I grant something, because sandboxes from the same recipe share it. That's why I
reject D.

The shared naming helper exists, so the two cards are cheap. The rest is mostly wording.

The list also misses a place. Notices in the bell about a slow Delete, Replace or Stop use the generated name too
(`rail_notices.rs`). Include them, with both names, because the session may be gone by then.

#### What the user would still run into

- Two sandboxes from one recipe look alike on the two cards. This is avoidable by adding the short suffix Hosts uses.
  It's small, because the sidebar does the same and the title and folder differ.
- An alias I chose no longer appears on those cards. This is avoidable by showing both names. It's small, because Hosts
  still shows the alias.

#### Doubts

Two names could crowd the narrow waiting-approval line. The short suffix may be enough there.

Option: C Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I choose “dev sandbox” in the switcher and land on a connection error naming something I've never heard of. I'd wonder
whether I opened the wrong session. If two sandboxes came from the same recipe, I'd also want to know which one I'm
about to give permission to run commands without asking.

#### Decision

Use the sidebar label on the hover card and unreachable-host card. Show that label alongside the specific host name or
alias in approvals, tunnel explanations, bulk confirmations and Replace's permission question. Keep exact resource names
in diagnostics and destructive confirmations.

#### Why

The label tells me what I'm working on. The specific name distinguishes two instances of it. Both matter when granting
permission, especially when the answer changes what Farhelm will allow on that host in future.

Farhelm already has both kinds of names. The sidebar helper supplies the friendly label, and the approval records
identify the requesting host independently of the displayed name. The same rule should cover the opened approval card
and its persistent permission choices, too.

#### What the user would still run into

Two sessions can still say “dev sandbox” in the sidebar. Their titles and folders usually distinguish them, and the
questions show the specific host. Adding an instance identifier to every sidebar row would remove that ambiguity at the
cost of more clutter.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I launch a session in a sandbox from my "dev" recipe. In the sidebar, quick switcher, and Rename dialog, Farhelm calls
it "dev sandbox". Then I hover over that exact row—especially in compact view, where the hover card is the only place
showing the host—or open it when the sandbox is unreachable, and suddenly Farhelm shows a long generated name like
"farhelm-sess-a1b2c3" (and for a container, omits which host it runs on). On the other hand, if I have two separate "dev
sandbox" sessions and an agent asks for permission or I am about to bulk-delete or turn off permission prompts for one
host, seeing only "dev sandbox" would not tell me which sandbox I am trusting or deleting.

#### Decision

Plan a follow-up to show the sidebar's friendly label on session-identifying cards (the session-row hover card and the
unreachable-host card's main explanation, keeping the exact name in its diagnostics line), and show both the friendly
label and the exact resource name (or alias) on approval dialogs, bulk-action confirmations, and Replace's
permission-free confirmation.

#### Why

Showing two unrelated names side by side on a row and its own hover card makes users distrust labels, and compact rows
lose the container's host machine today. Reusing `environment::host_name` in `Summary::of` and `Notice::of` fixes those
directly and matches the maintainer's earlier naming rulings.

By contrast, Option D would be unsafe: two sandboxes from the same recipe share one sidebar label ("dev sandbox").
Dropping the unique resource name on an approval card ("Always allow on … only"), Replace's "don't ask again on …"
prompt, or a bulk Delete would hide which specific sandbox is affected and make a per-sandbox permission setting look
recipe-wide. Showing both names there preserves recognition from the sidebar without sacrificing unambiguous
identification (`R-3YMM2`, `R-MVW5B`), and pairs cleanly with the queued approval-card local-host fix.

#### What the user would still run into

- Approval, bulk, and Replace confirmation host names are slightly longer when showing both the label and the exact
  name, and the unreachable card's diagnostics line still shows the exact name. Both are necessary so two same-recipe
  sandboxes stay distinguishable for security, deletion, and troubleshooting.
- If you gave a sandbox an explicit alias, session-identifying cards still show the recipe label (matching the sidebar)
  rather than the alias, and the hover card omits the raw resource ID. Avoidable by redesigning how aliases appear on
  session rows or adding another hover line; small because it matches the sidebar and Hosts/details/confirmations still
  show the alias and exact name.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I mark eight sessions, choose New group and type "backend", which already exists. The dialog stays open, so I can type
another name and press Create again without marking anything. The brief is wrong about that.

What I may really want is to put them in the existing "backend" group. I cancel to do that, and all eight marks are gone
even though nothing happened. That's annoying.

#### Decision

New group keeps the marks until the group has been made. If it's refused and I cancel, my sessions are still marked.
Leave Move, Mute and Pin as they are here.

#### Why

A refused action changed nothing, so it shouldn't cost me my selection. Moving the sessions to the group that already
has the name is the obvious next step.

The fix is very small: clear the marks when the request succeeds instead of when it's sent. The dialog blocks the list
meanwhile, so few new states appear. One test and one written rule change.

The argument about forgotten marks doesn't apply. I've just been told that it failed, and the bar still shows how many
are marked.

Whether marks should survive a successful Move, Mute or Pin is a different question with a real tradeoff. It can stay in
the queue.

#### What the user would still run into

- After a successful move, I must mark the sessions again to mute them too. This is avoidable by keeping marks after
  harmless actions. It's small, because one action is the usual case and nothing is lost.
- If a single Move, Mute or Pin is refused, that session loses its mark. This is avoidable by the same rule. It's small,
  because the refusal shows on its row and these rarely fail.

#### Doubts

If the maintainer wants one rule for all marked actions, this should wait for that decision.

Option: C Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I mark eight sessions, choose New group and type "work", which is taken. I could try another name in the same dialog,
but now I'd rather use the existing "work" group. I cancel, and all eight marks are gone although nothing happened.

Later I move eight sessions into a group and think of muting them too. I have to mark them again. That's a small
nuisance, and at least the first action worked.

#### Decision

New group keeps my marks until the group has been made. Leave Move, Mute, Pin and the other small actions to the queued
item about them.

#### Why

New group is one request that either happens or doesn't. When it's refused, nothing changed, so losing the selection has
no upside. The fix is tiny.

The others send one request per session, so some can succeed while others fail. Marks for that case already have a rule:
after a bulk Stop or Delete, failed sessions lose their marks as successful ones do. The history file records that the
maintainer confirmed this on 2026-12-20. Another queued item, `failed-bulk-rows-lose-their-marks`, asks to change it.

Member B's rule may well be better, but it should be decided for all marked actions together. Otherwise a failed Mute
would keep its mark and a failed Stop wouldn't.

#### What the user would still run into

- After a successful Move, Mute or Pin, I must mark the sessions again for a second action. This is avoidable by keeping
  marks after harmless actions, which would leave them armed for a later Stop or Delete. It's small, because one action
  is the usual case, the action worked and nothing is lost.
- A session whose Move, Mute or Pin fails loses its mark. This is avoidable through the wider rule. It's small, because
  the reason shows on its row and these changes rarely fail.

#### Doubts

Someone who often reorganizes many scattered sessions would find the first limit more than small. The queued item keeps
that question open.

#### What changed

My decision didn't change. Member B is right that a failed session has a good claim to its mark. But that reopens a rule
the maintainer confirmed, and I hadn't noticed that in the first round. It makes me surer that the wider change
shouldn't ride along here.

Option: C Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I mark eight sessions and try to create a group called Work. Farhelm says that name is taken. I can already type another
name and retry in the same dialog. The problem comes when I realize I want the existing Work group instead. I close the
dialog and have to find all eight sessions again.

#### Decision

Clear marks on success for New group. Apply the same rule to Move to group, Mute, Pin and similar actions, retaining
marks on sessions whose changes failed or were refused. Respect any newer selection I make while waiting.

#### Why

A refusal shouldn't cost me the selection I need to correct it. Clearing successful targets still protects against an
unintended later bulk action.

The distinction matters because New group sends one request for the whole selection, while several other actions send
separate requests for each session. The latter can succeed on some rows and fail on others. Farhelm already has a
precedent for protecting newer marking choices when a batch finishes.

#### What the user would still run into

After a successful move, I'd still have to mark the sessions again to mute them together. That's a plausible annoyance
when organizing several sessions. Removing it would mean keeping marks after successful actions too, which would leave
those sessions selected for subsequent Stop or Delete. I'd keep that separate question in ordinary triage.

#### Doubts

Keeping marks after successful organizational actions is a reasonable alternative. The case for retaining them after
failure is much stronger.

Option: C Confidence: confident Limits: avoidable

### Q2: B, final answer

#### As the user

I mark eight sessions and try to create a group called Work. The name is taken. I can already type another name and
retry. But if I want to use the existing Work group instead, closing the dialog loses all eight marks.

I might also want to move those sessions into Work and mute them together. Having to find them all again after moving
them is frustrating.

#### Decision

Change New group to clear marks only after creation succeeds. Leave the broader selection policy for Move, Mute and Pin
to ordinary triage, including what happens when some requests fail.

#### Why

New group has a particularly straightforward fix. It makes one request, the whole selection succeeds or fails together,
and the dialog prevents me from changing the selection while I wait.

The other actions can succeed on some sessions and fail on others. Clearing successful rows as replies arrive requires
protecting subsequent marking choices. That work might be unnecessary if the broader decision is to retain marks after
successful organizational actions anyway.

#### What the user would still run into

Move, Mute and Pin still discard marks even on refusal. Chaining successful actions also requires rebuilding the
selection. Retaining marks after organizational actions would address both, with the tradeoff that a later bulk Stop or
Delete could act on forgotten marks.

Organizing several sessions and then muting them is plausible everyday work. Being in the review queue doesn't make the
inconvenience smaller.

#### Doubts

I don't know how often people chain these actions versus expecting their selection to clear.

#### What changed

The distinction between one indivisible request and several independent writes persuaded me to narrow this follow-up. I
still think the broader inconvenience deserves a decision.

Option: C Confidence: confident Limits: avoidable

### Q2: C, first answer

#### As the user

I mark eight scattered sessions in the sidebar, choose "New group", type "work", and press Enter. Farhelm tells me a
group named "work" already exists. The dialog stays open so I can still type a different name like "work-2" without
re-marking anything—but often my reaction is "oh, I already have a work group; let me cancel and move these sessions
into it instead" (or cancel to clear a filter after a missing-session error). When I close the dialog, all eight marks
are already gone even though nothing was created, forcing me to find and mark them again.

#### Decision

Plan a follow-up so New group clears your session marks only after the group is actually created, leaving your marks
intact if creation is refused and you cancel. Leave the broader question of whether Move to group, Mute, and Pin should
keep marks after succeeding to ordinary triage.

#### Why

Note one factual correction to the brief: in `rename.rs` (`RenameEditor::save`) and `groups_tests.rs`, a refused New
group keeps the dialog open with its target list intact, so retrying with a different name already works. The real loss
happens when you cancel after a name conflict or filtered missing-session refusal to move the sessions into the existing
group or clear the filter.

Clearing marks at dispatch has zero safety benefit here: New group is a modal dialog that blocks bulk actions while
open, and group creation is a local helm database write. Moving `clear_marks` into the `Outcome::Done` callback is
trivial, preserves safety after creation succeeds (no forgotten marks left armed for bulk Delete), and stops a failed
action from erasing the user's selection. Keeping marks after _successful_ Move, Mute, or Pin is a separate
convenience-versus-safety tradeoff already tracked in `small-marked-actions-clear-the-marks.md`.

#### What the user would still run into

- Move to group, Mute, and Pin still clear marks immediately when submitted (including if one target fails), so chaining
  two metadata actions still requires re-marking. Avoidable by tracking per-target completion or changing `R-EG5RF` to
  retain marks; small here because ordinary triage of `small-marked-actions-clear-the-marks.md` is already set up to
  settle that broader policy.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I mark eight scattered sessions in the sidebar, choose "New group", type "work", and press Enter. Farhelm tells me a
group named "work" already exists. The dialog stays open so I can already type another name like "work-2" without
re-marking anything, but if I decide to cancel and move those sessions into the existing "work" group instead (or cancel
to clear a filter after a missing-session error), all eight marks are already gone even though nothing happened.

#### Decision

Plan a follow-up so New group clears session marks only after the group is actually created, leaving marks intact if
creation is refused and you cancel. Leave Move to group, Mute, and Pin to ordinary triage rather than changing them
here.

#### Why

Clearing marks only on success in New group is a ~5-line change in `rename.rs` (`Outcome::Done`) with no concurrency
edge cases, because the modal dialog blocks sidebar interaction while saving. It stays right no matter how triage later
rules on keeping marks after successful actions.

By contrast, Member B's wider scope for Move to group, Mute, and Pin adds real machinery prematurely: `apply_metadata`
in `marking.rs` fires independent per-row requests and immediately returns control to the user, so clearing only
successful rows while retaining failed ones and respecting newer selections requires new async completion and
mark-revision tracking. If ordinary triage of `small-marked-actions-clear-the-marks.md` decides to keep marks after
_successful_ Move/Mute/Pin altogether, that tracking would be thrown away.

#### What the user would still run into

- After a successful Move to group, Mute, or Pin, marks clear and chaining a second organizational action requires
  re-marking; if an individual row fails, its mark is also cleared (though its row shows the error). Both are avoidable
  by changing `R-EG5RF` or adding per-row completion tracking, and small here: one metadata action is the common case,
  nothing is lost, keeping marks after success carries a real forgotten-marks safety tradeoff, and ordinary triage
  already owns that policy question.

#### Doubts

None.

#### What changed

Held Option C, New group–only scope, and `Limits: small`. Checking `marking.rs` confirmed Move/Mute/Pin are
fire-and-forget per-row writes, so adding batch-style completion and revision tracking now risks wasted complexity
before `small-marked-actions-clear-the-marks.md` settles whether successful metadata actions should keep marks at all.
Keeping marks cleared after successful Move/Mute/Pin belongs in ordinary triage—which Member B also agrees with—so it
should not escalate Q2 as `avoidable`.

Option: C Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I press Replace on a pinned session, unpin the original while the new one is starting, and something else deletes the
original in those same moments. The new session comes up pinned. I can't picture this happening in ordinary work. If it
did, I'd unpin it and move on.

#### Decision

Leave it. In this rare overlap, the new session may have the group, pin or mute that the original had when I pressed
Replace.

#### Why

It needs two unlikely things during one start, and the result is visible and fixed with one click. No work or session is
lost.

What landed already covers the more plausible case, where the original disappears and the new session would have lost
its group, pin and mute. Closing the rest means following live edits through a start and past a Delete that erases them.
That adds subtle state to code that has to be reliable, for almost no benefit.

#### What the user would still run into

- A setting I had just removed comes back on the new session. This is avoidable by tracking edits during the start. It's
  small, because it takes both a last-second edit and somebody else's Delete, and one click undoes it.

#### Doubts

A restored mute could hide an alert for a while, which is the worst version of this. It's still too unlikely to change
the answer.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I replace a session, then unmute it while the replacement starts because I want to hear when the next turn finishes.
Meanwhile an agent deletes the original. The replacement comes up muted again. I might miss the completion sound before
I notice the bell icon.

#### Decision

Keep the current behavior. Preserve the original session's settings when it disappears during Replace, accepting that an
edit made during that overlap can be undone.

#### Why

Ordinarily, edits made during startup carry over. The difficult case requires both an edit and the original disappearing
before the settings are copied. Preserving the earlier settings is a useful fallback when deletion has cleared them.

A restored mute can hide new activity and suppress the turn-finished sound, but waiting and approval alerts still work.
The conversation and files are unaffected. Distinguishing intentional changes from deletion cleanup would require
tracking those changes across the launch and the different ways a session can disappear.

#### What the user would still run into

A pin or mute can return, a dissolved group can reappear, or the replacement can join a group that has since taken the
same name. A full session list evicting the original can also trigger the fallback. These are avoidable with extra
change tracking. They require overlapping events during one launch, and the settings remain editable.

#### Doubts

The cited council record was unreviewed, although the archived triage decisions confirm the maintainer dropped those 90
findings. My recommendation rests on the consequences here.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I choose Replace on a pinned or muted session. While the replacement is starting up over the next couple of seconds, I
simultaneously unpin, unmute, or ungroup the original session—and in that exact same window, someone else deletes the
original session before the replacement finishes starting. The new session shows up still pinned, muted, or in the old
group, and I click once to toggle it back.

#### Decision

Leave this race as is for good.

#### Why

From the user's point of view, this requires doing two unlikely things inside a single brief Replace launch (toggling a
setting on the session you are actively replacing while an external Delete removes it first), and the consequence is
harmless and undone in one click.

Inspecting `store.rs` (`inherit_viewer_state`) confirms that if the original session is still listed when Replace
finishes, the pre-captured `OriginalState` is ignored and any live unpin/unmute/ungroup is already honored. Closing the
remaining concurrent-Delete case would require recording deletion tombstones or tracking the cause of every pin, mute,
and group removal across three tables—substantial inherent complexity for a negligible, double-coincidence glitch. That
matches Farhelm's principle against investing heavy machinery in rare, harmless glitches.

#### What the user would still run into

- If you unpin, unmute, or ungroup a session during its own Replace launch and a concurrent Delete removes the original
  before the replacement finishes starting, the replacement gets the pre-toggle setting until you toggle it back.
  Avoidable by storing tombstones or causal edit history distinguishing user clears from Delete cleanup; small because
  it requires two rare events inside one start and takes one click to undo.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

My laptop changed networks. I press Stop on an agent that is doing something I don't want, and after 20 seconds Farhelm
says that Stop is still running. I move on. The Stop fails, and nothing tells me. I believe the agent stopped while it
keeps changing files. I would care about that a lot.

#### Decision

A Stop, Restart or Rename that fails late, or can't be confirmed, appears in Notifications with the session, the host
and the reason. This work is already on the maintainer's list, so do that and don't add a second entry.

#### Why

A false belief that an agent has stopped is the harmful kind of silence. The maintainer has called telling the user
"pretty much a basic principle".

`TODO.md` already has "Report late failures and unconfirmed outcomes of Stop, Restart, Rename, and session creation in
the Notifications bell". It covers both queue items, the timeout messages and the stale red line. It came from the
review of `deletes-finish-or-say-why`.

The cost is moderate. The bell already carries late Delete and Replace failures, and it already has the words for a
failed or unconfirmed Stop. This plan made the remaining step smaller, so I'd do the entry soon.

#### What the user would still run into

- After a lost connection, Farhelm may only be able to say that it doesn't know whether the Stop happened. This is
  necessary, because nobody can know until the host answers again.

#### Doubts

None about the outcome. I chose C because it describes the result I want, but the only action needed is to keep the
existing entry.

Option: C Confidence: confident Limits: necessary

### Q4: B, first answer

#### As the user

I press Stop just as my laptop changes networks. Twenty seconds later Farhelm tells me the request is still running. I
switch sessions. If the host eventually refuses, I need to know the agent may still be working. I shouldn't have to
inspect a log or guess whether to press Stop again.

#### Decision

Schedule a follow-up for late Stop, Restart and Rename failures. Put the outcome in Notifications, correct the message
where I acted, and distinguish a known failure from an outcome Farhelm couldn't confirm.

#### Why

The current behavior tells me about a terminal tab that stayed open after a successful Stop, yet gives me less
information when Stop itself fails. The latter can matter considerably more.

Delete and Replace already distinguish failed and unconfirmed outcomes and retain them in Notifications. Use that
precedent. Address the stale timeout messages alongside these notices, so a successful operation doesn't keep saying
it's underway and a newer attempt isn't overwritten by an older reply.

The queued reports also identify the same problem for launches and terminal tabs. Include those paths in the follow-up,
particularly launches that leave no session row.

#### What the user would still run into

If the connection dies after a request may have reached the host, Farhelm might never know whether it took effect. It
should say that plainly and show whatever the next reliable session update establishes.

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

My laptop switches Wi-Fi networks, or a remote host is slow, and I click Stop on a running agent. After 20 seconds,
Farhelm gives up waiting and shows a red message claiming the request is still being carried out. Twenty-five seconds
later, the dead connection or the host reports that Stop failed—and Farhelm tells me nothing at all, only writing to an
internal log. I walk away thinking the agent stopped when it may still be running. Restart, Rename, and launches fail
silently the same way, and even when a late action succeeds, the red timeout line stays stuck on the session.

#### Decision

Plan a follow-up to report late failures and unconfirmed outcomes for Stop, Restart, and Rename in Notifications—and
fold in the two open queue items covering late launches and terminal tabs plus clearing and softening the stale timeout
line—so no timed-out action fails silently or leaves false text on screen.

#### Why

Silent failure here is common and consequential: SSH keepalives take ~45 seconds to notice a silently dropped link
(longer than the 20-second reply bound), and a chat-view Restart's 20-second spawn timer starts after stopping the old
agent, so spawn failures routinely miss the reply bound. Telling the user an action is still running and then dropping a
failure into logs directly violates "don't fail silently" and the maintainer's 2026-12-24 ruling
(`2026-12-24-no-silent-failures.md`).

Most of the machinery already exists from PR 3: `stop_session` already uses `await_reply_or_expiry` and
`retain_late_report`, and `rail_notices.rs` already defines `"Stop failed on "` and `"Could not confirm Stop on "`.
Bundling the two existing `high`-bucket queue items (`timed-out-action-line-never-settles.md`,
`late-restart-launch-failure-only-logged.md`) fixes the whole timeout-reporting pattern once instead of leaving Launch,
tab actions, and stuck red lines behind.

#### What the user would still run into

- Between the 20-second timeout and when the host replies or the connection is detected dead, Farhelm cannot yet tell
  you the outcome (necessary: the network has not answered).
- If the connection dies after a request was sent, Farhelm can only report that the outcome could not be confirmed
  (necessary: nobody knows whether the host completed it).
- Quitting Farhelm before a late reply arrives prevents any notification (necessary: the app is closed).

#### Doubts

None.

Option: C Confidence: confident Limits: necessary

### Q5: A, first answer

#### As the user

I open the quick switcher, type until one session matches, and press Enter within a second or two. For this to matter,
that match must vanish and come back while I'm looking at it. I can't think of a realistic case. If it happened, I'd see
"New" highlighted, and pressing Enter would only open the New session dialog, which I can close.

#### Decision

Leave it. "New" stays selected until I move the selection or change what I typed.

#### Why

A highlight that stays where it is seems right. Moving it back by itself could send my Enter to something I wasn't
looking at, which is the problem this plan fixed.

It takes two host updates during one short visit. The switcher reads its sessions once per opening, so an update can
only change whether a session still matches by its host's name. The mistake costs one Escape, and nothing is started.

The fix would be small in lines, but it adds a hidden difference between "New because you chose it" and "New because
nothing else was left".

#### What the user would still run into

- After such a double change I have to press an arrow key or click to get back to the session. This is avoidable by
  remembering why "New" was selected. It's small, because it's very rare, visible and harmless.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I'm searching for a session by its sandbox label. The match disappears and New becomes highlighted. If the session comes
back, I might still want it. But I might also have read “New session named…” and decided to press Enter on that.

#### Decision

Keep New selected while it remains visibly highlighted. Let me move back to the returning session with the arrow keys or
change the search.

#### Why

The highlight is the clearest indication of what Enter will do. Farhelm can't tell that I accepted an automatic
selection just by looking at it. Remembering whether I pressed an arrow would miss that case.

The switcher reads the session list once per opening. The reported sequence needs changes to the host information that
affect matching while the switcher remains open. A session removed after Farhelm discovers it's actually gone doesn't
simply reappear on the next update.

Choosing New only opens the launcher. It doesn't start a session or spend resources.

#### What the user would still run into

Someone watching the returning match rather than the highlight might open New by mistake and have to dismiss it and
reopen the switcher. Remembering the previous matching session could prevent that particular surprise, at the cost of
moving the highlight away from New for someone about to choose it. The short window and harmless outcome make this
small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

I open the quick switcher and type a filter that matches one session. While the switcher stays open, a host rename makes
that session stop matching so the highlight moves to "New session", and then a second host rename brings that same
session back. The "New session" row stayed highlighted in front of me the whole time, and if I press Up or edit my
search I can pick the returning session; meanwhile, if I saw "New session" highlighted and pressed Enter, it does what
was highlighted on screen instead of jumping at the last instant.

#### Decision

Leave the quick switcher's behavior as is for good.

#### Why

Checking `quick_switcher.rs` confirms the switcher fetches the session list once when opened (`Read::Loaded`); sessions
themselves never vanish and reappear from session updates. The only way a single match disappears and returns during one
switcher opening is two opposite host-registry updates while the dialog is open (for example, a host alias changing away
from your query and right back again, since a simple disconnect keeps the host entry).

Even in that contrived case, staying on "New" once it has been drawn selected honors "clicks and keys act on what was on
screen": jumping selection back off a visible "New" highlight when a match returns would risk hijacking Enter from
someone who saw "New" highlighted and meant to press it.

#### What the user would still run into

- If two opposite host-registry updates make the only matching session disappear and reappear while the quick switcher
  stays open, selection stays visibly on "New" until you press Up or edit the query. Avoidable by tracking whether "New"
  was selected automatically rather than by arrow keys; small because the double update during a quick switcher opening
  is extremely rare, "New" stays visibly highlighted, and auto-jumping off it has its own surprise risk.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

I delete, replace, stop and group sessions while agents and other windows change the list. After these changes, those
actions do what I saw or tell me why not. I looked for something else in ordinary use that would still trip me up, and
found nothing that needs its own follow-up.

#### Decision

Nothing more, beyond Q1, Q2 and the late-failure work already on the list.

#### Why

I went through the report's other limits:

- **New group while a filter is on:** it still fails if one of its sessions is gone. It says so, and making a smaller
  group without telling me would be worse. It also needs a session to vanish while I type a name.
- **A slow Delete that fails:** Farhelm passes over that session when it picks the next one to open. A click still opens
  it, and the bell reports the failure.
- **"Don't ask again" saved without a message:** the maintainer already accepted this.
- **The extra steps in how Replace copies settings:** these have no effect on the user.

I found one thing the report doesn't mention: bell notices use a sandbox's generated name. It belongs in Q1's follow-up.

#### What the user would still run into

- New group can keep failing while a filter hides that a session is gone. This is avoidable by having the refusal name
  the missing sessions. It's small, because it's rare and clearing the filter resolves it.
- A session whose slow Delete failed isn't opened automatically. This is avoidable by using the late failure to clear
  that state. It's small, because one click opens it.

#### Doubts

I read the report, the commit descriptions and the code behind these questions. I didn't review every changed line or
run anything.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I use a screen reader. In New group I type a name and press Enter, and hear nothing. The name was taken, and the reason
is on screen, but I have to go looking for it. The same happens when a session disappears while I type and Create stops
working.

Separately, I filter to one host, and a session I marked is deleted while I name the group. Create fails, and trying
again fails too. I'd cancel and start over, which is fine if my marks are still there.

#### Decision

Add one small follow-up, done together with Q2: the New group and Rename dialogs speak their messages when they appear.
That covers a refused name, sessions left out, and a session that is gone. Don't plan separate work for New group under
a filter.

#### Why

**Announcements: yes.** Member B named the two warnings about vanished sessions, which are rare. The refused name is
silent too, and that's an ordinary mistake. The maintainer called screen reading "best-effort", but wanted it fixed
where it "is not costly". This is about as cheap as it gets: the message component already supports it, so it's one
setting on each of three lines, plus tests. A queued item covers silent results across the app but doesn't list these
dialogs.

**Filtered New group: no.** Q2 already removes the dead end. A deleted session also leaves the filtered list, and New
group takes only marked sessions that are showing. So I can cancel, choose New group again and succeed, even with the
filter on. Member B's version needs the helm to report which sessions are gone and the dialog to handle that. That's too
much for a session vanishing in the seconds I spend typing a name.

#### What the user would still run into

- Under a filter, I may have to cancel and type the group's name again. This is avoidable with Member B's change. It's
  small, because it's rare and costs a few seconds once Q2 is done.
- Other results in the app are still silent to a screen reader. This is avoidable, and the queue already tracks it. It's
  small for this decision, though not for people who depend on a screen reader.
- A session whose slow Delete failed isn't opened automatically. This is avoidable by using the late failure to clear
  that state. It's small, because one click opens it.

#### Doubts

If Q2's fix isn't done, the filtered case deserves another look. Nobody has listened to these dialogs with a screen
reader. I confirmed the silence from the code.

#### What changed

I moved from A to B because of Member B's point about announcements. I had read that correction in the report and passed
over it. Member C says the inactive button already signals the problem, but a screen reader user hears that only by
going to the button, and a refused name doesn't turn it off.

I didn't move on the filtered case. Checking how marks work showed that recovery is easier than I said before, because
the filter doesn't have to be cleared.

Option: B Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I filter the sidebar to one host, mark several sessions and start naming a group. Another window deletes one of them.
Create fails, and trying again can produce the same error indefinitely. If I use a screen reader, even the version that
successfully leaves out a vanished session can give me a smaller group without my hearing the warning.

#### Decision

Follow up on New group so a confirmed missing session can be left out even with a filtered or shortened list, with the
draft preserved. Have screen readers announce changes to the selection and the reason Create or Save became unavailable.

#### Why

Filtering to a host is ordinary work. It shouldn't determine whether I can recover from a deleted session without
starting over. Keeping marks after refusal helps, but still makes me leave the dialog.

The helm already resolves each target before creating the group. It could identify which targets it can establish are
gone and let the dialog explain the omission before retrying. A missing entry in an incomplete list alone remains
insufficient evidence.

The landing report also corrects an important claim about accessibility. The warnings are readable, but aren't announced
when they appear. Farhelm already supports polite announcements on the same text component.

I'd leave the other reported compromises alone, including skipping a session whose timed-out Delete later failed. It
remains directly accessible.

#### What the user would still run into

If Farhelm genuinely can't determine whether a session still exists, creation should wait or explain the uncertainty.
The lingering automatic-selection exclusion is avoidable by matching late Delete results to their requests. It costs a
click in an unusual sequence.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q6: B, final answer

#### As the user

I mark three sessions and start typing a group name with a screen reader. Another window deletes one session. Create
still works, so I press Enter and get a group of two without hearing that anything changed.

With a sidebar filter active, I can instead get a refusal that keeps happening whenever I retry.

#### Decision

Announce changes to which sessions New group will include, and explain aloud when Create or Save becomes unavailable.
Leave the filtered-list recovery improvement to ordinary triage once Q2 preserves marks.

#### Why

The disabled button addresses only the case where every target disappears. When one of three disappears, Create stays
enabled. A screen reader user has no reason to navigate away from the name field to check whether a warning appeared.

Farhelm already supports polite announcements on the text component used for these warnings. This is a small change with
a clear benefit, consistent with the maintainer's preference for inexpensive accessibility improvements.

For filtered lists, keeping the marks substantially lowers the cost of recovering. A better solution would require the
helm to distinguish confirmed deletion from incomplete information and identify the affected targets.

#### What the user would still run into

A deletion during naming can still require cancelling, clearing a filter and reopening New group. A capped list can
remain incomplete even after clearing filters. These cases require a concurrent disappearance, and surviving marks make
recovery easier.

A late failed Delete can still exclude a session from automatic selection. Matching the failure to the original request
would fix that. A click already opens it.

#### Doubts

None.

#### What changed

Q2's proposed fix makes a separate filtered-list follow-up less worthwhile. The argument about disabled buttons
overlooks partial disappearance, where the user can complete a changed action without hearing the warning.

Option: B Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

I use sessions while hosts, sandboxes, and other clients change things in the background: deleted sessions no longer
pull me into another session being deleted, Replace's permission dialog only launches what it showed and succeeds if the
original was already removed, old tunnels close once their host confirms the session is gone, agents no longer push out
my recent setups, New group drops sessions proven gone, and sandbox labels match in the quick switcher, Rename, and
waiting lines. Beyond Q1–Q5, nothing in everyday use stands out as broken or missing.

#### Decision

Nothing else needs to happen beyond what Q1–Q5 already cover.

#### Why

Reviewing all nine landed commits (`2e9f2efa7` through `a7f5507a1`), the plan, and the landing report shows each of the
ten outcomes is cleanly implemented and verified with automated tests across helm, GUI, smoke/lifecycle, and macOS
suites.

The remaining items mentioned in the report do not warrant follow-ups: a timed-out Delete that later fails leaving its
session skipped by automatic selection is harmless because clicking still opens it and another Delete clears it; New
group refusing to drop sessions while a filter or list cap is active prevents quietly creating a smaller group (and
becomes easy to recover from once Q2 keeps marks intact); Replace's missing saved-setting note when the session is
neither listed nor open was explicitly accepted by the maintainer; Replace's extra internal steps in
`put_back`/`take_off` have no user-visible effect; and minor wording tweaks like
`deleted-session-refusal-says-host-entry.md` already sit in ordinary triage.

#### What the user would still run into

- A slow Delete that later fails leaves its session passed over by automatic selection until another Delete answers or
  the app reconnects (avoidable by clearing the skip on late failure; small because clicking opens it).
- New group still cannot auto-drop a deleted session while a filter or list cap hides it (necessary client-side to avoid
  silently shrinking a group, and easy to recover from once Q2 preserves marks).
- When Rename or New group's subject vanishes while open, the warning text is readable by screen readers on navigation
  rather than spoken immediately as an alert (avoidable by adding a live-region announcement; small because the inactive
  Save/Create button already signals unavailability).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

I use a screen reader, mark three sessions, open "New group", and type a name. While I am typing, one of those sessions
is deleted. A warning appears below the text box saying that session will be left out, and Create stays enabled—so when
I press Enter from the text box, Farhelm creates a smaller group of two sessions without my ever hearing the warning.
Likewise, if all targeted sessions disappear or saving is refused while focus is in the text box, I hear nothing when
pressing Enter. Separately, a late Stop notice in the Notifications bell still names my sandbox by its generated name
rather than the sidebar label.

#### Decision

Plan a small follow-up so Rename and New group announce their left-out, unavailability, and refusal messages live to
screen readers as they appear, and fold Notifications bell entries into Q1's sandbox-naming follow-up. Do not add a
separate follow-up for New group while a sidebar filter or list cap is active.

#### Why

Checking `rename.rs` confirms `rename-left-out`, `rename-unavailable`, and `rename-refusal` all render `HostSentence`
without `.announced(Live::Polite)`, even though `screen-readers-hear-changes` landed that exact helper on `HostSentence`
and other dialogs (`prompt.rs`, `launcher/view.rs`) already use it. Adding `.announced(Live::Polite)` is a three-line
fix that closes a real silent-surprise gap for screen-reader users in the ordinary unfiltered flow PR 8 just built.
Similarly, `rail_notices.rs` renders `host.name` raw, so including it in Q1's follow-up avoids leaving another
mismatched sandbox name.

I would not take Member B's filtered New group follow-up. Checking `groups.rs` (`create_group`) and `sessions.rs`
(`viewer_session`) shows `create_group` stops on the first error without tracking host list-completeness per missing
target. Returning structured proven-gone targets without falsely dropping sessions from a truncated or disconnected host
cache adds protocol and helm complexity for a narrow overlap (a session deleted mid-typing while filtered) that Q2
already makes non-destructive to recover from.

#### What the user would still run into

- New group still fails without auto-dropping a deleted session while a sidebar filter or list cap hides proof of
  deletion (avoidable with a structured helm refusal checking cache completeness; small once Q2 keeps marks intact so
  cancelling and clearing the filter recovers cleanly).
- A timed-out Delete that later fails keeps its session skipped by automatic selection until another Delete answers or
  the app reconnects (avoidable by clearing the skip on late failure; small because clicking still opens it).

#### Doubts

None.

#### What changed

Changed from Option A to Option B. Member B's screen-reader point exposed a flaw in my Round 1 reasoning: when only
_some_ sessions vanish in New group, Create stays enabled and focus remains in the text field, so pressing Enter
silently creates a smaller group without a screen-reader user ever hearing the warning—and the fix is three
`.announced(Live::Polite)` calls on the existing `HostSentence` component. I also adopted Member A's verified catch that
`rail_notices.rs` still shows raw generated sandbox names (to fold into Q1), while holding against Member B's filtered
New group protocol change because its complexity outweighs a narrow case Q2 already makes easy to recover from.

Option: B Confidence: confident Limits: small
