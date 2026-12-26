# Follow-ups after naming the full loss in destructive confirmation questions

- Outcome: confident
- Reserved: no
- Asked by: landed-plan review of warnings-name-the-loss
- Commit: b13e90639aa833865f2b3c8af45a1d47fcafc23c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Confirmation questions for deleting a sandbox or container session, importing settings, and finishing an offline host
uninstall now keep their full destructive consequences explicit, and screen readers now receive question warnings. Three
follow-up questions came out of reviewing what landed:

1. **Settings-import warning hidden below the fold in small windows:** In a small app window, the settings-import
   dialog's red warning (that importing replaces folder trust, what agents on imported SSH hosts may do without asking,
   and checkout commands) can start scrolled below the visible fold while the Confirm button stays clickable. Should
   Farhelm leave it as is, plan a layout redesign, or fix it directly?
2. **Offline uninstall warning wording when Farhelm's program folder was deleted by hand:** Offline uninstall warns that
   still-running sessions "will end," but stops with an error (keeping the host listed and explaining how to stop
   leftovers) if someone manually deleted Farhelm's program folder on that host while sessions still ran. Should Farhelm
   leave the wording as is, soften "will end," or change how it handles that failure?
3. **Anything else needed now that this has landed:** Does anything else in what landed need a follow-up or fix?

## As the user

1. I open Farhelm in a smaller window to import a configuration file. I see the file version, host counts, and the red
   Confirm button, and click without realizing that a critical warning about replacing folder trust, SSH auto-allow
   permissions, and checkout commands is hidden below the scroll fold. I want that warning right in front of me before I
   confirm.
2. When finishing an offline uninstall that stopped halfway, I want a clear warning that any still-running sessions will
   end. If I manually deleted Farhelm's program folder while sessions were running, seeing a clear error explaining that
   they may still be running and how to end them is safe and helpful—there is no reason to soften the normal warning for
   everyone else.
3. If I mark eight finished sessions to delete in bulk—seven ordinary ones whose checkouts go to Trash, and one session
   in a live sandbox further down the scrolling list—Farhelm asks "Delete 8 sessions?" with Delete already focused and
   no visible warning on screen that uncommitted work will skip Trash and the whole sandbox could be destroyed.

## Decision

1. **Settings-import warning visibility — confident:** Fix this directly so the destructive replacement warning (folder
   trust, imported SSH host permissions, and new-checkout commands) is always visible without scrolling at Farhelm's
   minimum window size before the user confirms—moving the red replacement warning (and any version-mismatch and
   unsaved-changes warnings) to the top of the import dialog ahead of counts and details (or placing a prominent fixed
   summary directly above the buttons), and verifying both matching and mismatched imports with Confirm enabled at
   minimum window size.
   - _Limits:_ Lower details in the import summary—such as host and template counts, notes about SSH tunnels, and lists
     of items blocking the import—still require scrolling in a small window (necessary for unbounded lists in a finite
     window; small once the core destructive warning is visible).
