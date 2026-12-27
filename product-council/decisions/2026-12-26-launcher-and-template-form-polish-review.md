# Follow-ups after session launcher and Save as template polish

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of launcher-and-template-form-polish
- Commit: 1b297ea01c96fb5b24594d992a8e4e094121290e
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Recent updates polished six areas of the session launcher and Save as template: displaying invisible and
direction-changing characters as visible labels in session names and in the conversation ID / session file field while
keeping the underlying text unchanged unless edited (and still refusing hidden characters in conversation IDs); keeping
Approvals checked in Save as template when a safe default such as Guarded still applies after switching agents, and
clearing earlier validation errors when you edit the name or uncheck a field; refusing to save a host together with a
folder picked from an earlier installation of that host (for example, after reinstalling or replacing the host); showing
the red approval-warning banner with Undo whenever applying a template resets approvals to a riskier agent default (even
without switching agents or when started from the Command tab); showing one net changed-settings notice after applying a
sequence of templates (for example, a shortcut or preset that applies several templates in order) without repeating what
the red banner already shows; and starting a fresh folder-name check when applying an auto-numbered template base name
(such as `docs`) over a matching typed or fixed name that is already taken, so it advances to a free numbered name such
as `docs-2` (while reapplying the same already-numbered base on the same host and repository keeps its current number).

Three follow-up questions came up afterward:

1. **A template sequence that switches to another host and back at once can reuse an outdated folder-name check:** When
   starting a session in a managed checkout with an auto-numbered template name (a base name that advances to `docs-2`
   when `docs` is already taken), the launcher asks the chosen host whether that folder name is free. Changing hosts —
   or switching into a new container or sandbox environment and back — is supposed to cancel any check still running and
   start a fresh one. Because a sequence of templates is applied all at once in a single step, a sequence that switches
   from Host A to Host B (or to a new environment) and back to Host A in one batch ends on the same host and folder
   settings, so the launcher reuses the running check instead of asking again. In the worst case, a late "taken" reply
   from before the sequence can skip a numbered name that has since become free. Should Farhelm leave this as it is for
   good, fix the underlying check in a small follow-up so changing hosts (and equivalent environment resets) marks
   earlier checks as stale, or set it aside for later review?
2. **Two related launcher and template notice gaps already set aside for later review:** Two closely related paths were
   kept out of the open-form template updates and remain set aside for later review:
   - _Picking an agent through search from the Command tab:_ If you choose Guarded approvals on the Agent tab, switch to
     the Command tab, and use the launcher's agent/model search box to pick another agent that only supports YOLO (no
     approval prompts), the launcher switches back to the Agent tab with YOLO selected and shows only a plain line below
     the permission buttons — no red warning banner and no Undo — even though applying a template from the Command tab
     now compares against your kept Agent-tab choice and shows the red banner with Undo. (A host set to ask before YOLO
     still asks at launch, and YOLO is visible before you launch.)
   - _Direct template sequences launched without opening the form:_ If you launch a sequence of templates directly (for
     example via a shortcut or one-click launch without opening the New session form) and a later template picks a model
     or agent that cannot use an earlier template's effort or approval setting, Farhelm clears the incompatible choice
     and starts the session right away with the fallback setting without showing any notice. (A move to YOLO is still
     caught when the host asks before YOLO launches, but a shift from Approve to Guarded or a dropped effort level is
     silent.)

   Should Farhelm leave both set aside for later review, pull both into follow-up work now, pull only one into follow-up
   work now, or drop one or both as accepted behavior?
3. **Anything else needed after these six launcher and Save as template updates:** Beyond items 1 and 2, does anything
   else in these updates need a fix, follow-up, or decision?

## As the user

1. I am in New session with a managed checkout and an auto-numbered template name like `docs` on Host A. While a
   folder-name check is still running, I apply a template sequence that switches to Host B (or a new container or
   sandbox) and right back to Host A in one batch, and in that instant `docs` becomes free. Reusing the old check lets a
   late "taken" answer arrive and jump to `docs-2` even though `docs` is now free, unlike making the same host switches
   by hand.
2. First, I pick Guarded approvals on the Agent tab, glance at the Command tab, then use the launcher's search box to
   pick an agent that only runs in YOLO. The form jumps back to the Agent tab with YOLO selected and shows only a quiet
   note instead of the hard-to-miss red warning banner with Undo that I get everywhere else. Second, I launch a
   two-template sequence directly without opening the form where the first template asks for Approve permissions and
   maximum effort and the second switches to an incompatible agent or model; the session starts quietly at Guarded (or
   YOLO if the host does not ask) and default effort with no word that my earlier template's choices were dropped.
