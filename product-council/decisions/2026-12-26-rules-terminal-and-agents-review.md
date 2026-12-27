# Remote links on Linux, recipe deletion edits, and written rules for terminals and agents

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of rules-terminal-and-agents
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent updates brought thirty of Farhelm's written design and behavior rules — covering terminals, file uploads,
Settings, dialogs, and agent requests — into line with how the app already works, without changing app behavior. Five
open questions came out of checking those updates:

1. **Linux approval dialog for a remote agent's localhost link:** In the Linux desktop app, when an agent on a remote
   host asks to open a localhost link (such as a development server it started), Farhelm does not yet offer a tunnel on
   Linux. Instead, the approval dialog falls back to saying the link points to your own machine or local network, with
   Allow, Always allow, and Deny buttons. Clicking Allow opens the link against your own computer (reaching nothing or
   an unrelated local program), and clicking Always allow repeats that silently for future local links from that host.
   Should Farhelm leave the dialog as it is until Linux gains tunnel support, hold off and decide later whether to fix
   the dialog sooner, or fix the Linux dialog now so it tells you the port is on the remote host and that opening it
   directly reaches this computer (and decide whether to drop Always allow)?
2. **Configuration import leaving a deleting recipe out of its unsaved-changes list:** If you open Settings, edit a
   recipe, start deleting that recipe, and then open the configuration import confirmation dialog while the deletion is
   still running, the dialog lists which unsaved Settings forms will be discarded — but omits the recipe being deleted.
   If the deletion fails while the dialog is open and you then confirm the import, your unsaved edits on that recipe are
   discarded without having been named in the warning. Should Farhelm keep the behavior as it is and record this
   exception in the written rules alongside closing Settings during a recipe deletion, leave both the app and the
   written rules unchanged, or change the import warning so it also lists a deleting recipe's unsaved edits?
3. **Slow recipe deletion hitting the 20-second limit and discarding unsaved edits:** When deleting a recipe takes more
   than 20 seconds — or returns a timeout error sooner while cleanup may still finish on the remote side — Farhelm
   closes the recipe editor right away and moves the deletion status onto the recipe row while deletion continues in the
   background. Any unsaved edits in the editor are discarded, so if the background deletion later fails, the recipe
   stays in its last saved form without those edits. The written rules already record losing unsaved edits when you
   close Settings during a recipe deletion, but not when this 20-second timeout closes the editor. Should Farhelm accept
   the behavior and record it in the written rules, leave both the app and the written rules unchanged, or change the
   app to keep the editor or its unsaved edits around past 20 seconds until the deletion succeeds or fails?
4. **Two written rules omitting safety checks Farhelm already enforces:** This has no visible effect on users today;
   Farhelm already enforces both safety checks, and only the written rules are incomplete. One written rule says that if
   Farhelm cannot find a terminal's local connection endpoint, the terminal is unconditionally gone — leaving out that
   Farhelm still checks whether a running terminal process is still alive before treating it as gone. Another written
   rule omits a safety refusal when you delete a failed session (which can stop remaining tabs and agents in that
   session): Farhelm still refuses if it cannot check whether an earlier agent recorded in that session is still
   running. Should Farhelm leave both written rules as they are (since neighboring rules already state the stricter
   behavior), or update both written rules so they match the safety checks Farhelm already performs?
5. **Anything else left to fix or update after these rule changes:** Beyond questions 1 through 4, does anything else in
   these rule updates need a change or decision? In particular, Farhelm's main written promise about agent permission
   questions now names one exception — details an agent puts only in custom, agent-specific fields that Farhelm does not
   read or display — while omitting a second already-accepted gap where an agent sends details separately for an action
   Farhelm has no start record for (for example, because the agent skipped announcing the start or Farhelm forgot older
   actions in a long session). Should Farhelm add that second exception to its main permission-question promise and
   upcoming user-documentation updates, or leave the wording focused on the first exception alone (and do any other
   minor items from these updates need work, such as restarting into the right conversation when one Grok Build session
   runs inside another, or receiving a duplicate alert when Farhelm retries a notification for an agent waiting on you)?

## As the user

1. I am using Farhelm on Linux, and an agent on my remote development server starts a web app and asks to open a
   localhost link (such as port 3000 or 5173). The approval dialog says the link points to my own machine or local
   network and offers Allow, Always allow, and Deny. I trust that and click Allow, expecting to see the agent's page,
   and instead hit a dead port or an unrelated project running on my laptop — wasting time debugging a server that is
   working fine. Worse, if I click Always allow thinking I am approving future previews, I have silently allowed that
   remote host to open any local-network link on my computer without asking again. Before I approve the link, I want
   Farhelm to tell me which computer the port lives on and which computer my browser will actually visit.
2. I open Settings, edit a recipe, change my mind, and confirm deleting that whole recipe. While the deletion runs, I go
   to Export & import and choose a configuration file to import. The confirmation dialog's top warning tells me this
   replaces my entire configuration, including all recipes, and below that it lists the unsaved Settings forms that will
   be discarded. It does not list the recipe I just told Farhelm to delete. In the usual case where deletion succeeds,
   seeing that recipe flagged as an unsaved change would make me wonder whether the deletion worked at all. Still, if
   deletion happens to fail while I am reading the dialog, I might expect the list of drafts at risk to be accurate
   before I confirm.
3. I open a recipe in Settings, type a few edits, decide to scrap it, and confirm Delete. Remote cleanup takes longer
   than 20 seconds, so Farhelm closes the editor and shows the ongoing deletion status on the recipe row instead of
   leaving me stuck in a locked form. If the deletion later fails in the background, the recipe stays in the list as I
   last saved it, without the edits I typed before confirming Delete. Most of all I want to know that the deletion
   failed; whether I would miss edits on a recipe I had explicitly asked to throw away depends on whether I changed my
   mind after the failure.
4. I see nothing wrong in Farhelm today, because the app already enforces both safety checks. I would only feel the
   effect later if a future change trusted an incomplete written rule and dropped one of those safeguards, causing
   Farhelm to forget a terminal that is still running or to delete a failed session without confirming whether an
   earlier agent is still active.
5. When a directly integrated agent asks my permission to run a command or edit a file, I decide from what the
   permission bar shows. If the bar only shows a short label such as "Run build", I assume Farhelm would show the full
   command if the agent had supplied it. In a rare case where an agent sent details separately for an action Farhelm has
   no start record for, Farhelm ignores that update and shows only what came in the permission question itself, without
   telling me anything was left out. Even if no supported agent is known to behave this way today, I want Farhelm's
   promise and user documentation about the permission bar to be honest rather than implying that custom, agent-specific
   fields are the only exception.

## Decision

1. **Linux approval dialog for a remote agent's localhost link — confident:** Fix the Linux approval dialog now so that
   when a remote agent asks to open a localhost link, the dialog names the remote host and port, explains that opening
   the link directly reaches this computer instead, and replaces Allow and Always allow with just Open and Deny —
   matching the Mac app's direct-open buttons for remote localhost links, where Mac already withholds Always allow.
   Waiting for Linux tunnel support or holding off until later were turned down because the dialog currently shows a
   misleading message that users act on, and the fix is small because the dialog already knows the remote host name and
   that the link comes from a remote host. Keeping Always allow with clearer wording was also turned down because that
   button grants standing permission for all local-network links from that host — far broader than one remote preview —
   and anyone who wants that standing permission can still turn it on in that host's settings.
   - _Limits:_
     - On Linux, Farhelm still cannot tunnel the remote port from the dialog; you can only deny the link or open it
       directly against your own computer (avoidable by adding tunnel support on Linux, which is separate future work;
       small for this decision because the Linux desktop app does not yet have a released installer and few people run
       it).
     - Clicking a remote session's localhost link inside a Linux terminal still opens against your own computer without
       a warning (avoidable once Linux gains tunnel support; already accepted as small in the meantime).
     - Linux users who forward ports manually lose the one-click Always allow shortcut on this dialog and must click
       Open each time or turn on local-network links in that host's settings (avoidable by keeping the button; small
       because the host setting preserves the choice without exposing other users to an accidental broad grant).
     - A remote host that already has standing local-network link permission turned on still opens these links directly
       without asking, matching the Mac app (avoidable only by overriding an explicit permission the user already
       granted; small).
     - A remote localhost link on port 0 is not treated as a development server and still falls back to the generic
       local-network wording (avoidable; small because real services do not listen on port 0).
