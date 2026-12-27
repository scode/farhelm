# Follow-ups after launcher focus protection and deleted custom agent recovery

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of launcher-focus-and-custom-id
- Commit: 398e2d8fad79cf03cc71de12d9cae3a0c767234f
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent updates made launchers move keyboard focus to a safe control that cannot launch a session or start billed work
("Open Settings → Recipes" in New sandbox, which stays visible, and "Cancel" in other launchers such as New session and
"Restart with…") whenever a focused fix-it Settings button disappears after you resolve the issue in Settings or after a
live refresh, so an accidental extra Enter cannot start a session or build a snapshot. They also updated "Restart with…"
so that when a session's custom agent has been deleted, Farhelm names the exact deleted agent ID everywhere, prefills
valid IDs in Settings → Add custom agent without marking an untouched form as having unsaved edits or overwriting an
existing draft, and hides the Settings button for malformed or reserved IDs that Save would refuse. Four follow-up
questions came up afterward:

1. **The custom-agent editor directly updates the Settings window to switch pages after saving, breaking an internal
   crash-prevention rule:** This has no visible effect on users today. After you save a new custom agent in Settings,
   the custom-agent page tells the surrounding Settings window to switch to the saved agent's page directly while the
   page itself is still finishing its own update, instead of sending a notification upward for Settings to act on
   afterward. Farhelm's internal crash-prevention rule forbids a settings page from updating the Settings window
   directly while updating itself, because overlapping updates can crash the desktop app on macOS. Other Settings
   editors (such as credentials and recipes) and Settings → Export & import have similar pre-existing direct updates.
   Should Farhelm leave this alone until a broader Settings navigation rework, leave it alone unless a crash happens, or
   plan a small focused internal follow-up switching these overlapping updates to notifications across Settings
   sub-pages?
2. **"Save again" in Settings still appears enabled for a deleted custom agent whose ID Farhelm has since reserved:** If
   you have unsaved edits open to an older custom agent in Settings and that registration is deleted elsewhere, Settings
   keeps your edits open, advises you to save again, and shows a "Save again" button so you can recreate it. If an
   earlier Farhelm upgrade reserved that exact ID for a built-in agent, Settings still shows "Save again" enabled;
   clicking it sends nothing, keeps your edits intact, and immediately explains that the ID is reserved so you can copy
   your edits into a new agent under another ID. (By contrast, "Restart with…" now hides its Settings button for
   reserved IDs because that button sent you to another screen where Save could never succeed.) Should Farhelm leave
   "Save again" as it is for good, set it aside for later review, or disable it inline with the reservation reason and
   copy-out guidance?
3. **Whether to keep the specific missing-agent error marker that preserves the Settings button when the desktop app's
   agent list fails to refresh:** When you submit "Restart with…" for a session whose custom agent was just deleted
   elsewhere, Farhelm tries to refresh its list of custom agents so it can show the specific deleted-ID explanation and
   a one-click Settings button to re-register that ID. When that refresh itself fails, a missing custom agent and a
   missing session would otherwise look like the same generic "not found" failure. To handle that case, this update
   added a specific missing-agent error marker from the helm back to the desktop app so "Restart with…" still remembers
   why the restart failed, offers the Settings button, and shows the specific explanation on the session row if you
   switched sessions while waiting. Should Farhelm keep this error marker as built, or remove it in a follow-up and let
   that refresh-failure case fall back to a plain refusal message without the Settings button?
4. **Anything else needed after safe launcher focus return and deleted custom agent recovery:** Beyond items 1 through
   3, does anything else in these updates need a fix, follow-up, or decision?

## As the user

1. I add a new custom agent in Settings and expect Settings to switch to its saved page (or stay put if I already moved
   to another page while saving). Today everything works normally, and I cannot tell how the page switches internally; I
   would only care if a future change turned saving a custom agent into an abrupt desktop app crash.
2. I registered a custom agent long ago under an ID that a later Farhelm update reserved for a built-in agent. While I
   have unsaved edits open to that agent in Settings, someone deletes the registration from another window. Settings
   keeps my draft and advises me to save again. When I click "Save again", Farhelm immediately refuses locally, tells me
   the ID is reserved, and keeps my edits on screen so I can copy them into a new agent under a different ID.
3. I press "Restart with…" on a session whose custom agent was just deleted elsewhere, right as the desktop app fails to
   refresh its agent list. Instead of a vague error that leaves me hunting for the exact ID, Farhelm still tells me
   which custom agent ID is missing, gives me the one-click Settings button to add it back (when that ID is valid to
   register), and puts the specific explanation on the session row if I switched away while waiting.
4. I edit a session's restart command in "Restart with…", follow the Settings button to restore a missing custom agent,
   and press Escape to return. Because that fix-it Settings button disappears once the agent comes back, keyboard focus
   moves to "Cancel" rather than "Restart" (and to "Open Settings → Recipes" in New sandbox, never to "Build snapshot"
   or "Launch"). An accidental extra Enter cannot start billed work or launch a session — but in "Restart with…" (and
   New session), pressing Enter on "Cancel" closes the launcher and discards the unsaved edits I typed in the launcher.

## Decision

1. **The custom-agent editor directly updates the Settings window to switch pages after saving — confident:** This has
   no visible effect on users today. Plan a small, focused internal follow-up replacing overlapping direct updates into
   the Settings window with notifications across Settings sub-pages — covering Custom agents and sibling editors (such
   as credentials and recipes) — while leaving alone parts of Settings → Export & import where switching to delayed
   notifications could disrupt how pending closes or configuration imports finish in order. Leaving this until a broader
   navigation rework or waiting for a crash was turned down because saving a custom agent already performs an
   overlapping update into the Settings window that avoids crashing today only because switching pages happens not to
   look back into the custom-agent editor while it is busy, and fixing those direct-update spots is small and bounded.
   - _Limits:_ None.
