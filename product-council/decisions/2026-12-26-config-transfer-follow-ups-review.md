# Follow-ups after configuration export and import safeguards

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of config-transfer-follow-ups
- Commit: 398e2d8fad79cf03cc71de12d9cae3a0c767234f
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent updates added three safeguards to configuration export and import: quitting Farhelm normally now deletes active
private temporary copies used during transfers (which can hold saved credentials); once Farhelm detects that this
machine's own local supervisor reports a changed or duplicate identity, configuration imports stay blocked across failed
Retry attempts until this machine reconnects or its new identity is adopted; and in Settings → Export & import, transfer
results now appear in their own cards and an unseen export failure (for example, one that finished while scrolled out of
view or behind another dialog) keeps Settings open across Close, Escape, Discard, and Save — including if you open and
cancel the Export file dialog. Three follow-up questions came up afterward:

1. **Pressing "Import configuration…" and cancelling the file dialog still clears the previous import result:** In
   Settings → Export & import, if an export failed and you click "Export configuration…" and then cancel the file
   dialog, Farhelm now keeps the previous export result and error on screen until you actually pick a destination and
   start a new export. By contrast, if an earlier import succeeded, failed, or warned that your configuration may have
   been replaced, clicking "Import configuration…" immediately erases that previous message as soon as the file dialog
   opens — so cancelling the file dialog leaves it gone even though you never started a new import. (Unlike an unseen
   failed export, an already-finished failed import does not stop you from closing Settings later.) Should Farhelm leave
   this as is, set it aside for later review, or fix it so "Import configuration…" also keeps the previous import result
   until you actually choose a file?
2. **Export & import still calls back directly into Settings to resume a waiting close, breaking an internal
   crash-prevention rule:** This has no visible effect on users today. Importing happens in two steps — first Farhelm
   reads and checks the chosen file, then you confirm to apply it — and if you try to close Settings while an export or
   an import file check is still running, Settings waits for it to finish before deciding whether to stay open for a
   failure or close. While the new updates that keep Settings open for an unseen export failure notify Settings through
   events, the older handoff that resumes a waiting close still calls directly back into the Settings window. The
   desktop app's internal crash-prevention rule forbids a settings page from calling back directly into the Settings
   window while updating, because nested updates can crash the app on macOS. Today that callback only runs after an
   export or import check finishes in the background, so it does not crash on the current path, but it leaves a latent
   crash risk for future changes and breaks the app's crash-prevention rule. Should Farhelm leave this as is, set it
   aside for later review, or switch that handoff to the same event mechanism and test that Settings still records a
   failure before resuming a waiting close?
3. **Anything else needed after these configuration export and import updates:** Beyond items 1 and 2, does anything
   else in these updates need a fix, follow-up, or decision?

## As the user

1. I import a configuration in Settings → Export & import and get an error — or a warning saying my configuration may
   have been replaced and that I should check my settings. I click "Import configuration…" to pick another file, realize
   I need to re-read the previous message first, and press Cancel. Even though I cancelled and did not start a new
   import, the previous message is gone — unlike "Export configuration…" right above it, where cancelling leaves the
   previous export result intact.
2. I close Settings (or press Escape) while an export or an import file check is still running, possibly while another
   settings change is also saving. Today everything works as expected: Settings waits for the in-progress work to
   finish, stays open if anything it was waiting on failed, and closes if everything succeeded. I would never notice how
   the page notifies Settings internally — I would only care if a future change triggered a sudden macOS crash at that
   moment and interrupted my work.
3. I export my configuration from Machine A (which lists Machine B as a remote host with its own permission grants,
   credential choices, outbound tunnels, and enabled container templates), move to Machine B, and import that file.
   Normally Farhelm checks Machine B's own local supervisor identity so it recognizes which imported remote entry is
   actually this machine and does not leave those remote grants attached to an unrecognized self-entry. To avoid locking
   me out during an ordinary local outage, once Machine B has previously connected and recorded its identity, Farhelm
   allows offline imports when Machine B's local supervisor is unreachable. Two narrow edge cases remain from earlier
   tradeoffs:
   - If Farhelm detects a changed or duplicate identity for Machine B's supervisor and Retry fails, imports are blocked
     — but if I quit and reopen Farhelm as a normal troubleshooting step while Machine B's supervisor is still
     unreachable, Farhelm forgets that earlier identity conflict and falls back to allowing the offline import, which
     can leave those permission grants, credential choices, outbound tunnels, and enabled container templates intact on
     the imported entry for this machine.
   - If Farhelm crashes or is force-quit in the middle of an export or import, a private temporary copy that can hold
     saved credentials can remain on disk (ordinary Quit already removes it).