2. **Configuration import leaving a deleting recipe out of its unsaved-changes list — tentative (recommended):** Leave
   the app behavior as it is and record this exception in the written rules alongside closing Settings during a recipe
   deletion. Leaving the written rules unchanged was turned down because Farhelm's written rules and actual behavior
   should match. Changing the import confirmation dialog to list a deleting recipe with conditional wording ("if the
   recipe is still there when the import goes through") was turned down because in the ordinary case where deletion
   succeeds, listing a recipe the user just told Farhelm to delete adds noise and confusion to a warning about replacing
   the whole configuration. The failure path is also very narrow: you can open the import dialog while a recipe deletion
   is running, but Farhelm will not let the import go through while deletion is still active — nor while any built
   images for that recipe still need cleanup — so the omission only matters if deletion fails on a recipe with nothing
   left to clean up while the confirmation dialog is sitting open and you then confirm.
   - _Limits:_
     - If a recipe deletion fails while the import confirmation dialog is open and you then confirm the import, your
       unsaved edits on that recipe are discarded without having been named in the unsaved-forms list (avoidable by
       listing deleting recipes with conditional wording or updating the list live when a deletion fails; recommended as
       small because you already confirmed both deleting that recipe and replacing every recipe, though a stricter view
       holds that the warning should still list it conditionally).
3. **Slow recipe deletion hitting the 20-second limit and discarding unsaved edits — tentative (recommended):** Accept
   the current behavior and record it in the written rules alongside closing Settings during a recipe deletion: once you
   confirm deleting a recipe, its unsaved edits are given up if the editor closes at the 20-second limit — or sooner on
   a timeout error — before deletion finishes, even if the deletion later fails. Keep reporting late background deletion
   failures as a separate issue. Leaving the written rules unchanged was turned down because Farhelm's written rules and
   actual behavior should match. Keeping the editor open past 20 seconds was turned down because it would trap users in
   a locked form during slow remote cleanups. Stashing a hidden recoverable draft after closing the editor was turned
   down because the helm does not currently send late deletion results back to the desktop app once 20 seconds have
   passed, so preserving and restoring a draft would require new late-failure reporting plus complex state to match the
   draft back to the right recipe — disproportionate work for edits the user explicitly discarded when confirming
   Delete.
   - _Limits:_
     - If a recipe deletion hits the 20-second limit (or returns a timeout error sooner) and ultimately fails, the
       recipe remains in its last saved form and your pre-delete unsaved edits are lost (avoidable by keeping the editor
       open longer or adding late-failure reporting and saved-aside draft recovery; the recommendation treats this as
       small because you already confirmed deleting the whole recipe, though it stays tentative because — unlike closing
       Settings during a deletion — waiting 20 seconds involves no second user action, so losing draft edits after a
       failed deletion can still be viewed as an avoidable loss that matters).
     - After a late background failure, the recipe row can continue saying deletion is underway until late-failure
       reporting is added (avoidable; left to a separate fix).
4. **Two written rules omitting safety checks Farhelm already enforces — confident:** Update both written rules so they
   accurately describe the safety checks Farhelm already enforces, with no change to app behavior: note that when a
   terminal's local connection endpoint is missing, Farhelm still checks whether a live terminal process is running
   before treating the terminal as gone, and note the independent refusal when deleting a failed session if Farhelm
   cannot check whether a recorded agent is still running (without changing what Farhelm is allowed to stop). Leaving
   both written rules unchanged was turned down because future changes rely on these rules directly, and leaving out a
   safety check on running terminals or session deletion risks someone removing a working safeguard later.
   - _Limits:_ None for Farhelm users.
5. **Anything else left to fix or update after these rule changes — confident:** Along with the two rule corrections in
   item 4, add one sentence to Farhelm's main written promise about agent permission questions — and include it in the
   planned updates to Farhelm's user documentation on agent permissions — naming the second already-accepted gap:
   details an agent sends separately for an action Farhelm has no start record for are ignored and do not appear in the
   permission bar. Leave the permission behavior itself unchanged, and leave the remaining minor items alone (restarting
   into the right conversation when one Grok Build session runs inside another is honestly noted as unverified in real
   use, and receiving a duplicate alert when Farhelm retries a notification for an agent waiting on you follows existing
   alert rules). Leaving the main permission-question promise focused only on custom, agent-specific fields was turned
   down because naming one exception makes the list look complete on an approval screen users depend on. Refusing
   permission requests whenever an update arrives for an action without a start record was turned down because Farhelm
   forgets older actions in long sessions, so refusing those requests would risk cancelling legitimate work.
   - _Limits:_
     - In the rare case where an agent sends details separately for an action Farhelm has no start record for, the
       permission bar still omits those details without telling you (avoidable by retaining unbounded action history or
       refusing requests after unknown updates, at the risk of cancelling legitimate requests in long sessions; small
       because no supported agent is known to behave this way).
     - Farhelm's user documentation on agent permissions will continue to slightly overstate that the permission bar
       shows the full command until the next documentation update (avoidable by editing those pages immediately; small).
     - Restarting into the right conversation when one Grok Build session runs inside another has not yet been tested
       against a real nested session (avoidable by running a real nested session on a paid agent account to verify it;
       small because the setup is unusual).

## Why

1. **Q1 (Linux remote localhost approval dialog):** The dialog currently tells the user the link points to their own
   machine or local network, which is actively misleading about where the requested server lives and causes users to
   open dead ports or unrelated local services. Under the maintainer's `2026-12-24-messages-tell-the-truth.md` ruling,
   untrue messages get the smallest direct correction (unlike unwarned terminal link clicks on Linux, which
   `TRIAGE_OUTCOMES_ARCHIVE.md` accepted on 2026-12-24). The fix is small: the helm already sets `tunnel_available` and
   sends the remote host name (`crates/farhelm-helm/src/approvals.rs`), while
   `crates/gui/farhelm-gui/src/approvals/model.rs` couples the remote-loopback wording and the omission of
   `Always allow` to `TunnelOffer::Offered` (which `tunnel::offer` in `crates/gui/farhelm-gui/src/approvals/tunnel.rs`
   returns as `NotOffered` on Linux). Decoupling both the explanation and the button set from `TunnelOffer::Offered`
   fixes the message, clears `review_feedback_queue/trailing-linux-remote-loopback-link-unwarned.md` now, and prevents
   `Always allow` from silently setting `local_links_without_asking` (`R-X8BGV`, `R-70868`) for all future local-network
   links from that host — while Host settings keeps that switch available for users who genuinely want it.
2. **Q2 (configuration import omitting a deleting recipe):** The user has already confirmed deleting the recipe and is
   on a confirmation screen whose banner announces that importing replaces the entire configuration, including all
   recipes. In addition, the helm refuses an import while deletion is running and withholds confirmation while built
   images remain to clean up, so the omission only bites if deletion fails on a recipe with nothing left to clean up
   while the dialog sits open. Keeping `crates/gui/farhelm-gui/src/settings/transfer.rs` (`unsaved_sentence`) aligned
   with `Edit::state` (`settings/editing.rs`) and `asks_before_leaving` (`settings/recipes/editor/leaving.rs`) avoids
   splitting dirty-form logic and avoids noisy conditional warnings in the normal case where deletion succeeds. Adding
   the exception to `R-D49ES` / `R-NS0X3` (`CONTRACT/settings-and-preferences.md`) brings the written rules into
   agreement with accepted behavior (`close-during-recipe-delete-drops-edits.md`, 2026-12-24). The competing view
   (Option C) notes that `R-D49ES` promises an accurate inventory of drafts at risk before confirmation and that the
   editor already tracks whether it has edits, making a conditional entry inexpensive if the maintainer prefers an
   exception-free list.
3. **Q3 (slow recipe deletion hitting the 20-second timeout):** Confirming Delete expresses the user's intent to destroy
   the whole recipe, edits included — the same rationale accepted on 2026-12-24 for closing Settings during a recipe
   deletion — and the editor already prevents new edits once deletion starts. Closing the editor at the 20-second reply
   bound (`CARRIES_ON = 504` in `crates/gui/farhelm-gui/src/settings/recipes/editor/leaving.rs`, a 2026-11-15 design
   decision) keeps Settings responsive during slow remote snapshot and image cleanups. Preserving a recoverable draft
   past 20 seconds is much costlier than it looks because the helm never pushes late deletion failures back to the app
   today (it only logs them, tracked separately in `late-recipe-delete-failure-never-shown.md`), so restoring drafts
   would require new late-failure reporting plus hidden draft state handling replacement recipes with the same name and
   interactions with later edits or imports. Documenting both the 20-second timeout and early HTTP 504 timeout failures
   in `R-H6N07` (`CONTRACT/environments-recipes.md`) and `R-NS0X3` (`CONTRACT/settings-and-preferences.md`) aligns the
   rules with the app, while leaving the outcome tentative because one member kept `unsure` and `Limits: avoidable`
   given that waiting involves no second user action.
4. **Q4 (two incomplete written rules on existing safety checks):** Both omissions are real contradictions between
   written rules and code on safety-critical paths, and under `2026-12-24-wrong-written-rules.md` written rules must
   stay aligned with the implementation so future changes do not drop working guards. In
   `crates/farhelm-supervisor/src/hosts/CONTRACT.md`, `R-ESHTV` calls a missing socket file unconditionally gone even
   though `confirm_with_process` (`crates/farhelm-supervisor/src/hosts/client.rs`) and `R-HQRVS` still check for a live
   process and treat a failed lookup as uncertain. In `crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`,
   `R-JGQCF` says only a remaining liveness condition requires guarded host checks on Delete even though `teardown.rs`
   and `R-9BG71` still independently refuse when an unheld recorded agent host is unreadable. Updating both with a few
   sentences — and routing the `R-JGQCF` destructive-consent wording through normal wording review without widening or
   narrowing consent — costs almost nothing.
5. **Q5 (second accepted gap in the permission-question promise and docs note):** Commit `70a3dfa95` updated `R-N40W8`
   (`CONTRACT/direct-agents.md`) to name one accepted omission from the permission bar — details placed only in private
   fields (`rawInput` or `_meta`) — while leaving out the second accepted gap already recorded in `R-2G0T3`
   (`direct_agent/CONTRACT.md`): updates for an action Farhelm never saw start are ignored. Naming only one exception on
   a user-approval boundary makes the list look complete (its pointer to `R-2G0T3` is attached to the private-fields
   clause, so readers would not guess it hides a second gap). The behavior itself stays unchanged per
   `2026-12-23-damaged-message-approval-leftovers.md` because refusing requests after unknown updates risks cancelling
   legitimate requests in long sessions after old actions are evicted. Adding one sentence to `R-N40W8` alongside Q4 and
   extending `website/docs-notes.d/permission-question-unshown-details.md` fixes the gap cheaply. Everything else across
   the 14 commits (`be189cef5` through `c360aa03b`) is settled or tracked: the three wording refinements (`R-PT2FR`,
   `R-1P2ZG`, `R-6KVKF`) are strictly more accurate, nested Grok Build 2.x parent correction is honestly marked unproven
   (`R-5JY58`), repeated blocked alerts match `R-0880Z`, and the unrelated flaky test seen during landing is recorded in
   `FLAKES.md` and `TODO.md`.

## Where the members differed

- **Q1:** In round 1, all three members agreed on fixing the Linux approval dialog now, though the script did not count
  unanimous agreement because Member C used `Option: other` to specify omitting `Always allow` alongside the wording fix
  (the same position Member A took under `Option: C`), while Member B chose `Option: C` keeping `Always allow` with
  clearer wording explaining that it grants permission for future local-network links from that host. The chair
  corrected that comparison for round 2. In round 2, Member B was persuaded that a remote dev-server preview card is the
  wrong place to offer a broad standing local-network grant — and that Host settings already preserves the switch for
  users who want it — while Member C aligned its label to `Option: C`, bringing all three to confident unanimous
  agreement on fixing the wording and omitting `Always allow`. The best argument against omitting `Always allow` was
  that users who manually forward ports lose a one-click shortcut on the dialog.
- **Q2:** In round 1, Members A and C chose Option A (`confident`, `Limits: small`) to keep the behavior and document
  the exception, while Member B chose Option C (`confident`, `Limits: none`) to list a deleting recipe's unsaved edits
  in the import warning with conditional wording. In round 2, the 2–1 split held: Member B agreed that an unconditional
  entry would be confusing and shifted its limit rating to `small` (the conditional line becomes irrelevant if deletion
  succeeds while the dialog is open), but held Option C because the user has not yet confirmed the import when reading
  the inventory; Members A and C held Option A because conditional wording adds clutter for the 99% case where deletion
  succeeds just to warn about edits the user already confirmed deleting and is about to overwrite. Member B's argument —
  that the import dialog promises an accurate inventory of drafts at risk before confirmation and the editor already
  tracks dirty state — is the best case against the recommendation.
- **Q3:** All three members chose Option A in round 1 (accept and document the 20-second timeout behavior, keeping
  late-failure reporting separate), and all three held Option A in round 2 while adopting Member B's detail that the
  rule should also cover early `HTTP 504` timeout failures that close the editor within 20 seconds. Members A and C
  stayed `confident` with `Limits: small`, arguing that confirming Delete already gave up the edits and no new edits can
  be entered afterward. Member B remained `unsure` with `Limits: avoidable`, keeping the outcome tentative: unlike
  closing Settings, waiting 20 seconds involves no second user action, and a user whose deletion fails might reasonably
  expect a failed destructive action to leave their unsaved edits intact.
- **Q4:** All three members agreed unanimously and confidently on Option B from round 1 with no limits, so no debate
  round was needed.
- **Q5:** In round 1, Members A and B chose Option B (`confident`, `Limits: small`) to add the second accepted
  permission-bar gap to `R-N40W8` alongside Q4 (with Member B also flagging the queued docs-refresh note), while Member
  C chose Option A (`confident`, `Limits: small`) to keep `R-N40W8` brief and rely on its pointer to `R-2G0T3`. In round
  2, Member C moved to Option B — agreeing that naming only private fields on an approval boundary makes the exception
  list look complete, and updating both `R-N40W8` and the docs-refresh note alongside Q4 costs almost nothing — and
  Member A adopted Member B's docs-note addition, reaching confident unanimous agreement. The best argument against
  adding the sentence was Member C's initial concern about cluttering a top-level product promise with a rare protocol
  sequence no known agent triggers.

## Members' answers

### Q1: A, first answer

#### As the user

I run Farhelm on my Linux desktop, and an agent on my build server starts a web app and asks to open `localhost:5173`.
The dialog says the link points to my own machine. I trust that and press Allow, then get a connection error or some
other local program's page. I'd waste time debugging a server that works. I want to be told the port is on the build
server.

#### Decision

On Linux, this dialog should say what the Mac one does: this is port 5173 on that host, and opening it directly reaches
this computer instead. Like the Mac's, it should offer only Open and Deny, not Always allow.

#### Why

The sentence on screen is false, and the user acts on it. The maintainer chose to fix all untrue messages. They accepted
a terminal click that gives no warning on Linux, which is different from a dialog that says something wrong.

The fix is small. The request already says it comes from a remote host and could be tunneled, and the Mac wording
exists. The Mac card already leaves out Always allow for these links, so only Linux offers the button that makes the
mistake repeat silently. Having no installer lowers the urgency, but not enough to keep a false sentence. The follow-up
should remove the queue item.

#### What the user would still run into

- Linux still can't open the remote page through Farhelm. Nothing fundamental requires that. Tunnel support is already
  in the TODO list, and the dialog would now be honest about it.
- Someone who allowed all local-network links from that host gets no dialog, as on the Mac. They chose that, and few
  people run the Linux app.

#### Doubts

Someone who forwards the port themselves might miss Always allow. Open still works for them.

Option: C Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

An agent on my build server asks to open `localhost:3000`. I press Allow and get an error, or a different project
running on my own laptop. I want to know which computer I'm about to visit. I don't want one click made under that
confusion to open every later link the same way without asking.

#### Decision

Fix the Linux dialog now: name the port and the remote host, and say that opening it directly reaches this computer
instead. Leave out Always allow for these links, as the Mac dialog does, and offer only Open and Deny.

#### Why

The user decides on this sentence, and it leaves out the one fact that matters. The fix is small because the request
already carries that fact and the Mac wording exists.

Always allow is the wrong button here. It covers all local-network links from that host, much more than the port on
screen, and for remote localhost links it makes the wrong page open with no question at all. Explaining that well would
make the dialog longer, only to keep a button few people should press. Nobody loses the ability: the host's settings
have the same permission as a switch.

#### What the user would still run into

- Linux still can't open the remote page through Farhelm. Nothing fundamental requires that, and tunnels for Linux are
  already in the TODO list. It is small for now because the Linux app has no installer and few people run it.
- With the host's local-network permission already on, these links open directly without a dialog, as on the Mac. The
  user chose that.

#### Doubts

Someone who forwards ports themselves would have to find the switch in the host's settings.

#### What changed

My choice didn't change. B's case for keeping Always allow with clearer words was the best argument against it. I
checked, and the same permission is available in the host's settings, so leaving the button out takes nothing away. B is
also right that the agent might really mean a service on this computer. The Mac wording says where the link goes without
guessing what the agent meant.

Option: C Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I ask an agent on my development host to show me the page it just built. Farhelm asks permission to open
`localhost:3000`. I have another project running on that port on my laptop. The browser opens a perfectly plausible
page, and I start wondering why none of my changes are there.

I'd want Farhelm to explain which computer I'm about to visit before I give it permission, especially permission that
lasts.

#### Decision

Correct the Linux approval dialog now. Name the requesting host and port, explain that opening directly reaches this
computer, and make clear that Always allow grants permission for future local-network links from that host.

#### Why

The present explanation is literally true about where the browser goes. It leaves out the fact most likely to change my
answer.

The helm already distinguishes remote localhost requests from ordinary local-network links. The Linux app discards that
distinction when deciding what to say because it cannot offer a tunnel. Separating the explanation from the available
answers is a small correction.

The maintainer accepted unwarned terminal clicks on Linux. An explicit permission question that can grant lasting access
deserves better information.

#### What the user would still run into

Linux users still need to arrange forwarding themselves to reach the remote server. Previously granted permissions still
open links directly without asking. Supporting tunnels would remove the first limitation, and changing the meaning of
existing permissions would address the second at the cost of breaking an explicit choice.

The missing tunnel is a small remaining limitation across Farhelm's users, given that the Linux desktop app currently
requires building it yourself.

#### Doubts

Farhelm knows where the request originated, but cannot know whether the agent intended a local service. The wording
should leave that possibility open.

Option: C Confidence: confident Limits: small

### Q1: B, final answer

#### As the user

My agent starts a development server on another computer and asks to open `localhost:3000`. I have something else
running on that port locally. I want to know which page I'll get before opening it.

Even if I've arranged forwarding myself, agreeing to open that page doesn't mean I want the agent to open anything on my
home network from now on.

#### Decision

Fix the Linux dialog now. Name the remote host and port, explain that opening directly reaches this computer, and offer
Open and Deny without Always allow.

#### Why

The lasting permission is considerably broader than the apparent request. Someone trying to preview a remote application
could easily understand Always allow as permission to open future previews.

The Mac already omits that choice. The helm supplies enough information to distinguish this request from an ordinary
local-network link independently of whether the app offers tunnelling. Use that distinction for both the explanation and
the available answers.

#### What the user would still run into

Linux users still need their own forwarding to reach the remote page. Those who routinely arrange it themselves lose a
shortcut to granting permission, but can still enable local-network links for the host deliberately. Existing grants
remain effective.

Tunnels would remove the forwarding inconvenience. The missing shortcut is small given the narrower audience that both
builds the Linux app and arranges its own forwarding.

#### Doubts

None.

#### What changed

I originally thought explaining the grant adequately addressed the risk. The others' stronger point is that this
particular request is a poor occasion to grant access to an entire category of local services. The existing host setting
preserves that choice for users who actually want it.

Option: C Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I'm using Farhelm on Linux and an agent on a remote server starts a dev server and asks to open `http://localhost:3000`.
The approval dialog tells me the link points to my own machine or local network. That's confusing and misleading: either
I think the remote agent is trying to access something on my laptop, or I click Allow expecting to see the agent's dev
server and instead hit a dead port or an unrelated local service on my own computer. If I click Always allow, Farhelm
silently repeats that mistake for every future local link from that host.

#### Decision

Plan a follow-up for the Linux app so that when a remote agent asks to open a localhost link, the approval dialog
explains that the port is on the remote host and that opening it directly reaches this computer instead, and omits the
Always allow button just as the Mac app does.

#### Why

Messages in Farhelm must tell the truth, especially in an approval dialog deciding what opens in your browser. Unlike
terminal link clicks on Linux—which are simply unwarned until Linux gains tunnels—this dialog actively states something
misleading even though the helm already sets `tunnel_available` on the pending approval and sends the remote host name
(`crates/farhelm-helm/src/approvals.rs`, `crates/gui/farhelm-gui/src/approvals/model.rs`). Fixing it is a small change
in `approvals/model.rs` (decoupling the remote-loopback note and the `Always allow` omission from
`TunnelOffer::Offered`), clears the open review-queue item now rather than re-triaging it later, and avoids a footgun
where `Always allow` grants `local_links_without_asking` for that remote host.

#### What the user would still run into

- On Linux, you still cannot tunnel the link from the dialog; you can only deny it or open it directly against your own
  machine. Avoidable by porting tunnels to Linux (already in `TODO.md`), but small for this decision because Linux has
  no released installer yet.
- Clicking a remote session's localhost link inside a Linux terminal still opens your own machine without a warning
  (already accepted until Linux tunnels arrive).
- A remote loopback link on port 0 is not flagged as tunnelable and still falls back to the generic local-network note
  (avoidable, small; dev servers do not use port 0).

#### Doubts

None.

Option: other Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I'm using Farhelm on Linux and an agent on a remote server starts a dev server and asks to open `http://localhost:3000`.
The approval dialog tells me the link points to my own machine or local network. That's misleading: either I think the
remote agent is trying to hit something on my laptop, or I click Allow expecting the agent's dev server and instead
reach a dead port or an unrelated local service. Clicking Always allow turns that mistake into silent behavior for every
future local link from that host.

#### Decision

Plan a follow-up for the Linux app so that when a remote agent asks to open a localhost link, the approval dialog names
the remote host and port, explains that opening it directly reaches this computer instead, and omits Always
allow—offering only Open and Deny, matching the Mac app.

#### Why

Messages must tell the truth, especially in an approval dialog deciding what opens in your browser. The helm already
marks these requests with `tunnel_available` and sends the host name (`crates/farhelm-helm/src/approvals.rs`), so
decoupling the remote-port note and button set from `TunnelOffer::Offered` in `approvals/model.rs` is a small fix that
closes the open queue item now.

Omitting `Always allow` is safer than keeping it with clarified wording. On Mac, `Always allow` is already withheld on
remote localhost cards because clicking it enables `local_links_without_asking` for that host (`R-X8BGV`, `R-70868`),
silently opening all future local and LAN links from that host without asking. Nobody approving a remote dev server link
intends to grant standing LAN access; anyone who manually forwards a port can still click Open, and Host settings still
provides the switch.

#### What the user would still run into

- On Linux, you still cannot tunnel the link from the dialog. Removing this requires porting tunnels to Linux (tracked
  in `TODO.md`), which is small for this decision since Linux has no released installer yet.
- Clicking a remote session's localhost link inside a Linux terminal remains unwarned (already accepted until Linux
  tunnels arrive).
