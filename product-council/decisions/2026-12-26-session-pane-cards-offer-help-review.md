# Follow-ups after making session cards and dialogs report status and offer help

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of session-pane-cards-offer-help
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Farhelm's desktop app recently updated session cards, sidebar dialogs, and controls so that a confirmed Stop now sends
even when a sidebar filter hides the session row (or stays open explaining why it could not start), an open session's
Replace question about skipping permission prompts moves onto the session header or recovery card (shown when a session
is stopped) when a sidebar filter hides its row, and that recovery card scrolls and offers a Suspend button next to a
failed suspend. It also fixed the unavailable card (shown over a session when its host cannot be used) for a session's
own disposable sandbox or container that failed to delete, adjusted the conversation-tracking hint, preserved connection
state beside sign-in notices, and fixed several sidebar and keyboard issues. Four follow-up questions came out of
reviewing these changes:

1. **Centered "Stop and suspend" and "Suspend" dialogs closing without showing why a request was refused:** Normally a
   session confirmation appears on its sidebar row, but when a sidebar filter hides the row it opens in a centered
   dialog instead. When you confirm a plain Stop in a centered dialog while another session is open, Farhelm now keeps
   the dialog open to explain why the Stop could not start (for example, when another action for that session is already
   running). By contrast, confirming "Stop and suspend" (including the "Stop and suspend" choice inside a container's
   Stop question) or "Suspend" still closes the centered dialog immediately and writes any refusal only onto the session
   row or that session's own header or card — so if a filter hides the row and a different session is open, the dialog
   disappears with nothing visible to tell you the request was refused. Should Farhelm leave this as it is, or keep
   centered "Stop and suspend" and "Suspend" dialogs open with the refusal reason whenever the request cannot start?
2. **Unavailable session card telling you to choose Retry or another Hosts-only action:** When a session's own
   disposable sandbox or container fails to delete, the unavailable card over that session no longer tells you to click
   a missing button. Checking whether a standalone sandbox or container host managed in Hosts leaves the same
   missing-Retry message after a failed deletion showed that when a standalone host fails to delete, Farhelm returns
   that host to its normal state rather than showing a failed-deletion card at all (though if deletion takes longer than
   Farhelm's 20-second wait and fails later, that failure is written only to background logs instead of shown in the
   app). Meanwhile, for other host problems that have to be handled in the Hosts panel — a host whose identity changed
   (Adopt), a host managed by another Farhelm (Take over), or a duplicate or retired host (Retry) — the unavailable card
   over a session on that host still tells you to choose Adopt, Take over, or Retry even though those controls live only
   in Hosts, not on the card. Should Farhelm leave all of that absent-control wording wrong for good, wait and fix all
   of those Hosts-only card sentences together later (where adding a button to open Hosts is already proposed), or
   schedule that unified fix right now?
3. **Centered plain Stop giving a generic busy message instead of naming deletion when the row is filtered out:** When
   you confirm a centered plain Stop while another request for that session is already running, Farhelm refuses the Stop
   and checks whether the session's sandbox or container is being deleted (or failed to delete) so it can name the
   deletion instead of telling you to try again. However, if the session is not open and a sidebar filter has hidden its
   row, Farhelm misses that deletion state and falls back to the generic "another operation was in progress. Try again."
   message. (Nothing wrong is sent; if no other request is running, it does not fall back to the busy message.) Should
   Farhelm leave this as is, or have the centered Stop dialog report the ongoing or failed deletion even when the
   session's row is hidden by a filter?
4. **Anything else needed after these session-card and dialog changes:** Looking across everything these changes shipped
   beyond items 1 through 3, does anything else need a fix or follow-up? Three areas came up:
   - Centered **Delete** dialogs (including the second confirmation asking whether to delete the session's sandbox or
     container) and centered **Replace** dialogs close immediately on confirm in the same way as "Stop and suspend",
     hiding any refusal when the row is filtered out and another session is open.
   - When you filter the sidebar to Running sessions and choose **Stop and suspend** on a session that is not open,
     stopping the agent succeeds first and removes the session from the Running list, which looks like success; if
     suspending the sandbox then fails, the error message and its Suspend button appear only on the hidden session while
     the billed sandbox keeps running. More generally, any session action that fails after being sent leaves its error
     unseen if that session is neither open nor shown in the filtered sidebar list.
   - Three minor wording and navigation issues already noted for later remain: when a session's open Replace question
     about skipping permission prompts is sitting scrolled out of view in the sidebar (while the row is still in the
     filtered list), the open session's greyed-out header buttons tell you to wait for an action to finish instead of
     pointing you to the unanswered question; the conversation-tracking hint does not state clearly that turning it on
     applies to later launches and that closing the hint hides it only temporarily; and Hosts and the attention list do
     not distinguish a sign-in needed for an update from a lost connection.

## As the user

1. I finish with a sandbox session while looking at a different session and choose Stop and suspend from the sidebar.
   While Farhelm checks the host before opening the confirmation, the session stops matching my active sidebar filter
   (or I switch the filter) so that its row is hidden, and the confirmation opens in the center of the window. Another
   action for that session happens to be running at the same moment. I click Confirm, the dialog vanishes, and nothing
   on screen says anything went wrong. I assume the agent stopped and the sandbox paused so it is no longer costing
   money — when in fact Farhelm never sent the request at all. Even more confusingly, on a container's Stop dialog,
   confirming plain Stop explains a refusal while pressing Stop and suspend right beside it closes silently.
2. I open a session whose host needs attention in the Hosts panel — for example, a host whose identity changed after a
   reinstall, a host managed by another Farhelm, or a duplicate or retired host — and the unavailable card tells me to
   choose Adopt, Take over, or Retry. There is no such button on the card or in the session menu, so I have to figure
   out that it means another panel. For deleting a standalone sandbox or container host from Hosts, I do not hit a
   failed-deletion card on a session because Farhelm returns the host to its normal state — what worries me more there
   is a deletion that fails after Farhelm's 20-second wait and is written only to background logs instead of shown in
   the app.