3. Two additional problems came up when using the updated form:
   - In the open New session form — especially starting from a fresh form whose defaults are Guarded and normal effort —
     I apply a two-template sequence where the first template asks for Approve permissions and maximum effort and the
     second switches to an agent or model that supports neither. Because the form now compares only its settings before
     the whole sequence against its settings afterward (which end back at Guarded and default effort), Farhelm drops the
     first template's effort and weakens its approvals completely silently — showing neither a changed-settings notice
     nor the red warning banner — even though applying the same two templates one at a time warns me.
   - Separately, after applying a template that triggers the red warning banner (which stays on screen for about eight
     seconds unless hovered or focused), I start typing an initial prompt (or edit the session name or folder), then
     notice the red warning and click Undo. Farhelm restores my earlier safer setup, but also erases the words I just
     typed with no warning and no way to undo that text loss.

## Decision

1. **Mark earlier folder-name checks as stale on host and environment changes — confident:** Fix this in a tiny
   follow-up so changing hosts — and switching into a new container or sandbox environment and back — marks any earlier
   folder-name check as stale whenever the launcher restarts folder numbering, starting a fresh check just like
   equivalent hand edits while keeping the existing number when reapplying the same already-numbered base on the same
   host and repository. Leaving this as it is or setting it aside was turned down because the fix is tiny (keeping all
   numbering restarts consistent and matching Farhelm's rule that host changes drop pending checks) and can ride
   alongside the follow-up work in items 2 and 3.
   - _Limits:_ A folder on a live host can still become taken or free immediately after any fresh check completes
     (necessary because other programs share the host's filesystem; Farhelm already handles another program taking that
     folder name right before launch).
2. **Pull both Command-tab searches and direct template launches into follow-up work now — confident:** Fix both in a
   follow-up:
   - Compare agent or model searches started from the Command tab against the kept Agent-tab permission so switching to
     a riskier approval mode shows the same red warning banner with Undo as templates and other switches do.
   - On a direct template sequence launch without opening the form, never silently start with looser approvals than an
     earlier template asked for: open the New session form showing the resulting settings and red warning instead. Also
     visibly report any dropped model, effort, or approval choice rather than starting silently without showing a
     notice. (Whether a direct launch that drops only a non-safety choice such as model or effort should open the form
     or launch with a visible notice in the new session is a minor UX choice left to the follow-up, whereas looser
     approvals must always open the form first.)

   Leaving these set aside or accepting them as is was turned down because both quietly weaken permissions or drop
   settings the user asked for, going against the requirement that riskier permission changes be hard to miss and
   dropped choices not fail silently.
   - _Limits:_ On a direct launch where only a non-safety choice such as model or effort is dropped, launching with a
     notice means the session has already started at the fallback setting by the time you read it, whereas opening the
     form adds an extra Launch click for someone intentionally combining overriding templates (avoidable in either
     direction as a direct UX tradeoff; small once the user is informed and riskier approvals always stop in the form).
3. **Fix the silent dropped-setting bug in open-form template sequences only — tentative (2–1 recommendation for the
   maintainer to confirm):** Recommend fixing only the first issue in follow-up work (together with the direct-launch
   fix in item 2): when applying a sequence of templates in the open form, track choices introduced by earlier templates
   in the sequence — not only choices already present before the sequence started — so a later template dropping an
   earlier template's model, effort, or approvals still produces the changed-settings notice and (when approvals become
   riskier) the red warning banner. Recommend leaving the second issue (Undo on the red banner discarding text typed
   after the banner appeared, which is already set aside for separate review) out of this follow-up rather than adding a
   confirmation step now. Adding a confirmation prompt inside the brief red banner was turned down by the majority
   because whole-form Undo is pre-existing behavior with a short window, and selectively reverting only what the switch
   changed may be a cleaner solution when that separate review happens. Nothing else from these six updates needs
   follow-up beyond items 1 and 2.
   - _Limits:_
     - Clicking Undo on the red warning banner after typing a session name, folder, or initial prompt still reverts the
       whole form and discards those post-banner edits until that pre-existing behavior is reviewed separately
       (avoidable by confirming before discarding later edits or by reverting only what the switch changed; rated small
       by the majority because the banner lasts about eight seconds unless hovered or focused, though the dissenting
       member considers discarding newly typed user text important enough to guard now).
     - Until the next routine documentation update, the agents documentation page does not yet mention templates in its
       description of the red approval warning (avoidable by updating documentation sooner; small because the warning is
       shown directly in the app).

## Why

1. **Invalidating stale folder-name checks on host and environment round trips (Q3):** Even though a same-batch host
   detour producing an unnecessary `-2` has minimal user impact on its own, the omission is a genuine spec mismatch:
   `LaunchDraft::choose_host` (`crates/gui/farhelm-gui/src/launcher/draft.rs`, lines 1281–1284) and
   `LaunchDraft::place_on` (`draft.rs`, line 1693, for detouring through a new container or sandbox environment and
   back) both reset `checkout.naming = CheckoutNameSequence::default()` without incrementing `self.preview_generation`,
   unlike `choose_repository` and `set_name`. Because `preview_key` and `follow_preview`
   (`crates/gui/farhelm-gui/src/launcher/view/checkout.rs`, lines 373–417) reuse an in-flight preview whenever the key
   is unchanged, a round trip before redraw contradicts `R-ZN25R` (`CONTRACT/launcher-composer.md`) and `R-SAH4H`
   (`CONTRACT/templates.md`) and diverges from hand edits (which redraw in between). Adding the two
   `self.preview_generation` increments and a regression test is trivial and costs less than living with or documenting
   an exception, especially while a launcher follow-up is already needed for Q4 and Q5.