- A remote loopback link on port 0 is not flagged as tunnelable and still falls back to the generic local-network note
  (avoidable, small).

#### Doubts

None.

#### What changed

Aligned my label to `Option: C` per the chair's instruction while holding my position with Member A to omit
`Always allow`. Member B's proposal to keep `Always allow` with clearer text still leaves a risky permanent-grant
shortcut on a card about a remote dev server—one the Mac app deliberately withholds.

Option: C Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I edit a recipe, decide to delete it instead, and confirm. While that runs, I go to another Settings page and choose a
configuration file to import. The question says my entire configuration, recipes included, will be overwritten. I
wouldn't expect a reminder about edits to a recipe I just told Farhelm to delete. I struggle to imagine anyone doing
this and then missing those edits.

#### Decision

Leave the app as it is. Write the exception into the rule about what the import question lists, next to the one for
closing Settings.

#### Why

The user has given up these edits twice: by deleting the recipe, and by agreeing to replace every recipe. Even if the
deletion fails, a successful import replaces the recipe the edits belonged to, so they would have nothing to apply to.

The path is also narrower than the brief suggests. The import is refused while the deletion is still running, and it
can't be confirmed while a recipe still has built images to clean up. So the deletion must fail, on a recipe with
nothing left to clean up, while the question is open.