2. **Offline uninstall warning wording — confident:** Leave "Any still running there will end." unchanged, keeping the
   explicit error and recovery advice if someone manually deleted Farhelm's program folder.
   - _Limits:_ Someone who hand-deleted Farhelm's program folder while sessions still ran sees the uninstall stop and
     must end leftover processes themselves (avoidable only with fragile raw OS process-killing heuristics; small
     because Farhelm's own uninstall cannot cause this state and fails loudly).
3. **Anything else — confident:** Plan a small follow-up for bulk Delete so that whenever any marked session is in a
   sandbox or container, a fixed warning summary stays visible above the scrolling session list stating that its
   checkout skips Trash and deleting the last session removes the whole environment (and starting focus on Cancel when
   permanent non-Trash loss is possible), coordinated with the existing tracked issue for running sessions buried in
   bulk Delete. Nothing else needs action beyond item 1 and this follow-up.
   - _Limits:_ Long bulk selections still require scrolling to inspect individual session rows, and whether a checkout
     is shared or a session is the environment's last remains conditional until Delete runs (necessary).

## Why

1. Cancel focus prevents an accidental Enter press, not a deliberate click when the user never saw a warning scrolled
   out of view. Moving `REPLACES_ALL` (and `mismatch_banner` / unsaved-changes) to the top of `ImportSummary`
   (`settings/transfer.rs`) matches offline uninstall's own top-first warning pattern, fits ~250 px inside the ~317 px
   minimum-window body without touching `DialogFrame` or colliding with refusal notices, avoids double-announcing to
   screen readers, and is small enough for a direct fix plus golden updates.
2. Softening "will end" to "may end" would weaken a clear destructive warning for every ordinary user solely to describe
   a self-inflicted failure that already fails safely and loudly in `provisioning/backend.rs` and `macos.rs`.
3. While single-session Delete now keeps its warning visible outside any long title and whole-environment bulk Delete
   changes the title and focuses Cancel, `session_list/bulk.rs` still buries connected sandbox/container skip-Trash and
   environment-destruction warnings inside scrolling rows under a plain `"Delete N sessions?"` title with Delete
   focused. The existing `review_feedback_queue/bulk-delete-question-buries-running-session.md` covers only _running_
   sessions, so coordinating both in one small follow-up closes the exact same silent-loss gap in bulk Delete.
   Everything else (`deletes-spare-what-you-use`, `screen-readers-hear-changes`, and
   `import-question-hides-lost-hosts.md`) is already landed, complete, or queued.

## Where the members differed

- **Q4:** In round 1, A and B chose Option C (fix directly) while C chose Option B (plan a layout follow-up). In round
  2, C moved to Option C, making the direct fix unanimous. Within Option C, A and C preferred moving the prominent red
  warning to the top of the scrolling body (above counts), while B preferred placing a concise prominent warning in
  `DialogFrame`'s fixed footer note above the buttons so it stays visible even after scrolling down.
- **Q5:** All three members agreed unanimously and confidently on Option A from round 1.
- **Q6:** In round 1, A and C chose Option A (nothing else needed beyond Q4) while B spotted the bulk Delete
  connected-sandbox gap and chose Option B. In round 2, after verifying `session_list/bulk.rs` and confirming
  `bulk-delete-question-buries-running-session.md` covers only running sessions, both A and C moved to Option B, making
  it unanimous.

## Members' answers

### Q4: A, first answer

#### As the user

I'm moving to a new laptop, or trying a colleague's exported file. I choose the file, and Farhelm asks whether to
replace my configuration. In a small window I see the version and some counts, with the red button below. If the red
warning is further down, I may not realize there is more to read. I'd want the most important sentence first.

#### Decision

Show the red "This replaces your entire configuration" warning at the top of the question, with any unsaved changes that
would be lost right below it. The version, counts and other details follow. No redesign is needed.

#### Why

The maintainer decided that a question must show everything you agree to, or say what it isn't showing. This import
can't be undone and can change what agents may do without asking.

The brief treats this as a layout project, but the warning is simply drawn after the details today. Moving it up is a
small reordering plus new reference pictures. By my estimate, it and the version-mismatch warning both fit in the
smallest window.

The problem is also narrower than it sounds. The test that pushes the warning out of view uses four sandboxes that block
the import, and then the confirm button is disabled. With the button available, I'd expect it mainly in a small window
with a file from another version. That wouldn't justify a redesign, but it does justify moving a paragraph.

#### What the user would still run into

In a small window, details such as the counts or the note about tunnels may need scrolling. Nothing fundamental requires
that, but the warning above already says everything is replaced, so few would mind.

#### Doubts

I estimated the heights from the code and did not see the dialog drawn. The change should be checked in the smallest
window with a mismatched file.

Option: C Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I'm moving to a new laptop and import a file in a small window. I see the version and some counts, with the red button
below. If the red warning is further down, I may click without knowing there was more to read. I'd want the most
important sentence first.

#### Decision

Fix this directly. Show the red "This replaces your entire configuration" warning first in the question, then any
version-mismatch warning, then unsaved changes that would be lost. The version, counts and other details follow.

#### Why

The import can't be undone and can change what agents do without asking. The offline uninstall warning from this same
plan already comes before the details, so this matches it.

Moving it is a small reordering plus new reference pictures. It adds no second copy for a screen reader to repeat. C
estimates about 315 pixels of room in the smallest window. By my estimate both red warnings fit in that. If an import is
refused, the reason takes up to about 130 pixels, and the replacement warning should still fit because it comes first.

I prefer this to B's note beside the buttons. That note is drawn in small, dim text meant for side remarks, and it would
split one warning across two places.

#### What the user would still run into

In a small window, details such as the counts or the note about tunnels may need scrolling. Nothing fundamental requires
that, but the warning above already says everything is replaced, so few would mind.

#### Doubts

The heights are estimates. The fix should be checked in the smallest window with a mismatched file, both before and
after a refusal. If the warning doesn't fit whole, shorten its text.

#### What changed

C convinced me that the problem is more common than I said, since even a same-version import may cut the warning off.
C's worries about two warnings and refusals settled the order for me. They are things to check in one small fix, not
reasons for a separate plan.

Option: C Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I'm moving to a new laptop. I inspect an export, recognize the host and template counts, and click Replace
configuration. I might never scroll further. Learning later that I've also changed which commands run and which folders
agents trust would be a serious surprise.

#### Decision

Fix this directly. Keep a concise warning about folder trust, imported SSH host permissions and new-checkout commands
visible with the answers, with Cancel initially focused.

#### Why

Cancel protects against an accidental Enter. It doesn't help someone deliberately confirming an import based on the
information they saw.

The existing small-window test uses four sandbox blockers, which actually prevent confirmation. It establishes that
scrolling works. It doesn't establish how often an enabled confirmation hides the warning. A version mismatch or
temporary blockers can also lengthen the question while confirmation remains available.

The dialog already supports an accessible footer note that wraps above the answers when needed. I'd try moving the
essential sentence there, retaining the detailed replacement information in the body. Check both version cases with
confirmation enabled at minimum window size, including after a refusal. Ensure a screen reader gets the warning once.

That looks small enough to do directly.

#### What the user would still run into

The full inventory may require scrolling. A short window cannot show every detail of an arbitrarily long import. The
warning won't enumerate which individual permissions change. Doing that would require comparing the configurations, and
the maintainer already chose a fixed warning.

#### Doubts

The footer's actual fit and prominence need checking in the rendered dialog.

Option: C Confidence: confident Limits: small

### Q4: B, final answer

#### As the user

I'm importing settings from another machine. I scroll through the hosts, credentials and tunnels, then return to the
buttons. I want the warning about what agents can do and which commands will run to be visible when I decide, even if
I've scrolled past the beginning.

#### Decision

Fix this directly. Put a concise, prominent warning about folder trust, imported SSH host permissions and new-checkout
commands immediately above the answers. Keep the detailed replacement inventory in the scrolling body.

#### Why

Moving the existing banner to the beginning improves first impressions but lets it disappear again while I inspect the
file. A fixed summary is more useful at the moment of confirmation.

The dialog already supports an accessible footer note that can wrap above the answers. Start there, with sufficient
visual emphasis. Keep the version-mismatch warning distinct and avoid announcing the same warning twice.

Check the minimum window size with both versions matching and mismatching, with confirmation available, after scrolling
and after a refusal. Update the reference pictures and accessibility assertions. The existing scrolling test uses
blockers that prevent confirmation, so it doesn't establish the important case.

#### What the user would still run into

Some inventory details and unsaved changes may require scrolling. A finite window cannot accommodate an unrestricted
list of blockers. The fixed warning won't enumerate individual permission changes, which would require more extensive
inspection and goes beyond the maintainer's chosen wording.

#### Doubts

The footer's fit and prominence need visual verification.

#### What changed

C identified useful acceptance checks, particularly after a refusal. They belong in the direct fix. A's simpler
reordering would still allow the warning to scroll away. Neither argument changes my preference for the existing fixed
footer.

Option: C Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I open Farhelm in a smaller window—such as a laptop screen or a tiled half-screen—and import a configuration file
someone shared with me. The confirmation dialog opens showing the file's version, how many hosts and templates it holds,
and whether credentials or tunnels are included, with the **Replace configuration** (or **Import anyway**) button
clearly visible and clickable at the bottom. I expect any major security warning to be right in front of me before I
click. Instead, the red warning telling me that importing also replaces folder trust, what agents on imported SSH hosts
may do without asking, and commands run in new checkouts can start scrolled out of sight below the fold. Having Cancel
focused stops an accidental Enter press, not a deliberate click when I never saw the warning.

#### Decision

Plan a follow-up to adjust the settings-import dialog layout so the destructive replacement warning is always visible
without scrolling—even at Farhelm's minimum window size—before the user confirms.

#### Why

Hiding the exact warning we just added below the fold while the Confirm button stays clickable undercuts the principle
that clicks act on what the user saw, and contradicts how the sibling warnings in this same plan work (sandbox Delete
keeps its warning whole while the title scrolls; offline uninstall puts its warning at the top before the steps). In
`ImportSummary` (`settings/transfer.rs`), the replacement banner sits near the bottom after versions, the
version-mismatch banner, counts, credentials, tunnels, and blockers. At `MIN_WINDOW_SIZE` (720×560), the dialog's
scrollable body has roughly 315px of height—enough that even a same-version import clips the new sentence at the bottom,
and any version-mismatch import (where **Import anyway** is enabled) hides the replacement banner completely.
`DialogFrame` already supports pinned regions (`top_band` and `notices`), or the replacement warning can be moved above
the counts and tightened, so this needs a brief planned layout pass (and golden/screen-reader updates) rather than an
ad-hoc tweak.

#### What the user would still run into

Even with the replacement warning pinned or placed at the top, long lists of blockers, bundle counts, or secondary
details (such as unsaved drafts) will still require scrolling in a 560px-tall window. Necessary for unbounded lists like
blockers because screen height is finite; small for fixed secondary notes once the core replacement warning is always
visible.

#### Doubts

Choosing Option C (a quick direct move of the replacement banner to the top of the body) could also work, but Option B
is safer because a version mismatch displays two tall red banners and interacts with pinned refusal notices and golden
screenshots.

Option: B Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I'm importing a configuration file in a smaller window—such as a laptop screen or a tiled half-screen. When the
confirmation dialog opens, I expect the big red warning telling me that importing replaces my entire
configuration—including folder trust, what agents on imported SSH hosts may do without asking, and commands run in new
checkouts—to be right in front of me before I click Replace configuration or Import anyway, not hidden below the scroll
fold behind host counts.

#### Decision

Fix this directly now by moving the red replacement warning (and any unsaved-changes warning) to the top of the import
confirmation dialog ahead of the file version, counts, credentials, tunnels, and blockers—keeping it immediately visible
without scrolling even at the minimum window size.

#### Why

All three of us agree the warning must be visible on open at `MIN_WINDOW_SIZE` (720×560) while Confirm is enabled;
Cancel focus only stops accidental Enter presses, not clicking Confirm without seeing a hidden warning. Member A's
placement—moving `REPLACES_ALL` to the top of `ImportSummary`—is much simpler than my Round 1 redesign plan (Option B)
and much clearer than Member B's muted 11px `DialogFrame::note` footer text:

- At 720×560, the dialog body has ~317px of visible height. Putting `REPLACES_ALL` (~115–125px) and `mismatch_banner`
  (~115–125px) at the top fits both prominent red warnings completely above the fold (~250px total), with zero collision
  with `DialogFrame::notices` when a refusal appears.
- It matches offline uninstall's own pattern (`PlanBody` places its warning above the steps so plan length cannot bury
  it).
