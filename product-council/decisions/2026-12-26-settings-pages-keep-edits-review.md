# Follow-ups after making Settings keep your edits and show accurate messages

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of settings-pages-keep-edits
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Settings now gives accurate descriptions on the Notifications footer, Checkouts page, and credential deletion form
(showing "Deleting…" instead of "Saving…"), clears failed-save errors when you press Discard on file types (in Terminal)
and voice preamble (in Voice), and clears old errors on switches and choices that save right away when you import a
configuration. When a page's Save fails after you moved on, Settings keeps your current page, search, focus, and typed
edits intact — and marks Checkouts with a red exclamation mark in the sidebar until you open it, because Checkouts is
the one page that reverts refused text instead of leaving an unsaved dot. Eight follow-up questions came out of
reviewing these changes:

1. **Settings closing over a failed Tensorlake key Test started while closing with Save:** If you try to close Settings
   while a Tensorlake API key Test is already running, Settings waits for the Test to finish before offering Save and
   stays open if the Test fails. However, if you close Settings and choose Save for edits on another page, and while
   those earlier saves are still running you open Tensorlake and click Test on your saved key (without typing a new
   replacement key — or after discarding one you had typed, so there is no unsaved Tensorlake edit left to keep Settings
   open), and the Test fails _before_ the earlier saves finish, Settings closes as soon as those saves complete —
   leaving the Test failure on screen only briefly. (If the Test is still running when the earlier saves finish,
   Settings stays open.) Flipping a switch that saves right away during a closing Save behaves the same way if that
   switch save fails before the earlier saves finish. Should Farhelm leave Settings closing as it is, keep Settings open
   when a mid-close Test or immediate switch fails, or cancel the automatic close whenever you start a new Test during a
   closing Save?