Naming the recipe would be a small code change, but it would warn about something the user just threw away. The rule
does need a sentence: it says the question names the unsaved drafts the import would discard, with no exception. The
maintainer wants rules and app to agree.

#### What the user would still run into

- The question doesn't mention those edits, and they go with the import. Nothing fundamental requires that; listing the
  recipe anyway would remove it. A typical user wouldn't be bothered, because they asked for the recipe to be deleted
  and all recipes to be replaced.

#### Doubts

I read the code and didn't run it. The cited `2026-12-24-accepted-behavior.md` is missing from this copy, so I relied on
the triage record and excerpts from git history.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I've told Farhelm to delete a recipe, and now I'm importing a configuration that replaces all my recipes. The question
says so at the top. If it also listed "Recipe" among my unsaved changes, I'd wonder whether the deletion had worked. If
the deletion does fail, I still wouldn't miss edits to a recipe I tried to delete and then agreed to overwrite.

#### Decision

Leave the app as it is, and write the exception into the rule about what the import question lists, next to the one for
closing Settings.

#### Why

The user has agreed twice to lose this recipe, and the second agreement is on the same screen: the import overwrites all
recipes. After a successful import, the recipe those edits belonged to has been replaced.

Listing it would mostly produce false warnings, because deletions normally succeed. Conditional wording avoids that, but
it adds a sentence the user has to puzzle out at the moment they should be reading about their whole configuration being
replaced. The window is narrow too: the import is refused while the deletion runs, and it can't be confirmed while built
images still need cleanup.