- It is a small reorder in `settings/transfer.rs` plus updating the two goldens and asserting `shows_whole` before
  scrolling (for both same-version and mismatched files with Confirm enabled, plus checking the unsaved line is read
  once).

#### What the user would still run into

In a minimum-size window, lower details (counts, tunnel/credential notes, and blockers) still require scrolling, and
scrolling down moves the top warning out of view after the user has already seen it on open. Necessary for unbounded
lists like blockers because screen height is finite; small for fixed details once the core warning leads the dialog.

#### Doubts

Render heights were estimated from code; the direct fix must verify with the real text system that both red banners fit
wholly in view at `MIN_WINDOW_SIZE` on a mismatched file.

#### What changed

Switched from Option B to Option C, adopting Member A's top-of-body placement. My Round 1 call for a separate layout
plan assumed pinning the warning in `DialogFrame`'s footer or top band; reordering `ImportSummary` avoids touching
`DialogFrame`, avoids colliding with refusal notices, keeps the prominent red styling (unlike Member B's small muted
footer note), and is small enough to fix directly.

Option: C Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

An uninstall of a remote machine was cut short, and I choose it again. Farhelm says it couldn't check for running
sessions and that any still running will end. That is what I need to know before agreeing. I can't picture myself
deleting Farhelm's program folder by hand while my agents are still working there.