2. **"Save again" in Settings still appears enabled for a deleted custom agent whose ID Farhelm has since reserved —
   tentative:** Recommendation (two of three council members): leave the "Save again" button in Settings as it is for
   good. Clicking it already refuses locally before sending anything, explains that the ID is reserved right next to the
   button, and keeps the user's edits intact to copy out. The third member favors disabling "Save again" inline and
   replacing the "save again" advice with the reservation reason and guidance to copy the draft into a new agent,
   because an older custom agent can remain editable for months after an upgrade reserves its ID and Settings currently
   recommends an impossible save. The majority turned that down because hitting it still requires both an old built-in
   ID collision and a concurrent deletion elsewhere while unsaved edits are open, the consequence is one harmless local
   click with zero data loss, and disabling it also requires new wording and special handling for the Save-or-Discard
   prompt when closing Settings with a draft that cannot be saved under its old ID.
   - _Limits:_ In that rare concurrent-deletion case for a now-reserved ID, Settings advises saving again and shows
     "Save again" enabled until clicked, at which point the reservation error appears without losing edits (avoidable by
     checking ID validity when showing the removed-draft notice and button; small in the majority's view because the
     combination is rare, nothing is sent, and no edits are lost). Moving the edits to a new ID still requires copying
     them by hand (avoidable with a "Save as new" button; small for the same reason).
3. **Keeping the specific missing-agent error marker for "Restart with…" — confident:** Keep the helm's missing-agent
   error marker and the launcher's handling of it as built, so "Restart with…" still names the exact deleted ID, offers
   the Settings shortcut when re-registering can succeed, and explains the failure on the session row even when the
   agent list fails to refresh (clearing the missing state once a refresh sees the agent again). Removing it was turned
   down because it is already built, tested, and compact, it distinguishes a missing custom agent from a missing session
   when both would otherwise look like a generic "not found" error, and ripping it out would degrade a real failure path
   into a vague error for little simplification.
   - _Limits:_ If the custom agent is restored while Farhelm still cannot refresh its agent list, the launcher keeps
     reporting it as missing until a refresh succeeds (necessary because the desktop app needs fresh evidence that the
     registration and its settings, such as whether it supports resuming sessions, are back).