#### What the user would still run into

- If the deletion fails and the user then confirms the import, the edits go without being named. Nothing fundamental
  requires this; the conditional line would remove it. It is small because the user chose both to delete that recipe and
  to replace every recipe.

#### Doubts

The import question does promise to say which unsaved drafts it would discard. If the maintainer wants that list
complete without exception, C is cheap.

#### What changed

Nothing. B's best argument is that the list should be accurate even about things the user has already agreed to lose.
That is a fair reading of the present rule, and it is why the rule must change if the app doesn't. But the list exists
to stop people losing work they still want, and this isn't such work.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I'm cleaning up my configuration before importing a replacement. I've edited a recipe and decided to delete it. While
that runs, I select the import file. Farhelm lists the changes I'll lose.

I probably don't care about the recipe anymore. But if deletion fails and the recipe is still there, I'd expect the list
I just read to cover its edits too. Otherwise I have to remember which editors were open and what was happening in each.

#### Decision

Include a deleting recipe's unsaved edits in the import warning. Make clear that the warning applies if the recipe is
still there when the import goes through.

#### Why

An import offers an inventory of what I'd discard. That inventory should be accurate even when I have already agreed to
lose some of it through another action.

The import question takes a snapshot of the edits that would cause Settings to ask before closing. That excludes a
deleting recipe deliberately. But the import question has its own promise to name discarded drafts (R-D49ES). It needs
to distinguish having edits from needing permission to close.

The circumstances are narrower than the brief suggests. The helm refuses import while deletion is running, and recorded
resources needing cleanup can prevent confirmation altogether. The omission matters when the refusal clears and the
draft survives. The editor already knows whether it has edits, so covering that case should be inexpensive.

#### What the user would still run into

A recipe might disappear while the question is open. Conditional wording covers that outcome without asking again.
Cancelling import should leave any surviving draft alone.

#### Doubts

I couldn't establish how often an actual failed deletion would leave the import otherwise admissible. The
straightforward correction is worthwhile even if that combination is unusual.

Option: C Confidence: confident Limits: none

### Q2: B, final answer

#### As the user

I confirm deleting a recipe, then open a configuration import while I wait. The import question lists my unsaved
changes. If deletion fails while I'm reading, I can cancel the import and return to the recipe with my edits intact.

I'd expect the warning to cover those edits just as it would if deletion had failed a moment before I opened the
question.

#### Decision

Include the edited recipe in the import warning, with a short qualification that its edits will be discarded if deletion
fails.

#### Why

The import question is where I decide whether I'm willing to replace everything. I haven't made that decision yet. An
argument that replacement will discard the recipe anyway applies equally to every other draft the question names.

The important difference from closing Settings is that import explicitly inventories the drafts at risk. The current
inventory is frozen when the question opens and borrows the decision about which forms should hold Settings open. A
deletion refusal can make those answers diverge.

The case is narrow. Import cannot proceed during deletion, and remaining built images can prevent confirmation
altogether. But the editor already knows whether it has edits, and a conditional entry avoids tracking the deletion
throughout the question's lifetime.

#### What the user would still run into

If deletion succeeds while the question is open, the conditional warning becomes irrelevant. Updating the list live
would remove that small inconvenience. It requires overlapping two operations that users ordinarily perform separately.

#### Doubts

The extra warning has little value for someone completely committed to deleting the recipe.

#### What changed

The others persuaded me that an unconditional entry would be confusing. Their argument about having consented twice
overlooks when the inventory is read. I still favor the conditional entry.

Option: C Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I open Settings, make some edits to a recipe, then change my mind and confirm deleting that whole recipe. While the
deletion is still running, I go to Export & import to import a backup configuration. The confirmation dialog's top
banner explicitly tells me this replaces my entire configuration, including all recipes. Below that, it lists unsaved
Settings forms that will be discarded, without listing the recipe I just told Farhelm to delete. Even if the deletion
happened to fail while the dialog was open and I then confirmed the import, I wouldn't expect or want edits to a recipe
I'm deleting—inside an import that overwrites every recipe—to be flagged as unsaved work.

#### Decision

Keep the current behavior and document this exception in the written rules alongside closing Settings during a recipe
deletion.

#### Why

Listing a recipe you just confirmed deleting as an "unsaved change" would be noisier and more confusing in the normal
case where deletion succeeds. The scenario where it matters requires editing a recipe, confirming its deletion, starting
a full configuration import before deletion finishes, having that deletion fail, and still wanting the discarded draft
edits despite overwriting all recipes. Keeping `transfer.rs` aligned with `Edit::state` (`settings/editing.rs`,
`editor/leaving.rs`) avoids splitting dirty-form logic for a non-problem, while updating the written rule (`R-D49ES` /
`R-NS0X3`) matches the maintainer's rule that written rules should always agree with accepted implementation so future
reviews don't re-report it.

#### What the user would still run into

- If a recipe deletion fails while an open import confirmation dialog is on screen and you then confirm the import,
  those unsaved edits are discarded without being named in the unsaved-forms line. Removing this would require either
  warning about deleting recipes or dynamically re-checking drafts when a background delete fails. Avoidable, but small:
  you already confirmed deleting the recipe and overwriting all recipes.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I edit a recipe in Settings, decide to delete it instead, and confirm Delete. While deletion runs, I open Export &
import and choose a configuration file. The confirmation dialog's top banner tells me this replaces my entire
configuration, including all recipes. Below that, it lists unsaved Settings forms to be discarded, leaving out the
recipe I just told Farhelm to delete. Even if the deletion failed while the dialog sat open and I then confirmed the
import, I wouldn't expect edits to a recipe I'm deleting—inside an import replacing every recipe—to be flagged as
unsaved work.

#### Decision

Keep the current behavior and document this exception in the written rules alongside closing Settings during a recipe
deletion.

#### Why

You already gave up those edits twice: by confirming Delete on the recipe and by confirming a full configuration
replacement. The failure path is even narrower than it looks: the helm refuses an import while deletion runs and
withholds confirmation while built images remain to clean up, so the deletion must fail on a recipe with nothing left to
clean up while the dialog is open.

Keeping `transfer.rs` aligned with `Edit::state` (`settings/editing.rs`, `editor/leaving.rs`) avoids splitting
dirty-form logic and avoids adding noisy conditional warnings in the normal case where deletion succeeds. Adding the
exception to `R-D49ES` brings the rules into consistency with the app.

#### What the user would still run into

- If a recipe deletion fails while an import confirmation dialog is open and you then confirm the import, its unsaved
  edits are discarded without being named in the unsaved-forms line. Removing this requires listing deleting recipes
  with conditional wording or dynamically refreshing the dialog. Avoidable, but small because you already chose to
  delete the recipe and replace all recipes.