#### Decision

Leave the wording as it is.

#### Why

"Will end" is true in every case Farhelm can cause itself, and it is the clear warning someone needs before losing
running work. "May end" would weaken it for everyone to cover a state that only hand-deleting Farhelm's files creates.

When that does happen, the result is safe. Sessions keep running, the host stays in the list, and the message explains
what may still be running and how to end it. The warning promised more loss than occurred, which is the harmless
direction to be wrong in.

Handling the case differently would mean ending sessions without the program that normally does it. That is subtle work
for a self-inflicted situation.

#### What the user would still run into

Someone who deleted the program folder by hand sees the uninstall stop, and must end the leftover processes themselves
before trying again. Farhelm could be taught to do it, so this isn't fundamental. A typical user would never get there.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I started removing Farhelm from a host and lost the connection halfway through. Now I want to finish. The important
thing to know before I confirm is that an agent I assumed had stopped could still be working, and finishing the
uninstall will end it.

If removal fails, I want to know what's left and how to finish safely.

#### Decision

Keep “Any still running there will end.” Keep the explicit failure and the host available for retry when Farhelm cannot
finish.

#### Why

The warning describes the consequence of completing the operation. Weakening it to “may end” implies that a successful
uninstall might spare my running work. That's the wrong impression to give somebody deciding whether to proceed.