2. **Pulling both queued launcher and template notice gaps into follow-up work now (Q4):** Both items cut against
   established maintainer rulings — automatic moves to riskier approvals must be hard to miss
   (`guarded-choice-becomes-omp-yolo.md`, `stacked-templates-raise-permission-unwarned.md`) and dropped actions must be
   reported rather than failing silently (`2026-12-24-no-silent-failures.md`). For Command-tab hand searches
   (`review_feedback_queue/command-tab-switch-raises-yolo-unwarned.md`), #6817 already removed the Command-tab exclusion
   from `escalation_since`, leaving explicit suppression only in `switch_agent` (`draft.rs`, line 947) and
   `crates/gui/farhelm-gui/src/launcher/view/search.rs` (lines 615–660), so fixing it deletes special-case code and
   unifies hand searches with templates. For direct launches
   (`review_feedback_queue/stacked-template-drops-choice-unsaid.md`), `templates::dispatch::on_the_page` drops
   `applied.escalation` and attaches `applied.notice` to a hidden launcher that closes on launch, hiding both
   Approve-to-Guarded downgrades (which bypass the host's YOLO confirmation) and dropped effort. All three members also
   noticed that direct-launch reporting depends directly on fixing the batch comparison in Q5, so fixing Q4 and Q5
   together avoids duplicated work.
3. **Fixing the open-form batch-internal notice/escalation regression while leaving whole-draft Undo in its existing
   review-queue item (Q5):** On item 1, commit `1b949d508` (#6817) replaced per-step notices from
   `templates::apply::replay` with `template_batch_notice(&before, draft, ...)` (`draft.rs`, line 1854) and
   `escalation_since(&before)` (`draft.rs`, line 1171), both comparing only against the pre-batch `before` draft. On a
   fresh New form (`harness: None, permissions_explicit: false`, where `escalation_since` treats `from` as `None`) or a
   form already at default effort or Guarded, applying a two-template sequence where template 1 sets Approve and Max
   effort and template 2 switches to an incompatible agent or model produces `notice: None` and no red banner —
   regressing open-form notices that worked before #6817, breaking incomplete quick launches (`new_prefill`), and
   preventing Q4's direct-launch fix from working until explicit choices made within the sequence are tracked too (while
   still respecting deliberate replacements and resets). On item 2, `undo_escalation`
   (`crates/gui/farhelm-gui/src/launcher/view/escalation.rs`, line 158) intentionally restores the whole pre-action
   draft per `R-2456G` (`CONTRACT/launch-agent-options.md`, tested by
   `an_escalating_switch_shows_the_banner_and_undo_restores_the_draft`) and is already queued in
   `review_feedback_queue/permission-undo-discards-later-typing.md`. Adding a second-stage confirmation inside an
   8-second auto-expiring banner (while distinguishing user edits from async folder-default or preview updates and
   managing timers, focus, and screen-reader announcements) adds substantial transient-state complexity, and the
   existing queue entry also suggests selectively restoring only what the switch changed instead of prompting. The other
   landed changes in #6811, #6814, #6817, and #6826 match the settled planning choices, and the agents docs page
   omission waits for a dedicated docs refresh (`website/AGENTS.md`).

## Where the members differed

- On **Q3**, the council converged from **2–1** in round 1 to **3–0 confident** in round 2. In round 1, Member A picked
  Option A (`confident`), viewing the scenario as practically invisible and an unnecessary `-2` as harmless, while
  Members B and C picked Option B (`confident`; both A and B also noted the identical omission on `place_on` when
  switching through a new container or sandbox and back). In round 2, Member A moved to Option B (`confident`,
  `Limits: necessary`), agreeing that leaving a two-line inconsistency means living with a broken written rule
  (`R-ZN25R`/`R-SAH4H`) or adding an exception nobody wants, and that templates should match hand edits — provided the
  fix stays at that minimal size.
- On **Q4**, all three members agreed **unanimously and confidently** on Option B from round 1 with no debate needed
  (each independently spotting that #6817's before-vs-after comparison also broke the open-form notice). They differed
  only on a small implementation detail left to the follow-up: Member B favored opening New whenever a direct template
  sequence drops any explicitly requested setting, while Members A and C noted that for non-safety settings such as
  effort, either opening New or launching with a visible notice is reasonable so long as riskier approvals always stop
  in New.
- On **Q5**, the chair **corrected the council script's "agreed, all confident" readout to `tentative`** (which also
  makes this record's overall outcome `tentative`). Because the script compares option letters only, it read three
  `Option: B` answers as unanimous agreement even though the members disagreed on what to include. In round 1, Members A
  and C independently raised **Item 1** (the `#6817` regression where `template_batch_notice` and `escalation_since`
  ignore choices introduced by earlier templates in the same batch), whereas Member B raised **Item 2** (whole-draft
  Undo on the red warning banner discarding text typed after the banner appeared, having discussed Item 1 under Q4).
  After the chair verified both findings in `draft.rs` and `escalation.rs` for round 2, all three endorsed **Item 1**,
  but split **2–1 on Item 2**: Members A and C (`confident`, `Limits: small`) endorsed **Item 1 only**, leaving Item 2
  in its existing review-queue entry (`permission-undo-discards-later-typing.md`) because whole-draft Undo is deliberate
  pre-existing behavior (`R-2456G`), the 8-second banner window is brief, and selective revert may be cleaner than
  adding a confirmation step inside a transient banner; Member B (`confident`, `Limits: small`) retained **both Items 1
  and 2**, giving the strongest counter-argument that extending the red warning banner to template resets widens the
  exposure to silently erasing freshly typed prompts (whose text-field undo history is also cleared on restore) without
  the user's consent.

## Members' answers

### Q3: A, first answer

#### As the user

I apply several templates at once. One moves to another host and a later one moves back. In that same instant, a folder
called `docs` disappears from the host. My session is named `docs-2` although `docs` had just become free. I would never
know, and I wouldn't care if I did. I can't describe a realistic situation where this matters.

#### Decision

Leave it as it is. In this case Farhelm may use a numbered name when the plain one became free a moment earlier.

#### Why

The answer being reused was true when the host gave it, a moment earlier, and it is about the same host, repository and
name. If the form had already moved on to a numbered name, going back to the plain name triggers a new check anyway. So
the worst case is one unnecessary number.

The fix is probably one line, since other edits already mark earlier checks as outdated. But it would need a test and a
review, and no user would benefit.

The written rule says a host change drops a pending check. Here the form ends on the host it started with, so I read
this as harmless rather than as a broken promise.

#### What the user would still run into

- A session name with a number it didn't strictly need. Nothing fundamental requires this, and the one-line fix would
  remove it. A typical user would never run into it.

#### Doubts

Switching to a new container or sandbox and back resets the name in the same way, also without marking the check as
outdated. If anyone fixes this later, both cases belong together.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I apply several templates together, and they end on the host I started with. My session might be called `docs-2` when
`docs` had just become free. I would almost certainly never notice. If I did, I'd shrug.

#### Decision

Fix it in a tiny follow-up. Any real change of host starts a fresh folder check, even if a later template changes it
back. The same goes for switching to a new container or sandbox and back.

#### Why

No user needs this, so it is worth doing only because it is about as simple as a fix can be. Other edits already mark an
earlier check as outdated when they restart the numbering. Changing the host restarts the numbering but skips that step.

If I make the same two host changes by hand, the form normally redraws in between and asks again. The rules say
templates should behave like hand edits, and here they don't.

Leaving it for good has its own cost. The code would keep contradicting a written rule, so reviews would keep finding
it, or someone would have to write an exception for a case nobody wants.

It should stay at that size: the missing step in both places and a test. If it grows beyond that, drop it.

#### What the user would still run into

- A folder can be taken or freed just after any check. This is fundamental, because other programs use the same disk.
  Farhelm already handles a lost race at launch.

#### Doubts

None.

#### What changed

I changed my mind. I had weighed only the benefit to the user, which is still close to nothing. B and C are right that
leaving it means living with a broken rule or writing an exception, and either costs more than the missing step. I also
hadn't given enough weight to the difference from the same edits made by hand.

Option: B Confidence: confident Limits: necessary

### Q3: B, first answer

#### As the user

I apply a few templates together to prepare a checkout. The last one puts me back on my original host. I would expect
the suggested folder to be available there. I probably wouldn't notice an unnecessary `-2` unless I'd just freed the
original name or was deliberately trying to reuse it.

#### Decision

Start a fresh folder check whenever the chosen host actually changes, even if a later template immediately changes it
back. Keep the existing number when I simply reapply the same base on the same host and repository.

#### Why

This is an unusually narrow way to get the wrong name, with modest consequences. I'd leave it alone if fixing it
required tracking intermediate forms or redesigning the check.

The launcher already has the mechanism it needs. Changing hosts resets the numbering sequence, but leaves the old check
eligible to answer for the new sequence. Advance the existing preview generation at the same time. Apply that rule
wherever changing the destination resets the sequence, including a detour through a new environment.

That makes the check and the numbering agree about when a search starts over. It also prevents an old completed refusal
from surviving an otherwise identical round trip. The existing tests for changing a name or folder and changing it back
provide a straightforward model.

#### What the user would still run into

Another process can take or free a folder after a fresh check. A preview cannot guarantee availability at creation time
without reserving the folder. Farhelm already handles a lost race at launch.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: B, final answer

#### As the user

I apply several templates together and end up back on my original host. Farhelm suggests `docs-2` even though `docs` has
just become available. I'd probably never notice unless I'd deliberately freed that folder.

#### Decision

Start a fresh checkout name check whenever the chosen host changes, including a switch away and back within one
sequence. Apply the same rule when switching into a new environment and back.

#### Why

The immediate consequence is minor. The stronger reason to fix it is that Farhelm already starts a new numbering search
when the host changes. An answer belonging to the previous search should have no further effect.

The existing preview generation handles precisely this situation for repository and name changes. Advance it alongside
the numbering reset on host and equivalent placement changes. A regression test can follow the existing tests for a
destination changed and restored before redraw.

There's no need for another request scheduler, additional retained state or an exception to the written checkout rules.

#### What the user would still run into

A folder can become occupied or free immediately after any fresh check. The host's filesystem can change independently
of Farhelm, and a preview cannot predict that. Launch already handles a lost race.

#### Doubts

None.

#### What changed

A is persuasive about how little the unnecessary suffix matters. I would accept it if correcting it required appreciable
complexity. Here the correction keeps two parts of an existing operation consistent, and the same omission occurs on the
new-environment path. Leaving both exceptions buys very little.

Option: B Confidence: confident Limits: necessary

### Q3: C, first answer

#### As the user

I'm in New session with a managed checkout and an auto-numbered template name like `docs` on Host A. While a folder-name
check is still in flight over the network, I apply a multi-template sequence that switches to Host B and right back to
Host A in one batch, and in that same split second `docs` happens to become free on Host A. Reusing the in-flight check
lets the old "taken" answer arrive and jump to `docs-2` even though `docs` is now free. In practice I'd almost never hit
that combination, and getting `docs-2` is harmless.

#### Decision

Fix the underlying cause in a follow-up so changing hosts in the launcher draft marks earlier folder-name checks as
stale, matching the rule that any host change invalidates a pending check.

#### Why

Normally a rare scenario with tiny consequences wouldn't justify work, unless the fix is extremely simple. Here it is
literally one line plus a test: `LaunchDraft::choose_host` already resets
`checkout.naming = CheckoutNameSequence::default()` when the host changes, and simply omits the
`self.preview_generation += 1` that `choose_repository` and `set_name` already do right beside their resets. Leaving
that one-line omission leaves the code contradicting its own written rules (`R-ZN25R` and `R-SAH4H`), and filing it in
the review queue (C) or carving an exception into the spec (A) costs more effort than just adding the line.

#### What the user would still run into

A directory on a live host can still become taken or free right after any folder-name check finishes. That is
fundamental because the host's filesystem is live outside the launcher.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q3: C, final answer

#### As the user

I'm in New session with a managed checkout and an auto-numbered template name like `docs`. I apply a multi-template
sequence that switches to another host (or a new environment) and right back to my original host in one batch while a
folder-name check is in flight, and `docs` happens to become free in that instant. Reusing the old check lets a stale
"taken" reply jump me to `docs-2` instead of `docs`. In practice I'd almost never notice, and `docs-2` is harmless.

#### Decision

Fix the underlying cause in a tiny follow-up so changing hosts—or switching to a new environment and back—marks earlier
folder-name checks as stale whenever the checkout naming sequence resets.

#### Why

A's best argument is that the scenario is extremely rare, the worst case is an unnecessary `-2`, and even a tiny fix has
review overhead. Normally that would win, except here the fix is genuinely trivial—two lines incrementing
`self.preview_generation` right beside the existing `checkout.naming = CheckoutNameSequence::default()` resets in
`LaunchDraft::choose_host` (`draft.rs:1283`) and `LaunchDraft::place_on` (`draft.rs:1693`)—and can ride in the launcher
follow-up already needed for Q4/Q5. Doing so keeps every naming-sequence reset consistent (`choose_repository`,
`set_name`, `choose_host`, `place_on`) and keeps the code truthful to `R-ZN25R` and `R-SAH4H` rather than maintaining a
known spec mismatch.

#### What the user would still run into

A directory on a live host can still become taken or free right after any folder-name check finishes (necessary: the
host filesystem is live outside the launcher).

#### Doubts

None.

#### What changed

Held Option B (`confident`, `Limits: necessary`). Incorporated A and B's observation that `LaunchDraft::place_on`
(detouring through a new container/sandbox environment and back) resets `checkout.naming` in the exact same way and
should advance `preview_generation` alongside `choose_host`.

Option: B Confidence: confident Limits: necessary

### Q4: A, first answer

#### As the user

I chose Guarded, glanced at the Command tab, then searched for another agent. The form now says YOLO, with only a plain
line explaining it. Anywhere else I would get the red warning with Undo.

Or I queue two templates, one with maximum effort and one that picks a model. The session starts with default effort and
nobody tells me. I'd care most if I had asked to approve actions and the agent started with looser rules.

#### Decision

Fix both now.

- A search from the Command tab shows the same red warning with Undo as everywhere else.
- When a template sequence can't keep something an earlier template set, Farhelm says so, in the open form and on a
  direct launch.
- If the approvals would be looser than a queued template asked for, a direct launch opens the form instead of starting.
  If only the model or effort was dropped, or approvals became stricter, it starts and a notice says what changed.

#### Why

The maintainer asked for any automatic move to riskier approvals to be very hard to miss. Templates applied from the
Command tab now follow that, so search is the odd one out. That fix mostly removes an exception.

The brief is out of date on the second gap. Since this plan landed, the open form is silent too. The notice now compares
the form before the whole sequence with the form after it, so a choice made and lost within the sequence never counts.
Showing the existing notice after a direct launch would therefore show nothing. The fix must compare the result with
what the templates asked for.

#### What the user would still run into

- After a dropped effort, the session has already started when I read the notice. Always opening the form would avoid
  that, but would slow down people who combine such templates on purpose.

#### Doubts

I read this in the code and didn't run it. Where to draw the line between opening the form and showing a notice is a
judgment call.

Option: B Confidence: confident Limits: small

### Q4: B, first answer

#### As the user

I choose Guarded, look at Command, then find another agent through search. I expect Farhelm to tell me prominently if
that agent will run without asking.

Likewise, if I combine a template that asks for approval with one that chooses an agent, I expect to learn that my
approval choice was dropped before the agent starts. A message after startup could arrive too late.

#### Decision

Fix both now. Give hand searches from Command the same red warning and Undo as template switches. When a direct sequence
drops an explicitly requested setting through incompatibility, open New with the resulting choices and explanation
before launching.

#### Why

The host's optional YOLO question cannot cover every reduction in protection. The maintainer has already asked for
automatic increases in risk to be hard to miss.

There's a further problem with the proposed direct-launch fix. The new notice compares the draft before the entire
sequence with the final draft. Starting from an empty New form, an effort chosen by the first template and cleared by
the second can therefore produce no notice at all. The same applies to a permission chosen and lost within the sequence.

Track the last explicit choice for each field through the sequence. Explain unintended losses in both launch paths,
while respecting deliberate replacements and resets. Use the existing New fallback for incompatible quick launches.

#### What the user would still run into

An incompatible shortcut requires an extra Launch press. Automatically proceeding would save that press at the cost of
acting before the user can assess the fallback. Compatible shortcuts remain immediate.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q4: C, first answer

#### As the user

First, I pick Guarded approvals on the Agent tab, glance at the Command tab, then search for an agent that only supports
YOLO. Farhelm jumps back to the Agent tab with YOLO selected and shows only a quiet line below the buttons—no red
warning banner and no Undo—even though I had Guarded chosen and applying a template from the Command tab shows the red
banner. Second, I launch a template sequence directly where an earlier template asks for Max effort or Approve and a
later template picks an incompatible model or agent. The session starts quietly at default effort or Guarded (or YOLO if
the host doesn't ask) with no word that my earlier template's setting was dropped.

#### Decision

Pull both items out of the review queue into follow-up work now. Compare hand searches from the Command tab against the
kept Agent-tab permission so they show the red warning banner with Undo just like templates do. On a direct template
launch, refuse to auto-launch silently when approvals become riskier (open New with the red banner instead), and report
any dropped model, effort, or permission choice instead of hiding it.

#### Why

Both items weaken safety or drop user intent silently, cutting against the maintainer's rulings that permission
escalations must be hard to miss and that dropped actions must not fail silently. For item 1, #6817 already moved the
Command-tab exclusion out of `escalation_since` into `switch_agent` and `search.rs`; fixing it actually deletes
special-case suppression code and unifies hand switches with templates. For item 2, `templates::dispatch::on_the_page`
drops `applied.escalation` completely and attaches `applied.notice` to a hidden launcher that closes on launch—leaving
Approve-to-Guarded downgrades (which bypass the YOLO prompt) and dropped effort completely silent. Both also intersect
the batch-notice gap in Q5, so fixing them together fixes the pattern once.

#### What the user would still run into

- On a direct launch where a non-safety choice like effort is dropped, if Farhelm launches and posts a notice rather
  than opening New, the session has already started at the fallback effort; conversely, opening New adds a click for
  someone who intentionally overrides an effort template. Either tradeoff is small once the user is told and approval
  weakenings always stop in New.

#### Doubts

Whether a dropped non-safety setting (like effort) on a direct launch should open New or launch with a visible window
notice is a mild UX judgment call, though either is far better than silence.

Option: B Confidence: confident Limits: small

### Q5: A, first answer

#### As the user

In New session I apply two templates as one sequence. The first sets maximum effort, the second picks a model that
doesn't support it. The effort goes back to default and the form says nothing. If I apply the same two templates one at
a time, it tells me the effort was cleared. I couldn't guess why.

It matters more with approvals. The first template says Guarded, the second switches to an agent that only runs in YOLO.
Starting from an empty form, YOLO is selected with no red warning and no line explaining it.

#### Decision

Fix one more thing: when templates are applied together in the open form, Farhelm should say when a later one drops what
an earlier one set. If approvals became riskier that way, it should show the red warning. The other changes need nothing
more.

#### Why

The new notice compares only the form before and after the whole sequence. That correctly removed false messages about
steps in between, but it also removed true ones about choices a template had made. Before this change, the plain line
did appear for these sequences.

The red warning has the same blind spot, though that part is older. It compares with the form before the sequence, and
an empty form has nothing to compare with.

Farhelm already tracks the last approvals level a sequence asked for. It would need to do the same for model and effort,
then compare those with the result. This is the same cause as the second half of Q4, so one follow-up should fix both.
The queue entry for that half needs updating, because it still says the open form shows the message.

#### What the user would still run into

None from this decision. Until it is fixed, the form still shows the real settings, and a host that asks before YOLO
still asks.

#### Doubts

The maintainer's request was worded as a comparison of the form before and after, which literally produces this result.
I don't think silence was intended, since the brief also assumes the message still appears. I traced this in the code
and existing tests, but didn't run it.

Option: B Confidence: confident Limits: none

### Q5: A, final answer

#### As the user

I apply two templates together in New session. The first asks for Approve and maximum effort. The second switches to an
agent that supports neither. The form now shows looser approvals and default effort, and says nothing. Applied one at a
time, the same templates would have warned me.

#### Decision

Item 1 only. When templates are applied together, Farhelm says what a later one dropped from an earlier one, and shows
the red warning if approvals became riskier than a template asked for.

Item 2, Undo discarding later typing, stays in the review queue.

#### Why

Item 1 belongs here because this change removed a message that used to appear. It also has to be fixed together with the
direct launch half of Q4, which would otherwise have nothing to report.

Item 2 is real, but it is older than this change and already queued as `permission-undo-discards-later-typing.md`. That
entry also suggests a better fix than B's extra question: Undo restores what the switch changed and keeps what I typed
afterwards. A question would interrupt me at the moment I'm trying to get back to safer approvals. Choosing between
those is a separate decision, now that Undo can also cover several templates at once.

#### What the user would still run into

- Until item 2 is triaged, Undo on the red warning also removes anything typed since. Nothing fundamental requires this.
  The warning lasts about eight seconds unless I hover over it or focus its buttons, so usually only a few words are
  lost. The queue's rules, set by the maintainer, treat unsaved form input as something the user can quickly recreate.

#### Doubts

The new template warnings make Undo appear more often, which is a fair reason to triage item 2 soon. I read item 1 in
the code and didn't run it.

#### What changed

C reached item 1 independently, and the chair confirmed it. B's Undo finding was new to me and is correct, but the queue
already has it, so it needs no second follow-up from here.

Option: B Confidence: confident Limits: small

### Q5: B, first answer

#### As the user

I apply a template that switches me to an agent with less restrictive approvals. I start entering the initial prompt,
notice the red warning, and press Undo. I'd expect to get back to my safer setup. I wouldn't expect the words I just
typed to disappear with it.

The same surprise is possible if I change the session name or folder before pressing Undo.

#### Decision

Keep immediate Undo for an untouched form. If restoring the earlier setup would discard subsequent user edits, tell me
which edits would be lost and let me keep editing or restore the earlier setup.

#### Why

Undo deliberately restores the entire draft from before the switch or template batch. The existing test even checks that
a name entered afterward disappears. Replacing the text in a changed field also clears its ordinary undo history. The
new template reset warnings extend the circumstances in which this can happen.

Restoring a whole draft makes sense because the agent, permissions, model and destination may depend on one another.
Trying to merge arbitrary later edits into that draft could produce another unexpected combination. A warning only when
subsequent edits would actually be discarded preserves the simple and reliable restoration behavior.

The other changes look consistent with the settled choices, including the literal character spelling and the saved host
and folder checks.

#### What the user would still run into

Restoring after further edits takes an extra decision. Preserving every compatible edit automatically would require
resolving interactions between the two setups. That seems disproportionate for edits made during the brief warning
period.

#### Doubts

The existing whole-draft behavior is deliberate. I think its broader use warrants reconsideration because Undo can
discard text the user created afterward.

Option: B Confidence: confident Limits: small

### Q5: B, final answer

#### As the user

I combine a template that asks for approval with one that selects another agent. The form ends up on YOLO without
warning. Applying the templates separately would have warned me.

Another time, I start typing an initial prompt after applying a template, notice the red warning and press Undo. My new
text disappears along with the template's changes.

#### Decision

Fix both items 1 and 2. Report choices lost within a template sequence and show the red warning when approvals become
riskier. Keep immediate Undo unless restoring the earlier setup would discard subsequent user edits, in which case
explain what would be lost and let me decide.

#### Why

The new notice compares the initial and final drafts. An initially empty form therefore conceals a choice introduced and
subsequently lost within the sequence. Track explicit choices made during the sequence too, respecting deliberate
replacements and resets. Share that work with the direct-launch fix in Q4.

The Undo issue is independent. Restoring the entire earlier draft makes sense because settings can depend on one
another. But the existing behavior also discards later edits, and replacing a text field's contents clears its undo
history. Someone intending to reverse a permission escalation hasn't necessarily consented to losing newer work.

#### What the user would still run into

Undo after additional edits sometimes needs another decision. Automatically preserving compatible edits would require
reconciling two drafts. That complexity seems disproportionate for edits made during the brief warning period.

#### Doubts

None.

#### What changed

A and C convinced me that item 1 deserves explicit inclusion here, even though I previously covered it under Q4. The
open form has its own regression. Neither answer gives a reason to accept the loss of subsequent edits, so I retain item
2 as well.

Option: B Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

I open a fresh New session form (or one at default effort) and apply a two-template sequence: the first template sets an
agent with Max effort and Approve permissions, and the second picks a model that doesn't support Max effort—or switches
to an agent that doesn't support Approve, falling back to Guarded or even YOLO. Farhelm drops my first template's effort
or switches its Approve to Guarded or YOLO completely silently, showing neither a changed-settings notice nor the red
warning banner, even right inside the open New form.

#### Decision

Fix a regression introduced by #6817 so that when applying a template sequence, choices introduced by earlier templates
in the batch—not only choices already in the form before the batch—count as choices a later template in the batch can
lose or weaken, triggering the changed-settings notice and (when approvals get riskier) the red warning banner.

#### Why

Before #6817, per-step notices in `templates::apply::replay` reported when a second template in a batch dropped an
earlier template's effort or permission inside New (in fact,
`review_feedback_queue/stacked-template-drops-choice-unsaid.md` explicitly relied on New still showing that notice). In
#6817, `template_batch_notice(&before, draft, ...)` and `escalation_since(&before)` compare only against the pre-batch
`before` draft. Any choice introduced by template 1 that wasn't already in `before` is invisible to
`before.choices_for(harness)` and `before.agent.permissions_chosen`, so a later template in the same batch dropping it
produces `notice: None`. Worse, on a fresh New form (`harness: None`, `permissions_explicit: false`, where
`escalation_since` treats `from` as `None` with danger 2) or on a form already on Guarded, stacking
`[T1(Goose + Approve), T2(Pi)]` or `[T1(Goose + Approve), T2(Codex)]` silently drops `Approve` to YOLO or Guarded with
neither a red banner nor a notice. This also breaks notices on incomplete quick launches from the page (which start from
`new_prefill`) and would prevent Q4's direct-launch fix from working unless fixed together.

#### What the user would still run into

None.

#### Doubts

None.

Option: B Confidence: confident Limits: none

### Q5: C, final answer

#### As the user

In the open New session form (especially a fresh one), I apply a two-template sequence where the first template sets Max
effort or Approve permissions and the second picks an incompatible model or switches to an agent that only supports
Guarded or YOLO. Farhelm drops my first template's effort or weakens its approvals completely silently—showing neither
the changed-settings notice nor the red warning banner—even though applying the same two templates one at a time
explains the drop.

#### Decision

Fix **item 1 only**: update template-batch notice and escalation handling so choices introduced by earlier templates in
the same batch (not only choices already in the form before the batch) count as choices a later template can drop or
weaken, restoring the changed-settings notice and red warning banner. Leave **item 2** (whole-draft Undo on the red
banner) as it is.

#### Why

Item 1 is a concrete regression introduced by #6817 (`template_batch_notice` at `draft.rs:1854` and `escalation_since`
at `draft.rs:1171` compare only against the pre-batch `before` draft): it broke open-form drop notices for stacked
templates, silently weakens approvals from fresh forms (`harness: None, permissions_explicit: false`), and shares the
exact root cause needed for Q4's direct-launch fix.

Item 2 is different: whole-draft Undo is deliberate, pre-existing behavior (`R-2456G`, tested by
`an_escalating_switch_shows_the_banner_and_undo_restores_the_draft`), not a regression here. Adding a second-stage
confirmation inside an 8-second auto-expiring banner—while distinguishing user edits from async folder-default or
checkout-preview updates and managing focus, timers, and announcements—adds real state complexity for a narrow window
where the user missed a sliding red banner, typed text within 8 seconds, and then clicked Undo instead of clicking the
desired permission button.

#### What the user would still run into

- Clicking Undo on the 8-second red banner after typing a name, folder, or initial prompt still reverts the whole draft
  and discards those post-banner edits (pre-existing behavior; avoidable by confirming or tracking post-banner edits,
  but narrow enough to be small given the brief window and explicit revert action).

#### Doubts

None on item 1. Item 2's prompt-loss case is real if someone types quickly after ignoring the sliding red banner, though
it belongs in ordinary triage against `R-2456G` rather than this plan's follow-up.

#### What changed

Held Option B (`confident`) and explicitly endorsed **item 1 only**, aligning with A's matching Q5 finding while
declining B's item 2 (confirming Undo after later edits) because it targets deliberate pre-existing behavior and adds
disproportionate transient-banner state complexity. Changed `Limits` from `none` to `small` to acknowledge the remaining
Undo edge case B identified.

Option: B Confidence: confident Limits: small