#### Doubts

None.

#### What changed

Held Option A after weighing Member B's argument that the import dialog's inventory promise (`R-D49ES`) should list
deleting recipes conditionally. Conditional text ("if the recipe is still there") adds clutter for the 99% case where
deletion succeeds just to warn about edits the user explicitly discarded twice, so documenting the exception is cleaner.

Option: A Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I change a recipe, don't save, then decide to delete it and confirm. Cleanup is slow, so after 20 seconds I'm back at
the list, which says the deletion carries on. I've stopped thinking about my edits. If the recipe is still there later,
I mainly want to know why it wasn't deleted. I might be mildly annoyed if I then decided to keep it and had to redo a
few fields.

#### Decision

Accept this and write it down beside the same exception for closing Settings: once you confirm deleting a recipe, its
unsaved edits are given up, even if a slow deletion later fails.

#### Why

The user's last clear instruction was to destroy the recipe. The maintainer accepted the same loss for the same reason
when Settings closes, and here it happens in the same situation.

Keeping the draft costs more than it seems. After 20 seconds the app never learns whether the deletion failed; the
reason goes only to a log. Farhelm would need a new way to report late results, plus a hidden or locked editor waiting
for one. That is a lot of subtle state to protect edits to something being deleted.

#### What the user would still run into

- After a slow deletion that fails, the recipe is back in its last saved form. Nothing fundamental requires this;
  removing it takes the late reporting above. I call it small because the user chose to discard the recipe, edits
  included, and must also have unsaved edits, a slow cleanup and a failure.
- The list keeps saying the deletion carries on after it has failed. That is the more noticeable problem, but it has its
  own review item (`late-recipe-delete-failure-never-shown.md`) and should be settled there.

#### Doubts

Lost user work is normally never small, and council members have disagreed about the Settings case. If late failures are
ever reported, keeping the draft becomes cheaper and worth another look.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I edit a recipe, decide to scrap it, and confirm Delete. Cleanup is slow, so the editor closes and the list says the
deletion carries on. If it fails later, the recipe is back as I last saved it. I'd care that it wasn't deleted. I'd
hardly expect Farhelm to have kept edits I had thrown away with it.

#### Decision

Accept this and write it down beside the exception for closing Settings: once you confirm deleting a recipe, its unsaved
edits are given up if the editor closes before the deletion is settled, even if the deletion then fails.

#### Why

Confirming Delete gives up the edits. Closing Settings afterwards never did, so the maintainer's reason for accepting
that case applies equally here.

Keeping the editor open would leave the user in front of a locked form during a long cleanup. Keeping a hidden draft
would mean tracking a result the app never receives today, and deciding what to do if a new recipe takes the same name.
That is a lot of subtle state for something the user discarded.

The rule should also cover a cleanup that fails early with a timeout, since the editor closes then too.

#### What the user would still run into

- After a slow deletion that fails, the unsaved edits are gone. Nothing fundamental requires it; avoiding it takes the
  extra state above. I call it small because the user explicitly discarded the recipe, and would notice only by changing
  their mind after a slow deletion had also failed.
- The list can keep saying the deletion carries on after it has failed. That matters more, and it has its own review
  item.

#### Doubts

If late failures are one day reported to the app, keeping the draft becomes cheaper and worth another look.

#### What changed

My answer and confidence stay the same. B is right that here the user does nothing after confirming, unlike when closing
Settings. I don't think that changes much, because the confirmation is what gives up the edits. I took from B that the
rule should cover early timeout failures.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I've been editing a recipe, decide to scrap it, and confirm Delete. If Farhelm refuses immediately because something
still uses it, my edits are there. If the refusal takes longer, the editor disappears and I may eventually find the
original recipe without my edits.

I did ask to throw the whole thing away. I wouldn't expect Farhelm to keep a recovery copy of something I'd deliberately
deleted. I would expect to learn whether the deletion finished.

#### Decision

Accept and document that a confirmed deletion can close the editor and discard its draft when cleanup takes too long,
even if deletion subsequently fails. Keep the separate question of reporting late failures in review.

#### Why

The maintainer's reason for accepting the same loss on closing Settings applies here. Confirming Delete expresses what I
want done with the entire recipe, including my edits.

Keeping a disabled editor open could leave me waiting through lengthy remote cleanup. Retaining a recoverable draft
separately would require tracking the deletion's eventual outcome, distinguishing a replacement recipe with the same
name, and deciding how recovery interacts with subsequent edits and imports. I wouldn't build that for a draft the user
explicitly chose to discard.

The rule should also cover a cleanup failure that returns the same timeout status sooner. The editor closes in that case
too.

#### What the user would still run into

A failed deletion can leave the saved recipe without the draft. Preserving it is technically possible, and losing edits
is consequential if the user changes their mind.

Separately, the list can continue saying deletion is underway after it failed. Reporting the actual outcome would fix
that. This is already tracked in `late-recipe-delete-failure-never-shown.md`.

#### Doubts

Unlike closing Settings, waiting involves no second user action. Someone could reasonably expect a failed Delete to
leave everything intact.

Option: A Confidence: unsure Limits: avoidable

### Q3: B, final answer

#### As the user

I edit a recipe, reconsider, and confirm Delete. If cleanup takes a long time, I'm happy to return to the list. I don't
want to wait in a locked editor.

If cleanup eventually fails, I may decide to keep the recipe after all. I'd be surprised that an immediate refusal
preserves my edits while a slow refusal loses them.

#### Decision

Accept and document the current behavior, including that a timeout can close the editor and discard the draft even if
deletion fails. Keep reporting late failures as a separate issue.

#### Why

Confirming deletion is strong evidence that the draft is no longer wanted. The maintainer accepted that reasoning when
Settings closes, and the editor prevents further edits once deletion starts.

Preserving the draft without trapping the user in the editor would require tracking the eventual result, retaining the
draft somewhere, and deciding when it belongs to a recipe the user opens again. That is substantial complexity for work
the user had decided to throw away.

#### What the user would still run into

A timeout followed by failure can leave the saved recipe without the user's edits. Preserving a recoverable draft would
avoid that. The list can also continue reporting that deletion is underway after failure, which already has its own
review item.

I retain `avoidable` because a failed destructive operation can still cost the user their work. The unusual combination
makes the investment questionable, but doesn't make the loss itself small.

#### Doubts

If Farhelm starts reporting late deletion outcomes, preserving the draft may become inexpensive enough to justify.

#### What changed

The others' strongest point is that the draft cannot acquire new edits after confirmation. That reinforces my decision
to accept the behavior. I still distinguish consenting to successful deletion from expecting a failed deletion to
discard edits without another action.

Option: A Confidence: unsure Limits: avoidable

### Q3: C, first answer

#### As the user

I open a recipe in Settings, type a few edits, then decide to delete the recipe instead and confirm Delete. Because
deleting a recipe cleans up remote snapshots or images, it takes longer than 20 seconds. After 20 seconds, Farhelm
closes the editor and shows the ongoing deletion status on the recipe row so I'm not stuck staring at a locked form. If
the deletion later fails in the background, the recipe stays listed without the draft edits I typed before deciding to
delete it. That's what I'd expect: freeing the editor is helpful, and once I confirmed deleting the recipe, I was
throwing those edits away anyway.

#### Decision

Keep the current behavior and document it in the written rules alongside closing Settings during a recipe deletion.

#### Why

Closing the editor at the 20-second reply bound (`leaving.rs`, `CARRIES_ON = 504`) keeps Settings responsive during slow
remote cleanups, and the same rationale the maintainer accepted for closing Settings during a delete applies here: the
user already confirmed deleting the whole recipe. Keeping the editor locked open indefinitely would hurt everyday use,
and stashing hidden drafts after closing the editor would add fragile state for edits the user chose to discard. Writing
this into `CONTRACT/environments-recipes.md` (`R-H6N07`) brings the spec in line with the 2026-11-15 design decision and
stops future reviews from re-flagging it.

#### What the user would still run into

- If you edit a recipe, confirm deleting it, and deletion hits the 20-second bound (or fails with a timeout error inside
  20 seconds) and ultimately fails, your unsaved edits are gone. Keeping the editor open longer or saving draft edits
  aside would avoid this, at the cost of a stuck editor or extra state. Avoidable, but small, since you already
  confirmed deleting the recipe.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I open a recipe in Settings, type a few edits, then decide to delete the recipe and confirm Delete. Cleanup takes longer