Both the Linux and Mac removal paths check for remaining session-host directories and report the missing program when
they cannot stop the processes. They give recovery instructions and fail the operation. The normal removal sequence
stops the processes before removing the program.

I see no reason to complicate that sequence or its warning to accommodate someone manually removing the very program
needed for cleanup.

#### What the user would still run into

Someone who has manually removed the program while leaving sessions behind may need to finish cleanup themselves.
Farhelm could supply another copy of its cleanup program, but that adds recovery machinery for an externally damaged
installation. Ordinary uninstall and retry don't create that condition.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

I'm finishing an uninstall on a host Farhelm can't connect to. The confirmation warns me plainly: "Farhelm couldn't
check this host for running sessions. Any still running there will end." That tells me the real risk I'm accepting if I
proceed. If I had manually gone onto that host and deleted Farhelm's program folder while sessions were still running,
clicking Uninstall stops cleanly, keeps the host in my list, and gives me an error saying sessions may still be running
and how to end them. I wouldn't expect the normal confirmation warning to hedge with "may end" just for a broken
installation I caused myself.

#### Decision

Leave the offline uninstall warning wording as it is.

#### Why

Softening "will end" to "may end" or "will be ended if reachable" (Option B) weakens a clear, direct destructive warning
for every normal user just to cover a self-inflicted failure mode that Farhelm's own uninstall cannot create. Farhelm's
stop script (`provisioning/backend.rs` and `macos.rs`) already handles a missing binary safely: when the `hosts` or
`agents` socket directory still exists without the Farhelm executable, it refuses to silently ignore it, exits with
explicit manual recovery instructions, and keeps the host listed. Adding raw process-killing logic without the Farhelm
binary (Option C) would add fragile, platform-specific risk for a self-sabotaged setup.