2. **Pressing Discard leaving behind an "another change was already saving" busy message:** On the file types and voice
   preamble forms, pressing Discard clears leftover failed-save errors. On notification alerts (ntfy alerts), checkout
   fields (both in Settings and in a host's own settings), and the Tensorlake API key form, pressing Discard clears your
   typed text and any old "Saved" notice (and on notification alerts and the Tensorlake key form it already clears an
   ordinary failed-save refusal), yet on all three forms it still leaves behind the busy message ("Not saved: another
   change was already saving. Try again.") until the next save attempt. On checkout fields today, Farhelm intentionally
   keeps an earlier save refusal on screen after you discard a later edit because that earlier refusal already reverted
   your previous text, whereas the busy message only applies to the edit you just discarded. Should Farhelm leave that
   busy message behind, or make Discard clear it on all three forms while keeping earlier checkout refusals?
3. **Settings pages claiming external changes appear right away for settings loaded only on open:** Hovering over the
   header badge that shows where a page's settings apply (such as "This helm" or "Every host on this helm") on the
   Tensorlake, Notifications, and agent pages still includes a sentence promising that changes made from the command
   line or an agent appear there right away. In reality, nothing on the Tensorlake page updates live (its saved key
   details, SSH key, leftover sandboxes, and creation switch are loaded once when Settings opens). On Notifications,
   sound choices update live while Blocked agents and notification alerts are only loaded on open; on agent pages, hint
   choices update live while folder trust and persistent hooks are only loaded on open. Should Farhelm leave that
   live-updates sentence in the hover help as it is, or remove that sentence on Tensorlake and remove or accurately
   narrow it on Notifications and agent pages (keeping the header badge itself) so every page's hover help is true?
4. **Settings search results saying "Switches save right away" even when matching switches wait for Save:** The
   Notifications page footer no longer claims every switch saves immediately, because Blocked agents and notification
   alert switches wait for Save. When you search inside Settings, however, the footer still says "Switches save right
   away. Form changes wait for Save." — except when you happened to start the search from a custom agent page, in which
   case the footer note disappears completely. Should Farhelm leave the search-results footer as it is, reword it, or
   omit the generic saving note while search results are showing so each opened page shows its own accurate note?
5. **Credential replacement showing "Saving…" for up to 20 seconds while delivering the token to hosts:** Deleting a
   credential now says "Deleting…", but replacing an existing credential still shows plain "Saving…" for up to 20
   seconds while Farhelm stores the new token and delivers it to any remote hosts using it. Separate planned work
   already aims to stop a slow host during credential replacement from holding up other actions in Farhelm. Should
   Farhelm leave the label as "Saving…" until that slow-host work settles how saving and delivery are shown, or add a
   short explanation about host delivery now?
6. **Failed "Always update" error in the host attention list surviving a configuration import:** Importing a
   configuration now clears old errors on switches and choices that save right away inside Settings. Outside Settings,
   in the host attention list, an earlier failed "Always update" attempt leaves a notice saying automatic updates could
   not be turned on with a "Try again" button. If you later import a configuration that leaves automatic updates turned
   off (importing one that turns them on already clears it), that old failure and "Try again" button stay on screen —
   whether Settings stays open or closes while the import finishes. Should Farhelm leave it as it is, or clear any
   leftover "Always update" failure whenever an import replaces or may have replaced your configuration (keeping it only
   if the import was refused before making changes)?
7. **Refused save during a closing Save still pulling you away from what you are typing:** When you press a page's own
   Save button and move on, a refused save leaves your current page, search, keyboard focus, and typed text intact. If
   instead you close Settings with Save, start working on another page or in Search while the saves are still running,
   and one save is refused (or you edited another form that was waiting to save as part of closing, or replacing a
   Tensorlake key asks a confirmation question about existing sandboxes), Settings still switches back to the refused
   page, clears Search, and steals keyboard focus mid-keystroke (keeping your typed text). Should Farhelm keep jumping
   back on a closing Save, or apply the same stay-put behavior once you have moved on while still jumping directly to
   the failure when you waited without moving on?
8. **Anything else needed after these Settings changes:** Looking across everything these Settings changes shipped
   beyond items 1 through 7, does anything else need a fix or follow-up? Two already-known issues sit directly on what
   just changed:
   - When an ordinary page Save is refused — or when you open Checkouts after it was marked with the red exclamation
     mark for a failed save — Settings clears the red mark as soon as the page opens at the top without scrolling down
     to the refusal message below the visible area, so Save can look like it did nothing or the marked page can look
     fine.
   - When a checkout folder or post-clone command save is refused, Farhelm erases what you typed and reverts the field,
     forcing you to rewrite a potentially long script from scratch, unlike every other Settings form. Separately, a
     developer screenshot-comparison check has an out-of-date list of screens to capture (no user-facing effect), and
     the maintainer already accepted on 2026-12-24 that closing Settings during a confirmed recipe deletion can lose
     unsaved edits if the deletion fails. Should Farhelm leave these alone, or include the two user-facing refusal fixes
     in the same follow-up alongside item 7?

## As the user

1. I have unsaved edits on another Settings page, close Settings, and choose Save. While those saves are still running,
   I switch to Tensorlake, click Test to check my saved key (without a new replacement key left unsaved on that page),
   and the Test fails just before the earlier saves finish. Settings closes as soon as those saves complete, so the Test
   failure flashes past briefly. Similarly, if I flip a switch that saves right away during that same brief wait and it
   fails before the earlier saves finish, Settings closes over that error too, leaving the switch quietly unsaved —
   though starting new work inside a window I just asked to close is rare. On the Test, nothing was changed or lost, and
   since I never saw confirmation that the key works, I can reopen Settings and press Test again — though if I
   specifically wanted to read that Test result right then, having the window disappear forces me to reopen it and test
   again.
2. I edit notification alerts, a checkout field, or a Tensorlake API key and press Save while another Settings change is
   already saving. Farhelm shows a red message telling me to try again because another change was already saving. I
   decide against the edit and press Discard. My typed text disappears and any old "Saved" notice clears, yet the red
   "another change was already saving. Try again." line stays sitting beneath a clean form — unlike the file types and
   voice preamble forms, where Discard clears it. I wonder whether something is still unsaved or whether discarding
   failed.
3. I open Tensorlake, Notifications, or an agent page in Settings and hover over the header badge ("This helm" or "Every
   host on this helm"). Its hover help tells me that changes made from the command line or an agent appear here right
   away. I look for a command to change my Tensorlake key, notification alerts, or agent hooks, or change one externally
   while Settings is open, and nothing updates on screen. What Farhelm promised does not match what it does.
4. I type "blocked" or "quiet hours" (a notification alert setting) into Settings Search to find a notification switch.
   Beneath the search results, the footer says "Switches save right away. Form changes wait for Save." — unless I
   happened to start searching from a custom agent page, where the footer note vanishes altogether. When I open the
   matching Notifications page, the footer contradicts what I just read and says Blocked agents and notification alert
   switches wait for Save.
5. I open an existing credential, paste a rotated token, and press Save. Usually it finishes quickly, but when one of my
   remote hosts is slow or unreachable, the editor stays on "Saving…" for up to 20 seconds before returning to the
   Credentials overview and listing any hosts that missed the token. While waiting, I wonder why saving is taking so
   long and whether the new token has already been stored — though "Saving…" is still truthful, and once it finishes
   Farhelm tells me clearly which hosts missed the update.
6. In the host attention list, I click "Always update" and turning on automatic updates fails, leaving a notice saying
   Farhelm could not turn on automatic updates with a "Try again" button. Later I import a configuration file from
   another machine — possibly with a completely different set of hosts — that leaves automatic updates off. Back in the
   main window, the old "Could not turn on automatic updates" error and "Try again" button are still sitting beside my
   newly imported hosts, making it look like the import failed and offering a button that would turn on a setting the
   imported configuration left off.
7. I close Settings and choose Save. While a slow save is still running, I remember another change, click another page
   or Search, and start typing. Suddenly an earlier save is refused: Settings wipes out my search, jumps back to the
   refused page, and sends my next keystrokes into the wrong place. If I had simply waited without touching anything, I
   would want Settings to take me straight to the failure — but once I have moved on, I expect my page, search, focus,
   and typing to stay put while Settings clearly shows that closing stopped.
8. I turn on notification alerts without entering a topic and press Save, and nothing seems to happen because the
   refusal message sits at the bottom of a long page below what I can see. Or I edit a long post-clone command on
   Checkouts, press Save, and switch pages; a red exclamation mark appears, I click Checkouts, the mark vanishes
   immediately, and the top of the page looks normal while the error sits out of sight further down — and when I scroll
   down to find it, Farhelm has erased the entire command I wrote so I have to reconstruct it from scratch.

## Decision

1. **Settings closing over a failed Tensorlake key Test started while closing with Save — tentative (2–1
   recommendation):** Leave Settings closing as it is once the requested saves finish, without adding tracking for
   mid-close Test or immediate-switch failures or cancelling automatic close when a new Test starts. Tracking unrelated
   mid-close failures across forms was turned down because it adds extra complexity for a narrow timing overlap — a Test
   changes and loses nothing and is one click to repeat, and a failed switch during the same brief wait is too rare to
   build for. Cancelling automatic close whenever a new Test starts (the minority proposal) was turned down by the
   majority because a user who just asked to close Settings rarely starts a new Test and hits this timing overlap
   against earlier saves.
   - _Limits:_ If you start a Tensorlake key Test (or flip a switch that saves right away) while a closing Save is
     already running and it fails before the earlier saves finish, Settings closes over the error message (avoidable by
     cancelling automatic close when a new Test starts or tracking mid-close failures across forms; small, because the
     timing window is very narrow, a Test changes nothing and can be repeated with one click, and the user never sees
     confirmation that the key works, though a failed immediate switch is slightly sharper because its toggle quietly
     did not take effect).
2. **Pressing Discard leaving behind an "another change was already saving" busy message — confident:** Plan a small
   follow-up so pressing Discard also clears the stale "another change was already saving" busy message on notification
   alerts, checkout fields (both in Settings and in a host's own settings), and the Tensorlake API key form, while
   keeping earlier Farhelm refusal messages on checkout fields. Leaving the busy message behind was turned down because
   it tells the user to retry an edit they just threw away and disagrees with other Settings forms that already clear
   it.
   - _Limits:_ On checkout fields today, an earlier refusal message explaining why a previous save was rejected remains
     visible after you discard a later edit (avoidable; small, because it explains a separate refused save rather than
     the discarded busy press — and once item 8 changes Checkouts to keep refused text in the field, discarding that
     refused text would naturally clear its refusal too). None for the busy message itself.
3. **Settings pages claiming external changes appear right away for settings loaded only on open — confident:** Plan a
   small follow-up to remove the untrue live-updates sentence from the Tensorlake page's header hover help and remove or
   accurately narrow that sentence on the Notifications and agent pages (and any other page where it overpromises),
   keeping the header badges themselves so every page's hover help is strictly true for what it shows. Leaving the claim
   alone was turned down because promising live updates for settings loaded only on open misleads users into expecting
   live updates or hunting for commands that do not exist; adding automatic live updates for all of those controls
   solely to justify hover help was turned down as disproportionate.
   - _Limits:_ External changes to Tensorlake settings, Blocked agents, notification alerts, folder trust, or persistent
     hooks still appear only after reopening Settings or importing a configuration (avoidable by updating those settings
     automatically or reloading them when switching pages; small, because Checkouts, Containers, Recipes, and
     Credentials already work this way and changing those settings externally while keeping Settings open is uncommon).
4. **Settings search results saying "Switches save right away" even when matching switches wait for Save — confident:**
   Plan a small follow-up to omit the generic saving-advice note from the footer while Settings search results are
   showing, letting each opened page display its own accurate note and fixing the inconsistency where the footer note
   already disappeared when searching from a custom agent page. Leaving the unqualified note was turned down because it
   contradicts switches that wait for Save; rewording it to "Most switches save right away" was turned down because it
   still leaves users guessing which switches wait for Save, and inspecting search results dynamically was turned down
   because search results are only links to pages with no editable switches on screen.
   - _Limits:_ None.
5. **Credential replacement showing "Saving…" for up to 20 seconds while delivering the token to hosts — tentative (2–1
   recommendation):** Leave the replacement label as "Saving…" for now, and settle any wording change together with the
   planned work on slow-host credential replacement. Adding "Saving and delivering…" unconditionally was turned down
   because it is inaccurate when no hosts use the credential; adding a short conditional host-delivery sentence now (the
   minority proposal) was turned down by the majority because "Saving…" is already truthful while the save is still
   running, Farhelm lists any missed hosts once it finishes, and temporary wording written now may be rewritten once the
   slow-host work decides how storage and host delivery should behave.
   - _Limits:_ Replacing a credential used by a slow or unreachable host still shows plain "Saving…" for up to 20
     seconds without explaining that it is waiting on remote host delivery or whether storage has finished (avoidable by
     adding a conditional host-delivery sentence now or separating storage from delivery in the planned slow-host work;
     small for the wording gap alone in the majority's view because the wait is bounded, accurate, and loses nothing,
     though the minority considers the 20-second ambiguity bothersome during token rotation).
6. **Failed "Always update" error in the host attention list surviving a configuration import — confident:** Include a
   fix in the Settings follow-up so importing a configuration clears any leftover "Always update" failure in the host
   attention list whenever the import replaces or may have replaced your configuration — even when automatic updates
   stay off and whether Settings stays open or closes before the import finishes — keeping the failure only when the
   import was refused before making any changes. Leaving the notice behind was turned down because an old failure and
   "Try again" button sitting next to newly imported hosts makes the import look broken and invites turning on a setting
   the import left off, and clearing it is straightforward alongside the other Settings fixes.
   - _Limits:_ If the connection drops during an import so Farhelm cannot tell whether the import took effect, the old
     "Always update" failure is cleared even if nothing changed (necessary, because without a reply Farhelm cannot know
     which configuration survived; Farhelm already warns that the import's outcome is uncertain, and the automatic
     updates switch remains available in Settings).
7. **Refused save during a closing Save still pulling you away from what you are typing — confident:** Plan a follow-up
   applying the same stay-put behavior to closing Saves once you have moved on — keeping your current page, search,
   keyboard focus, and typed text intact, and showing a visible mark or notice (including when Search hides the sidebar
   list) across every reason a closing Save can stop — while still jumping directly to the failed page when you waited
   without moving on. Keeping the jump-back behavior was turned down because stealing focus mid-keystroke sends typing
   to the wrong place and behaves inconsistently with single-page Saves and closes that wait for a running Test or
   deletion, which already leave your focus alone once you move on.
   - _Limits:_ After moving on, you have to open the failed page yourself to see the full refusal details rather than
     being taken there automatically (necessary consequence of not interrupting your current work). If you only clicked
     another page to glance at something without editing, Settings still stays on the page you clicked rather than
     jumping back, leaving you to follow the mark or notice or press Close again (avoidable by jumping back unless you
     actually started typing; small, because you intentionally moved to another page and the cue or pressing Close again
     leads you straight to the failed form).
8. **Anything else needed after these Settings changes — confident:** Include both user-facing refusal fixes in the
   Settings follow-up alongside item 7: scroll a refused save's error into view on ordinary page Saves (when you have
   not moved on) and when you open a red-marked page, and keep refused checkout folder and post-clone command text in
   the field so you can fix it instead of retyping it (if the stored value changed elsewhere in the meantime, Farhelm
   shows the newer stored value alongside what you typed so you do not silently overwrite the external change). Fix the
   stale developer screenshot-comparison screen list separately as a small developer-tooling cleanup, and leave the
   already-accepted recipe-deletion behavior alone. Deferring these two refusal fixes was turned down because opening a
   red-marked page only to see no visible error directly undermines what this work just shipped, and erasing a refused
   post-clone command loses user work while every other Settings form keeps refused text for correction.
   - _Limits:_ None for the two included refusal fixes. Separately, if you confirm deleting a recipe, close Settings
     before deletion finishes, and the deletion later fails, the recipe remains without your unsaved edits (avoidable by
     waiting for deletion or keeping the draft, but already explicitly accepted by the maintainer on 2026-12-24 because
     the user had just confirmed deleting the whole recipe, so it needs no new decision here).

## Why

1. Reading `crates/gui/farhelm-gui/src/settings/editing.rs` (`advance_loop`, `finish_loop`) and
   `crates/gui/farhelm-gui/src/settings/tensorlake_key.rs` (`TensorlakeKey::working`) shows the window is narrower than
   first described: closing Settings while a Test is already running already waits and stays open on failure
   (`R-NR1D5`), and if a Test started during a closing Save is still running when earlier saves finish, `close_busy()`
   keeps Settings open. The error disappears only when a Test (or immediate switch) is started _after_ choosing Save on
   close and fails _before_ an earlier save completes. Cancelling auto-close on Discard would contradict `R-7HPJ6`, and
   tracking unrelated mid-loop failures in `SaveLoop` adds cross-form state for a read-only check that loses nothing and
   repeats in one click. Member B's round 2 idea — withdrawing automatic close when a new Test starts while letting
   approved saves continue — is simpler than tracking failures, which is why the outcome stays tentative for the
   maintainer to weigh.
2. This applies the maintainer's 2026-12-24 principle that a message goes away with what it is about, and finishes the
   pattern started by `0c224ff33` (#6542). Checking every Settings form holding `Refused` shows `FileTypes::discard` and
   `Preamble::discard` already reset `self.refused`, whereas `NtfyAlerts::discard`, `CheckoutField::discard` (shared
   with host settings), and `TensorlakeKey::discard` (`crates/gui/farhelm-gui/src/settings/tensorlake_key.rs:550`) do
   not. Resetting `self.refused = Refused::default()` in all three is one line each, preserves `CheckoutField`'s
   intentional server refusal (`R-8YPQ2`), and closes `review_feedback_queue/discard-keeps-already-saving-line.md`.
3. Checking `crates/gui/farhelm-gui/src/settings/frame.rs` (`Section::has_live_choices`) and
   `crates/gui/farhelm-gui/src/settings/tensorlake_key.rs` shows nothing on the Tensorlake page is live-pushed: its API
   key, SSH key, leftover sandboxes, and "create without asking" switch all read `/api/tensorlake` once on open. On
   Notifications (Blocked agents, ntfy alerts) and agent pages (folder trust, persistent hooks), the main controls also
   load only on open while only minor preferences update live, and no CLI command edits the remaining pages' switches.
   Updating or removing the hover help upholds the maintainer's 2026-12-24 principle that every untrue message gets the
   smallest correction that makes it true, and closes `review_feedback_queue/tensorlake-page-claims-live-updates.md`.
4. Checking `crates/gui/farhelm-gui/src/settings/search.rs` and `crates/gui/farhelm-gui/src/settings.rs:2243` confirms
   that search results only render links that open target pages — there are no toggleable switches or forms on screen
   while searching — and that the footer condition currently tests `self.shown.custom_agent_key().is_none()` even when
   `searching` is true, making Search's footer arbitrarily depend on whichever page is hidden underneath. Omitting
   `FOOTER_NOTE` whenever `searching` is true is a tiny condition change that fixes both the false claim for Save-gated
   switches and the hidden custom-agent inconsistency.
5. Unlike "Saving…" during credential deletion, "Saving…" during replacement is accurate because
   `crates/farhelm-helm/src/credentials.rs:515-538` stores the token and delivers it to hosts in one request, and
   failures are reported afterwards on the Credentials overview. Saying "Saving and delivering…" unconditionally would
   be untrue when no hosts use the credential. `TODO.md` ("A slow host still delays ordered desktop actions") and
   `review_feedback_queue/token-replacement-stalls-settings.md` already track the underlying stall; while that `TODO.md`
   entry specifically addresses taking replacement off the ordered lane rather than guaranteeing the editor returns
   before delivery completes, the majority preferred deciding storage-vs-delivery wording once there instead of shipping
   temporary copy now.
6. "Always update" writes the exact same automatic-updates preference whose stale Settings failure `b3ee093dd` (#6550)
   already clears on import, and leaving the old error and "Try again" button beside a newly imported host fleet can
   mislead the user into changing the imported setting. `crates/gui/farhelm-gui/src/hosts/status.rs:689` already exposes
   `pub(crate) fn auto_update_chosen(cx: &mut App)`; calling it from `settings/transfer.rs::imported` whenever
   `may_have_replaced(&result)` is true is one line plus a test, works even if Settings closed before the import reply
   arrived, and rides cheaply inside the Settings follow-up already planned for Q2–Q4.
7. Waiting closes (`R-NR1D5`) and ordinary page Saves (`R-6EQWQ`) already respect `focus::has_moved_on`, whereas closing
   Saves (`R-MBG7X` / `R-4ZHP5`) do not, creating an explicit conflict with `R-V4P1S` / `R-8E0C9` and breaking the
   maintainer's 2026-12-24 principle that the last choice wins while focus and typed text stay put. `SaveLoop::close`
   already stores and refreshes the initiating input `Mark`, and `reveal_loop_failure` already handles staying put and
   setting `unseen_refusal`. Extending `has_moved_on` checks across `reveal_loop_failure`, `scroll_to_close_refusal`,
   and `advance_loop` (covering refusals, changed drafts, key prompts, and missed hosts, with a clear refusal mark or
   cue that works even when Search filters the sidebar) unifies all three paths and closes
   `review_feedback_queue/refused-close-save-pulls-user-back.md`.
8. Both queued items directly finish PR 5 (`1c94f4c3d`, #6547) and touch the same code as Q7:
   - `review_feedback_queue/refused-settings-save-shows-no-reason.md`: `edit_finished` already has
     `scroll_to_close_refusal` for closing Saves, while ordinary page Saves and clicking a sidebar row carrying
     `unseen_refusal` (which `page_drawn()` immediately clears) do not scroll to the refusal error below the fold.
   - `review_feedback_queue/refused-checkout-save-erases-typed-text.md`: Checkouts is the only Settings form that erases
     refused input instead of keeping it for correction, which is what forced PR 5's Checkouts-only red mark and PR 2's
     special-cased Discard. Preserving refused text across shared checkout fields (showing a newer stored value without
     silently overwriting an external change) updates `R-8YPQ2`, `R-V8TGG`, and `R-C4076` and closes both queue items.
   - Separately, `scripts/test-gui-screenshot-batch.py` has a stale scene list that affects only developer checks and
     warrants a tiny separate tooling fix. Recipe-deletion edit loss was explicitly accepted by the maintainer on
     2026-12-24 (`R-NS0X3`) and stays untouched.

## Where the members differed

- **Q1:** In round 1, Members A and C chose Option A (confident) while Member B chose Option B (confident, proposing to
  keep Settings open on both failed mid-close Tests and failed immediate switches). In round 2, A and C held Option A
  (confident), while B was persuaded against tracking unrelated failures across forms and moved to `other` (unsure),
  proposing instead to cancel automatic close whenever a new Test starts during a closing Save (leaving immediate
  switches out). The best argument against Option A is B's observation that starting Test explicitly asks for an answer
  on the still-stored key and Settings already stays open if the Test finishes after the saves, so finish order decides
  visibility. Because the vote ended 2–1 (with B unsure on `other`), Q1 is `tentative`.
- **Q2:** All three members agreed unanimously and confidently on Option B from round 1. All three independently spotted
  that `TensorlakeKey::discard` has the exact same leftover busy message as ntfy alerts and checkout fields (A and B
  included it in Q2 directly; C flagged it in Q8), so all three forms are included together.
- **Q3:** All three members agreed unanimously and confidently on Option B from round 1. Member A favored removing the
  live-updates sentence from all Settings pages (finding no CLI command editing the remaining pages' switches), while B
  and C favored removing it from Tensorlake and either removing or accurately narrowing it on Notifications and agent
  pages.
- **Q4:** All three members agreed unanimously and confidently on Option B from round 1, with all three favoring
  omitting the generic saving note during Settings search (C also noted a qualified note as an acceptable alternative).
  Members B and C both spotted that Search's footer currently already vanishes if started from a custom agent page,
  which omitting the note during search fixes automatically.
- **Q5:** In round 1, Members A and C chose Option A (confident) while Member B chose Option B (confident,
  `Limits: avoidable`). In round 2, A and C held Option A (confident) — with A revising one rationale to acknowledge B
  and C's point that the `TODO.md` entry does not guarantee freeing the editor from waiting on delivery — while B moved
  to Option B (`unsure`, `Limits: avoidable`), narrowing the proposal from unconditional "Saving and delivering…" to a
  short conditional sentence such as "Saving… This can take longer if hosts need the new token." The best argument
  against Option A is that a 20-second stall during token rotation leaves the user wondering whether storage finished,
  and the slow-host task may not shorten the editor's wait. Because the vote ended 2–1, Q5 is `tentative`.
- **Q6:** In round 1, Member A chose Option A (confident, calling it rare and literally true and not worth its own plan)
  while Members B and C chose Option B (confident). In round 2, after the chair confirmed the existing one-line helper
  `hosts::status::auto_update_chosen`, Member A moved to Option B (confident), persuaded by B's point about a newly
  imported fleet of hosts and the negligible cost inside the already-planned Settings follow-up, making Q6 unanimous and
  confident.
- **Q7:** All three members agreed unanimously and confidently on Option B from round 1. Members A and B emphasized
  covering every reason a closing Save can stop (refusals, changed drafts, key prompts, missed hosts) and ensuring a
  clear refusal mark or banner works even when Search filters the sidebar; Member C noted that the strongest
  counterargument is that the user asked to close, outweighed by stealing focus mid-keystroke once they moved on.
- **Q8:** In round 1, all three members chose Option B for different reasons: Members A and B proposed pulling forward
  `refused-settings-save-shows-no-reason.md` and `refused-checkout-save-erases-typed-text.md` alongside Q7 (with A also
  noting the stale scene list in `scripts/test-gui-screenshot-batch.py` and B noting the accepted recipe-deletion
  tradeoff), while Member C only named the `TensorlakeKey::discard` and custom-agent Search footer loose ends already
  folded into Q2 and Q4. In round 2, after reading both queue items, Member C unanimously and confidently joined A and B
  in promoting both refusal fixes alongside Q7, noting the stale screenshot scene list as a separate developer-tooling
  chore and leaving recipe deletion alone. _Correction to the script's comparison:_ The script flagged
  `Limits: avoidable` on Q8 from Member B solely because B marked the maintainer's already-accepted recipe-deletion
  edit-loss tradeoff (2026-12-24, `R-NS0X3`) as technically avoidable while explicitly agreeing it warrants no new
  decision here; with all three members unanimously and confidently agreed on the Q8 scope and no new avoidable limit
  that matters, Q8's outcome is `confident`.

## Members' answers

### Q1: A, first answer

#### As the user

I changed two things in Settings, closed it and chose Save. Before those saves finish, I open the Tensorlake page and
press Test, throw away the key I had typed, and the Test fails. Then the other saves finish and Settings closes, so I
see the error only briefly.

I can't picture doing this by accident. Saves normally take a moment, and I had just asked Settings to close. If I still
wondered about the key, I'd reopen the page and press Test again.

#### Decision

Leave it as it is. Settings closes once the requested saves are done, and a Test can be repeated at any time.

#### Why

- **Little harm:** The Test changes nothing and loses nothing. A bad key also shows itself when a sandbox is next used.
- **Very unlikely:** Several unusual actions must fall inside one short wait.
- **The brief is slightly wrong:** Settings does not close when the Test fails. If the Test is still running when the
  saves finish, Settings stays open. It closes only if the Test failed first and the saves finished afterwards, so the
  error is visible until then.
- **Cost:** Keeping Settings open would need a new notion of a failure that hasn't been seen, for something repeatable
  with one click.

#### What the user would still run into

A failed Test's message can disappear when Settings closes. Nothing fundamental requires this. Removing it would mean
tracking unseen Test failures during a closing Save. A typical user wouldn't meet it, and pressing Test again brings the
answer back.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

I chose Save on closing, and while that runs I press Test on my saved Tensorlake key. The Test fails, I see the error,
and then Settings closes because the earlier saves finished.

I was watching that Test, because I had just pressed it. If Settings closed before I could read the answer, I'd know I
never saw "The key works." I'd reopen the page and press Test again.

#### Decision

Leave it as it is. Settings closes once the requested saves are done, and a Test can be repeated at any time.

#### Why

- **Nothing is lost or changed:** The answer is one click away, and a bad key shows itself when a sandbox is next used.
- **Very narrow:** I must start a Test during the short wait of a close I just asked for, and the Test must fail before
  that wait ends. If it takes longer, Settings already stays open.
- **Cost:** Settings would have to remember failures that belong to no save it was asked to make, and decide which of
  them still matter.

#### What the user would still run into

A failed Test's message, or that of a switch flipped during the same wait, can disappear when Settings closes. Nothing
fundamental requires this. Removing it would mean tracking such failures during a closing Save. A typical user doesn't
start new work in a window they are closing, so they wouldn't meet it.

#### Doubts

The switch is the stronger case, because its change silently doesn't happen. It needs the same short wait plus a refused
save of a simple preference, so I still wouldn't build for it.

#### What changed

Nothing. Member B is right that the failure concerns the key still in use, so it matters. But someone who starts a Test
is waiting for its answer, and a missing answer doesn't look like success.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I’m saving several settings and decide to check whether my current Tensorlake key still works. I discard the replacement
I pasted because I want to keep the existing key. If the test fails, that’s precisely when I need to know. Settings
disappearing could leave me thinking the key was fine.

#### Decision

Keep Settings open when a Tensorlake key Test fails during a closing Save. Keep the failure visible without interrupting
work on another page, and apply the same rule to failed immediate switches.

#### Why

The order in the brief is slightly wrong. If Test is already running when I press Close, Settings waits before offering
Save. The gap arises when I start Test after choosing Save and it fails before the other saves finish.

Test checks the **stored key**. Discarding a replacement leaves that key in use, so the failure still matters. The same
problem can occur without a replacement draft at all.

Whether the error remains visible currently depends on which request finishes first. The closing Save should remember
relevant failures that arrive while it runs. The existing behavior for switches is another instance worth fixing.

#### What the user would still run into

I need to close Settings again after a failure. That costs one action, but gives me the opportunity to read the result.
A persistent notification could avoid that extra action, at the cost of moving the explanation away from the control.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

I choose Save while closing Settings, then remember I want to check my Tensorlake key. I press Test. I want to see the
answer, even if I’ve decided against replacing the key. If Settings disappears before I can read it, I have to reopen
Settings and ask again.

#### Decision

Starting a new Test during a closing Save should cancel the automatic close. Finish saving the approved changes and
leave Settings open for the result, whether the Test succeeds or fails. Discard alone should still let closing proceed.

#### Why

The newer action gives Farhelm a much simpler way to decide what I want. Pressing Test explicitly requests information.
Closing Settings before I can read it defeats the purpose of that request.

Settings already stays open if the Test is still running when the saves finish. Making that decision when Test starts
removes the dependence on which answer arrives first.

There is already a mechanism for withdrawing an automatic close while letting approved saves continue. Use that
distinction for newly requested tests, including ntfy. I would leave immediate switches out of this particular change
because their purpose is to change a setting.

#### What the user would still run into

Someone who presses Test during a closing Save must close Settings again, even after success. Automatically closing
after a readable delay could avoid that extra action, but would introduce timing uncertainty for very little benefit.

#### Doubts

The overlap is uncommon enough that leaving it alone is defensible.

#### What changed

A and C persuaded me that tracking unrelated failures across forms costs too much here. Withdrawing the automatic close
when someone explicitly requests a result addresses the problem more directly.

Option: other Confidence: unsure Limits: small

### Q1: C, first answer

#### As the user

I have unsaved edits on two Settings pages—say notification alerts and a new Tensorlake API key—and I close Settings and
choose Save. While the first page is still saving, I switch to Tensorlake, click Test to check my currently saved key,
and also click Discard to throw away the new key I had typed. The Test comes back with an error, and a moment later the
first save finishes and Settings closes, so the Test error only flashes on screen. I would barely notice, and even if I
did, nothing I care about was lost: I already discarded the typed key, my saved key is untouched, and I can reopen
Settings and run Test again.

#### Decision

Leave it as it is. Do not add special handling to keep Settings open when a Tensorlake key Test fails in this narrow
overlap during a closing Save.

#### Why

Checking the code shows the window is even narrower than the brief suggests. You cannot start a closing Save while a
Test is already running—closing then waits for the Test and stays open if it fails (`R-NR1D5`). To hit this, you must
start a closing Save for an earlier form and a key draft, start Test while the earlier form is still saving, discard the
key draft, and have the cloud Test fail before the earlier form finishes (if the earlier form finishes first,
`close_busy()` keeps Settings open). The same already happens if you toggle an immediate switch during a closing Save
and it fails first. Tracking unrelated mid-loop failures across forms adds subtle state for an unlikely timing overlap
with no lost work, and cancelling auto-close on Discard would contradict `R-7HPJ6`.

#### What the user would still run into

If you trigger Test and Discard during an active closing Save and the Test fails before an earlier save completes,
Settings closes over the Test error. Nothing fundamental requires this—tracking failed background work started during a
closing Save would keep Settings open—but it requires an unusual sequence of actions in a narrow timing window and loses
no data, so a typical user will not run into it or be bothered.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I have unsaved edits on two Settings pages, close Settings, and choose Save. While the first page is saving, I switch to
Tensorlake, click Test to check my saved key, and discard a replacement key I had typed. The Test fails, and a moment
later the first save finishes and Settings closes, so the Test error only flashes briefly. Even though Test checked the
key I am keeping, I would almost never run into this sequence during a closing Save, nothing was changed or lost, and I
can reopen Settings and press Test again.

#### Decision

Leave it as it is. Do not add mid-close failure tracking for Tensorlake key Tests or immediate switches started while a
closing Save is already running.

#### Why

Member B is right that Test checks the stored key and that whether the error stays visible depends on which request
finishes first. Still, the bar for adding new state is not met: closing while a Test is already running already waits
and stops on failure (`R-NR1D5`), so this window only opens when you start a Test _after_ choosing Save to close and it
fails _before_ an earlier save finishes (usually milliseconds). Cancelling the close on interaction would break
`R-7HPJ6`, so keeping Settings open requires adding cross-form failure tracking to `SaveLoop` for unrelated operations
(Test, Clear, Send test, immediate switches). That adds subtle state for an improbable overlap where Test changes
nothing and is one click to repeat.

#### What the user would still run into

If you start a Test or flip an immediate switch during a closing Save and it fails before the earlier saves finish,
Settings closes over the error. Tracking mid-loop failures across forms would avoid this, but the sequence is rare
during a closing Save and loses no work, so it is small.

#### Doubts

None.

#### What changed

Held Option A, `confident`, `Limits: small`. Member B's best point—that discarding a replacement leaves the tested
stored key in use and finish order decides visibility—is factually right, but the overlap still requires starting new
work during an active closing Save and losing that race, which does not justify new cross-form tracking machinery for a
repeatable read-only check.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I press Save on my ntfy alerts while another setting is still saving. Farhelm says "Not saved: another change was
already saving. Try again." I decide against the change and press Discard. My text goes away, but the red line still
tells me to try again. I'd wonder whether something is still unsaved.

It's a small annoyance, but Discard should mean that this is over. It already does on the file types and voice preamble
forms.

#### Decision

Discard also removes the "another change was already saving" line on the ntfy form, the checkout fields and the
Tensorlake key form. A checkout field keeps the reason when the change was actually refused.

#### Why

- **It's misleading:** The line gives advice about text that no longer exists.
- **Precedent:** The maintainer agreed on 2026-12-24 that a message goes away with what it is about, and all 22 cases of
  that kind were to be fixed.
- **It's rare, but the fix is trivial:** Each form needs one more thing reset on Discard, with no new states.
- **The brief misses a form:** The Tensorlake key form has the same leftover. The open review item
  `discard-keeps-already-saving-line.md` names all three. Fixing only two would leave the same surprise in the third.

The fix should close that review item. The checkout part also applies to a host's own settings.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q2: B, first answer

#### As the user

I change an alert topic, press Save too soon after changing something else, and get told to try again. I decide against
the change and press Discard. The old topic returns, but Farhelm still tells me to retry. I’d wonder whether even
restoring the old value had failed.

#### Decision

Clear the busy message when I discard the affected edit in ntfy alerts, checkout fields and both Tensorlake key forms.
Preserve the explanation when Farhelm itself rejected a checkout value.

#### Why

“Try again” refers to a change I just withdrew. Leaving it there gives me an instruction I can no longer follow.

The distinction between the two checkout errors matters. A busy press sent nothing. A rejected checkout save can already
have erased what I typed, and its explanation tells me why the saved value came back.

The existing review item `discard-keeps-already-saving-line.md` identifies a third affected form omitted from the brief.
I checked that the Tensorlake key form still records a busy save separately and leaves that message behind on Discard.
The checkout field is shared with individual host settings.

These are small changes using the same distinction the file types and voice forms already make.

#### What the user would still run into

A genuine checkout refusal can remain visible after I discard a subsequent edit. It explains a separate failed attempt.
I would keep that distinction explicit and address the handling of rejected checkout text separately, as discussed in
Q8.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q2: C, first answer

#### As the user

I edit notification alerts, a checkout setting, or a Tensorlake API key, and press Save while another Settings change is
already being saved. A red message appears under the form saying my change was not saved because another change was
already saving. I decide not to bother and press Discard to go back to the saved settings. My typed text resets and any
old "Saved" notice disappears, yet the red "another change was already saving" error stays sitting under a completely
clean form—even though pressing Discard on the file types or voice preamble forms clears that exact same error. That
looks stuck and inconsistent.

#### Decision

Plan a small follow-up so pressing Discard clears the stale "another change was already saving" message on notification
alerts, checkout fields, and the Tensorlake API key form, while keeping intentional server refusal messages on checkout
fields.

#### Why

This directly matches the maintainer's principle that a message goes away with what it is about, and fixes the whole
pattern rather than leaving three forms behind two siblings. Checking every Settings form that holds `Refused` shows
`FileTypes::discard` and `Preamble::discard` already reset `self.refused`, while `NtfyAlerts::discard`,
`CheckoutField::discard`, and `TensorlakeKey::discard` do not. Resetting `self.refused = Refused::default()` in those
three methods is one line each, preserves `CheckoutField`'s server refusal (`R-8YPQ2`), and automatically covers host
settings through the shared `CheckoutField::discard`.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q3: A, first answer

#### As the user

I rest the pointer on the small label at the top of a Settings page and read "Changes from the command line or an agent
show here right away." I might conclude that I can ask an agent to change my alerts or the Tensorlake key and watch it
happen. I'd then look for a command that doesn't exist.

Few people will read this. Those who do are the ones who want to script things, and they would be misled.

#### Decision

Remove the sentence from the Tensorlake, Notifications and agent pages. Remove it from the other Settings pages in the
same change, because it helps nobody there either.

#### Why

- **The promise is empty:** I looked for commands that change these settings. The command line changes only checkout
  settings, and that page already lost the sentence. Agents can change templates, their key bindings and hosts, but I
  found no command for any switch or choice on the pages that still show it.
- **Half true is no better:** On Notifications, the sounds do follow outside changes while ntfy doesn't. Explaining that
  split would need more words than the fact is worth.
- **Removing is simplest:** It takes away a sentence and the list deciding which pages show it. Values that update live
  keep doing so.
- **Precedent:** An untrue message gets the smallest correction that makes it true.

The open review item `tensorlake-page-claims-live-updates.md` covers one page and should be closed with this.

#### What the user would still run into

Some values refresh only when Settings is reopened. Nothing fundamental requires that. A typical user won't notice,
because hardly anything outside Settings changes them. Removing it would mean having the helm push those values.

#### Doubts

I searched the commands by reading the source. If I missed one, the sentence could stay on the page it affects.

Option: B Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I’m setting up Tensorlake and see help saying changes from an agent or the command line appear immediately. I’d take
that as an indication that I can manage these settings that way and trust the open page to show the result.

I couldn’t find an ordinary way to change the Tensorlake key from Farhelm’s command line. I could still waste time
looking for one.

#### Decision

Remove the live-update promise from Tensorlake. On Notifications and agent pages, retain it only where it clearly
identifies choices that actually update live, or omit it altogether.

#### Why

The heading’s help describes the whole page. Someone reading it has no reason to distinguish sound preferences from
alert configuration, or an agent’s hint preference from its hook setup.

Tensorlake is a stronger case than the brief suggests. Its account settings are read once per Settings opening and
shared between its forms. Seeing a change made in Credentials appear on Tensorlake does not establish that external
changes arrive live. I also found no supported command for changing those account settings.

Changing the help is enough. Building a new synchronization mechanism solely to justify this sentence would be
disproportionate.

#### What the user would still run into

Some settings are read again only after reopening Settings. Live updates would require additional coordination with
unsaved edits. The ordinary commands I found don't offer changes to the affected settings, and configuration import
already refreshes them, so this is a small practical limitation.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

I open Settings to Tensorlake, Notifications, or an agent's page (for example, to check folder trust or persistent
hooks). When I hover the scope label in the page header, Farhelm tells me that changes made from the command line or an
agent appear here right away. If I run a command or let an agent change my Tensorlake key, ntfy alerts, folder trust, or
persistent hooks while Settings is open, the page does not update—contradicting what Farhelm just promised on screen. I
would think my command failed or stop trusting what Settings says.

#### Decision

Plan a small follow-up to remove the live-updates claim from the Tensorlake page and remove or accurately qualify it on
the Notifications and agent pages (and the App page when it shows both local and helm settings) so no Settings page
promises live updates for controls that only load when opened.

#### Why

Checking `settings/frame.rs` and `settings/tensorlake_key.rs` shows Option A's premise is false for Tensorlake: nothing
on the Tensorlake page is live-pushed—its API key, SSH key, leftover sandboxes, and "create without asking" switch all
read `/api/tensorlake` once on open, just like Checkouts. On Notifications, the main cards (Blocked agents and ntfy
alerts) only load on open; on agent pages, the main switches (folder trust and persistent hooks) only load on open,
while only their "show hint" preferences update live. Removing `Section::Tensorlake` from `has_live_choices` and either
dropping or accurately scoping the hover help on mixed pages (while keeping `Scope::of(Section::App)` intact) is a tiny
change that upholds the maintainer's rule that every untrue message gets the smallest correction that makes it true.

#### What the user would still run into

External changes made from the command line or an agent to Tensorlake, Blocked agents, ntfy alerts, folder trust, or
persistent hooks still will not appear until Settings is reopened. Pushing those settings or refetching on page switch
would avoid that, but it is small—Checkouts, Containers, Recipes, and Credentials already work this way, and editing
settings externally while keeping Settings open is uncommon.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I type "blocked" into the Settings search and see a list of matching settings. The bottom of the window says "Switches
save right away. Form changes wait for Save." I open the result, and the page tells me that Blocked agents waits for
Save. The two contradict each other.

I'd probably not notice, since I'm looking at the results. If I did remember the first sentence, I might flip the switch
and expect it to be saved.

#### Decision

Show no saving note under search results. Each page keeps its own note, where the switches are.

#### Why

- **Nothing to save there:** The brief says that search shows switches. It doesn't. It lists links that open pages, so
  advice about saving has no purpose until a page is open.
- **Better than new wording:** "Most switches save right away" would leave me asking which ones. A note that changes
  with the results adds logic for a sentence nobody needs there.
- **Very small:** It is one condition, and other pages already go without a note.
- **Precedent:** The maintainer wants untrue messages corrected in the smallest way that makes them true. Here that
  means leaving the sentence out.

Closing with unsaved edits still asks first, so today's wrong note rarely costs anyone a change.

#### What the user would still run into

None.

#### Doubts

The footer looks slightly emptier during a search. I don't think that matters.

Option: B Confidence: confident Limits: none

### Q4: B, first answer

#### As the user

I search for “quiet hours” because I want to mute overnight alerts. The footer tells me switches save immediately. I
open the matching setting and turn it on. I’d expect it to take effect straight away and might overlook the Save button
while continuing through Settings.

#### Decision

Omit the generic saving advice while search results are showing. Show the destination page’s own saving instructions
when I open a result.

#### Why

The results are links to controls. I cannot actually flip the switch in the results themselves. That makes the problem
less serious than the brief might suggest, but also makes this particular footer unnecessary.

Once I open Notifications, the corrected footer names the choices that wait for Save. After I change one, the unsaved
indicator and Save button appear. Closing also asks about outstanding edits.

“Most switches save right away” would be technically safer but still leaves me guessing about the switch I searched for.
Dynamically inspecting search matches would add another place that needs to know how every control saves. Omitting the
sentence during search is simpler and tells no falsehood.

It also makes search behave consistently regardless of which page I happened to be on when I started searching.
Currently a search started from a custom-agent page can already have no such note.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q4: C, first answer

#### As the user

I open Settings and use Search to find a notification switch like Blocked agents or ntfy alerts. The search results list
those switches, and right beneath them the Settings footer says "Switches save right away. Form changes wait for Save."
Even though clicking a result opens the Notifications page—where the footer corrects itself—seeing an unqualified claim
that switches save right away directly under switches that wait for Save is flatly untrue and trains me not to trust the
footer.

#### Decision

Plan a small follow-up to fix the search-results footer—either by omitting the save-behavior note while search results
are showing (since search results are only links to pages, not editable switches or forms), or by showing a true general
note such as "Most switches save right away. Form changes wait for Save." regardless of which page is open underneath.

#### Why

The maintainer's principle is that every untrue message gets the smallest correction that makes it true. Checking
`settings/search.rs` confirms search results only display selectable rows that open the target page—there are no
toggleable switches or forms on screen during search—so showing `FOOTER_NOTE` there adds no value while actively
contradicting matching Notifications switches. Checking `settings.rs:2243` also reveals an existing inconsistency: the
footer note already vanishes during search if the hidden page happens to be a custom agent
(`self.shown.custom_agent_key().is_none()`), and appears otherwise. Omitting the note whenever `searching` is true (or
showing a qualified search note independent of `self.shown`) is a ~5-line fix that resolves both issues cleanly.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q5: A, first answer

#### As the user

I replace a GitHub token and press Save. The form says "Saving…". Usually it finishes quickly. If one of my hosts is
slow, it can stay for up to 20 seconds, and I'd start to wonder whether something is stuck.

"Saving and delivering…" wouldn't help me much. I'd still be waiting, and the longer label would show even when
everything is fast. What I want is not to wait.

#### Decision

Leave the label as it is. The planned work that stops a slow host from holding up a token replacement should decide what
the form says while hosts are still receiving the token.

#### Why

- **The label is true enough:** The operation I started with Save isn't finished. "Saving…" for a deletion named the
  wrong action, which is why that one was corrected.
- **The wait is the cause:** `TODO.md` names credential replacement as the next candidate for this work. The review item
  `token-replacement-stalls-settings.md` describes the larger effect, that other settings are held up too.
- **Avoid doing it twice:** Once saving no longer waits for hosts, new wording for the wait would probably be thrown
  away.
- **Failures aren't hidden:** Hosts that didn't get the token are listed afterwards.

#### What the user would still run into

"Saving…" can stay for up to 20 seconds without saying why. Nothing fundamental requires that. The planned work removes
it. It needs a slow or unreachable host at the moment a token is replaced, which is occasional, and the wait is limited
and loses nothing.

#### Doubts

If the planned work is dropped or far away, a line naming the slow host would be worth reconsidering.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I replace a token and press Save. The form says "Saving…", usually for a moment. With a slow host it can last up to 20
seconds, and I'd wonder what it is waiting for. When it ends, Farhelm lists any hosts that didn't get the token, so I
know then whether the old one can be retired.

#### Decision

Leave "Saving…" as it is and plan no separate wording change. Whoever does the slow-host work on replacing credentials
should decide what the form says during the wait.

#### Why

- **It's true:** The save I asked for hasn't finished. That differs from "Saving…" during a deletion, which named the
  wrong action.
- **It leads to no wrong step:** I wait, and then I get the result, including any missed hosts.
- **An explanation doesn't shorten the wait:** The wait is the real annoyance, and the to-do list names credential
  replacement as the next candidate for that work.
- **Wording now may not last:** That work changes what happens during the wait, so the sentence would probably be
  rewritten.

#### What the user would still run into

"Saving…" can stay for up to 20 seconds without a reason. Nothing fundamental requires that. A line about sending the
token to hosts would explain it, and separating storing from sending would remove the wait. It needs a slow host at the
moment a token is replaced. That is occasional, limited to 20 seconds and followed by a clear result, so I don't think a
typical user would be much bothered.

#### Doubts

Member B's sentence would be true and cheap. If the slow-host work is dropped, I'd add it.

#### What changed

My decision didn't, but one reason did. I had said that the planned work removes this wait. Members B and C are right
that the to-do entry only promises that other actions won't be held up. The form itself might still wait. I still prefer
to settle the wording there, because the present label is accurate.

Option: A Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I rotate a token used by several hosts. Saving normally takes a moment, but this time the editor sits on “Saving…” and I
can’t go back. I’d wonder whether Farhelm has stored the new token, whether a server is unreachable, and whether I
should wait before retiring the old token.

#### Decision

Explain during a replacement that saving can include sending the token to hosts. When delivery is made independent of
saving, show the two outcomes separately.

#### Why

The current label describes the outstanding request reasonably well, but omits the part that can explain a surprisingly
long wait.

The helm stores the replacement before attempting delivery. The editor receives one reply covering both, so it cannot
accurately announce the moment storage succeeds. A sentence such as “Saving… This can take longer while Farhelm sends
the token to hosts.” would explain the wait without claiming that storage or delivery has succeeded.

The to-do entry describes credential replacement as the next candidate for letting other desktop actions proceed
independently. It doesn't commit to returning a storage acknowledgement before delivery finishes. I wouldn't assume that
work will settle the wording.

#### What the user would still run into

A slow host can still hold the editor open for much of the 20-second delivery deadline. The user cannot distinguish
storage progress from delivery progress during that wait. Removing both limitations requires a separate acknowledgement
of storage and a delivery report that remains available after leaving the editor. That is worth addressing with the
existing work on slow hosts.

#### Doubts

The current wording is defensible as a description of the whole operation. I favor explaining the wait because the
distinction matters when rotating credentials.

Option: B Confidence: confident Limits: avoidable

### Q5: B, final answer

#### As the user

I replace a GitHub token. The form says “Saving…” and stays there for considerably longer than other settings. I wonder
whether the token has been stored and why saving it takes so long. Knowing that Farhelm may be contacting remote hosts
would explain the delay.

#### Decision

Include a short explanation in the Settings wording follow-up for credential replacements, such as “Saving… This can
take longer if hosts need the new token.”

#### Why

The existing label describes the requested operation accurately. The reason to change it is that replacement can involve
an unexpectedly long second step.

The suggested wording works even when no host uses the token. It also avoids claiming Farhelm has already stored it,
which the editor cannot establish until it receives the combined reply.

The existing slow-host task concerns whether credential replacement holds up other desktop actions. It could leave the
editor waiting just as long. Explaining that wait now is cheap alongside the other wording changes.

#### What the user would still run into

A slow host can still delay the editor for up to the delivery deadline. I cannot tell precisely when the token was
stored. Separating the storage acknowledgement from the delivery report would remove that uncertainty and allow the
editor to finish earlier. That belongs in the broader credential-delivery work. Twenty seconds is enough to be
bothersome when rotating a token.

#### Doubts

A and C have a reasonable case for waiting until the larger change is designed. I would not commission a separate plan
solely for this sentence.

#### What changed

I agree that unconditional “Saving and delivering…” would introduce a new inaccuracy. Conditional wording avoids it. C’s
distinction between freeing other desktop actions and freeing the editor reinforces my reason for addressing the wording
now.

Option: B Confidence: unsure Limits: avoidable

### Q5: C, first answer

#### As the user

I open an existing credential in Settings, paste a rotated token, and click Save. While Farhelm stores the token and
pushes it to any remote hosts using it, the form shows "Saving…" for up to 20 seconds if a host is slow or unreachable,
then reports any missed hosts on the Credentials overview. Waiting 20 seconds can feel slow, but "Saving…" is
truthful—the save really has not finished yet—and unlike saying "Saving…" while deleting, it does not mislead me into
thinking the wrong action is happening.

#### Decision

Leave the replacement label as "Saving…" and do not plan a standalone follow-up just to reword it.

#### Why

Unlike "Saving…" during deletion, "Saving…" during replacement is accurate: the helm stores the credential and delivers
it to hosts in one request (`crates/farhelm-helm/src/credentials.rs:515-538`), so the save is genuinely in flight until
that completes. Saying "Saving and delivering…" unconditionally on every replacement would actually be misleading when
no hosts use the credential. Note one nuance against the brief: the `TODO.md` item ("A slow host still delays ordered
desktop actions") is about taking credential replacement off the ordered lane so slow hosts do not block other desktop
actions, not necessarily making the editor return before delivery finishes. If that work still leaves the editor waiting
on delivery, the label can be reconsidered alongside it, rather than spending a separate plan on wording that is already
true.

#### What the user would still run into

Replacing a credential used by a slow or unreachable host still shows plain "Saving…" for up to 20 seconds without
explaining that it is waiting on remote host delivery. Showing a more specific label when hosts use the credential would
avoid that ambiguity, but the current label is accurate, causes no wrong action, and is small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

I rotate a credential used by several hosts and press Save. Usually it finishes quickly, but if a host is slow or
unreachable, the editor stays on "Saving…" for up to 20 seconds before returning to the overview and listing any missed
hosts. Waiting that long is annoying, and I might wonder why saving is slow, but "Saving…" is truthful—the save has not
finished—and what I actually want is not to wait 20 seconds for a slow host, not a longer sentence while I stay stuck
waiting.

#### Decision

Leave the label as "Saving…" for now, and settle any wording change together with the planned work on slow-host
credential replacement.

#### Why

Unlike saying "Saving…" during deletion, "Saving…" during replacement is accurate: the helm stores the token and
delivers it to hosts in one request (`crates/farhelm-helm/src/credentials.rs:515-538`). Member B's proposed sentence
("Saving… This can take longer while Farhelm sends the token to hosts.") is honest when hosts use the credential, though
noisy on fast saves and inaccurate if no hosts use it unless gated. More importantly,
`token-replacement-stalls-settings.md` and `TODO.md` already track the real root cause—that credential replacement
blocks for up to 20 seconds and stalls other Settings actions—and deciding whether storage returns immediately with
separate delivery reporting belongs there rather than shipping throwaway copy now.

#### What the user would still run into

Replacing a credential used by a slow host still shows plain "Saving…" for up to 20 seconds without explaining that host
delivery is the wait. Explaining delivery now (when hosts use the credential) would avoid that ambiguity, and decoupling
delivery removes the wait itself; until that work lands, the wait is bounded, accurate, and loses nothing, so the
wording gap alone is small.

#### Doubts

If the slow-host credential replacement work is deferred indefinitely, adding a host-delivery explanation when hosts use
the credential would be worth revisiting.

#### What changed

Held Option A, `confident`, `Limits: small`. Member B's strongest point—that a user rotating a token during a 20-second
stall cannot tell whether storage finished or a host is slow—is real, and `TODO.md` does not guarantee decoupling
storage from delivery. Even so, `token-replacement-stalls-settings.md` already queues fixing the stall itself, where the
real storage-vs-delivery UX should be designed once rather than patched with temporary copy.

Option: A Confidence: confident Limits: small

### Q6: A, first answer

#### As the user

A host needs an update, and I press Always update. Turning on automatic updates fails, and the list says "Could not turn
on automatic updates. Later updates will still wait for you." with a Try again button. I leave it there, import a
configuration that has automatic updates off, and the line is still there.

I can hardly picture this. Importing is something I do when moving to a new machine, and I'd have to ignore a failure
first. If it did happen, the line would still be right: automatic updates are off, and updates do wait for me.

#### Decision

Leave it as it is.

#### Why

- **The message is still true:** It describes the current state correctly, and Try again does what it says. The errors
  this plan cleared were different, since they stood beside a freshly imported value.
- **It takes two unlikely things:** One is a failed save of a simple preference. The other is an import while the
  failure is still showing and a host still needs an update.
- **It's easy to end:** Try again or the switch in Settings clears it, and so does any later point at which automatic
  updates are on.
- **Cost:** The fix is probably one line and a test, but nobody has reproduced the problem. If someone is changing this
  code anyway, clearing the line on import would be fine. It doesn't deserve a plan of its own.

#### What the user would still run into

An old but correct failure line can outlive an import. Nothing fundamental requires it. A typical user would never see
it, and pressing Try again or using the switch removes it.

#### Doubts

One could say that an import is a newer choice and should silence older failures, as a press of the switch does. That is
consistent, but the user gains almost nothing.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I press Always update, and turning on automatic updates fails. Later I import a configuration from another machine, with
automatic updates off. The list still says "Could not turn on automatic updates" with Try again, now beside hosts that
may have come from the import. I might think that the import went wrong.

I'd rarely get here, but if I did, the old line would be confusing.

#### Decision

Importing a configuration also clears an earlier "Always update" failure, even when automatic updates stay off. An
import that was refused before changing anything leaves the failure in place.

#### Why

- **The import is my newer choice:** A written rule already says that an older save's failure isn't reported once a
  newer choice has been made. Pressing the switch in Settings follows it, and an import should too.
- **It's nearly free:** The function that retires the old failure exists, and the import can call it in one place. The
  principles allow fixing a rare, harmless problem when the fix is extremely simple.
- **No plan of its own:** It belongs in the small Settings follow-up that Q2 to Q4 already need.

#### What the user would still run into

If the connection drops during an import, Farhelm can't tell whether the import happened, and the old failure goes away
in either case. That is necessary, because the answer never arrived. Farhelm says so and asks me to review the settings.

#### Doubts

None.

#### What changed

I chose A because the message stays literally true and the case is rare. Member B's point about a different set of hosts
convinced me that it can still mislead. With a ready-made function and a follow-up already planned, my argument about
cost no longer holds.

Option: B Confidence: confident Limits: necessary

### Q6: B, first answer

#### As the user

I try to enable automatic updates, get an error, then import a configuration from another machine. It has a different
set of hosts and leaves automatic updates off. Seeing “Could not turn on automatic updates” and “Try again” beside those
hosts makes me wonder whether the import failed or whether I need to repair something.

#### Decision

Retire the previous Always update failure when an import replaces the configuration, including when automatic updates
remain off. Keep the failure if the import was refused before changing anything.

#### Why

The error belongs to an earlier attempt to enable automatic updates. Importing a configuration is a newer decision about
what Farhelm should use, even when the resulting switch position happens to be unchanged.

There is a subtle distinction here. An imported file can leave this preference unspecified, in which case Farhelm keeps
the receiving machine’s saved choice. Even then, the old retry invitation accompanies a potentially different fleet of
hosts. I would retire it.

The attention list already knows how to retire an earlier choice when the Settings switch is pressed. The import
completion can use the same mechanism. It should do so independently of whether the Settings dialog is still present.

#### What the user would still run into

If the import may have committed but its outcome is uncertain, the old failure could disappear even if nothing changed.
Farhelm already warns about that uncertainty. Retaining exactly the applicable messages would require confirming which
configuration survived. The old error carries no unsaved work, and the current setting remains available to check.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q6: B, final answer

#### As the user

I tried enabling automatic host updates and it failed. Later I imported a configuration from another machine. Automatic
updates are off in that configuration. The attention list still says Farhelm couldn’t enable them and offers Try again.

I might reasonably interpret that as a problem applying the imported configuration. Pressing Try again would change the
setting I just imported.

#### Decision

Clear the earlier Always update failure when an import replaces or may have replaced the configuration. Preserve it when
the import was definitely refused before making changes.

#### Why

The second sentence of the error still describes the current setting correctly. The first sentence and retry button
refer to a decision made before the import, potentially about an entirely different fleet.

Try again is particularly misleading here. It enables automatic updates, which may be exactly what the imported
configuration was meant to turn off.

The existing `auto_update_chosen` helper retires an earlier choice. Calling it from the import completion alongside the
existing reset handles this even when Settings has closed. The cost is small enough to include with the other
follow-ups.

#### What the user would still run into

An import whose outcome is uncertain could retire the old retry invitation even if nothing changed. Determining exactly
which configuration survived would avoid that. Farhelm already warns about the uncertain import, and the preference
remains available in Settings. This is a small inconvenience.

#### Doubts

None.

#### What changed

A is persuasive about how infrequently this occurs. I would agree it needs no standalone plan. The existing helper and
the opportunity to include it with the other Settings work settle the cost question for me.

Option: B Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

In the sidebar's host attention list, I click Always update to turn on automatic remote-host updates, and saving that
preference fails, leaving an error banner saying automatic updates could not be turned on. Later I open Settings and
import a configuration file from another machine where automatic updates are turned off. Back in the main window, my
entire configuration has been replaced by the imported file, yet the old "Could not turn on automatic updates" error
from before the import is still sitting in the attention list as if it still applied to my current settings.

#### Decision

Plan a small follow-up so importing a configuration also clears any leftover "Always update" failure in the host
attention list.

#### Why

Always update writes the exact same automatic-updates preference whose stale failure inside Settings was just cleared on
import (`b3ee093dd`). Leaving the failure behind in the attention list violates the maintainer's principle that a
message goes away with what it is about. Checking `hosts/status.rs` and `settings/transfer.rs` shows
`hosts::status::auto_update_chosen(cx)` already exists and is `pub(crate)`; calling it in `transfer.rs::imported`
whenever `may_have_replaced(&result)` is true is literally one line of code (and works even if the Settings dialog
closed before the import reply arrived). Even for an uncommon sequence, a one-line reuse of an existing helper easily
clears the bar.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q6: C, final answer

#### As the user

In the sidebar's host attention list, I click Always update and saving that preference fails, leaving a notice saying
Farhelm could not turn on automatic updates with a Try again button. Later I import a configuration file from another
machine where automatic updates are off. Back in the main window, my configuration—and possibly my whole list of
hosts—has been replaced, yet the old "Could not turn on automatic updates" failure is still sitting there as if the
import failed or my old click still applied.

#### Decision

Include a fix in the Settings follow-up so importing a configuration clears any leftover "Always update" failure in the
host attention list, even when the imported configuration leaves automatic updates off. Keep the failure only if the
import was refused before changing anything.

#### Why

Member A notes the second sentence ("Later updates will still wait for you.") stays true and the sequence is rare, not
worth its own plan. However, the first sentence ("Could not turn on automatic updates.") is an error from a pre-import
attempt on a potentially different fleet, tied to the exact same preference whose Settings refusal PR 8 already clears
on import (`b3ee093dd`). Because we are already planning a Settings follow-up (Q2, Q3, Q4, Q7), this needs no separate
plan—it is a one-line call to the existing `pub(crate)` helper `hosts::status::auto_update_chosen(cx)` inside
`settings/transfer.rs::imported` whenever `may_have_replaced(&result)` is true, plus a small test.

#### What the user would still run into

If an import fails with an uncertain outcome (such as a lost connection where the helm may or may not have committed),
the old Always update failure is cleared even if nothing changed. Telling for sure would require knowing whether the
helm committed, which is impossible when the reply is lost (necessary), and Farhelm already warns that the import's
outcome is uncertain.

#### Doubts

None.

#### What changed

Held Option B and `confident`, and changed `Limits` from `none` to `small` to acknowledge Member B's point about
uncertain imports retiring the old failure even when the helm may not have committed (though I note the underlying
uncertainty is necessary). Member A's cost concern disappears once this rides along as one line in the Settings
follow-up we are already planning.

Option: B Confidence: confident Limits: small

### Q7: A, first answer

#### As the user

I close Settings and choose Save. One save takes a while, perhaps a token going to a slow host. I remember something
else, open another page and start typing. Then a save is refused. The page changes under my hands, my search is cleared,
and my next keys go somewhere I didn't choose.

I did ask to close, but I've visibly gone on working. I want to know that something failed, without being dragged to it.

#### Decision

If I've pressed or clicked anything since choosing Save, Settings stays open where I am, with my search, focus and text
untouched. The failed page is marked in red in the list, even if it also has unsaved changes. If I've done nothing,
Settings shows the failed page as today.

#### Why

- **Same situation, same behavior:** A page's own Save already works this way. I couldn't guess why the closing Save
  differs.
- **Keys go to the wrong place:** That is worse than a cosmetic jump.
- **Precedent:** The maintainer agreed that the last choice wins while focus and typed text stay put. The general focus
  rules say the same, and the rule about closing doesn't mention someone who has moved on.
- **Moderate cost:** The check and the red mark exist. The same treatment should cover every way a closing Save can
  stop: a refusal, a draft changed meanwhile, a key question and hosts that missed a token.

This settles the open review item, which should be closed with the fix.

#### What the user would still run into

If every save succeeds and I've only been looking around, Settings still closes. Nothing fundamental requires that, but
I asked for it, and newly typed changes keep Settings open. A typical user wouldn't mind.

#### Doubts

The reason closing stopped is less prominent than today. The red mark must therefore appear for every kind of failure,
not only for checkout fields.

Option: B Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

I choose Save while closing Settings. While it works, I remember another change, find it through Search and start
typing. Suddenly the search disappears and another page opens. My earlier text may be intact, but my next keystrokes are
going somewhere I didn’t intend.

If I’d simply waited for Settings to close, I’d want it to take me straight to whatever prevented that.

#### Decision

Show the failed page directly when I’m still waiting. Once I’ve moved on, leave my page, search, focus and typing alone,
and give me a visible, actionable explanation of why Settings stayed open.

#### Why

The two expectations are compatible. The original request to close matters until the user does something newer.

The closing Save already records the initiating input. Apply the existing moved-on check before changing pages, clearing
Search or scrolling. Do the same when a listed draft has changed meanwhile or a key question needs an answer.

A sidebar mark alone is insufficient because Search can filter out the affected page. A brief persistent explanation
with an action to open that page would work even then. Distinguish a failure from an unsaved draft, and keep later
drafts unsaved when the sequence stops.

Resolve the conflicting written rules as part of the existing `refused-close-save-pulls-user-back.md` follow-up.

#### What the user would still run into

After moving on, I have to choose when to visit the failed form. That is the appropriate consequence of keeping my
current work uninterrupted. The explanation should let me get there directly by keyboard.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q7: C, first answer

#### As the user

I close Settings with unsaved changes and choose Save. Usually I wait a moment, and if a save fails I want Settings to
stay open on that page and show me why closing stopped. Sometimes, though—especially if a credential replacement takes
several seconds—I change my mind while it is saving, click another page or Search, and start typing. Right now, when an
earlier save fails, Settings rips me off the page I am working on, wipes out my search query, and steals keyboard focus
mid-keystroke. That breaks my typing for no reason the user could guess, since saving a single page or waiting on a
close already leaves my focus alone once I move on.

#### Decision

Plan a follow-up applying the same stay-put behavior to closing Saves once the user has moved on—keeping their current
page, search, focus, and typed text intact, marking a refused page that dropped its draft in red in the sidebar, and
still jumping immediately to the refused page when the user has waited without moving on—and align the written rules
accordingly.

#### Why

Right now waiting closes (`R-NR1D5`) and page Saves (`R-6EQWQ`) respect `focus::has_moved_on`, while closing Saves
(`R-MBG7X`) do not, creating an explicit conflict with `R-V4P1S` / `R-8E0C9`. Everything needed is already built:
`SaveLoop::close` already stores and refreshes the close press `Mark`, and `reveal_loop_failure` already handles staying
put plus setting `unseen_refusal` (the red `!` mark that stops the next Close) when a form drops its draft. Passing the
close press through `reveal_loop_failure` and guarding `scroll_to_close_refusal` and `advance_loop`'s changed-draft
`show_page` with `has_moved_on` unifies all three paths cleanly in minimal code. Users who wait without touching
anything still see the refusal immediately.

#### What the user would still run into

If you choose Save on close, click another page just to glance at something without editing, and a form that keeps its
draft (such as ntfy alerts) fails, Settings stays open without jumping to Notifications; you see the existing
unsaved-changes dot in the sidebar, and pressing Close again names or shows it. That is avoidable (by showing a toast or
marking every failed page in red), but small because you intentionally navigated away and pressing Close immediately
surfaces the remaining unsaved form.

#### Doubts

A sensible person could argue that because the user explicitly asked to close Settings, a refusal stopping that close
should still take them back even if they clicked elsewhere; however, once they start searching or typing elsewhere,
stealing focus mid-keystroke is the sharper violation, and leaving waiting users completely unchanged avoids hurting the
common case.

Option: B Confidence: confident Limits: small

### Q8: A, first answer

#### As the user

I turn on ntfy alerts for the first time and press Save, but I haven't entered a topic. The save is refused, and the
reason is on the last line of a long page, probably below what I can see. Save seems to do nothing.

On Checkouts, I type a long command to run after cloning. The save is refused, and my text is gone. The error tells me
why, but I have to write everything again. I'd care about both, and losing the text would annoy me most.

#### Decision

Plan two fixes together with Q7. A refused page Save scrolls to its reason unless I've moved on. A refused checkout
folder or command stays in the field so that I can correct it.

#### Why

- **They finish this plan's job:** The plan settled which page a refused save shows, but only a closing Save scrolls to
  the reason. The review item `refused-settings-save-shows-no-reason.md` asked for both to be fixed together.
- **Lost text is the cause of a workaround:** The red mark exists because refused checkout text is thrown away. The
  other forms keep it. No rule gives a reason for the difference, and `refused-checkout-save-erases-typed-text.md`
  records it.
- **Moderate cost:** The scrolling exists. Keeping the text changes a written rule and needs care when the stored value
  was changed elsewhere: show the new value and still offer my text.

Separately, the report names a failing check of the screenshot comparison tool, whose scene list is out of date. Two
other plan reports name it too, and I found no to-do entry. It needs one small fix, unrelated to users.

I found nothing else. The flaky test from the landing is already recorded.

#### What the user would still run into

None.

#### Doubts

Both problems already wait in the review queue, so ordinary triage could handle them. I read the code but didn't see the
page drawn, so "below what I can see" is likely, not confirmed.

Option: B Confidence: confident Limits: none

### Q8: A, final answer

#### As the user

I save a long command to run after cloning and go to another page. Checkouts gets a red mark. I open it, the mark
disappears, and the top of the page looks normal. The error is further down, and my command is gone.

Or I turn on ntfy alerts without a topic and press Save. Nothing seems to happen, because the reason is at the bottom of
a long page. Both are ordinary things to do, and both would annoy me.

#### Decision

Bring both queued items into this follow-up, together with Q7. A refused save shows its reason when I'm still waiting or
when I open the marked page. A refused checkout folder or command stays available for correction.

#### Why

- **The red mark needs it:** The mark goes away when the page opens, but the page opens at its top. I checked that
  nothing scrolls to the error. The new mark can therefore lead me to a page that seems fine.
- **Typed work is lost:** Other forms keep refused text, and no rule gives a reason for the difference. If the stored
  command changed elsewhere, Farhelm should show the new one and still offer mine.
- **One change, not three:** Q7 touches the same code, and one review item asks for the fixes to be made together. Both
  items leave the queue with the fix.

The screenshot comparison tool deserves a mention, but not here. Its scene list is out of date, so it refuses to run,
and I found no to-do entry. It needs a small separate fix.

#### What the user would still run into

None from this decision. Losing a recipe's unsaved edits when its deletion fails is separate. The maintainer accepted
that on 2026-12-24, because the user had just agreed to delete the recipe. Nothing new suggests reopening it.

#### Doubts

I read the code but didn't see the pages drawn. Keeping refused checkout text also changes a written rule.

#### What changed

Member B's point about opening the marked page makes the case stronger: this is a gap in what the plan delivered, not
only an older problem. Member C's two items belong to Q2 and Q4 and don't replace these.

Option: B Confidence: confident Limits: none

### Q8: B, first answer

#### As the user

I edit a long post-clone command, press Save and switch pages. A red exclamation mark tells me something failed. I open
Checkouts, the mark disappears, and I see no explanation. Further down the page, my command has reverted and the error
is below the visible area.

Even if I find it, I may have to reconstruct the command I wrote.

#### Decision

Make opening a marked page reveal the actual failure, and make ordinary page saves expose their errors when I’m still
waiting. Also preserve rejected checkout text for correction or recovery.

#### Why

The new mark is cleared when the page is drawn. Drawing the page does not establish that the explanation was visible.
The existing short-window test establishes that the post-clone field can be below the visible area. Closing Settings
explicitly scrolls to that failure, but opening the marked row normally does not.

The queue already has `refused-settings-save-shows-no-reason.md` and `refused-checkout-save-erases-typed-text.md`.
Address those together. A conflicting external change should still require reviewing the newly stored value before
overwriting it.

I would leave the recipe deletion decision alone. The maintainer explicitly accepted losing those edits after confirming
deletion of the whole recipe on December 24. The other reported Tensorlake overlap is covered by the landed change
locking both key forms during Test.

#### What the user would still run into

If a confirmed recipe deletion fails after Settings closes, the recipe survives without its edits. Waiting for deletion
or retaining the draft would prevent that loss. The maintainer accepted this tradeoff, but the loss remains avoidable.

#### Doubts

None.

Option: B Confidence: confident Limits: avoidable

### Q8: B, final answer

#### As the user

I enter a long post-clone command, press Save and move on. A red mark tells me the save failed. I return to Checkouts,
the mark disappears, and the reason is somewhere below the visible part of the page. My command is gone.

I’d want the explanation in view and my text available to correct. Having to reconstruct a script is considerably worse
than an inaccurate footer.

#### Decision

Promote both queued fixes into the follow-up alongside Q7. Reveal a refused save’s explanation when I’m waiting or
deliberately return to its marked page, and preserve rejected checkout text for correction or recovery.

#### Why

The existing scroll behavior for closing saves provides a starting point for `refused-settings-save-shows-no-reason.md`.
Drawing a page is insufficient evidence that its error was visible.

`refused-checkout-save-erases-typed-text.md` addresses the reason Checkouts needs special treatment in the first place.
Preserve the attempted value while showing any newer stored value, and require a fresh decision before overwriting an
external change. Apply this across the shared checkout fields.

The stale screenshot scene inventory deserves a separate tooling follow-up. It predates this plan and does not affect
these product decisions.

#### What the user would still run into

Closing during a confirmed recipe deletion can still lose unsaved edits if deletion fails. Waiting for deletion or
retaining the draft would prevent that. The maintainer explicitly accepted this tradeoff on December 24 because the user
had agreed to delete the whole recipe. I would leave that decision intact.

#### Doubts

None.

#### What changed

A reinforced the case for promoting both queued items. C’s additional findings are covered by Q2 and Q4. The recipe
limitation remains technically avoidable and involves lost edits, but it warrants no new decision here.

Option: B Confidence: confident Limits: avoidable

### Q8: C, first answer

#### As the user

Two small loose ends remain in the landed changes beyond Q1–Q7. First, if I type a Tensorlake API key, try to save while
another Settings change is already saving, and then press Discard, the "another change was already saving" error stays
stuck under the empty field—the exact same bug Q2 raised for notification alerts and checkout fields, just missed on the
Tensorlake key form. Second, if I start a Settings search while viewing a custom agent page, the footer note disappears
completely, whereas starting the exact same search from any other page shows the footer note.

#### Decision

Fold both missed loose ends into the small follow-ups from Q2 and Q4: clear the stale busy message on Discard for the
Tensorlake API key form as well, and make the search-results footer independent of whichever page happens to be open
behind Search. Nothing else in the landed plan needs action.

#### Why

Inspecting all eight landed commits (`99ae5d883` through `b3ee093dd`) and every Settings form holding `Refused` shows
`TensorlakeKey::discard` (`crates/gui/farhelm-gui/src/settings/tensorlake_key.rs:550`) clears `self.outcome` but forgets
`self.refused = Refused::default()`, which neither the report nor Q2 listed. Likewise, PR 1's footer condition in
`crates/gui/farhelm-gui/src/settings.rs:2243` checks `self.shown.custom_agent_key().is_none()` even when `searching` is
true, so Search's footer arbitrarily depends on the hidden page. Both are one-line fixes that belong in the Q2 and Q4
follow-ups. Everything else in the plan and report—including skipping a recipe whose deletion is in flight (`R-NS0X3`),
PR 6's 106-line size, and the already-closed Tensorlake Test race—is settled and sound.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q8: C, final answer

#### As the user

Two real usability problems sit right beside what this plan changed. First, if I turn on notification alerts without a
topic and press Save, the refusal appears at the bottom of a long page, out of sight—so Save looks like it did nothing.
The same happens if a red exclamation mark warns me a Checkouts save failed: clicking Checkouts immediately clears the
mark, and if the failed post-clone command is below what is visible, I see no error at all. Second, if a Checkouts
folder or a long post-clone script is refused because of a typo or conflict, Farhelm erases everything I typed and makes
me write it again—unlike every other Settings form.

#### Decision

Promote both fixes into the Settings follow-up alongside Q7: scroll to the failure on ordinary page Saves (when the user
has not moved on) and when opening a red-marked page, and keep refused checkout folder and post-clone text in the field
so the user can fix it rather than retyping it. Leave the already-accepted recipe-deletion behavior alone, and fix the
stale screenshot-tool scene list separately as a small developer-tooling chore.

#### Why

Reading `refused-settings-save-shows-no-reason.md` and `refused-checkout-save-erases-typed-text.md` confirms both
Members A and B are right. `edit_finished` already has `scroll_to_close_refusal` for closing Saves; extending it to
ordinary page Saves (and to clicking a section row that holds `unseen_refusal`, before `page_drawn()` clears the mark)
finishes PR 5 cleanly. Keeping refused checkout text fixes lost user input and addresses the root cause that forced PR
5's Checkouts-only red mark and PR 2's special-cased discard—requiring rule updates (`R-8YPQ2`, `R-V8TGG`, `R-C4076`)
and care on stale-base conflicts so the newly stored value is shown without silently overwriting it or wiping the user's
draft. The recipe-deletion edit-loss tradeoff was explicitly accepted by the maintainer (`R-NS0X3`) and stays as is. The
out-of-date scene list in `scripts/test-gui-screenshot-batch.py` affects only developer checks and warrants a separate
tiny cleanup.

#### What the user would still run into

If you confirm deleting a recipe, close Settings before the deletion finishes, and the deletion later fails, the recipe
remains without your unsaved edits. Waiting for deletion or keeping the draft would avoid that, but the maintainer
explicitly accepted this tradeoff (`R-NS0X3`) because the user just chose to delete the whole recipe, so it is small.

#### Doubts

Keeping refused checkout text touches Host settings and the launcher's first-time folder field as well, and needs clean
conflict UX when the stored value changed elsewhere, so it may fit best as its own PR within (or right beside) the
follow-up.

#### What changed

Kept Option B and `confident`, shifted `Limits` from `none` to `small` (for the accepted recipe-deletion tradeoff), and
adopted Members A and B's proposals to pull forward `refused-settings-save-shows-no-reason.md` (including scrolling when
opening a red-marked page) and `refused-checkout-save-erases-typed-text.md`. In Round 1 I had not read those two queue
items; reading them showed they directly finish PR 5 and fix the root cause of losing typed checkout scripts, while my
Round 1 loose ends are already folded into Q2 and Q4.

Option: B Confidence: confident Limits: small