than 20 seconds, so Farhelm closes the editor and shows the ongoing deletion status on the recipe row instead of leaving
me stuck in a locked form. If the deletion later fails, the recipe remains in its last saved state without the edits I
typed before deciding to delete it. Once I confirmed Delete, I was discarding the recipe and those draft edits anyway.

#### Decision

Accept the current behavior and document it in the written rules alongside closing Settings during a recipe deletion,
including timeout failures that close the editor within 20 seconds. Leave late-failure status reporting to its own open
review item.

#### Why

Confirming Delete is an explicit choice to destroy the whole recipe, including any unsaved edits—the same rationale the
maintainer accepted when closing Settings during a delete. Keeping the editor locked open past 20 seconds (`leaving.rs`,
`CARRIES_ON = 504`) would hurt ordinary use during slow remote cleanups. Stashing recoverable drafts is far costlier
than it looks: after 20 seconds the helm never pushes a late deletion outcome back to the app (only logs it, tracked
separately in `late-recipe-delete-failure-never-shown.md`), so restoring drafts would require new late-result reporting
plus hidden draft state for edits the user explicitly threw away.

#### What the user would still run into

- If a deletion hits the 20-second bound (or returns a timeout failure sooner) and ultimately fails, the recipe stays
  without its pre-delete draft edits. Removing this would require late-failure reporting and retained draft state.
  Avoidable, but small because you already confirmed deleting the recipe.
- The recipe row keeps saying deletion carries on even after a late failure; that is tracked separately in
  `late-recipe-delete-failure-never-shown.md`.

#### Doubts

None.

#### What changed

Held Option A, `confident`, and `Limits: small`, adding Member B's detail that the rule should also mention early 504
timeout failures. Member B's concern that waiting involves no second user action doesn't make this an avoidable loss of
wanted work: confirming Delete was already the user's explicit instruction to destroy the recipe and its edits.

Option: A Confidence: confident Limits: small

### Q4: A, first answer

#### As the user

I'd see nothing today. What I care about is that a later change doesn't make Farhelm forget a terminal that is still
running, or delete a failed session whose agent it can't account for, because someone followed an incomplete rule.

#### Decision

Correct both written rules to describe the safety checks Farhelm already makes. The app doesn't change.

#### Why

The maintainer's position is explicit: when rules and app disagree, always bring them into line. Here the app is right.

Both mismatches are real:

- **Missing terminal connection file:** the rule says it means the terminal is gone. The app first looks for a live
  process serving it, and if it finds one, or the search fails, it doesn't treat the terminal as gone. The next rule
  says so, but this one reads as complete. A short exception or pointer is enough.
- **Deleting a failed session:** the rule says that once the failed run matches, further checks are needed only if some
  "still running" condition remains. The app also refuses when a recorded agent's terminal can't be read, even with no
  such condition left. Another rule already names that refusal.

These rules protect running work and consent, and agents build from them. Two or three sentences cost almost nothing.
The second should say only what the app does, without widening or narrowing consent, and get the normal wording review.

#### What the user would still run into

None.

#### Doubts

The report doesn't spell out the omitted refusal. I identified it from the code, so the follow-up should confirm it is
the same one.

Option: B Confidence: confident Limits: none

### Q4: B, first answer

#### As the user

I wouldn't notice either correction today. I'd notice a future regression if Farhelm concluded that my terminal had
ended while it was still running, or if deleting a failed session stopped an agent whose identity Farhelm couldn't
establish.

I'd want Farhelm to preserve the session and explain why it couldn't safely proceed.

#### Decision

Correct both written rules through the normal review process. Keep the existing safety checks and the scope of
permission to stop agents unchanged.

#### Why

These are precisely the places where a reader following an incomplete rule could remove a safeguard as unnecessary.

On connection, a missing socket file is provisional evidence. The process search can establish that a host is still
running, and a failed search leaves its status uncertain. R-ESHTV should defer to R-HQRVS for that qualification,
keeping the separate startup behavior intact.

For deletion, matching the failed run and having permission to close all tabs still doesn't authorize ending an
unreadable recorded agent host. The supervisor checks that independently. R-JGQCF currently says only a remaining
liveness condition requires guarded host checks. That sentence should preserve the independent refusal, with a reference
to the detailed consent rules.

These are small corrections to rules about consequential actions. The maintainer's earlier decision to correct
conflicting rules supports both. Using references where possible also reduces the chance of another disagreement later.

#### What the user would still run into

None from these corrections. Existing refusals when Farhelm cannot establish what is running remain intentional.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q4: C, first answer

#### As the user

I don't see Farhelm's internal rules, and today Farhelm already performs both safety checks: it doesn't treat a terminal
as gone while its process is still serving the socket, and it safely refuses deleting a failed session when it can't
verify an older run isn't still alive. I'd only feel the impact if a future change trusted an incomplete rule and
stripped out one of those checks, risking a lost running terminal or an unsafe deletion.

#### Decision

Plan a follow-up to update both written rules so they accurately describe the safety checks Farhelm already enforces,
putting the destructive-consent rule wording through normal wording review.

#### Why

Written rules are what future changes and reviews treat as authoritative, and the maintainer's precedent
(`2026-12-24-wrong-written-rules.md`) is clear: whenever the spec is inconsistent with the implementation, bring them
into consistency. Here both omissions are real contradictions rather than harmless shorthand: `R-ESHTV`
(`hosts/CONTRACT.md`) states unconditionally that a missing socket is gone even though `confirm_with_process`
(`hosts/client.rs`) and `R-HQRVS` still check the process table, and `R-JGQCF` (`service/sweep/CONTRACT.md`) says only a
remaining liveness condition requires guarded host checks on Delete even though `teardown.rs` and `R-9BG71` still refuse
when an unheld recorded agent host is unreadable. The fix is a few lines of text with negligible complexity.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q5: A, first answer

#### As the user

An agent asks permission to do something, and I decide from what the bar shows. In a rare case, the agent sent more
detail earlier, about an action Farhelm never saw begin, and the bar doesn't include it. I couldn't notice that. I'd
want the product's promise about that bar to be honest. I know of no agent that does this today.

#### Decision

Add one sentence to the main promise about permission questions, naming this second accepted gap beside the one already
there. Do it with the Q4 corrections. Nothing else needs new work.

#### Why

The promise says the bar shows the exact action, and it now names one exception: details an agent puts only in its
private fields. A detailed rule accepts a second: updates about an action Farhelm never saw start are ignored. Naming
only one makes the list look complete. An earlier council looked at closing this gap and left it, because doing so could
cancel good requests in long sessions. So this is a wording fix, not a reason to reopen the behavior.

I checked the other leftovers:

- **Docs pages that promise the "full command":** a note is already waiting for the next docs refresh.
- **One Grok running inside another:** the rule now says this is unproven. A real recording would cost paid agent use
  for an unusual setup, so I'd wait for a report.
- **The test that failed during landing:** it is already recorded in both the flake log and the TODO list, with a
  proposed fix.
- **Duplicate phone alerts and links opening twice:** these are harmless and written down.

#### What the user would still run into

- In that rare case the bar still omits the detail without saying so. Nothing fundamental requires this, but closing it
  risks cancelling good requests. A typical user wouldn't meet it, since it needs an agent that skips announcing its
  actions.

#### Doubts

If a supported agent turns out to skip those announcements, this becomes a real approval problem and the behavior should
change.

Option: B Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

An agent asks to do something and the bar says "Run build". I assume that if Farhelm had been given the actual command,
I'd see it. In one rare case that isn't so, and nothing tells me. I don't need the protocol explained, but what Farhelm
promises about this bar should be true.

#### Decision

Add one sentence to the main promise about permission questions, naming the second accepted gap: details an agent sent
separately, about an action Farhelm never saw start. Do it together with the Q4 corrections, and add the same point to
the note already waiting for the next docs refresh. Nothing else needs work.

#### Why

The promise says the bar shows the exact action, then names one exception. A reader will take that as the full list. The
maintainer has said that the whole point of an approval is that what you see is what you agree to, so this is a poor
place for an incomplete exception.