#### What the user would still run into

If someone manually deletes Farhelm's program folder on a host while sessions are still running and then runs an offline
uninstall, the uninstall fails with a clear recovery message instead of ending those sessions. Avoidable only by adding
raw OS process-killing heuristics, and small because it requires manually breaking Farhelm's installation and fails
loudly rather than silently.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

I delete a sandbox session, import a configuration or finish an uninstall, and the question now tells me what I'll lose.
With a screen reader, I now hear the warnings too, though not yet every line, such as the steps of an uninstall.

#### Decision

Nothing else needs to happen for this plan beyond moving the import warning up (Q4). The remaining screen reader gaps
should arrive with the finished plan that is waiting to land.

#### Why

All four questions now name the loss, which was the goal. I checked that the waiting plan covers what this one left: the
line under a question's title, the reason an answer failed, the steps of a setup or uninstall, and session status in
questions about several sessions.

One related gap remains in the import question. It doesn't say which of your current remote hosts will disappear, or
that their agents keep running. That is already in the review queue as `import-question-hides-lost-hosts.md`. It needs
new information from the import check, so it should be triaged there. Q4's change doesn't depend on it.

#### What the user would still run into

- Until the waiting plan lands, a screen reader misses the steps of an uninstall. Nothing fundamental requires this, and
  the work is done.
- Nobody has tried these questions with a real screen reader, so something may be read awkwardly. An hour with one would
  settle it. Most users aren't affected, and the other plan's report says the same about its own work.
- The import question doesn't name the hosts that will go. This is avoidable and already recorded. The agents survive,
  and the hosts can be added again.

#### Doubts

If the waiting plan were dropped or delayed for long, the silent uninstall steps would need their own fix.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I mark eight old sessions and press Delete. Seven have ordinary checkouts that I could get back from Trash. The one in a
sandbox is further down the list. I see "Delete 8 sessions?" with the Delete button already selected, and press Enter.
Uncommitted work in that sandbox is gone for good, and nothing in view said that one session was different.

#### Decision

Plan a small follow-up for bulk Delete. Above the scrolling list, always show a short warning when any marked session is
in a sandbox or container: its checkout skips Trash, and deleting the last session removes the whole sandbox or
container. The same place should say when marked sessions are still running.

#### Why

This is lost work, confirmed by someone who wasn't shown the risk. The plan fixed exactly this for deleting one session,
and the maintainer decided that a question must show everything you agree to, or say what it isn't showing.

Farhelm already changes the title and selects Cancel when it knows a whole sandbox will go. A connected sandbox gets
neither, though deleting its last session has nearly the same result.

The queued finding `bulk-delete-question-buries-running-session.md` describes the same weakness for running sessions and
suggests a line above the list. One fix should cover both.

#### What the user would still run into

- To see which sessions are affected, they may need to scroll a long list. This is necessary, because a window is
  finite.
- The warning says what can happen, not what will. This is necessary, because another session may start or stop using
  the checkout before the delete runs.

#### Doubts

The warning must stay correct as sessions leave the open question, which needs a careful test.

#### What changed