3. I choose Stop on a non-open session, a sidebar filter hides its row so the confirmation opens in the center of the
   window, and when I confirm Stop, another action for that session is already running while its sandbox or container is
   being deleted (or failed to delete). Because the row is hidden by the filter, Farhelm misses the deletion state and
   says "another operation was in progress. Try again." Telling me to try again is bad advice when the machine is being
   deleted or needs deletion attention; I want to be told that deletion is underway or failed so I stop retrying.
4. My sidebar is filtered to Running sessions. I choose Stop and suspend on a sandbox session that I do not have open,
   so it stops costing money. Stopping the agent succeeds and the session disappears from the Running list, looking
   completely done. Then suspending the sandbox fails, putting the error and Suspend button on a row I cannot see while
   the sandbox keeps running and billing. Separately, if I confirm a centered Delete (including the second confirmation
   to remove the sandbox or container) or a centered Replace for a hidden, non-open session while another action is
   running, the dialog vanishes with no visible refusal. And separately again, if a session's Replace question about
   skipping permission prompts is sitting scrolled out of view in the sidebar, the open session's greyed-out buttons
   tell me to wait for an action to finish instead of pointing me to the unanswered question; the conversation-tracking
   hint can make me expect turning it on to help my current session; and Hosts can show a sign-in prompt without
   clarifying whether it is for an update or a lost connection.

## Decision

1. **Centered "Stop and suspend" and "Suspend" dialogs closing without showing why a request was refused — confident:**
   Schedule a follow-up to keep centered "Stop and suspend" and "Suspend" confirmation dialogs open with the refusal
   reason whenever the request cannot start — matching plain Stop, and including the "Stop and suspend" choice inside a
   container's Stop question. Leaving these dialogs closing silently was turned down because a disappearing dialog looks
   like success on a billed sandbox and makes two buttons in the same Stop dialog behave in contradictory ways, while
   the centered dialog already supports reporting refusals.
   - _Limits:_ Once a request is accepted and sent, the dialog closes; if the host then refuses it over the network,
     that failure still appears only on the session (avoidable by holding the dialog open for the network reply, which
     would block the window, or by posting a window notice when the session is neither open nor shown in the filtered
     sidebar list, which item 4 addresses; small here on its own because the dialog cannot promise host success before
     sending and plain Stop behaves the same way).
2. **Unavailable session card telling you to choose Retry or another Hosts-only action — tentative (2–1
   recommendation):** Wait and fix all of the unavailable session card's Hosts-only wording (Adopt, Take over, and
   Retry) together with the proposed Open Hosts button later in one pass, rather than scheduling a fix right now (and
   note alongside those later issues that a failed deletion on a standalone host normally returns the host to its
   ordinary state rather than showing a failed-deletion card). Leaving the wording wrong for good was turned down by all
   three members because telling users to click a missing button violates truthful messaging. Scheduling the full
   unavailable-card Open Hosts fix immediately (the minority position) was turned down by the majority because the
   standalone failed-deletion card that prompted this question does not occur in normal use today, and all of the
   remaining absent-control messages are already grouped together to be fixed in one pass alongside separate work
   already noted for late host-deletion failures that are only logged.
   - _Limits:_ Until that unified fix is scheduled, unavailable cards for hosts that need Adopt, Take over, or Retry
     still name controls found only in the Hosts panel instead of offering a button that jumps straight to that host
     (avoidable by scheduling the Open Hosts button and unified card wording now; small in the meantime because those
     host-recovery states are uncommon and Hosts has the controls). Even once an Open Hosts button is added, the action
     itself stays one click away in Hosts rather than on the card (avoidable by repeating those actions on the card;
     small, because consequential host actions belong in the Hosts context).
3. **Centered plain Stop giving a generic busy message instead of naming deletion when the row is filtered out —
   confident:** Include this small fix alongside item 1's centered-dialog follow-up (rather than scheduling it on its
   own) so a refused centered plain Stop reports an ongoing or failed deletion even when the session row is hidden by a
   filter, matching the explanation shown on the session itself and matching the deletion explanations item 1 will show
   for centered Stop and suspend and Suspend refusals. Leaving it as is was turned down because item 1 already updates
   these centered refusal dialogs with the same deletion explanation, and telling someone to "Try again" while a sandbox
   or container is being deleted (or failed to delete) is unhelpful advice.
   - _Limits:_ None when current host details are available. If Farhelm does not have up-to-date host information, it
     can only give the reason it knows rather than guessing that deletion is underway (necessary).