The behavior itself should stay. An earlier council looked at it and left it, because refusing such requests could also
cancel good ones in long sessions.

The other leftovers are recorded where they belong: the nested Grok uncertainty in its rule, and the failing test in the
flake log and TODO list.

#### What the user would still run into

- In that rare case the bar still leaves the detail out without saying so. Nothing fundamental requires this, but
  closing it risks cancelling good requests. A typical user wouldn't meet it, because it needs an agent that doesn't
  announce its actions, and none is known.

#### Doubts

If a supported agent turns out to behave that way, the behavior needs another look, not just the wording.

#### What changed

I added the docs note, which was B's point. C's best argument is that a rare protocol case clutters the main promise,
and that the promise already points to the detailed rule. But that pointer is attached to the private-fields exception,
so nobody would guess that it leads to a second one. The sentence can go in the detailed part of the rule, leaving the
short summary uncluttered.

Option: B Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

An agent asks permission to run a command. The question says something general like “Run build,” and I assume I'd see
the actual command if the agent had supplied one. Farhelm's documentation encourages that assumption.

I care whether the question contains everything Farhelm received that would help me decide. I don't need an explanation
of the agent's messaging protocol.

#### Decision

Make one further correction to the permission-question promise and extend the existing note for the next documentation
refresh. Explain that the question can lack details supplied separately in an update about an action Farhelm never saw
start.

#### Why

The corrected product rule names private fields as an exception to showing the exact action. There's another accepted
exception. The supervisor ignores updates for unknown actions, and in the absence of evidence of lost output it can
subsequently offer permission using only the question's own details. The detailed rule already says this (R-2G0T3).

The December 23 council decision on damaged messages considered that case. I would retain the behavior and qualify the
promise in R-N40W8. Both affected documentation pages still promise the full command, path or diff.

I found no further work warranted across the fourteen commits. Repeated blocked alerts follow the existing notification
policy. The uncertainty about nested Grok Build sessions is accurately recorded, and inventing a process arrangement for
a test wouldn't resolve it. The unrelated intermittent test failure is already recorded in FLAKES.md.

#### What the user would still run into

An unusual sequence of agent messages can still leave an incomplete question. Refusing requests after every unknown
update could also reject legitimate requests because Farhelm forgets old actions. No ordinary agent workflow
demonstrating that sequence was established.

#### Doubts

The existing detailed exception may suffice for general documentation. The specific promise about what users see before
granting permission merits the extra qualification.

Option: B Confidence: confident Limits: small

### Q5: B, final answer

#### As the user

An agent asks permission to run something. I see a short description and assume Farhelm would show the command if the
agent had supplied it. I have no way to tell that an earlier message containing the command was ignored.

I'd want the description of what the permission bar shows to help me understand how much I can infer from it.

#### Decision

Add a short qualification to the main permission-question rule and the existing documentation refresh note. Explain that
details sent separately about an action Farhelm never saw start can also be missing. Leave the approval behavior
unchanged.

#### Why

The product rule now promises the exact action and specifically identifies private fields as an exception. The detailed
rule accepts another exception involving ordinary display information in an update for an unknown action.

The earlier council considered this case. Refusing requests after every such update could interfere with legitimate work
because Farhelm eventually forgets older actions. That reasoning still holds.

A sentence beside the existing exception would make the scope clear without reproducing the protocol details. It fits
naturally alongside the Q4 corrections.

The other report leftovers are settled or tracked. In particular, the Grok uncertainty is recorded accurately, repeated
alerts follow existing notification behavior, and the unrelated test failure has been recorded.

#### What the user would still run into

The permission bar can still omit information in this unusual message sequence. Avoiding that would require retaining
more history or refusing additional requests. No supported agent has been established to routinely send updates this
way.

#### Doubts

Evidence that an agent routinely does this would justify reconsidering the behavior itself.

#### What changed

C's concern about clutter is sound for general descriptions. Here the existing wording makes a specific assurance about
the information available before granting permission and singles out one exception. A second short qualification earns
its place.

Option: B Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

Nothing in the app changed in this plan—its purpose was to make Farhelm's written rules match how the app works so
future updates don't break working features. Beyond the four items already asked in Q1–Q4, there is nothing left broken
or half-finished from these changes that would surprise me in ordinary use.

#### Decision

Nothing else needs to happen after this plan.

#### Why

Checking all 14 landed commits and the report's remaining items confirms everything else is cleanly settled or tracked:

- The three wording refinements past the maintainer's approved drafts (`R-PT2FR` noting that wide-character blanks
  persist until erased, `R-1P2ZG` pointing to `R-9BG71` instead of implying zero consent, and `R-6KVKF` repeating the
  accepted scope in its detail) are strictly more accurate and preserve the same product decisions.
- The two affected docs pages already have a queued note (`website/docs-notes.d/permission-question-unshown-details.md`)
  for the next docs refresh, and the unrelated test flake found during landing is already recorded in `FLAKES.md` and
  `TODO.md`.
- Leaving `R-N40W8` focused on private fields (with its pointer to `R-2G0T3`) avoids cluttering the product promise with
  obscure protocol edge cases, and marking nested Grok Build 2.x parent correction unproven (`R-5JY58`) was explicitly
  allowed by triage.
- The `R-8K281`/`R-66SF7` note that a retried blocked notification can repeat an alert simply reflects existing
  `R-0880Z`, and all 30 outcomes are archived cleanly (leaving only the trimmed Q1 finding in
  `review_feedback_queue/INDEX.md`).

#### What the user would still run into

- If you run one Grok Build 2.x inside another and the inner one reports first, Farhelm switching back to the outer
  conversation on restart remains unproven until someone records a real nested Grok Build process tree (avoidable by
  running a real nested session to capture it, small).
- Two documentation pages will slightly overstate what the permission bar shows until the next docs refresh processes
  the queued note (avoidable by editing docs now, small).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

When a directly integrated agent asks permission to run a command or edit a file, I rely on the permission bar showing
everything Farhelm received about that action. In a rare case where an agent sends details in an update for an action
Farhelm never saw start, Farhelm ignores that update and shows only what came in the permission request itself. I
wouldn't know that happened, so the product's promise about what the bar shows shouldn't imply that private fields are
the only exception.

#### Decision

Plan one small wording update alongside Q4 to add this second accepted gap to the main permission-question rule and
extend the queued documentation-refresh note. Nothing else from this plan needs follow-up.

#### Why

Commit `70a3dfa95` updated `R-N40W8` (`CONTRACT/direct-agents.md`) to name one accepted omission—details placed only in
private fields (`rawInput` or `_meta`)—while leaving out the second accepted gap already recorded in `R-2G0T3`
(`direct_agent/CONTRACT.md`): updates for an action Farhelm never saw start are ignored (reviewed in
`2026-12-23-damaged-message-approval-leftovers.md`, since rejecting requests on unknown updates could cancel legitimate
requests after old calls are evicted). Naming only one exception in the top-level approval promise makes the list look
complete. Adding one sentence to `R-N40W8` (going through wording review alongside Q4's consent rule) and extending
`website/docs-notes.d/permission-question-unshown-details.md` fixes that cheaply.

Everything else from the 14 commits and report is settled: the three wording refinements (`R-PT2FR`, `R-1P2ZG`,
`R-6KVKF`) are strictly more accurate, the unrelated test flake is recorded in `FLAKES.md` and `TODO.md`, repeated
blocked alerts match `R-0880Z`, and nested Grok Build 2.x is honestly marked unproven (`R-5JY58`).

#### What the user would still run into

- In that rare protocol sequence, the permission bar still omits details from an unknown-action update without saying so
  (avoidable by cancelling such requests, which risks false refusals in long sessions; small since no supported agent is
  known to do this).
- Nested Grok Build 2.x parent-conversation correction remains unproven until someone records a real nested session
  (avoidable, small).
- Two docs pages will briefly overstate what the permission bar shows until the next docs refresh picks up the updated
  note (avoidable, small).

#### Doubts

None.

#### What changed

Changed from Option A to Option B. In round 1 I favored keeping `R-N40W8` brief and relying on its pointer to `R-2G0T3`.
Members A and B made the better point: once `R-N40W8` explicitly names one omission on an approval boundary, leaving out
the second already-accepted omission makes the list look complete, and fixing both the rule and docs-refresh note
alongside Q4 costs almost nothing.

Option: B Confidence: confident Limits: small