B changed my mind. I had checked only the questions this plan touched and missed that bulk Delete still hides the same
loss. I confirmed it in the code: the warning is only in the scrolling rows, the title gives just a count, and Cancel
isn't selected first. C's list of handled leftovers is right, but doesn't include this one.

Option: B Confidence: confident Limits: necessary

### Q6: B, first answer

#### As the user

I mark a group of old sessions for deletion. Most have ordinary checkouts that I can recover from Trash. One further
down the list is in a connected sandbox. I see “Delete 8 sessions?” and press Enter. I might have just permanently
deleted uncommitted work without seeing that this session was different.

#### Decision

Plan a follow-up to keep a concise permanent-loss warning visible in bulk Delete whenever marked sandbox or container
sessions are involved. Say that deleting the last session can remove the entire environment.

#### Why

The single-session question now keeps the warning visible independently of the title. The bulk question still puts it
after the title and host in each scrolling row.

When Farhelm knows it will delete an entire environment outright, the question's title and answer change and Cancel gets
focus. When the environment is connected, the ordinary session-count title and initially focused Delete answer remain,
even though deleting its last session can have nearly the same consequence. The hover help mentions removal but omits
the checkout's bypass of Trash.

A fixed summary would address mixed selections and long titles alike. It must stay accurate as sessions disappear from
the open question. That's worth planning alongside the import layout work.

I checked that the recipe snapshot exception is present and the remaining screen-reader work is covered by the separate
plan.

#### What the user would still run into

A long selection still requires scrolling to inspect individual sessions. That's necessary in a finite window. Whether
another session will still use a checkout when deletion runs cannot be known reliably in advance, so the warning must
remain conditional.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q6: B, final answer

#### As the user

I mark several finished sessions for deletion. Most have ordinary checkouts that I could recover from Trash. One further
down the list belongs to a connected sandbox. I see “Delete 8 sessions?” and press Enter without realizing that one
checkout and possibly the entire sandbox will disappear permanently.

#### Decision

Plan a follow-up to keep a permanent-loss summary visible in bulk Delete whenever the selection includes sandbox or
container sessions. Cover this alongside the existing finding about running sessions buried in the list.

#### Why

The single-session fix establishes a useful expectation. A long title cannot push the destructive consequence out of
view. Bulk Delete still puts that consequence beneath each session's title in a scrolling list.

When Farhelm explicitly deletes a whole unreachable environment, the title and answer change and Cancel gets focus. For
connected environments, the ordinary session-count title and initially focused Delete answer remain, even when deleting
the last session could destroy the environment.

The summary should distinguish checkouts that skip Trash from ordinary ones and explain the last-session consequence. It
must update when the selection changes while the question is open.

#### What the user would still run into

A long selection still requires scrolling to inspect individual targets. That's necessary. The warning must remain
conditional because another session can begin or stop using a checkout before deletion runs.

#### Doubts

None.

#### What changed

A and C correctly account for the report's listed leftovers. The chair's additional finding strengthens my concern about
bulk Delete. Running processes and permanently discarded checkouts are separate losses that the same presentation can
conceal. Addressing them together is preferable to commissioning another independent dialog redesign.

Option: B Confidence: confident Limits: necessary

### Q6: C, first answer

#### As the user

Across sandbox/container Delete, settings import, and offline uninstall, each confirmation now states the full
consequence up front: sandbox and container deletes keep their warning visible no matter how long a session title is and
state that the checkout skips Trash (while keeping recipe-base snapshots), settings import states that it replaces
folder trust, imported SSH host permissions, and checkout commands, and offline uninstall warns that unchecked running
sessions will end. Screen readers receive these warnings too.

#### Decision

Nothing else needs to happen for this plan beyond Q4 and Q5.

#### Why

Every remaining loose end from the report and landing notes is already handled:

- `deletes-spare-what-you-use` has already landed, and `session_delete_consequence` (`environment_ui.rs`) cleanly keeps
  both the "(not moved to Trash)" sentence and the recipe-base snapshot exception.