4. **Anything else needed after safe launcher focus return and deleted custom agent recovery — tentative:**
   Recommendation (two of three council members): keep "Cancel" as the focus fallback when a launcher Settings button
   disappears outside New sandbox, and schedule nothing else beyond item 1. The third member (unsure) recommends
   reconsidering "Cancel" for edited launchers — keeping a harmless Settings link available as New sandbox keeps "Open
   Settings → Recipes" — so a reflexive extra Enter after returning from Settings neither starts work nor discards
   edited restart settings. One of the two majority members deferred to the maintainer's earlier explicit choice of
   "Cancel" while still flagging that discarding edited restart settings on an accidental Enter is too serious to call
   small — so this goes to the maintainer to confirm whether they weighed lost edits when choosing "Cancel". The
   majority kept "Cancel" because the maintainer explicitly chose it for non-sandbox launchers, "Restart with…" already
   opens with focus on "Cancel", activating a visibly focused "Cancel" matches standard dialog behavior, and keeping a
   lingering Settings button after the problem is resolved adds clutter and risks reopening Settings on Enter.
   - _Limits:_ Outside New sandbox, an accidental Enter after returning from Settings activates the focused "Cancel"
     button, closing the launcher and discarding unsaved edits typed in the launcher (avoidable by keeping a harmless
     Settings link or neutral focus target instead of focusing "Cancel"; one majority member judged this not small
     because it discards user edits, while the other judged it small because "Cancel" is visibly focused and the
     session's previously saved command stays intact when reopening "Restart with…"). Moving from "Cancel" (or "Open
     Settings → Recipes") to the launch button takes extra key presses (avoidable only by focusing the launch button,
     which reintroduces accidental launches; small and deliberate). If a deleted-agent Settings link prefilled an ID
     into Add custom agent and you later click the Settings link for a different deleted session while that prefilled ID
     is still sitting untouched in the form, the first ID stays in place rather than being replaced (avoidable by
     tracking whether the form's ID was prefilled rather than typed by the user; small). The custom-agents documentation
     page will not mention that "Restart with…" requires the exact deleted ID back until the next routine documentation
     update (avoidable by updating documentation sooner; small because the app states it inline).

## Why

1. **Replacing live nested parent-dialog updates in Settings (Q3):** `R-0M22M` in
   `crates/gui/farhelm-gui/src/store/CONTRACT.md` forbids a child view from updating its parent through a parent handle
   because re-entrant entity updates panic in GPUI and abort the app inside a macOS AppKit callback. In commit
   `8d74d70de` (#6767), `crates/gui/farhelm-gui/src/settings/custom_agents.rs` (lines 543–565) calls
   `editor.parent.update(cx, |dialog, cx| dialog.show(...))` while already inside `view.update(cx, |editor, cx| ...)`.
   It avoids panicking today only because `SettingsDialog::show` currently happens not to read or update the
   `AddCustomAgent` editor; any later change to `show` that inspects open editors would turn saving a custom agent into
   an immediate abort. Sibling editors (`settings/credentials/editor.rs` lines 245 and 389,
   `settings/recipes/editor/leaving.rs` line 184) have the same nested `parent.update` pattern, while
   `settings/transfer.rs` runs mostly from top-level async callbacks that coordinate pending closes and configuration
   replacement in a fixed order. Consistent with the maintainer's 2026-12-24 ruling
   (`product-council/decisions/2026-12-24-internal-loose-ends.md`), a focused cleanup targeting the live nested
   `parent.update` sites — using the observer and event subscriptions Settings already has, while preserving
   `transfer.rs`'s ordering-sensitive close and import paths — removes a real crash trap at low cost.
2. **Leaving "Save again" as is for reserved IDs (Q4):** In `crates/gui/farhelm-gui/src/settings/custom_agents.rs` (line
   913), `"Save again"` renders whenever `this.removed` is true without checking `validate_id`. When clicked,
   `Editor::save` checks `draft.validate()` locally before sending anything, shows the reservation reason right beside
   the button, and keeps the draft intact (covered by `crates/gui/farhelm-gui/src/settings/tests.rs`, lines 1372–1462).
   Unlike the deleted-agent Settings button removed from **Restart with…** during landing — which sent users on a detour
   to a separate dialog where Save could never succeed — here the user is already looking at their draft and sees the
   explanation where they clicked. Disabling the button inline is small in UI code, but also requires new removed-draft
   copy and a close-save policy for an unsaveable dirty draft, which two members judged unnecessary for a rare
   combination that loses no data.
3. **Keeping missing-agent refusal tagging (Q5):** Both a missing session and a missing custom agent return HTTP 404
   from the helm. Adding one variant (`HelmMarker::RestartRegistrationMissing`) to `HelmMarker` in
   `crates/farhelm-proto/src/http.rs` and `ui_channel.rs`, threading it through `resolve_launch_or` in
   `crates/farhelm-helm/src/sessions.rs`, and tracking it with a small `RegistrationFailure` enum in
   `crates/gui/farhelm-gui/src/launcher/launch.rs` lets the desktop app tell the two apart without matching error prose,
   keep the exact deleted-ID alert and Settings shortcut when catalog refresh fails or races, explain the failure on the
   session row if the user switched away, and clear the missing state on the next successful refresh. Because it is
   already landed, tested, and contained, spending a follow-up to remove it would degrade a real failure path for little
   simplification.
4. **Keeping `Cancel` as the non-sandbox focus fallback and nothing else needed (Q6):** Commits `55781a0b4` (#6752) and
   `8d74d70de` (#6767) and the landing fixes cover all three button-disappearance timings, unfocused click preservation,
   template-batch focus coexistence, escaped host text across all four **Restart with…** surfaces, clean-baseline
   edit-dot parity, and omitting the dead Settings button for reserved or malformed IDs. The docs note about needing the
   exact deleted ID back is already captured in `releasing/changelog.d/launcher-settings.md` for the next docs refresh,
   and the vaguer launch-time message is already tracked separately. The remaining tension is `Cancel`: **Restart
   with…** already opens with focus on `Cancel` (`R-E3V4R`), and the maintainer explicitly chose `Cancel` for
   non-sandbox modes on 2026-12-26 (`product-council/decisions/2026-12-24-sandbox-launcher-polish.md`). However, because
   activating `Cancel` discards edited launcher settings on a fresh Enter (unlike New sandbox's
   `Open Settings → Recipes`), Member B recommended revisiting it and Member A escalated the discarded-draft limit as
   avoidable and not small so the maintainer can confirm whether they weighed lost edits when choosing `Cancel`.

## Where the members differed

- On **Q3**, Members B and C picked Option B (confident) in round 1, while Member A picked Option A (confident),
  believing there was no nested update path and that fixing sibling editors would be too large. In round 2, after the
  chair verified that `custom_agents.rs:558` is a live nested `view.update -> parent.update` borrow (and confirmed
  sibling nested sites in `credentials/editor.rs` and `recipes/editor/leaving.rs`), Member A moved to Option B
  (confident) on the narrow scope focused on live nested updates while keeping ordering-sensitive `transfer.rs`
  coordination intact — giving a 3–0 confident decision. The best argument against fixing it now is that
  `SettingsDialog::show` does not currently read the open editor and existing save tests would likely catch a future
  panic before release.
- On **Q4**, Members A and C picked Option A (confident, small limits) in both rounds, while Member B picked Option B
  (confident, small limits) in both rounds. Member B's strongest argument was that ID reservation can predate deletion
  by months and Settings actively advises saving again on an impossible ID; Members A and C acknowledged that timing
  point in round 2 but held Option A because concurrent external deletion during active editing of a colliding ID is
  still rare and clicking **Save again** costs one harmless local click with zero data loss.
- On **Q5**, all three members agreed unanimously and confidently on Option A from round 1 with no debate needed. Member
  A noted that if the launcher's cached missing-agent state ever causes bugs later, simplifying it then would be
  reasonable.
- On **Q6**, Members A and C picked Option A (confident) in round 1 while Member B picked Option B (unsure), pointing
  out that pressing Enter on a focused **Cancel** discards unsaved edits to the restart command. In round 2, Member B
  held Option B (unsure) and Member C held Option A (confident, small limits). Member A also held Option A (confident)
  because the maintainer explicitly chose **Cancel**, but changed `Limits` from `small` to `avoidable` after verifying
  that **Cancel** discards edited restart settings — noting that lost user work cannot be called small and should be
  confirmed by the maintainer. (The outcome is `tentative` both because of the 2–1 split and because of the avoidable
  limit.)

## Members' answers

### Q3: A, first answer

#### As the user

I can't come up with a situation where I'd notice this. I add a custom agent, Settings shows its page, and everything
works.

#### Decision

Leave it alone for now. Tidy it when someone next reworks how Settings moves between pages. Users see no difference.

#### Why

The danger is a crash when two parts of the window update each other at the same moment. In the paths I read, the page
change happens after the helm's reply arrives, or from a click inside the editor. The parent dialog isn't being updated
at either point. I found no path that crashes.

The brief understates the size. The same pattern is also in deleting a custom agent, in the credential editor and in the
recipe editor. Fixing only custom agents and export/import would leave the rule broken elsewhere. Fixing all of them
touches working save, delete, close and focus behavior, for no visible gain.

The maintainer agreed earlier to fix internal traps that take a few lines and to leave the larger ones. This is one of
the larger ones. New code should still follow the rule.

#### What the user would still run into

None.

#### Doubts

I traced the main paths, not every one. A crash report pointing here, or a new Settings page copying the pattern, would
justify doing it sooner.

Option: A Confidence: confident Limits: none

### Q3: A, final answer

#### As the user

I still can't find a situation where I'd notice this today. What I'd hate is Settings taking the whole app down as I
press Save, and a later change here could cause that.

#### Decision

Plan a small internal follow-up, limited to the places where a Settings page updates its parent while it is itself being
updated. Users see no difference, except a lower chance of a future crash.

#### Why

When a new custom agent is saved, the editor is still being updated while its parent switches pages. If the page switch
ever read that editor, the app would abort. It doesn't today.

The custom-agent fix is small, because Settings already watches that editor and can receive an event from it. The
credential editor has the same nested updates. The recipe editor should be checked in the same pass.

Export & import can mostly stay as it is. One call I read deliberately defers its work, and others run from top-level
callbacks that must settle closes and imports in a fixed order. Converting those just for uniformity could cause real
bugs.

#### What the user would still run into

None.

#### Doubts

The existing test for saving a new agent would probably catch such a crash before release, so waiting is defensible too.

#### What changed

I moved from A to B. I had judged this by whether it crashes today and by the size of a full conversion. C's point that
the update is truly nested, and avoids a crash only because of what the page switch happens not to read, makes it a real
trap. B's narrow scope answers my concern about cost. It also fits the maintainer's earlier ruling to fix small traps.

Option: B Confidence: confident Limits: none

### Q3: B, first answer

#### As the user

I add a custom agent and expect to land on its saved Settings page. If I've already gone to another page while the save
finishes, I expect to stay there.

I can't identify a situation today where the way Farhelm switches these pages causes a visible problem. An app crash
while saving settings would matter a great deal.

#### Decision

Plan a small internal follow-up covering navigation from both Custom agents and Export & import. Keep the existing
visible behavior, including what happens when I change pages or close Settings while work is finishing.

#### Why

The current save completion updates Settings while the custom-agent editor itself is being updated. I found no evidence
that this particular path enters the same editor again today. But a future change to what Settings reads when switching
pages could make that happen, with an app abort as the consequence.

Settings already subscribes to events from the transfer page and observes the custom-agent editor. Moving navigation
requests into that arrangement removes a known trap without introducing a new navigation system.

I'd keep the scope tight. Configuration transfer also coordinates pending closes, failures and replacement of the saved
configuration. Those have ordering requirements that a mechanical conversion to delayed events could break.

#### What the user would still run into

None. A successful save should still open the saved registration only if Add is still showing. Import results should
still reach the correct page before their confirmation closes.

#### Doubts

I found a maintenance risk, no demonstrated crash. If preserving the transfer behavior requires a sizeable redesign, I'd
separate that work from the straightforward custom-agent change.

Option: B Confidence: confident Limits: none

### Q3: B, final answer

#### As the user

I save a custom agent and expect Settings to show its saved registration. If I've moved to another page while waiting, I
expect to stay there.

I can't identify a situation where this goes wrong today. A crash while saving settings would be a serious problem.

#### Decision

Plan a focused cleanup of how Settings pages request navigation, including Custom agents and the sibling editors.
Preserve the existing behavior when saves finish, Settings closes or an import replaces the configuration.

#### Why

The custom-agent save completion updates Settings while the editor is still being updated. That works today because
switching pages doesn't reach back into that same editor. A future change that inspects the open editors during
navigation could make saving abort the app.

The distinction matters. Updating two different entities is permitted by the framework. Re-entering an entity already
being updated causes the panic. Farhelm's stricter rule removes the opportunity to accidentally create that cycle.

Settings already observes its editors and subscribes to events from the transfer page. Using those mechanisms for
navigation removes a recurring maintenance hazard.

#### What the user would still run into

None.

#### Doubts

Configuration transfer has ordering requirements around pending closes and replacement of the saved configuration.
Preserve those even if some coordination needs to remain outside the page's events.

#### What changed

A identified more affected editors, which increases the scope. I'd distinguish live nested updates from independent
completion callbacks before changing them. The former warrant a targeted cleanup now. The latter needn't all be
rewritten to justify it.

Option: B Confidence: confident Limits: none

### Q3: C, first answer

#### As the user

Nothing goes wrong for me today when I save a custom agent in Settings. What I care about is that saving a setting never
crashes the desktop app and closes my window unexpectedly.

#### Decision

Plan a small internal cleanup to replace direct parent-dialog updates with emitted events across Settings sub-pages,
covering custom agents and configuration transfer (and checking the sibling credential and recipe editors in the same
pass).

#### Why

In GPUI, updating a parent entity while a child entity is already borrowed mutably panics, and inside an AppKit callback
on macOS that aborts the whole app (`R-0M22M`). Checking the code shows `settings/custom_agents.rs:558` actually does
this nested update today: inside `view.update(editor)` on save completion, it calls `editor.parent.update(dialog)` to
run `dialog.show(...)`. It avoids panicking today only because `dialog.show` happens not to touch the `AddCustomAgent`
editor; any future change to `show` that inspects open editors would turn saving a custom agent into an instant crash.

`settings/credentials/editor.rs` (lines 245, 389) and `settings/recipes/editor/leaving.rs` (line 184) have the same
nested `parent.update` pattern, while `settings/transfer.rs`'s calls are top-level async callbacks that also read dialog
state synchronously. Consistent with the maintainer's 2026-12-24 ruling on internal loose ends, removing a real crash
trap like `custom_agents.rs:558` (and tidying the sibling Settings sub-pages onto events where clean) is small,
low-complexity work worth doing before something trips it.

#### What the user would still run into

None.

#### Doubts

In `settings/transfer.rs`, `come_back` and `imported` read live dialog state and reset the dialog even if the Transfer
page is gone, so a small portion of transfer's dialog coordination may stay outside `Transfer` events rather than
forcing awkward indirection.

Option: B Confidence: confident Limits: none

### Q3: C, final answer

#### As the user

Nothing goes wrong for me today when I add a custom agent in Settings. What I care about is that saving a setting never
abruptly crashes the desktop app and closes my window.

#### Decision

Plan a small internal follow-up to replace direct parent-dialog updates with emitted events across Settings sub-pages,
starting with Custom agents and covering Export & import navigation without disturbing its close or import ordering.

#### Why

In GPUI, updating a parent entity while a child entity is already mutably borrowed panics, and inside a macOS AppKit
callback that aborts the app (`R-0M22M`). Contrary to A's check, `settings/custom_agents.rs:558` performs that nested
update today: inside `view.update(cx, |editor, cx| ...)`, it calls
`editor.parent.update(cx, |dialog, cx| dialog.show(...))`. It avoids panicking only because `dialog.show` currently
happens not to read or update the `AddCustomAgent` editor; any later change to `show` that checks open editors turns
adding a custom agent into an instant crash.

A is right that `credentials/editor.rs` and `recipes/editor/leaving.rs` also have nested `parent.update` calls, and B is
right that `transfer.rs` has ordering-sensitive close and configuration-replacement logic that shouldn't be converted
mechanically. A small, bounded cleanup that removes `custom_agents.rs`'s parent handle (just two call sites) and moves
pure navigation in `transfer.rs`—auditing the sibling editors in the same pass or as a scoped part of the plan—removes a
real crash trap without a full Settings navigation rewrite.

#### What the user would still run into

None.

#### Doubts

If untangling `transfer.rs`'s synchronous dialog reads proves awkward, keeping that coordination outside `Transfer`
events while still fixing the nested `parent.update` sites is the safer split.

#### What changed

Held Option B. A's strongest argument is that there is no live crash path today and the pattern spans several Settings
sub-editors; however, `custom_agents.rs:558` is already a live nested `view.update -> parent.update` borrow waiting for
any future read in `SettingsDialog::show` to panic and abort the app, which merits a small proactive fix rather than
waiting for an indefinite refactor.

Option: B Confidence: confident Limits: none

### Q4: A, first answer

#### As the user

I'd need an old custom agent whose ID Farhelm has since taken for a built-in one. I'd also need unsaved edits open while
something else deletes that agent. I struggle to picture both.

If it happened, I'd press **Save again** and be told that the ID is reserved. My edits would still be there, and I could
copy them into a new agent with another ID.

#### Decision

Leave it as it is. The button explains the problem when pressed, and nothing is lost.

#### Why

It takes two unlikely things at once, and the result is one wasted click with a clear answer. I checked that the refusal
happens before anything is sent, and a test covers it for two such IDs.

The **Restart with…** case was worse, because its button sent you to another screen where you couldn't succeed. Here the
explanation appears right where you clicked. Hiding the button would also need new wording to explain why it's missing.

#### What the user would still run into

- **A button that can't succeed.** Nothing fundamental requires it. Removing it would take a check when the page is
  drawn, plus the reason shown beside it. It's small, because a typical user will never meet it, and one who does gets
  the reason and keeps their edits.

#### Doubts

The fix is only a few lines, so someone already working on that page could reasonably include it. It doesn't deserve its
own follow-up.

Option: A Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

I have an old custom agent whose ID Farhelm now uses itself. I'm halfway through editing it when it's deleted from
somewhere else. I press **Save again**, and I'm told the ID is reserved. My edits are still on screen, so I can copy
them into a new agent.

I'd shrug at the wasted click. I doubt I'd ever see this.

#### Decision

Leave it as it is. The button explains the problem when pressed, and nothing is lost.

#### Why

The bad moment costs one click, and the answer appears on the same page. Nothing is sent and the draft stays. Tests
cover this for two real built-in names.

Disabling the button needs new wording and a decision about what the "save before closing?" question does with a draft
that can't be saved. That's more thought than the case deserves.

#### What the user would still run into

- **A button that can't succeed, beside advice to save again.** Nothing fundamental requires it. Removing it would take
  an ID check when the page is drawn, plus new wording. It's small, because it needs an old conflicting ID, unsaved
  edits and a deletion elsewhere during those edits. The user still gets the reason and keeps the work.

#### Doubts

If someone is already changing this page, adding the check would be reasonable.

#### What changed

Nothing. B is right that the reservation can be months old, so the timing is less tight than the brief suggests. The
case still needs a deletion elsewhere while unsaved edits are open on that one page. B's best point is that the advice
on screen is wrong, but pressing the button corrects it at once.

Option: A Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I have an old custom agent whose ID Farhelm now uses for a built-in agent. I can still edit it. While I'm changing its
command, someone deletes the registration from another copy of the app.

When I return to my draft, Settings tells me to save it again to keep my edits. I follow that instruction and find out
that saving is impossible. I want to know immediately what I can still salvage.

#### Decision

Disable **Save again** when the original ID cannot be registered. Replace the instruction to save again with the reason
and explain that the draft can be copied into a new registration with a different ID.

#### Why

The reservation and deletion don't have to happen simultaneously. An older registration can remain editable for months
after an upgrade reserves its ID. The repository has examples involving two real built-in agent names.

The editor already distinguishes an update from recreating a deleted registration. It also has the same ID check the
launcher uses. Applying it when presenting the recovery action is cheap.

Keep the existing save-time check, including when closing Settings with unsaved changes. Never discard the draft because
recreating its ID is impossible.

#### What the user would still run into

A new ID won't repair sessions that require the old one. That's a consequence of Farhelm's chosen ID reservation policy.

Copying the draft by hand is avoidable with a **Save as new** action. I'd leave that out given the combination of an
older conflicting registration and deletion elsewhere during editing. The draft remains available to copy.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: B, final answer

#### As the user

My custom agent still works after Farhelm adds a built-in agent with the same ID. Later, someone deletes my registration
while I'm editing its command.

Settings keeps my draft and tells me to save it again to keep my edits. When I follow that instruction, it tells me
saving is impossible. I'd prefer an accurate explanation when I return to the draft.

#### Decision

Disable **Save again** for IDs that cannot be registered. Explain why in the existing deletion notice and tell me I can
copy the edits into a new registration with a different ID.

#### Why

The reservation can predate the deletion by months. The combination is still unusual, and the existing refusal protects
the draft.

What tips the balance for me is that Settings actively recommends an impossible recovery step. The editor already knows
whether the registration was deleted and has the check that determines whether its ID can be created again. Using those
facts to choose the notice and button state requires no additional stored state.

Keep the existing validation when saving through the close question. A failed save must continue to preserve the draft.

#### What the user would still run into

Keeping the edits under another ID requires copying them. A **Save as new** action could avoid that work. I wouldn't add
it for this combination of an older conflicting registration and deletion during editing. The existing draft remains
available.

#### Doubts

None.

#### What changed

A and C correctly distinguish this from the longer detour through Restart with. That reduces the severity. I still favor
fixing it because the misleading instruction and enabled button can be corrected together using information already
available.

Option: B Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

I'm editing a custom agent in Settings whose ID happens to match a built-in agent Farhelm added in a later upgrade. At
the exact same moment, that registration is deleted somewhere else. Settings keeps my unsaved edits open and shows "Save
again". When I click it, Farhelm refuses cleanly, tells me the ID is reserved, and keeps all my edits intact so I can
copy them out or discard. That's completely fine.

#### Decision

Leave the "Save again" button in Settings as it is for good.

#### Why

This requires three unlikely conditions at once: a user had an existing custom agent under an ID Farhelm later reserved
for a built-in agent, they have unsaved edits open to that specific page, and someone deletes that registration
elsewhere before they save. Even when all three coincide, clicking "Save again" sends nothing, loses no work, and
immediately displays the exact reservation explanation right next to the button.

Unlike the Restart with… Settings button removed during landing—which sent the user on a detour to a separate dialog
where Save could never succeed—here the user is already looking at their unsaved draft in the editor, and existing tests
(`settings/tests.rs`) already pin this clean refusal. Adding disabled-button and close-save special cases for this
triple coincidence isn't worth the extra state.

#### What the user would still run into

In that rare concurrent-deletion case for a now-reserved ID, "Save again" appears enabled until clicked, at which point
the reservation error appears without losing edits. This is avoidable by checking ID validity when rendering the
removed-draft banner and button (and deciding how close-save treats an unsaveable dirty draft), but almost no user will
ever hit it and nothing is lost if they do.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I registered a custom agent long ago under a name Farhelm later claimed for a built-in agent. While I'm editing it in
Settings, it gets deleted from another window. Settings keeps my edits open and says to save it again. When I click
**Save again**, Farhelm immediately tells me the ID is reserved and keeps all my edits so I can copy them into a new
agent with a different ID. That's annoying for one click, but nothing is lost.

#### Decision

Leave the **Save again** button in Settings as it is for good.

#### Why

B is right that the upgrade reserving the ID can happen months before the deletion, and that the deleted-draft notice
currently invites clicking **Save again**. Still, hitting this requires two unlikely conditions at once: owning an old
custom agent whose ID collided with a new built-in agent, and having it deleted elsewhere while you happen to hold
unsaved edits open to it.

Even when both happen, the consequence is one wasted click with zero data loss: `Editor::save` checks `draft.validate()`
locally before sending anything, prints the reservation reason right beside the button, and preserves the draft. Unlike
**Restart with…**, which sent users to another dialog that could never succeed, the explanation here appears right where
they clicked. Adding an inline disabled state, new recovery copy, close-save handling for an unsaveable dirty draft, and
test rewrites isn't worth it for a rare, one-click, zero-loss case.

#### What the user would still run into

In that rare concurrent-deletion case for a reserved ID, the deleted notice tells the user to save again and **Save
again** looks enabled until clicked, when the reservation error appears without losing edits. Removing this is avoidable
by checking ID validity when rendering the removed-draft notice and footer, but almost no user will hit it and nothing
is lost if they do.

#### Doubts

None.

#### What changed

Held Option A. B's sharpest point is that ID reservation doesn't need to be simultaneous with deletion and the notice
invites clicking **Save again**; even so, it still requires both a legacy built-in name collision and a concurrent
external deletion during active editing, and the consequence is a single local click with a clear explanation and intact
edits.

Option: A Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

I press **Restart with…** just as its custom agent disappears, and the app can't refresh its list of agents. I want to
know which agent is missing and how to get it back. A plain "no longer registered" would leave me hunting for the exact
ID.

This is rare. When it happens, though, the better message tells me what to do.

#### Decision

Keep it as landed. You still see the missing ID and, when adding it back can work, the button that takes you there.

#### Why

It's built, tested and fairly contained. It uses the app's existing way of labeling refusals, so it adds one more label
to a list of fifteen. The app also has a rule to act on such labels and never on the wording of a message. The label is
what separates "the agent is gone" from "the session is gone", which otherwise look alike.

I might not have asked for this in advance, given how rare the case is. Removing it now would cost another change and
review, and would make the message worse. The part with some real complexity is the launcher remembering that the agent
was missing and later came back. That isn't enough reason to undo it.

#### What the user would still run into

None.

#### Doubts

If the launcher's memory of this refusal causes bugs later, simplifying it would be reasonable.

Option: A Confidence: confident Limits: none

### Q5: B, first answer

#### As the user

I change a session's restart settings and press Restart. Farhelm tells me the custom agent is gone, even though I could
still see it when I started editing.

I want the exact ID and the shortcut to put it back. If I switch sessions while waiting, I still want to understand what
failed when I return.

#### Decision

Keep the specific missing-agent refusal and the Settings shortcut. Stop treating the registration as missing once
Farhelm successfully sees it again.

#### Why

The useful distinction is who knows what happened. The helm checked the registration while handling my restart. A failed
refresh can leave the desktop showing an old entry, so the desktop cannot independently recover that fact.

The marker also distinguishes a missing registration from a missing session or a similar refusal from the supervisor.
Those require different remedies. Matching error messages would be unreliable.

The implementation uses an existing mechanism for identifying particular helm refusals. Remembering the result until a
successful refresh is additional complexity, but it also keeps stale information from immediately undoing the
explanation. The tests cover restoration while the launcher is hidden and both kinds of custom-agent launch.

Beyond the button, the session row and header get a more useful explanation too.

#### What the user would still run into

If the agent is restored while Farhelm still cannot refresh its list, the launcher can continue reporting it missing. It
needs fresh evidence to know that the registration and its required capabilities are available again.

#### Doubts

None.

Option: A Confidence: confident Limits: necessary

### Q5: C, first answer

#### As the user

I click "Restart with…" on a session whose custom agent was just deleted elsewhere. Even if the desktop app's agent list
fails to refresh right then, I still want Farhelm to tell me which custom agent ID is missing and give me the one-click
button to re-register it—and if I switched sessions while waiting, I still want the session row to explain that the
custom agent was deleted rather than showing a vague error.

#### Decision

Keep the helm's missing-agent refusal tagging and the launcher's handling of it as landed.

#### Why

The tagging does more than cover a catalog-refresh failure: because both a missing session and a missing custom agent
return HTTP 404, `HelmMarker::RestartRegistrationMissing` is what lets the desktop app tell them apart reliably. That
lets `launcher/launch.rs` put the specific deleted-ID explanation onto the session row when the user switches away, show
the exact ID and Settings button even if the catalog refresh races or fails, and reconcile cleanly once the agent is
registered again.

The code is already landed, tested, and small: one variant added to the existing 16-variant `HelmMarker` enum in
`farhelm-proto`, a small parameter on `resolve_launch_or` in `sessions.rs`, and a 3-variant `RegistrationFailure` enum
in `launcher/launch.rs`. Spending a follow-up PR to rip out working, tested code and revert specs just to make a real
race degrade into a generic error is net negative.

#### What the user would still run into

None.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q6: A, first answer

#### As the user

I fix something in Settings, come back and press Enter without looking. Nothing launches and nothing is billed. When my
custom agent is gone, I'm told its ID, and the form for adding it back is already filled in. Both are what I'd want.

After fixing the problem, I have to move from **Cancel** to the restart button myself. That's a small price for never
launching by accident.

#### Decision

Nothing else needs to happen beyond Q3 to Q5.

#### Why

The maintainer already agreed to the safe focus choice. **Cancel** also matches where **Restart with…** puts focus when
it opens. The landing removed the button that led nowhere.

One leftover is that the docs page on custom agents doesn't say **Restart with…** needs the exact ID back. The app now
says so at the moment it matters, and the release note mentions the ID. The next docs refresh reads release notes and
the product rules, so it needs no separate task.

The similar but vaguer message when you launch with a deleted custom agent is already tracked with the user experience
work.

#### What the user would still run into

- **An extra key press or two after returning from Settings.** Focus could go to the main button instead, but then a
  stray Enter could launch or cost money. It's small, and the maintainer accepted it.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I open **Restart with…**, change the command, and find that the custom agent is gone. I follow the button to Settings,
add the agent and come back. **Cancel** is highlighted. If I look, I move to the restart button. If I press Enter out of
habit, the launcher closes and my changed command is gone.

I'd be annoyed, though less than if something had launched or cost money.

#### Decision

Keep **Cancel**, and schedule nothing else beyond Q3 to Q5.

#### Why

B's facts are right: **Cancel** discards the draft. But the maintainer's own request names **Cancel** as the safe
control for **Restart with…**, and that form already opens with **Cancel** highlighted. A highlighted **Cancel** that
cancels is also what the user would expect from the screen.

B's alternative keeps a Settings button on screen after there's nothing left to fix. That's odd in its own way, and
Enter would take you back to a page you just finished with.

What can be lost is limited. **Restart with…** keeps the folder, name and prompt fixed, so it's the edited command or
options, not a long prompt.

#### What the user would still run into

- **A reflexive Enter on Cancel discards edits to the restart settings.** Nothing fundamental requires it. Keeping a
  harmless button for that return would remove it. I expect it to be rare, because the agent must be missing or unable
  to resume, the form edited, and Settings opened from the keyboard. It is still lost work, so I can't call it small.
- **Extra keys to reach the restart button.** This is small and deliberate.

#### Doubts

I found no sign that the maintainer weighed the lost edits when choosing **Cancel**. One sentence from them would settle
it.

#### What changed

My choice stands, but I had missed that **Cancel** discards edits, and B is right to raise it. That changes my limits
answer, which sends this to the maintainer. I think that's the right outcome.

Option: A Confidence: confident Limits: avoidable

### Q6: B, first answer

#### As the user

I edit a long restart command, follow the button to Settings, fix the missing registration and return. I press Enter
again, expecting either to return to Settings or to continue with my edited launch.

Instead, Cancel closes the launcher and discards my command. I'm relieved nothing started unexpectedly, but I still have
to recreate my work.

#### Decision

Reconsider Cancel as the fallback when a Settings button disappears from an edited launcher. Keep a harmless Settings
button available for that return, as New sandbox already does, so an extra Enter neither starts work nor discards the
draft.

#### Why

The landing correctly implements the maintainer's chosen focus targets. The remaining issue is that Cancel has a
consequence beyond avoiding a billed action.

The launcher explicitly discards its draft on Cancel. Its buttons activate on a fresh Enter. The new restart tests
verify that the draft survives returning from Settings and that focus lands on Cancel, but stop short of pressing Enter
there.

A general Settings link could stay available without offering to recreate an agent that has already returned. Retaining
it for the rest of that launcher's lifetime would avoid another disappearing focus target.

The deleted-agent explanations, ID prefill, existing-draft protection and explicit resumption choice otherwise look
sound. The next docs refresh should mention the exact-ID requirement.

#### What the user would still run into

An extra Enter could reopen Settings, costing another Escape. A neutral focus target that consumes Enter could avoid
that, at the cost of another keyboard behavior to learn.

#### Doubts

The maintainer explicitly selected Cancel. I'd revisit that choice because of the unsaved draft consequence. A
deliberate fresh press on a visibly focused Cancel is nevertheless a reasonable interpretation.

Option: B Confidence: unsure Limits: small

### Q6: B, final answer

#### As the user

I spend a few minutes editing a restart command. Restart fails because the custom agent was deleted, so I follow the
shortcut to Settings, restore it and return.

I press Enter again. The launcher closes and my edited command disappears. I wanted to avoid accidentally starting work,
but I also expected my draft to survive the detour.

#### Decision

Reconsider the Cancel fallback for edited launchers. Keep a harmless Settings link available for that return, following
the precedent of **Open Settings → Recipes** in New sandbox.

#### Why

Cancel is a reasonable starting point when opening Restart with. Returning from Settings with an edited draft is
different because there is now work to lose.

The launcher explicitly discards its draft on Cancel. The new tests verify that the draft survives closing Settings and
that Cancel receives focus. They stop before activating Cancel with the next fresh Enter.

A general Settings link could remain available without suggesting that an already restored agent needs registering
again. That would protect the draft as well as prevent an accidental launch.

I found no other issue requiring a separate follow-up. The exact-ID explanation belongs in the next ordinary docs
refresh.

#### What the user would still run into

An extra Enter could reopen Settings. Avoiding that would take a neutral focus target that performs no action on Enter.
Reopening Settings is a small inconvenience because Escape returns to the intact draft.

#### Doubts

The maintainer explicitly chose Cancel. A fresh Enter on a visibly focused Cancel can reasonably count as deliberate
cancellation.

#### What changed

A and C emphasize the approved focus behavior and the extra navigation needed to launch. Neither addresses the draft
discarded by the very extra Enter this change anticipates. I'd surface that consequence for reconsideration.

Option: B Confidence: unsure Limits: small

### Q6: C, first answer

#### As the user

When I fix a problem in Settings and close it, disappearing launcher buttons no longer drop my keyboard focus onto Build
snapshot or Launch, so an extra Enter won't accidentally start billed work. And when a custom agent has been deleted,
Restart with… names the exact ID everywhere, carries valid IDs into Add custom agent without dirtying an untouched form
or overwriting an existing draft, and leaves unusable IDs without a dead Settings button.

#### Decision

Nothing else needs to happen for this plan beyond Q3.

#### Why

Inspecting both commits (`55781a0b4` and `8d74d70de`) and the landing fixes shows all three button-disappearance timings
(pushed while Settings is open including same-tick close-save, synchronous close, and async account re-read),
non-focused click preservation, template-batch focus coexistence, escaped host text on all four Restart with… surfaces,
clean-baseline edit-dot parity, and the dead-button fix for reserved/malformed IDs are implemented and well tested. The
remaining docs leftover—mentioning on the custom-agents docs page that Restart with… needs the exact deleted ID back—is
already captured in `releasing/changelog.d/launcher-settings.md` for the next docs refresh, and the app itself explains
it at the point of need.

#### What the user would still run into

After a launcher Settings button disappears, focus lands on Open Settings → Recipes or Cancel, so someone ready to
launch must Tab away (deliberate safety choice already confirmed by the maintainer). If an untouched prefilled ID from
one deleted session is already sitting in Add custom agent, clicking the Settings link from a second deleted session
leaves the first ID in place (avoidable by distinguishing untouched prefill from a user draft, but minor). And the
custom-agents docs page won't mention the exact-ID rule until the next docs refresh (avoidable only by running a docs
refresh, minor since the app states it inline).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

I follow a Settings button out of the launcher, fix the problem, and press Escape to return. Because the button I came
from disappeared, focus moves to **Open Settings → Recipes** in New sandbox and to **Cancel** elsewhere—never to **Build
snapshot** or **Launch**. And when a custom agent is deleted, **Restart with…** names the exact ID everywhere, prefills
it cleanly into **Add custom agent**, and omits the button for IDs that can't be re-registered.

#### Decision

Nothing else needs to happen for this plan beyond Q3.

#### Why

B raises a fair concern: pressing Enter on a focused **Cancel** closes the launcher and drops unsaved edits made in that
launcher session, whereas New sandbox's **Open Settings → Recipes** keeps the draft intact. However, **Restart with…**
already places initial focus on **Cancel** when it opens (`R-E3V4R`), the maintainer explicitly approved **Cancel** for
non-sandbox modes on 2026-12-26, and pressing Enter on a visibly focused **Cancel** button matches standard dialog
behavior.

In non-sandbox modes there is no permanent Settings button once the refusal clears; inventing a lingering Settings link
solely as a focus parking spot after the error is gone would add clutter and a second inconsistency across dialogs. And
even if a user accidentally confirms **Cancel** in **Restart with…**, the underlying session's saved command remains
intact when reopening it. The remaining docs note about the exact-ID requirement is already captured in
`releasing/changelog.d/launcher-settings.md` for the next docs refresh.

#### What the user would still run into

After a disappearing launcher Settings button outside New sandbox, an accidental Enter on **Cancel** closes the launcher
and discards unsaved edits from that dialog session, and a user ready to launch must Tab away from **Cancel** (or **Open
Settings → Recipes** in New sandbox). Avoiding the draft-discard risk on Enter would require keeping a harmless control
or Settings link in the launcher, which the maintainer already declined in favor of **Cancel**; a typical user returning
from Settings sees **Cancel** focused and won't be tripped up often.

#### Doubts

None.

#### What changed

Held Option A. B's point about **Cancel** discarding unsaved launcher edits on an extra Enter is real, but it does not
outweigh the fact that **Restart with…** already opens with focus on **Cancel**, the maintainer explicitly settled
**Cancel** for non-sandbox modes in this plan, and keeping a phantom Settings link after the refusal disappears would
clutter the launcher.

Option: A Confidence: confident Limits: small