## Decision

1. **Pressing "Import configuration…" and cancelling the file dialog still clears the previous import result —
   confident:** Fix "Import configuration…" so cancelling the file dialog keeps the previous import result, error, or
   warning on screen until you actually choose a file and Farhelm starts checking it, matching "Export configuration…".
   Leaving it as is was turned down because cancelling a file dialog should mean nothing happened, an erased message may
   carry an important warning that your configuration could already have been replaced, and the Export button right
   above it already preserves its result on Cancel. Setting it aside for later review was turned down because reviewing
   it later would take more effort than the tiny fix itself. Already-finished failed imports still do not block closing
   Settings later.
   - _Limits:_ None.
2. **Export & import still calls back directly into Settings to resume a waiting close, breaking an internal
   crash-prevention rule — confident:** This has no visible effect on users today. Replace Export & import's direct
   callback into Settings with the event mechanism the page already uses, and add tests confirming that when Settings is
   waiting to close, it records any failure before resuming the close so it never closes over a failed export or a
   failed import file check (including when other settings saves finish at the same time). Leaving it as is or setting
   it aside for later review was turned down because the crash-prevention rule guards against real desktop crashes,
   implementation and rules should stay in agreement, and leaving both patterns side by side invites future changes to
   copy the unsafe one.
   - _Limits:_ None.
3. **Anything else needed after these configuration export and import updates — tentative:** Recommendation (two of
   three council members): nothing else needs to happen beyond items 1 and 2. Keep the earlier tradeoff that restarting
   Farhelm clears its memory of an identity conflict on this machine (while keeping imports refused across failed
   Retries in the same session), and keep the earlier tradeoff that a sudden crash or force-quit mid-transfer cannot
   clean up a private temporary copy on disk. The third council member (unsure) recommends reconsidering clearing a
   confirmed identity conflict on restart — remembering it until this machine reconnects under its recorded identity or
   you adopt its new one, while still allowing ordinary offline imports when no conflict was seen — because restarting
   is a routine troubleshooting step and a recent change also made imports preserve enabled container templates,
   expanding the settings an unrecognized imported entry for this machine can retain. The majority turned that down
   because the tradeoff was already weighed against more sensitive grants (permissions, credential choices, and outbound
   tunnels) to avoid blocking offline imports across restarts, adding enabled container templates does not materially
   shift that balance, and hitting the gap requires a very narrow failure chain across a restart.
   - _Limits:_ If Farhelm detects an identity conflict on this machine and you restart Farhelm while this machine's
     supervisor remains unreachable, Farhelm forgets the conflict and allows an offline import (avoidable by saving
     confirmed conflicts across restarts; small in the majority's view because it requires a changed or duplicate
     identity, an unreachable local supervisor across a restart, and an imported file listing this same machine as a
     remote host, and was deliberately weighed against blocking offline imports). If Farhelm crashes or is force-quit in
     the middle of a transfer, a private temporary copy that can hold saved credentials may remain on disk (failing to
     clean up at the moment of a crash is unavoidable because the operating system kills the process before cleanup can
     run; cleaning up abandoned copies on the next startup is avoidable with extra tracking, and small because transfers
     are short and rare and this tradeoff was already accepted).

## Why

1. **Preserving previous import result on file-picker Cancel:** Cancelling a file picker should leave the page
   unchanged, especially because an import result can explain why replacement was refused or warn that an import may
   have replaced the configuration and the user should review their settings. In
   `crates/gui/farhelm-gui/src/settings/transfer.rs`, `Transfer::import` (line 587) clears `self.import_outcome = None;`
   before opening the picker, whereas landing already moved Export's equivalent clear (lines 461–464) to after a
   destination is chosen. Moving that single line into `Transfer::inspect` (line 645) plus copying the Export
   cancellation test is smaller than filing and triaging a separate review-feedback-queue entry, and it does not change
   the maintainer's rule that only failed exports hold Settings open.