- Every silent screen-reader line left in `review_feedback_queue/question-consequences-silent-to-screen-readers.md`
  (dialog summaries, app-worded failure reasons, setup/uninstall plan steps, and bulk-question session statuses) is
  fixed in the completed `screen-readers-hear-changes` plan waiting to land.
- The missing assertion verifying that the import question's unsaved-changes line is read once (not twice) is
  trivial—the code already uses the same `named_by_parent()` pattern as the tested banners—and can ride along in the Q4
  follow-up rather than needing its own task.
- The three skipping install/uninstall tests in the landing checks are unrelated and tracked separately.

#### What the user would still run into

- The settings-import confirmation uses one fixed warning sentence rather than listing which specific trust rules,
  permissions, or checkout commands a given file turns on. Avoidable by expanding bundle inspection, but small and
  explicitly settled by the maintainer.
- Offline uninstall warns instead of checking live sessions, because without a supervisor connection Farhelm cannot
  reliably enumerate them and refusing could trap a host mid-uninstall (necessary).

#### Doubts

None of the screen-reader announcements, macOS offline uninstalls, or cut-short real-host uninstalls were manually
exercised against a real screen reader or real Mac, relying on automated unit and accessibility-tree tests instead.

Option: A Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

I select ten finished sessions to clean up my sidebar: nine are ordinary sessions whose checkouts go to Trash, and the
tenth—scrolled below the visible rows—is in a connected sandbox. Farhelm opens "Delete 10 sessions?" with the Delete
button already focused and only ordinary Trash-backed rows visible on screen. I press Enter, permanently deleting
uncommitted work (skipping Trash) and potentially destroying the entire sandbox and its snapshots without ever seeing a
warning on screen.

#### Decision

Plan a follow-up to add a fixed warning summary above the session list in bulk Delete whenever marked connected sandbox
or container sessions are included—stating that their checkouts skip Trash and deleting the last session removes the
whole environment—and start focus on Cancel when permanent non-Trash loss is possible. Beyond that and Q4, nothing else
from `warnings-name-the-loss` needs action.

#### Why

Member B caught a real gap in `session_list/bulk.rs` that I missed in Round 1: while single-session Delete now keeps its
warning whole above any long title (`warnings-name-the-loss` PRs 1–2) and whole-environment bulk Delete changes the
title and focuses Cancel, a bulk Delete containing connected sandbox/container sessions keeps the plain
`"Delete N sessions?"` title, leaves focus on `"Delete sessions"`, buries the permanent-loss / skip-Trash wording on the
scrolling row, and omits skipping Trash even from the button tooltip. The existing queue item
`bulk-delete-question-buries-running-session.md` covers only _running_ sessions, so an ended sandbox session still
triggers the dialog with zero visible explanation above the fold. Planning this follow-up (coordinating with
`bulk-delete-question-buries-running-session.md` and ensuring live rewords stay accurate) finishes the pattern.
Everything else in `warnings-name-the-loss` is settled: `deletes-spare-what-you-use` preserved both sentences cleanly,
`screen-readers-hear-changes` covers the remaining silent lines, and `import-question-hides-lost-hosts.md` is already
queued.

#### What the user would still run into

- Long bulk selections still require scrolling to inspect individual session rows, and whether a checkout is shared or a
  session is the environment's last remains conditional until Delete runs (necessary).
- Settings import still uses a fixed warning sentence rather than itemizing a file's settings (avoidable, small, already
  settled by the maintainer), and offline uninstall cannot list sessions without a connection (necessary).

#### Doubts

None.

#### What changed

Switched from Option A to Option B. Member B's verified finding in `bulk.rs` exposed a genuine silent-data-loss gap
directly parallel to the single-session and settings-import warnings this plan addressed, and checking
`bulk-delete-question-buries-running-session.md` confirmed it does not cover ended connected sandbox/container sessions.

Option: B Confidence: confident Limits: small