4. **Anything else needed after these session-card and dialog changes — tentative (unanimous on the two follow-ups; 2–1
   majority on leaving three minor wording and navigation issues for later):**
   - **Follow-up 1 (unanimous):** Expand item 1's centered-dialog follow-up to cover centered **Delete** dialogs
     (including the second confirmation to delete the session's sandbox or container) and centered **Replace** dialogs
     alongside "Stop and suspend" and "Suspend", so every centered session confirmation stays open and explains why when
     it cannot start.
   - **Follow-up 2 (unanimous):** When any session action fails after being sent and that session is neither open nor
     shown in the filtered sidebar list (such as "Stop and suspend" under the Running filter), show the failure in the
     window's notices with a way to open that session, without interrupting your current work.
   - **Leave for later (2–1 majority):** Keep the three minor wording and navigation issues (greyed-out header wording
     for a scrolled-away Replace question about skipping permission prompts, conversation-tracking hint wording on later
     launches and temporary dismissal, and sign-in wording in Hosts and the attention list) to be decided later rather
     than scheduling them now. Scheduling those three immediately (the minority position) was turned down by the
     majority because they are already noted for later, each calls for its own wording or placement choice, and none
     carries a silent billing or data-loss risk.
   - _Limits:_ A suspend or sandbox or container deletion that fails after Farhelm's 20-second wait still goes
     unreported until separate late-failure work already noted for those actions is taken up (avoidable by reporting
     those late failures to the desktop window; occasional, requiring a slow provider that then fails). If a host
     becomes unreachable, Farhelm can only report the outcome as unknown until the host answers (necessary). Until those
     three minor wording and navigation issues are picked up, their rough edges remain (avoidable by scheduling them
     now; small in the majority's view because they lose no work and incur no hidden charges, though the minority
     considers getting stuck waiting on a scrolled-away Replace question noticeably confusing).

## Why

1. A disappearing confirmation dialog looks like success and violates the maintainer's 2026-12-24 ruling against silent
   failures (`product-council/decisions/2026-12-24-no-silent-failures.md`) and `R-0GZCQ`, with real billing risk when a
   sandbox stays running. "Stop and suspend" and "Suspend" are even more likely than plain Stop to open centered because
   they wait on a host activity check before opening, giving filters or scrolling time to hide the row. In
   `crates/gui/farhelm-gui/src/session_list/stop.rs`, plain Stop already uses `ask_about_row_or` +
   `prompt::ask_fallible`, and the prompt machinery already supports fallible extra answers (covering the container Stop
   dialog's "Stop and suspend" choice). Updating `crates/gui/farhelm-gui/src/session_list/environment.rs` (`question`,
   `confirm`, `send`) to return its refusal reason to the same fallible centered dialog is small, low-risk reuse.
2. Checking `crates/farhelm-helm/src/hosts.rs:1972` and `manager.rs:3381` established that only sealed session-owned
   hosts retain `Deleting { failure: Some(_) }` in the helm; when a standalone host's deletion fails, the helm releases
   its hold and returns the host to its ordinary state (where Retry reconnects it). So the standalone failed-deletion
   card in Q2 does not actually appear in normal use today, even though `session_pane/unavailable.rs` can render those
   words if fed that state in tests. What remains real are the other `phase::remedy` sentences (`Adopt`, `Take over`,
   `Duplicate`, `Retired`) already grouped in `review_feedback_queue/session-card-names-absent-controls.md`, plus the
   high-priority `late-whole-environment-delete-failure-only-logged.md` for standalone deletions that fail after 20
   seconds. Members A and C favored leaving `session-card-names-absent-controls.md` in ordinary triage so all five
   messages are fixed once rather than spawning a follow-up from this plan, whereas Member B saw that
   `session_list::open_host` already exists and favored scheduling the unified unavailable-card fix right now.
3. All three members agreed this four-way coincidence does not merit its own plan. Because Q1 is settled and already
   edits `session_list/environment.rs` and `stop.rs` — and needs a host-based deletion lookup for Stop and suspend /
   Suspend anyway — passing `frozen.host` (already captured on `stop::Frozen`) directly instead of querying
   `collections.get::<SessionRow>(key)` (which omits filtered-out non-open rows) is roughly five lines, keeps visible
   and hidden refusal reasons identical, and removes bad "Try again" advice during deletion.
4. On the two unanimous additions:
   - `session_list/delete.rs` (`237`, `256`, including the async second environment-delete confirmation) and
     `session_list/replace.rs` (`292`) use the same `ask_about_row` helper as Stop and suspend and silently drop
     refusals the exact same way; fixing the shared centered-dialog path once covers all row confirmations.
   - Checking `environment.rs:901` and `operations.rs:1326` confirms `recover_suspend` writes only to the session's
     operation slot with no window notice. Under the Running filter, stopping the agent hides the row before suspend
     fails — making the successful first half hide the failed second half while billing continues. Posting a window
     notice with a way to open the session for any failed post-send action on a hidden, non-open session directly
     follows `2026-12-24-no-silent-failures.md` and closes Q1's post-send gap too.
   - On the 2–1 split: Members A and C left `hidden-row-yolo-question-disables-header.md`,
     `trailing-hook-band-copy-misstates-opt-in-and-suppression.md`, and `avatar-sign-in-words-hide-connected-phase.md`
     in `review_feedback_queue/` because they are already tracked, carry no silent billing or data-loss risk, and
     involve separate UX/design choices (such as `R-1QBY8` on scrolled-away approval questions); Member B recommended
     scheduling them now because their misleading wording fires whenever those situations occur.

## Where the members differed

- **Q1:** All three members agreed unanimously and confidently on Option B from round 1 (no debate). Member A also noted
  in Q1 that Delete and Replace share the same silent-close gap, and Member B suggested naming the session and
  environment in centered questions.
- **Q2:** Round 1 split three ways: Member A chose Option C (confident, schedule the unified unavailable-card Open Hosts
  fix now), Member C chose Option B (confident, keep `session-card-names-absent-controls.md` in ordinary triage), and
  Member B chose `other` (confident, identifying from `manager.rs`/`hosts.rs` that standalone failed deletion returns
  the host to its ordinary state and proposing to schedule `late-whole-environment-delete-failure-only-logged.md` while
  leaving the unavailable-card wording in triage). In round 2, Member A verified Member B's helm finding and switched to
  Option B (confident), joining Member C (confident) in a 2–1 majority to leave the unavailable-card wording and Open
  Hosts button in ordinary review. Meanwhile Member B checked `session_list::open_host` and was persuaded by A's round 1
  argument to fix all five absent-control sentences together, switching to Option C (confident). The best argument
  against Option B is that the other absent-control sentences on the card are real today and `session_list::open_host`
  already makes the unified fix inexpensive. Because the final vote is 2–1, Q2 is `tentative`.
- **Q3:** Round 1 split 2–1: Members A and B chose Option B (confident, fold into Q1's follow-up), while Member C chose
  Option A (confident, leave as is, noting it would be harmless as an optional tidy-up in Q1). In round 2, Member C
  switched to Option B (confident) because Q1 is settled and already needs the same host-based lookup in
  `environment.rs`, making Q3 unanimously `confident`. The best argument against Option B is the extreme rarity of the
  four-way coincidence, which rules out a standalone plan but not a few lines in code Q1 already touches.
- **Q4:** All three members chose Option B (confident) in round 1 with different proposals: Member A proposed window
  notices for failed post-send actions on hidden, non-open sessions (highlighting Stop and suspend under the Running
  filter); Member B proposed scheduling the three narrowed queue items (`hidden-row-yolo-question-disables-header.md`,
  `trailing-hook-band-copy-misstates-opt-in-and-suppression.md`, `avatar-sign-in-words-hide-connected-phase.md`) plus
  centered Delete and Replace; Member C proposed expanding Q1 to centered Delete and Replace while leaving the three
  narrowed items in ordinary triage. In round 2, all three members unanimously and confidently agreed on BOTH (1)
  expanding Q1's follow-up to centered Delete (including the second environment-delete confirmation) and centered
  Replace, AND (2) surfacing failed post-send session actions in window notices with a way to open the session whenever
  the session is neither open nor visible in the sidebar. However, they split 2–1 on the three narrowed UX/wording
  items: Members A and C (confident) left them in ordinary review, while Member B (confident) recommended scheduling
  them now. **Correction to the script's tally:** because all three members wrote `Option: B` with
  `Confidence: confident`, `scripts/product-council.ts` reports Q4 as unanimous agreement, masking the 2–1 disagreement
  over whether to schedule the three narrowed items now; this record marks Q4 as `tentative` to reflect the unanimous
  core follow-ups alongside the 2–1 sub-scope split. The best argument against leaving the three narrowed items for
  ordinary review is that greyed-out controls telling a user to wait for an action to finish can leave them genuinely
  stuck when Farhelm is actually waiting on an approval question scrolled off-screen.

## Members' answers

### Q1: A, first answer

#### As the user

I finish with a sandbox session, choose Stop and suspend, and confirm in the middle of the window. The dialog closes, so
I believe the sandbox is paused and has stopped costing money. If Farhelm never sent the request, I'd want to know. I'd
rarely meet this, because something else must be happening to that session at the same moment. But "it closed, so it
worked" is what I'd conclude.

#### Decision

Keep the centered dialog open with the reason whenever Suspend or Stop and suspend can't be sent, as plain Stop does. Do
the same for the centered Delete and Replace questions, which close the same way today.

#### Why

- **Same dialog, two behaviors:** when a Stop question offers both answers, "Confirm stop" now explains a refusal and
  "Stop and suspend" beside it doesn't. Nobody could guess that.
- **Precedent:** the maintainer chose to fix all such silent refusals, and named only rarity weighed against extreme
  complexity as a reason not to. A written rule (R-0GZCQ) also covers dialogs that close as if they had worked.
- **Cost:** the dialog already supports answers that can fail, including extra ones. Sending would have to return its
  refusal, as plain Stop's does. I read in the code that Delete and Replace also leave the reason only on the session.

#### What the user would still run into

If the request is sent and fails later, the reason still appears only on the session, which may be hidden. Nothing
fundamental requires that. It is rare, and Q4 proposes the fix.

#### Doubts

I found no common way to start the competing request. This is worth doing because it is cheap and consistent, not
because it is frequent.

Option: B Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I'm finishing work on a sandbox while looking at another session. I choose Stop and suspend, confirm, and the dialog
disappears. I assume the agent has stopped and the sandbox is suspended. I might close Farhelm and go home.

If neither happened, I'd want to know immediately. I shouldn't have to clear a filter and find the session again to
discover that it's still running.

#### Decision

Keep the centered Stop and suspend and Suspend questions open with an explanation whenever the request cannot start.
Apply this to the Stop and suspend choice inside a container's ordinary Stop question too.

#### Why

The consequences include leaving an agent working and a sandbox billing. The circumstances are unusual, but a centered
question and a hidden row aren't independent coincidences. The question can be centered precisely because the row is out
of view.

The maintainer's December 24 decision about silent failures applies directly. Plain Stop already demonstrates the
desired behavior. The dialog machinery also supports an additional answer that can report failure, which covers the
container case.

I'd have these centered questions name the session and environment as well. “This session” is ambiguous when another
session is open behind the question.

#### What the user would still run into

A request that starts can subsequently fail. The dialog should close when the request starts, with a later failure
reported on the session and through a notice if the user cannot see it. Farhelm cannot promise success before the host
answers.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q1: C, first answer

#### As the user

I pick Stop and suspend (or Suspend) on a session in the sidebar. While Farhelm checks the host, a sidebar filter hides
that session's row, so the confirmation dialog opens in the center of the window while I have another session open.
Another action for that session is already running. I click Confirm, the dialog vanishes, and nothing on screen says
anything went wrong. I assume the session is stopping and suspending, when in fact nothing was sent at all.

#### Decision

Plan a follow-up so centered Stop and suspend and Suspend confirmation dialogs stay open and display why the request
could not start whenever it is refused.

#### Why

A disappearing confirmation dialog looks like success, violating the principle against silent failure and the
maintainer's ruling that refused actions report where the user is looking. Stop and suspend and Suspend are even more
prone to opening centered than plain Stop because they wait for a host activity check before opening, giving filters or
scrolling time to hide the row. Plain Stop already solves this cleanly through `ask_about_row_or` and
`prompt::ask_fallible`, so wiring `environment::send` to return its refusal reason to a fallible centered dialog is
small, low-complexity reuse.

#### What the user would still run into

Once the request is accepted and sent, the dialog closes; if the host refuses it later over the network, that refusal
still lands on the session's row (and open header or card), hidden if the row is filtered out and another session is
open. Waiting for the network reply inside the dialog would block the window; posting a bell notice for hidden non-open
failures would avoid it, and is small since plain Stop behaves the same way.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I open a session and a card covers it: deleting its sandbox failed, "Choose Retry to try deleting it again." There is no
Retry. I look over the card, then the session's menu, and have to work out that it means another part of the app. The
same card tells me to choose Adopt "from this host's menu" when a host has changed identity, for example after a
reinstall. I'd want a button that takes me there.

#### Decision

Fix the card once, for every such sentence. Whenever the remedy is in Hosts, the card says so and has one button that
opens Hosts at that host. This settles the open queue item.

#### Why

- **Already decided in principle:** the maintainer chose to correct every message whose advice can't work, and fixed
  this same sentence for a session's own sandbox. The other half differs only in how the sandbox was created, which a
  user wouldn't connect to the wording.
- **One cause:** the card borrows sentences written for the Hosts panel. Correcting only this sentence would leave its
  neighbors wrong, and the button would replace the correction later.
- **Cost:** the card already has a button that opens Host settings in one case, so this extends an existing pattern.

#### What the user would still run into

The action itself is one press away in Hosts, not on the card. Repeating Retry, Adopt and Take over on the card would
avoid that. It is small, because the button leads to the right host, and those actions deserve the context Hosts gives.

#### Doubts

If the button turns out to need more than expected, "Open Hosts to retry deleting it" is an acceptable first step.

Option: C Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I delete a sandbox in Hosts. If that fails, I want to hear about it, and Hosts is where I'd look. A card telling me to
press a missing Retry would annoy me, but it turns out I'd hardly ever get that card.

For other problems, such as a host that changed identity, the card still sends me looking for a menu it doesn't show.

#### Decision

Leave the card's wording in the review queue, to be fixed for all its sentences at once with a button that opens Hosts.
Add there that the failed-deletion sentence probably never shows for a standalone host.

#### Why

Farhelm keeps "Delete failed" only for a machine already closed for good, which happens when its last session is
deleted. A failed Delete from Hosts puts the machine back to its ordinary state. So the example that made this look
urgent mostly falls away.

What remains is a broader improvement to other cards, already recorded and unrelated to what this plan changed.

The real problem is the reverse: a deletion that fails after 20 seconds can leave no visible reason at all.
`late-whole-environment-delete-failure-only-logged.md` records that with a suggested high priority. Written rules accept
it today, so the maintainer should triage it, and soon.

#### What the user would still run into

Cards for a changed identity or a duplicate host still name controls found only in Hosts. The button would remove that.
It is small, because these states are uncommon and Hosts has the controls.

#### Doubts

I found no ordinary route to the card in question, but I didn't prove there is none.

#### What changed

Member B's fact. I had assumed the card could appear in normal use, and the code says otherwise. Member C is right that
the sentences belong together.

Option: B Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I delete a sandbox from Hosts and return to my work. If deletion fails, I want to know that the sandbox is still there,
why deletion failed, and where to try again. I'd be particularly concerned if it seemed to disappear into the background
and might still be costing me money.

#### Decision

Address the actual failure of standalone host deletion by reporting late failures visibly and directing me to the
appropriate Delete action in Hosts. Leave the broader improvements to the unavailable card's directions in ordinary
triage.

#### Why

I couldn't establish that the particular card described in the question occurs in normal use.

The card can display those words if given that state. But `manager.rs` and `hosts.rs` distinguish a machine permanently
closed to new sessions after its last session was deleted from an ordinary standalone host. Only the former retains the
failed-deletion state. A failed standalone deletion releases the hold and returns the host to its ordinary state. Retry
there ordinarily retries the connection.

The more consequential problem is already recorded in `late-whole-environment-delete-failure-only-logged.md`. After the
20-second reply, the reason for a failed standalone deletion can reach only the log. I'd schedule that correction.
Giving directions to a Retry that would reconnect the host could make matters worse.

#### What the user would still run into

Other unavailable cards can require finding a host's menu manually. This is avoidable with a button opening Hosts at the
relevant host. It is a small inconvenience for these uncommon recovery situations, already recorded for triage.

#### Doubts

The desktop tests construct the standalone failed-deletion state directly. I found no ordinary route producing it in the
helm.

Option: other Confidence: confident Limits: small

### Q2: B, final answer

#### As the user

I open a session whose host needs attention. The card tells me to choose Adopt or Retry. I look for that action on the
card, then in the session menu. I'd like Farhelm to take me straight to the host where I can resolve the problem.

#### Decision

Schedule the whole unavailable-card correction now. Whenever the remedy belongs in Hosts, name that location and offer
Open Hosts at the relevant host.

#### Why

The standalone failed-deletion example remains questionable. The helm normally returns a standalone host to its ordinary
state after deletion fails. Its Retry then reconnects the host. The separate problem of unreported late deletion
failures deserves attention.

The other examples are enough to justify fixing the card. Its instructions borrow wording intended for someone already
looking at Hosts. Farhelm already has `session_list::open_host`, which opens Hosts, reveals the relevant row and focuses
its menu button while preserving the session and filters. That makes a common remedy relatively inexpensive.

Keep the existing direct route to Host settings where appropriate.

#### What the user would still run into

The user still has to choose the action in Hosts. Putting every remedy on the card would eliminate that step, but these
are uncommon situations, and the host's details help explain consequential choices such as Adopt.

#### Doubts

None about the broader correction.

#### What changed

A's argument for fixing all the sentences together persuaded me once I checked the existing host-navigation support. C's
concern about piecemeal fixes is valid, but scheduling the whole item now addresses it equally well.

Option: C Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I open a session running on a standalone sandbox or container host whose deletion failed. The unavailable card over the
session says "Delete failed" and tells me "Choose Retry to try deleting it again." I scan the card for a Retry button
and find none—Retry only lives in the Hosts panel. Even though I started deletion from Hosts, the card gives me
impossible advice on the screen I am looking at.

#### Decision

Leave this in the review queue to be triaged alongside the other sentences on the unavailable session card that name
controls only found in Hosts, so all of them get one unified fix (naming Hosts and adding a button to open Hosts).

#### Why

Telling the user to click a missing button should definitely be fixed, not left for good. However,
`session_pane/unavailable.rs` pulls its wording from `phase::remedy` (written for Hosts), which causes the exact same
problem for five states on this card: Adopt, Take over, duplicate-host Retry, retired-host Retry, and standalone
failed-deletion Retry. All five are already tracked together in
`review_feedback_queue/session-card-names-absent-controls.md`. Fixing the pattern once—adding an Open Hosts button and
truthful wording across all five—is cleaner than scheduling a one-off follow-up for failed deletion alone.

#### What the user would still run into

Until that review-queue item is triaged and executed, the unavailable card for a standalone sandbox or container host
after a failed deletion still says "Choose Retry" without a Retry button. Removing this sooner would take only a few
lines in `environment_notice`, so it is avoidable, but small in the interim because deleting a standalone host starts in
Hosts, where Retry already appears.

#### Doubts

A sensible person could choose C to finish failed deletion immediately since `session-pane-cards-offer-help` already
fixed session-owned hosts, though keeping all five `phase::remedy` gaps together avoids touching the same card twice.

Option: B Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I open a session whose host has a problem I have to fix in Hosts—for example, a changed identity or a host managed by
another Farhelm—and the unavailable card tells me to choose Adopt, Take over, or Retry without a button to get there.
For a standalone sandbox or container whose deletion failed, Farhelm returns the host to its normal state rather than
showing a failed-deletion card in the first place, though if a late deletion fails silently I still need to hear about
it.

#### Decision

Leave the unavailable card's absent-control wording and proposed Open Hosts button in ordinary triage so all five such
messages are fixed together once, rather than scheduling a follow-up from this plan review.

#### Why

Checking `crates/farhelm-helm/src/hosts.rs:1972` and `manager.rs:3381` confirms Member B's finding: only sealed
session-owned hosts retain `Deleting { failure: Some(_) }` in the helm. A standalone sandbox or container whose deletion
fails releases its hold and returns to its ordinary state, so the specific standalone failed-deletion card in Q2 does
not even occur in normal use today. Meanwhile, the real absent-control card messages (`Adopt`, `Take over`, `Duplicate`,
`Retired`) are already grouped with standalone failed deletion in
`review_feedback_queue/session-card-names-absent-controls.md`, and silent late standalone deletion failures are already
queued as high priority in `late-whole-environment-delete-failure-only-logged.md`. Both belong in ordinary triage rather
than spawning a separate follow-up from this plan.

#### What the user would still run into

Until `session-card-names-absent-controls.md` is triaged and fixed, unavailable cards for hosts needing Adopt, Take
over, or Retry still require opening Hosts manually. Adding an Open Hosts button would avoid this, and it is small in
the interim because these recovery states are uncommon.

#### Doubts

None.

#### What changed

Kept Option B. Member B's verified helm check actually strengthens B over A's C: since standalone hosts do not enter
`Deleting { failure: Some(_) }` today, there is no urgent incomplete fix from `session-pane-cards-offer-help` requiring
an immediate follow-up. I did not adopt B's `other` to schedule `late-whole-environment-delete-failure-only-logged.md`
here because that is an already-queued high-priority item about 20-second host deletion bounds, not a leftover of this
plan.

Option: B Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I can hardly construct this. I confirm Stop on a session that a filter has just hidden, while its sandbox is being
deleted and another request for it is running. I read "Not stopped: another operation was in progress. Try again." I'd
try again or shrug, since the session is going away anyway. "Its sandbox is being deleted" would be better, because then
I'd stop trying.

#### Decision

Give the real reason, as a small addition to the Q1 follow-up. It doesn't deserve a plan of its own.

#### Why

By itself this is too rare and harmless to schedule. But the fix is about as simple as fixes get. The question already
remembers which host the session is on, and only the lookup of the reason goes through the filtered list. Q1 changes the
same code and needs the same reason for its own answers, so leaving this out would mean writing the right lookup beside
the wrong one.

"Try again" is also poor advice while a sandbox is being deleted, and the maintainer has asked for such advice to be
corrected.

#### What the user would still run into

None.

#### Doubts

If Q1 is turned down, I'd leave this as it is.

Option: B Confidence: confident Limits: none

### Q3: A, final answer

#### As the user

I can hardly construct this. If it did happen, "Try again" would be the wrong advice, because the session's container is
being deleted. I'd rather be told that.

#### Decision

Include it in the Q1 follow-up, with no plan of its own: the dialog names the deletion even when the session is filtered
out of the list.

#### Why

All three of us agree that it doesn't deserve its own work and that it is about five lines. The only question is whether
to write it down. I would, because Q1 changes this same code and needs the same reasons for its other answers. "Optional
if convenient" leaves the implementer to decide again, and probably produces another review finding later.

The question already remembers the host, so this removes a special case and adds none.

#### What the user would still run into

None.

#### Doubts

If Q1 were dropped, I'd drop this too.

#### What changed

Nothing. Member C's best argument is rarity, and I agree with it. It rules out a separate plan, but not five lines in
code that is being changed anyway.

Option: B Confidence: confident Limits: none

### Q3: B, first answer

#### As the user

I confirm Stop and get “Not stopped: another operation was in progress. Try again.” I wait a moment and try again. If
Farhelm already knows the container is being deleted, I'd rather it tell me that. There's no point repeatedly asking it
to stop a session that's going away.

#### Decision

Use the current state of the host identified when the Stop question opened to explain a refusal, even when the session
has disappeared from the filtered list.

#### Why

The important part of the busy message is “Try again.” That's bad advice during deletion, and especially after a failed
deletion that needs attention in Hosts.

This looks exceedingly uncommon. A session-owned Tensorlake sandbox doesn't ordinarily offer plain Stop in the first
place. The straightforward case is a container.

Still, the question already remembers the host, and the new plain Stop handling already consults that host independently
of the sidebar. Using the same information for the refusal removes an unnecessary distinction between visible and hidden
sessions. I'd include this with Q1 rather than commission a separate project.

The explanation on the session itself should agree with the dialog.

#### What the user would still run into

If the host information is unavailable or hasn't caught up with events, Farhelm can only give the reason it knows. It
shouldn't guess that deletion is underway.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: B, final answer

#### As the user

I confirm Stop. Farhelm says another operation was in progress and tells me to try again. If the container is being
deleted, trying again is pointless. If deletion failed, I need to resolve that in Hosts instead.

#### Decision

Explicitly include the host-based deletion explanation in Q1's follow-up. Give the dialog and the session's own message
the same accurate reason.

#### Why

The circumstances are exceptionally unlikely, and the existing behavior already prevents an unintended request. I
wouldn't schedule this independently.

But the dialog already remembers the host, and Farhelm already checks that host when deciding whether it can send Stop.
The explanation alone still depends on finding a session that the sidebar filter may have removed.

Using the captured host for both decisions is simpler to understand and avoids telling someone to retry an action that
cannot help. Q1 is an appropriate opportunity to settle that distinction.

#### What the user would still run into

None, provided the host information is available. When it isn't, the existing explanation that Farhelm cannot establish
whether Stop is available remains appropriate.

#### Doubts

None.

#### What changed

C's strongest argument is that this combination is too unlikely to justify separate work. I agree. With Q1 proceeding,
however, there's little reason to preserve two ways of finding the same host. I'd make this an explicit part of that
work.

Option: B Confidence: confident Limits: none

### Q3: C, first answer

#### As the user

I have a centered Stop dialog open for a session that is neither open nor visible because a filter hid its row. At the
exact same moment, its sandbox or container is being deleted AND another request for that session is already running. I
confirm Stop. The dialog stays open and tells me the session was not stopped because another operation is in progress,
instead of mentioning the deletion. Nothing wrong happens, and I clearly know Stop did not run.

#### Decision

Leave this as is rather than planning a dedicated follow-up; if Q1's follow-up touches the same Stop code, it can
optionally pass the host along if convenient.

#### Why

Hitting this requires four simultaneous conditions: a centered plain Stop dialog, a non-open session hidden by a filter
(so the store drops its `SessionRow`), a deleting sandbox or container, and a separate concurrent in-flight request on
that session key. Even then, the dialog stays up, sends nothing, and states a true reason ("Not stopped: another
operation was in progress"). Looking up `frozen.host` directly in `environment.rs` is only a few lines, so it is
harmless as an incidental tidy-up inside Q1, but it does not justify its own follow-up plan.

#### What the user would still run into

In that four-way coincidence, the dialog says to try again after the other operation finishes rather than pointing out
that the sandbox or container is being deleted. Passing `frozen.host` to a host-based `deleting_reason` helper would
avoid this in about five lines, so it is avoidable, but small because typical users will virtually never meet all four
conditions at once and still get a clear refusal.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I confirm a centered Stop dialog for a non-open session whose row is hidden by a sidebar filter while its sandbox or
container is being deleted and another action is already running. Farhelm refuses Stop and tells me "another operation
was in progress. Try again." Telling me to try again is unhelpful when the machine is being deleted; I would rather know
it is being deleted so I stop retrying.

#### Decision

Include this small fix inside Q1's centered-dialog follow-up so a refused centered Stop checks the session's remembered
host directly and reports an ongoing or failed deletion even when the row is filtered out.

#### Why

By itself this four-way coincidence would not warrant a standalone plan. However, Q1 is now unanimously settled and
already touches `session_list/environment.rs` and `stop.rs` to report hidden-row centered-dialog refusals—where Stop and
suspend and Suspend also need a host-based deletion lookup rather than going through the filtered `SessionRow`
collection. Passing `frozen.host` (already captured on `stop::Frozen`) into that same helper takes a single line, keeps
visible and hidden refusal reasons consistent, and removes misleading "Try again" advice during deletion.

#### What the user would still run into

None.

#### Doubts

If Q1's follow-up were not scheduled, this would not be worth a plan on its own.

#### What changed

Changed from Option A to Option B (and Limits from `small` to `none`). Members A and B made the decisive point: now that
Q1 is definitely happening and must build the exact same host-based deletion lookup in `environment.rs` for its own
centered dialogs, leaving `stop.rs` calling the filtered-list lookup right next to it makes no sense.

Option: B Confidence: confident Limits: none

### Q4: A, first answer

#### As the user

My sidebar shows only running sessions. I choose Stop and suspend on one I don't have open, to end the day's cost. The
agent stops, so the session leaves the list, which looks like success. If suspending the sandbox then fails, the message
and its Suspend button are on a row I can no longer see. The sandbox keeps running, and I find out from the bill.

#### Decision

Plan one more follow-up. When an action on a session fails and that session is neither open nor listed, show the failure
in the window's notices, with a way to open the session.

#### Why

This plan put Suspend beside that message on the recovery card, which helps only if the session is open. Under the
Running filter, success at the first half of the action is exactly what hides a failure of the second half. That makes
it likelier than Q1, where a competing request is needed.

The maintainer's ruling on silent failures already names the place: where you acted, or in the notifications if you have
moved on. Doing it for any failed session action also covers Stop, Delete and Replace.

The report's other leftovers need nothing now. The remaining notes are in the review queue, the failing test is
recorded, and the card that briefly lacks its Suspend button corrects itself.

#### What the user would still run into

A suspend that fails after more than 20 seconds still isn't reported anywhere. Farhelm would have to pass on the late
result. Two queue items cover that, one of them suggested as high priority, and they should be triaged soon. It needs a
slow provider that then fails, so it is occasional.

#### Doubts

I established this by reading the code and rules, not by running it.

Option: B Confidence: confident Limits: small

### Q4: A, final answer

#### As the user

My sidebar shows only running sessions. I stop and suspend one that isn't open. The agent stops, so the session leaves
the list, which looks like success. If suspending then fails, the message and its Suspend button are on a row I can't
see, and the sandbox keeps running.

I'd also expect Delete and Replace to tell me when they couldn't start.

#### Decision

Include two things:

1. Centered Delete, its second confirmation for a sandbox or container, and centered Replace join Q1's follow-up.
2. When a session action fails and that session is neither open nor in the filtered list, the window's notices say so,
   with a way to open the session.

Member B's three items stay in ordinary triage.

#### Why

The second item isn't recorded anywhere I could find. It needs only one thing to go wrong, because success at the first
half is what hides the row. The maintainer has already said where such failures belong: where you acted, or in the
notifications if you have moved on. The window already has notices to put it in.

The three narrowed items are already in the queue and lose nothing by waiting. Each needs its own wording or placement
decision. The misleading "wait for the current action" text is the one I'd triage first.

#### What the user would still run into

- A suspend that fails after more than 20 seconds still isn't reported. Farhelm would have to pass on the late result.
  Two queue items cover it, one suggested as high priority. It is occasional.
- The three queued wordings stay for now, and are small.

#### Doubts

I read the hidden-failure case in the code and didn't run it.

#### What changed

I now name Delete and Replace explicitly here. Member B's items are sound, but already recorded, so I wouldn't pull them
forward.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I choose Replace on several sessions and continue working. Later I find that one session's controls are greyed out.
Their help tells me to wait for an action to finish. I could wait indefinitely because Farhelm is actually waiting for
me to answer a question somewhere in the sidebar.

I'd also expect turning on conversation tracking to help the session that sent me to Settings, unless the hint explains
otherwise.

#### Decision

Give waiting questions an accurate explanation and an obvious way to reach them. Correct the remaining tracking and
sign-in wording, and extend visible refusal handling to centered Delete and Replace questions.

#### Why

The new placement of the question about approvals fixes a real problem, but a listed row can still be several screens
away. I'd keep the question where the user started Replace and offer a way to reveal it from the open session. That also
works with several outstanding questions without moving focus unexpectedly.

The tracking hint should explain that setup applies to subsequent launches and that × hides the hint temporarily. Hosts
and the attention list should distinguish signing in for an update from losing a connection.

Delete and Replace still use the ordinary centered question and can leave a refusal solely on the session. Their
requests don't need the filtered row, but their explanations have the same visibility problem as Q1.

The recovery card's scrolling and focus changes look justified. I wouldn't add a Suspend button for a session that's
already gone.

#### What the user would still run into

Revealing a question can move the sidebar farther than expected. More precise measurement could reduce that movement.
Given that it happens when returning to a focused answer, the inconvenience is small.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: B, final answer

#### As the user

With the Running filter selected, I stop and suspend a sandbox session while working in another. The session disappears,
exactly as I'd expect. If stopping succeeded but suspension failed, I could go home believing the sandbox had stopped
billing for compute.

I can also get stuck waiting for a session's controls to become available when Farhelm is actually waiting for me to
answer a question.

#### Decision

Include centered Delete, its second environment confirmation, and centered Replace in Q1. Schedule visible notices for
failures and partial results on sessions I cannot see, alongside the three remaining corrections to approval questions,
tracking hints and sign-in explanations.

#### Why

The Running filter makes a partial success particularly deceptive. Show the notice with a way to open the affected
session, without interrupting my current work. Include outcomes that arrive after the initial reply deadline, using the
existing late-failure findings to cover those missing reports.

For an outstanding approval question, explain what needs answering and offer to reveal it. Keep each question associated
with its original session.

The tracking hint should explain that setup affects subsequent launches and that × hides it temporarily. Hosts and the
attention list should preserve connection information and identify the sign-in purpose when known.

All three narrowed items warrant scheduling. They needn't share a single implementation plan.

#### What the user would still run into

An unreachable host can leave an outcome genuinely unknown. Say so until better information arrives.

#### Doubts

None.

#### What changed

A's Running-filter example makes the case for reporting failures after dispatch much stronger. The successful first step
itself hides the unsuccessful second one. I retain the three wording and navigation corrections because their misleading
advice occurs whenever those situations arise.

Option: B Confidence: confident Limits: necessary

### Q4: C, first answer

#### As the user

I confirm a centered Delete dialog (including the second confirmation for a sandbox or container session) or a centered
Replace dialog after a filter hides the session's row while I have another session open. Another action for that session
(or a host change for Replace) is already running. The dialog closes immediately with no visible error, leaving me
thinking the session was deleted or replaced when nothing was sent.

#### Decision

Expand Q1's centered-dialog follow-up to cover centered Delete (including the second environment-delete confirmation)
and centered Replace dialogs alongside Stop and suspend and Suspend, so every centered row confirmation stays open and
explains why when it cannot start.

#### Why

Checking `session_list/menu.rs`, `delete.rs`, and `replace.rs` shows that `ask_about_row` is shared by Stop and suspend,
Suspend, Delete, Environment Delete's async ask-again flow (`delete.rs:256`), and Replace (`replace.rs:292`). Only plain
Stop moved to `ask_about_row_or` + `prompt::ask_fallible`. Fixing the shared pattern once covers all row-triggered
centered confirmations and prevents silent drops across all of them. Everything else in `session-pane-cards-offer-help`
landed cleanly: the `R-Q56DY` internal update for the scrolling recovery card is sound, and the three narrowed follow-up
items are already in the review queue for triage.

#### What the user would still run into

The three narrowed items returned to the review queue (tracking-hint wording on later sessions and × reset, "Waiting for
sign-in" in Hosts/attention list, and busy-button wording during an open approval question) wait for ordinary triage;
all are avoidable and small. Late network refusals after a centered dialog sends its request still go to the session row
as in Q1 (small).

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: C, final answer

#### As the user

I filter my sidebar to Running sessions and choose Stop and suspend on a session I do not have open. Stopping the agent
succeeds, so the session disappears from the Running list, looking like success—then suspending the sandbox fails,
leaving the error and Suspend button on a hidden row while the billed sandbox keeps running. Separately, if I confirm a
centered Delete or Replace dialog for a hidden, non-open session while it is busy, the dialog closes silently with no
visible refusal.

#### Decision

Do two things in follow-ups: (1) include centered Delete (including the second confirmation for a sandbox or container
session) and centered Replace in Q1's centered-dialog follow-up so every centered row confirmation stays open on
refusal; (2) when any session action fails after being sent and its session is neither open nor visible in the sidebar,
surface the failure in the window's notices with a way to open that session. Leave the three narrowed UX items in
ordinary triage.

#### Why

All three members verified that `delete.rs` (`237`, `256`) and `replace.rs` (`292`) share `ask_about_row` and have Q1's
exact silent-close gap. Member A's Running-filter scenario is even more realistic than Q1: checking `environment.rs:901`
and `operations.rs:1326` confirms `recover_suspend` writes only to the session's operation slot, with no window notice,
so success of the Stop half hides failure of the Suspend half while billing continues. Routing failed post-send session
actions for hidden, non-open sessions to the window's notices follows the maintainer's no-silent-failures ruling and
closes Q1's post-send gap too. By contrast, Member B's three narrowed queue items
(`hidden-row-yolo-question-disables-header.md`, `trailing-hook-band-copy-misstates-opt-in-and-suppression.md`,
`avatar-sign-in-words-hide-connected-phase.md`) lose nothing, bill nothing, and are already tracked in
`review_feedback_queue/` for ordinary triage (including the `R-1QBY8` design choice on scrolled-away approval
questions).

#### What the user would still run into

A suspend or whole-environment delete that fails after the 20-second reply bound still waits on existing review-queue
items (`late-whole-environment-delete-failure-only-logged.md`), and the three narrowed wording/UX items wait for
ordinary triage. Both are avoidable and small within this plan's scope.

#### Doubts

None.

#### What changed

Kept Option B and adopted Member A's follow-up for failed actions on hidden, non-open sessions alongside centered Delete
and Replace. Member A's Running-filter Stop-and-suspend case is an ordinary workflow that silently leaves a billed
sandbox running. I did not adopt Member B's proposal to pull the three narrowed queue items out of ordinary triage
because they are already tracked and carry no silent billing or data-loss risk.

Option: B Confidence: confident Limits: small