2. **Replacing Export & import's direct parent callback:** `Transfer::settled` in
   `crates/gui/farhelm-gui/src/settings/transfer.rs` (lines 424–436) calls
   `self.dialog.update(cx, |dialog, cx| dialog.close_settled_later(...))`, directly violating `R-0M22M` in
   `crates/gui/farhelm-gui/src/store/CONTRACT.md` ("A child never holds a parent handle to call `update` on it. Why:
   re-entrant entity updates panic, and abort the app inside an AppKit callback."). It does not panic today because
   current callers enter from async completions rather than inside a parent update, but keeping it contradicts the
   maintainer's rulings to bring code and specs into agreement (`2026-12-24-wrong-written-rules.md`) and fix small
   internal traps (`2026-12-24-internal-loose-ends.md`). `LineEvent` and `SettingsDialog::transfer_changed` already
   exist in `transfer.rs`, so adding a `Settled` event variant is ~15–20 lines plus ordering tests. As Member B noted,
   the test matters because `close_settled_later` currently records a refusal synchronously before postponing the close,
   so switching to an event must verify competing completions (failed export, failed import inspection during a waiting
   close, and a successful transfer alongside a failed settings save) in both orders. Members A and C also noted that
   other Settings editors (credential, custom agent, recipe) and helper paths on `Transfer`
   (`dialog: WeakEntity<SettingsDialog>`) hold parent handles; the follow-up should check whether neighboring `Transfer`
   helpers can move cleanly too and either check or note the other editors without bloating this change.
3. **Nothing else needed beyond Q5–Q6:** Inspecting commits `d39b97701` (#6780), `17c8a9102` (#6793), and `8906d0915`
   (#6804) and the plan report confirms that Quit cleanup, Retry conflict persistence, export error cards/visibility,
   and the docs refresh note (`import-needs-this-machine-known.md`) are in place. On clearing
   `unresolved_identity_conflict` across restarts, Members A and C verified Member B's factual point: once this machine
   has connected once and recorded an identity, restarting while the local supervisor stays unreachable clears the
   in-memory flag and allows an offline import, and commit `6d2d6ef98` (#6788, landed alongside #6793) added keeping
   container templates enabled on an unrecognized colliding SSH host entry. However, when the maintainer accepted
   clearing on restart during planning (Default 1), a colliding SSH entry already kept higher-risk grants (auto-YOLO,
   auto-commands, link permissions, credential delivery, and outbound tunnels), an imported host normally still requires
   Take over before sessions can be used, the desktop app starts its local supervisor on launch so hitting the gap
   requires a narrow chain across a restart, and persisting the conflict adds a database migration and clearing logic
   while reintroducing cross-restart offline-import blocks.

## Where the members differed

- **Q5:** All three members agreed unanimously and confidently on Option C from round 1, with no debate needed.
- **Q6:** All three members agreed unanimously and confidently on Option C from round 1, with no debate needed. Member A
  added that the credential, custom agent, and recipe editors in Settings also call their parent directly and suggested
  checking them if small (or leaving them listed); Member B highlighted testing competing completion orders including a
  failed import inspection during a waiting close; and Member C noted checking the other
  `dialog: WeakEntity<SettingsDialog>` helper uses in `transfer.rs`.
- **Q7:** In both rounds, Members A and C chose Option A (confident: nothing else needed beyond Q5–Q6), while Member B
  chose Option B (unsure) to ask the maintainer to reconsider clearing a confirmed local-host identity conflict on
  restart given commit `6d2d6ef98` (#6788) adding container-template retention. In round 2, Member A corrected its
  round-1 misstatement (round 1 had wrongly said Farhelm still refuses an import after restart until this machine
  connects; that holds only if this machine never connected before), and both A and C held Option A because container
  templates are milder than the permissions, credentials, and tunnels the maintainer already weighed in Default 1. The
  best argument against the majority recommendation (Member B's view) is that quitting and reopening the app is a
  routine troubleshooting step that provides no new evidence about a confirmed identity conflict, and letting an import
  succeed right afterward can lead the user to assume the identity problem resolved itself.

## Members' answers

### Q5: A, first answer

#### As the user

I import a configuration and it fails with a long reason, or it says that my configuration may have been replaced and
that I should review my settings. I press Import again to look for another file, change my mind and cancel. The message
is gone, although I did nothing. I'd expect Cancel to leave everything as it was, as it now does for Export right above
it.

#### Decision

Keep the last import result until I actually choose a file. Cancelling the file dialog changes nothing on the page. Fix
it directly.

#### Why

Cancel should mean that nothing happened. Two buttons on the same page shouldn't differ in this for a reason nobody
could guess. One of the messages that can vanish is important: it warns that an import may have replaced the
configuration.

The fix is very small. The old result is cleared when the dialog opens, and that has to move to the moment when Farhelm
starts checking the chosen file. The same change was just made for Export, and its test can be copied. Putting it in the
queue would cost more attention than fixing it.

A failed import still shouldn't stop Settings from closing. The maintainer settled that, and this doesn't change it.

#### What the user would still run into

None.

#### Doubts

If I choose a file but Farhelm can't go on because something else covers Settings, the old result would stay beside the
notice about the dropped import. That is still true, since no new import started.

Option: C Confidence: confident Limits: none

### Q5: B, first answer

#### As the user

I try importing a configuration and get an error. I open the picker again, realize I need to reread the error to decide
which file to use, and press Cancel. The explanation has disappeared.

That's particularly unsettling if the previous message said the import might already have replaced my configuration.

#### Decision

Keep the previous import result until a file is chosen and its inspection starts. Cancelling the picker should leave the
page as I found it.

#### Why

Cancel is a decision to do nothing. Opening a picker supplies no new information about the previous attempt.

The import result can say considerably more than whether a file was readable. It can tell me what was imported, why
replacement was refused, or that Farhelm lost the answer and I should check my settings before trying again.

The page already keeps independent results for Export and Import. Moving the point where Import clears its result is a
small change with an existing example and a straightforward cancellation test.

This doesn't require extending the rule that prevents Settings from closing over an unseen export failure.

#### What the user would still run into

None.

#### Doubts

None.

Option: C Confidence: confident Limits: none

### Q5: C, first answer

#### As the user

I'm in Settings → Export & import. My last import failed with an error (or succeeded with a summary of what changed). I
click "Import configuration…", look through the file dialog, realize I want to re-read that error or grab the right file
first, and press Cancel. Even though I cancelled and didn't import anything, the previous import result disappears.
Right above it, clicking "Export configuration…" and pressing Cancel keeps the previous export result intact.

#### Decision

Fix this directly (or in a tiny follow-up alongside Q6) so "Import configuration…" keeps the previous import result and
error until the user actually picks a file and inspection begins, matching "Export configuration…".

#### Why

Cancelling a file picker should not erase information on screen when no new operation started. Users expect the Export
and Import buttons in the same dialog to behave the same way.

In `crates/gui/farhelm-gui/src/settings/transfer.rs`, the fix is literally moving one line
(`self.import_outcome = None;`) from `Transfer::import` (line 587, before opening the picker) down into
`Transfer::inspect` (line 645, once a file is actually chosen), plus a small unit test. Filing a review-feedback-queue
item to triage and plan later would cost more effort than just fixing it, and leaving it keeps an avoidable
inconsistency right next to the Export button.

#### What the user would still run into

None.

#### Doubts

None.

Option: C Confidence: confident Limits: none

### Q6: A, first answer

#### As the user

I would never notice this. Closing Settings while an export finishes works today. I'd only care if a later change made
the app crash at that moment, because a crash could interrupt everything I have open.

#### Decision

This has no visible effect. Make a small follow-up that replaces the direct call with the event the page already uses,
and test that Settings still stays open to show a failed export.

#### Why

The maintainer has said that when a written rule and the app disagree, they should be brought into line. The page
already sends events to Settings, so the mechanism exists and the change is small. The code now shows both ways side by
side, and that invites someone to copy the wrong one.

There is no urgency. Every current call comes after a transfer finishes, so I found no way for it to crash today.

The brief makes this look like the last exception, and it isn't. The credential, custom agent and recipe editors in
Settings also call their parent directly, and an earlier report left the custom agent one alone. The follow-up should
look at these too. If some of them are safe and awkward to change, the rule should say so.

#### What the user would still run into

None.

#### Doubts

The order matters: a failure must be recorded before a waiting close goes ahead, or Settings could close over it. That
is why the test is needed. If the other editors turn out to be much more work, do only this page and list the rest.

Option: C Confidence: confident Limits: none

### Q6: B, first answer

#### As the user

I press Escape while an export is finishing and another settings change is being saved. I expect Settings to wait, show
me anything that failed, and close if everything succeeded.

I couldn't find a way this particular handoff makes the app crash today.

#### Decision

Schedule the small follow-up. Preserve which failure Settings shows first and ensure it never closes over a failure it
was waiting for.

#### Why

The existing callback records a refusal immediately and postpones the rest of closing. That distinction matters. Another
notification can resume the close before the postponed work runs.

Moving the entire callback to an event without checking that ordering could introduce exactly the failure the current
code avoids. The issue also affects a failed import inspection while Close is waiting, even though an earlier import
failure doesn't generally prevent closing.

The transfer page already emits events for its results, and Settings already subscribes. Use that relationship for
completion too. Test competing completions in both orders, including a failed inspection, a failed export, and a
successful transfer alongside a failed settings save.

The maintainer wants written rules and implementation brought into agreement. The rule here prevents a known class of
desktop crashes, and the fix has a reasonably narrow scope.

#### What the user would still run into

None.

#### Doubts

None. I would schedule this separately so the ordering receives proper attention.

Option: C Confidence: confident Limits: none

### Q6: C, first answer

#### As the user

I don't see anything wrong today when I close Settings while an export or import is finishing. What I care about is that
Farhelm doesn't suddenly crash on macOS after a future edit to Settings, potentially losing unsaved changes or
interrupting my work.

#### Decision

Plan a small follow-up (which can be bundled with Q5) to replace the Export & import page's direct callback into
Settings with the same event mechanism its other updates use, and add a test confirming that Settings remembers failures
and resumes waiting closes in the right order.

#### Why

`Transfer::settled` in `crates/gui/farhelm-gui/src/settings/transfer.rs` calls `self.dialog.update(...)` from inside a
`Transfer` update, directly violating `R-0M22M` ("A child never holds a parent handle to call `update` on it. Why:
re-entrant entity updates panic, and abort the app inside an AppKit callback."). It only avoids crashing today because
its current callers enter `Transfer` from async callbacks rather than from inside `SettingsDialog::update`.

The maintainer already ruled in `2026-12-24-wrong-written-rules.md` that when code and spec diverge we bring them into
consistency, and in `2026-12-24-internal-loose-ends.md` to fix small internal traps (~25 lines). Here `LineEvent` and
`SettingsDialog::transfer_changed` already exist right in `transfer.rs`; adding a `Settled` event variant is ~15–20
lines plus a test, actually improves notification ordering (`ExportChanged` runs before `Settled` rather than after
`close_settled_later`'s refusal recording), and removes a real crash trap.

#### What the user would still run into

None.

#### Doubts

`Transfer` also still holds `dialog: WeakEntity<SettingsDialog>` for read-only checks (`import_refusal`) and async
free-function helpers (`come_back`, `show_again`, `imported`) that run outside `Transfer::update`; the follow-up should
verify whether any of those also need to move to events to satisfy `R-0M22M` cleanly.

Option: C Confidence: confident Limits: none

### Q7: A, first answer

#### As the user

I export my configuration, move to another machine and import it. Results appear under the button I pressed, and an
export that failed out of view is shown before Settings closes. If I quit halfway, no readable copy of my credentials
stays behind. Apart from the cancelled import dialog, I found nothing that would surprise me.

#### Decision

Nothing else needs to happen.

#### Why

I looked at what the report leaves open:

- **A crash or force-quit during a transfer can leave a private copy on disk.** The plan deliberately left out a cleanup
  at startup, and the release note tells users about it.
- **Restarting Farhelm forgets that this machine's identity was in conflict.** Farhelm still refuses an import until
  this machine has connected, and connecting checks the identity again.
- **The documentation doesn't mention the change to Retry.** A note for the next docs refresh covers it.

The landing review found one real bug, where cancelling an export could hide an error. It was fixed with a test.

#### What the user would still run into

After a crash or force-quit in the middle of a transfer, a copy that may hold credentials can remain. Farhelm can't
clean up at the moment it is killed, so that part is necessary. Removing the copy at the next start is possible, but it
would need a safe way to recognize abandoned copies. A typical user is unlikely to hit it, because transfers are rare
and short and the crash has to fall inside one.

#### Doubts

The leftover copy can hold readable credentials, so it deserves more care than its rarity suggests. The plan had already
settled this, and I found nothing new that would reopen it.

Option: A Confidence: confident Limits: small

### Q7: A, final answer

#### As the user

Farhelm says that this machine's identity has changed. Retry fails, so I restart Farhelm. The machine still can't be
reached, and now an import is allowed. I might take that as a sign that the problem is gone.

For harm to follow, the file must also contain this same machine as a remote host. That entry then keeps the
permissions, credential choices, tunnels and container templates I had given it on the other machine.

#### Decision

Nothing else needs to happen. Keep the maintainer's decision that a restart forgets the conflict.

#### Why

The maintainer decided exactly this during planning, for a reason that still holds: remembering the conflict would block
people from importing while this machine is offline, even after a restart.

What is new is that container templates are now affected too. That is one more item on the same list, and a milder one
than permissions or credentials, which the maintainer already knew about. It doesn't change the balance.

The harm is also limited. The permissions that stay are ones I gave to this same machine under its other entry. No
stranger's machine gets them. The imported entry normally also needs me to press Take over before its sessions can be
used here.

#### What the user would still run into

- After a restart, an import can go ahead although the identity conflict was never resolved. This is avoidable by saving
  the conflict permanently. A typical user wouldn't hit it, because it needs a changed identity, a machine that stays
  unreachable, a restart, and a file that lists this same machine as a remote host.
- After a crash or force-quit during a transfer, a private copy can remain. Farhelm can't clean up at the moment it is
  killed. Removing the copy at the next start would be possible, but the crash has to fall inside a short and rare
  transfer.

#### Doubts

This touches permissions, so it deserves more care than its rarity suggests. If the maintainer wants to reopen it, B's
rule for when to forget the conflict is the right one.

#### What changed

I have to correct my first answer. I said that after a restart Farhelm still refuses an import until this machine has
connected. That is true only if it has never connected before. In B's scenario the import does go through, so B
described the gap correctly and I didn't. I still choose A, because the maintainer knew of this gap when deciding, and
the added consequence is small.

Option: A Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

Farhelm says this machine's identity has changed. Retry fails, so I quit and reopen the app, an ordinary troubleshooting
step. The machine is still unreachable, but now I can import my configuration.

I'd assume Farhelm had resolved the problem. Nothing has actually established that.

#### Decision

Reconsider forgetting a confirmed identity conflict on restart. Remember it until this machine connects under its
recorded identity or I explicitly adopt its new one, while continuing to allow ordinary offline imports.

#### Why

The maintainer explicitly accepted forgetting the conflict at restart. The strongest reason to revisit that choice is
what the combined changes now leave exposed.

An imported SSH entry that is really this machine can retain permission grants, credential choices, outbound tunnels and
enabled container templates. The latter consequence was added by another plan during landing.

Restarting supplies no better evidence than a failed Retry. Farhelm should remember a positively established conflict
against the recorded identity across both. This requires durable state and careful clearing on adoption or successful
connection. It doesn't require treating every offline host as suspect.

I found no further reason to expand ordinary Quit cleanup or the export visibility changes. The documentation refresh
already has a note.

#### What the user would still run into

Someone with a known conflict whose local host stays unavailable cannot import until it is resolved. Farhelm lacks the
information to recognize this machine safely. A separate import mode stripping potentially affected permissions and
connections could avoid the block, at considerable complexity and with surprising results.

#### Doubts

The existing decision favors offline recovery, and an imported host may still require Take over. I would have the
maintainer weigh those protections against the expanded consequences.

Option: B Confidence: unsure Limits: small

### Q7: B, final answer

#### As the user

Farhelm detects that this machine's identity has changed. Retry fails. I restart the app, which is something I'd
ordinarily try when a connection isn't working.

The machine remains unreachable, but importing is suddenly allowed. I'd assume the identity problem had been resolved.

#### Decision

Reconsider forgetting a confirmed identity conflict on restart. Remember it until the machine reconnects successfully or
I explicitly adopt its new identity, while allowing offline imports when no conflict has been established.

#### Why

Restarting provides no evidence that the recorded identity is correct.

An SSH entry in the imported configuration that actually represents this machine can retain permission grants,
credential choices and outbound tunnels. The accompanying container changes mean its container templates can also remain
enabled.

The original decision predates that expanded consequence. Persisting the conflict requires a storage change and careful
handling when the identity is adopted or confirmed. The benefit is that a known trust problem cannot disappear simply
because the app restarted.

I found no additional issue with ordinary Quit cleanup or export visibility.

#### What the user would still run into

A known conflict could prevent an offline import until the machine becomes available. An alternative import mode that
removes potentially affected permissions and connections could avoid that restriction, at considerable complexity. This
affects users who have already encountered an identity conflict and cannot reconnect.

A crash during a transfer can still leave a private copy behind. Safe startup cleanup would require identifying
abandoned copies.

#### Doubts

Blocking offline recovery after a known conflict has a genuine cost. The maintainer may prefer the existing tradeoff.

#### What changed

A's argument assumes the machine must reconnect after restart. The import rules expressly allow an offline import after
restart if an identity was recorded previously. C correctly identifies the cost of preserving the refusal. I still think
the expanded consequences justify reconsideration.

Option: B Confidence: unsure Limits: small

### Q7: C, first answer

#### As the user

The configuration transfer follow-ups already handle the real risks: quitting Farhelm during a transfer cleans up
temporary copies that can hold credentials, a local host identity conflict stays refused across failed Retries, and
export errors appear in their own card, scroll into view, and keep Settings open across Close, Escape, Discard, and
Save. Beyond Q5 and Q6, I wouldn't hit any remaining gap from this plan.

#### Decision

Nothing else needs a fix, follow-up, or decision beyond Q5 and Q6.

#### Why

Reviewing the three landed commits (`d39b97701`, `17c8a9102`, `8906d0915`) and the plan report shows the requirements
were met cleanly, including the landing review's fix to preserve unseen export failures when cancelling the Export file
picker and the manual merge of the local take-over identity recheck. The docs refresh note
(`import-needs-this-machine-known.md`), changelog fragments, and TODO/effort cleanup are all in place, and no other bug
or unaddressed leftover remains in the code or report.

#### What the user would still run into

Two limits already accepted in the plan remain: a crash or force-quit mid-transfer can still leave a private working
copy on disk (necessary: no shutdown handler runs when the OS kills a process), and restarting Farhelm clears its memory
of a local identity conflict (avoidable by persisting a new database column, but small and explicitly decided by the
maintainer at planning so offline imports aren't permanently blocked across restarts).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q7: C, final answer

#### As the user

Quitting during an export or import cleans up temporary credential copies, a local host identity conflict stays refused
across failed Retries, and export failures appear in their own card and hold Settings open until seen. Beyond Q5 and Q6,
I wouldn't hit another gap from this plan in ordinary use.

#### Decision

Nothing else needs a fix, follow-up, or decision beyond Q5 and Q6. Keep the accepted decision that restarting Farhelm
clears its memory of a local-host identity conflict.

#### Why

Member B is factually right (and Member A misstated) that once this machine has connected once and recorded an identity,
restarting Farhelm while the local supervisor stays unreachable clears `unresolved_identity_conflict` and allows an
import. And commit `6d2d6ef98` (#6788) added keeping container templates enabled alongside keeping permission grants,
credential choices, and outbound tunnels on a colliding SSH host.

Even so, this doesn't justify reopening the maintainer's planning decision:

- When the maintainer accepted clearing the conflict on restart (Default 1), an unrecognized colliding SSH host
  _already_ kept auto-YOLO, auto-commands, link permissions, credential delivery, and outbound tunnels. Keeping
  container templates enabled is strictly less severe and does not materially change that risk balance.
- Hitting the gap requires a very narrow chain: this machine's supervisor had a recorded identity, switched to a new
  identity already known to another Farhelm that exported an SSH entry for it, reported the conflict here, and then went
  down and stayed unreachable across a Farhelm restart (even though the desktop app starts its local supervisor on
  launch) while the user imported that bundle.
- Persisting the conflict requires a database migration and clearing logic across connection/adoption paths, while
  reintroducing the cross-restart offline-import block the maintainer chose to avoid.

#### What the user would still run into

A crash or force-quit mid-transfer can still leave a private working copy on disk (necessary: no shutdown handler runs
when the OS kills a process). Restarting Farhelm clears its memory of a local-host identity conflict while this machine
stays unreachable (avoidable with a persisted column, but small and explicitly accepted by the maintainer).

#### Doubts

None.

#### What changed

Held Option A while correcting the factual point that restart does allow offline imports once an identity was previously
recorded. Member B's strongest argument—that restarting is routine troubleshooting and `#6788` added container templates
to what a colliding SSH host keeps—didn't change my mind because the maintainer already accepted this tradeoff against
much higher-risk grants (YOLO, commands, credentials, tunnels) and the multi-step failure chain across a restart remains
very rare.

Option: A Confidence: confident Limits: small
