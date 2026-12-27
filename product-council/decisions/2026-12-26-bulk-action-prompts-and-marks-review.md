# Follow-ups after bulk confirmation wording, kept marks, lost-status Replace, and sandbox/container bulk Delete changes

- Outcome: tentative
- Reserved: yes, Q6 reverses the maintainer's 2026-12-20 ruling that admitted bulk failures clear their selection marks
  like successes
- Asked by: landed-plan review of bulk-action-prompts-and-marks
- Commit: 2a50e2cfb8e7f3490e3b764b537a19bf9a62632d
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Three bulk-action and confirmation updates were recently made:

- **Complete-sentence confirmation wording:** Every row in bulk **Delete**, **Stop**, **Restart/Replace**, and **Stop
  and suspend** confirmations now explains what happens to that session as a complete sentence ending in a period, with
  no dangling colons and no nested questions. The top bar's **Restart** prompt now states that the conversation resumes
  and terminal tabs stay open, and the interrupted session card's **Replace** prompt ends in a period while prompts
  followed by a quoted session title keep their colons.
- **Keeping marks on sessions skipped while waiting in bulk Restart/Replace:** When bulk **Restart/Replace** skips a
  session at its turn because it changed while waiting behind earlier rows, that session now keeps its selection mark so
  you can try it again, while the other sessions in the batch that finished clear their marks and any selection changes
  made during the batch still take precedence.
- **Asking before lost-status Replace and naming sandboxes/containers in bulk Delete:** **Replace** now asks before
  acting on a session whose status Farhelm has permanently lost even when **Skip session confirmations** is turned on —
  across the row menu, top bar, interrupted card, and once for bulk **Restart/Replace** when it would replace such a
  session (while **Restart** and sessions merely waiting for their first status stay unasked). When confirmations are
  turned on, bulk **Restart/Replace** already leaves lost-status replaces out of the batch and points you to each
  session's own **Replace** instead; when **Skip session confirmations** is turned on, bulk **Restart/Replace** can
  include them, so it now asks once before replacing them. The **Skip session confirmations** help text now names both
  deleting and replacing. Bulk **Delete** titles, confirm buttons, and button help now name sandboxes, containers, or
  both specifically (counting each whole destroyed host once, never claiming that shared or externally managed hosts
  will be destroyed outright when deleting only their sessions, wrapping cleanly in small windows, and updating live if
  a session drops out). Disabled bulk **Stop** and **Delete** help now names what is being deleted and distinguishes
  failed deletions with a prompt to open Hosts to retry.

Two follow-up questions came up afterward:

1. **Sessions whose bulk action fails, or that are busy or held back during a host change, still lose their selection
   marks when the batch finishes:** When you mark several sessions and run a bulk action such as **Stop**, **Delete**,
   **Restart/Replace**, or **Stop and suspend**, rows excluded up front by bulk **Stop** (such as sessions whose host
   needs **Stop and suspend** or cannot be verified, or whose sandbox or container is being deleted) and rows skipped
   while waiting in bulk **Restart/Replace** keep their selection marks. However, sessions whose action fails after
   starting — as well as sessions not started because they are busy, a host change is in flight, or a bulk **Delete** or
   **Restart/Replace** is held back by a sandbox or container deletion still running on that host — still lose their
   selection marks once the batch finishes (as long as you did not change your selection or open another bulk menu or
   confirmation dialog while the batch ran). If one host drops off the network and five of fifteen **Stop** requests
   fail, the marked-sessions bar disappears completely when the last reply arrives, looking like full success; each
   failure appears only on its own row — which may be scrolled out of view or inside a collapsed group — nothing says
   how many failed, and you have to find and re-mark those sessions by hand to try again. The maintainer previously
   confirmed on December 20, 2026 that sessions whose bulk action started and then failed (or were refused as busy or
   held back) clear their marks like successes while rows skipped beforehand stay marked, and left revisiting failed-row
   mark clearing set aside for later review. Should Farhelm leave this set aside for later review, leave the current
   rule in place for good, clear marks only for sessions whose action succeeded so failed and unstarted sessions stay
   marked, keep clearing marks while adding a summary notice of partial failures, or combine kept marks with a brief
   summary notice?
2. **Anything else needed after these three updates:** Beyond item 1, does anything else in the confirmation wording,
   keeping marks on sessions skipped while waiting, lost-status **Replace** prompt, sandbox/container bulk **Delete**
   naming, or disabled bulk **Stop** and **Delete** button help need a fix, follow-up, or decision?

## As the user

1. I mark fifteen sessions across three hosts and click **Stop** before stepping away. One host drops off the network,
   so five stops fail while ten succeed. Today, if I leave my selection alone while waiting (or scroll elsewhere), the
   marked bar vanishes completely when the last reply arrives, making it look like all fifteen stopped cleanly while
   five agents keep running — and if I do notice, my selection is gone so I have to hunt down and re-mark all five
   sessions by hand. Even if Farhelm kept those five sessions marked, if I switch the sidebar to another host filter
   while the slow batch runs, the marked bar only counts currently visible rows and disappears; and if I start selecting
   a different group of sessions, the bar shows only my new selection — either way hiding that five sessions from the
   earlier batch failed unless Farhelm also tells me.
2. I mark a session in a container whose deletion failed alongside a session in a sandbox that needs **Stop and
   suspend** (or on a host Farhelm cannot currently verify). **Stop** is greyed out, so I rest my pointer on it to see
   why. When I mark only the failed-deletion session, Farhelm tells me the deletion failed and to open Hosts to retry.
   As soon as I include the second session, the hover help falls back to a generic catch-all sentence that lists
   unrelated possibilities — even mentioning retired (already ended) sessions, which are already filtered out before
   checking why **Stop** is disabled — and drops the advice to open Hosts to retry.

## Decision

1. **Keep failed and unstarted sessions marked AND post a brief summary notice — confident (reserved for the maintainer
   because it reverses the December 20, 2026 ruling):** Plan a follow-up so a finished bulk batch clears selection marks
   only for sessions whose action succeeded — including deletions that were accepted and are still carrying on, and
   partial replacements that already created the replacement session (so retrying cannot accidentally create a
   duplicate) — while keeping failed, refused, busy, skipped, and host-change- or sandbox/container-deletion-held
   sessions marked (and, for **Stop and suspend** where sessions stopped but suspending their host failed, keeping the
   affected host's sessions marked so you can retry suspending the host) so the marked bar stays visible and ready to
   retry, while still preserving any newer selection changes (or an active selection after opening another bulk menu or
   confirmation while the batch ran). In addition, post a brief summary notice whenever a bulk batch finishes with
   failures, refusals, sessions that were not started (busy, held back by a host change or sandbox/container deletion,
   or skipped while waiting), or partial outcomes (such as a replacement that created the new session but could not
   remove the old one, or **Stop and suspend** where sessions stopped but suspending their host failed), so problems
   cannot go unseen when affected rows are hidden behind a filter, collapsed group, scroll position, or newer selection.
   Leaving this set aside, leaving marks cleared, or showing only a notice without keeping marks were turned down
   because wiping the failed subset makes partial failures look like full success and destroys the user's selection;
   keeping marks without a notice was turned down because the marked bar only counts currently visible rows
   (disappearing if you switch host filters) and reflects your new selection if you move on to mark other sessions while
   a slow batch finishes.
   - _Limits:_
     - If a host disconnects mid-request, whether the action actually ran on that host can remain genuinely unknown
       until it responds; Farhelm should report that uncertainty without encouraging blind duplicate destructive retries
       (necessary because Farhelm cannot know what happened on an unreachable host).
     - If you change your selection or open another bulk menu or confirmation while a batch is running, Farhelm leaves
       your active selection untouched — even if some sessions in it finished — rather than disrupting what you are
       currently acting on (necessary to protect newer user choices).
     - When a failure is permanent or you decide not to retry, failed sessions remain marked until you press Escape or
       click **Clear**, and the brief summary notice gives a count while individual per-session reasons stay on each
       row. Clearing automatically or listing every failed session inside the notice would avoid this, and it is small
       because clearing takes one keystroke and listing every session would clutter the notice.
2. **Combine only the applicable reasons in disabled bulk Stop hover help, and leave the rest of the three updates as is
   — tentative (two of three council members recommend this for the maintainer to confirm):** Recommend a small
   follow-up so disabled bulk **Stop** hover help (both on the marked bar and in the marked actions menu) combines only
   the exclusion reasons that actually apply to the marked sessions, keeping the "Open Hosts to retry" guidance whenever
   a failed sandbox or container deletion is part of a mixed selection instead of showing a generic catch-all sentence
   that drops the retry advice and mentions retired sessions. Disabled bulk **Delete** help has no equivalent
   mixed-reason fallback issue, and nothing else across the three recent updates needs follow-up beyond item 1. Keeping
   the single catch-all sentence was turned down by the two-member majority because Farhelm already knows which
   exclusion categories apply, and dropping the retry guidance whenever a failed deletion is marked alongside another
   unstoppable session makes a real problem harder to diagnose.
   - _Limits:_
     - _On disabled bulk Stop help:_ The tooltip summarizes the applicable categories rather than listing individual
       session names, so you still check the session rows or Hosts to see which session has which issue (avoidable by
       naming every session in the tooltip; small because enumerating sessions would clutter it).
     - _On leaving the rest of the three updates as is:_ A host whose details Farhelm cannot currently verify still
       cannot offer plain **Stop** until Farhelm knows what kind of host it is (necessary to avoid offering the wrong
       stop action for a host that requires **Stop and suspend**), and user-guide pages that still need updating for
       these changes — including an existing inaccurate note saying open terminal tabs exclude sessions from bulk
       **Restart/Replace** when confirmations are on, as well as the new confirmation exceptions — are left for the next
       routine documentation refresh (avoidable by editing documentation now; small because the app explains the
       behavior directly when you encounter it).

## Why

1. **Keeping uncompleted bulk rows marked and posting a failure summary notice (Q6):** Partial failures across hosts
   (for example, one host dropping off the network) are routine in multi-host work, and wiping the selection makes a
   partial failure look like full success — contradicting the maintainer's `2026-12-24-no-silent-failures.md` ruling —
   while forcing the user to hunt down and re-mark failed rows by hand. Keeping marks removes the arbitrary split in
   `CONTRACT/session-list.md` (`R-Q4DVY`) where waiting-skipped bulk Restart/Replace rows keep their marks while busy or
   host-change-blocked rows clear with the batch, and builds on `Batch::keep_mark` already in
   `crates/gui/farhelm-gui/src/session_list/bulk.rs`. Adding a brief summary notice via the existing `notices::post`
   pattern (already used by `report_skipped` in `bulk.rs`) closes the gap left by kept marks alone: because bulk actions
   run serially per host, users routinely switch filters, open Hosts, or start a new selection while a batch runs, which
   hides the marked bar's remaining count. Per-row outcome tracking must still clear marks for accepted deletions that
   are carrying on and for partial **Replace** failures where the replacement session was already created (preventing
   duplicate replacements on retry), and report partial **Stop and suspend** outcomes (sessions stopped, host suspend
   failed) clearly without ever retrying automatically. Because this reverses the December 20, 2026 ruling (`R-Q4DVY` in
   `spec-lore/HISTORY.md`, recorded without a stated rationale), it is reserved for the maintainer.
2. **Combining applicable reasons in disabled bulk Stop hover help (Q7):** Inspecting
   `crates/gui/farhelm-gui/src/session_list/bulk.rs` (`DrawnAction::unavailable`),
   `crates/gui/farhelm-gui/src/environment_ui.rs` (`MIXED_STOP_EXCLUSIONS`, line 479), and
   `crates/gui/farhelm-gui/src/session_list/bulk_tests.rs` (lines 3700–3712) confirms that when a selection mixes a
   failed sandbox/container deletion with an unresolved host or a host requiring Stop and suspend, disabled bulk
   **Stop** falls back to `MIXED_STOP_EXCLUSIONS`
   (`"Each marked session is retired, needs Stop and suspend, runs on a host Farhelm can't verify, or is in a sandbox or container that's being deleted or couldn't be deleted."`).
   That catch-all drops the `"Open Hosts to retry"` instruction that #6839 just added for failed deletions, and
   inaccurately mentions retired sessions even though retired rows are filtered out before `unavailable` runs. Because
   `unavailable` already classifies targets into the exact exclusion categories (`Deleting`, `RequiresSuspend`,
   `Unresolved`) and tracks whether any deletion failed, composing only the applicable sentences for both the marked bar
   and the marked menu is roughly twenty lines. Across the rest of commits #6827, #6831, and #6839 (including their
   integration with #6828 and #6841 and the landing `enforced_by` citation added to `R-RY01J`), no other issues were
   found; updating `website/src/content/docs/` (including stale open-tabs wording for bulk Replace) belongs to the
   dedicated docs refresh already mapped in `website/CONTRACT.md`.

## Where the members differed

- **Q6 (failed/refused bulk row marks and summary notice — chair correction to script readout):** The council script
  compares option letters only and reported "no majority" for round 2 because all three members selected `other`, which
  the script never treats as agreement without chair review. Reading the final answers shows all three members actually
  converged **3–0 confident** on the exact same combined design: clear marks only for succeeded rows (including accepted
  carrying-on deletions and partial Replaces that already created the replacement), keep failed, refused, busy,
  host-change-blocked, and skipped rows marked while preserving newer selections, **and** post a brief summary notice
  when a batch finishes with failures or refusals. In round 1, Members A and C picked Option C (confident, kept marks
  alone) while Member B picked `other` (confident, Option C plus a summary notice). In round 2, Member B's point that
  the marked bar counts only currently displayed rows — and vanishes when you switch filters or start a new selection
  while a batch finishes — convinced both Members A and C to adopt the summary notice as well, while Member A's
  guardrail to clear marks on partial Replaces that already created a replacement was adopted by Members B and C. The
  best caveat against the combined design (noted by A and C) is that this reverses the December 20, 2026 ruling without
  knowing its unrecorded rationale, and the maintainer might prefer kept marks alone if a notice feels noisy when failed
  rows are already on screen (or clearing marks with a notice if lingering marks feel sticky).
- **Q7 (anything else needed):** In round 1, Members A and C picked Option A (confident) while Member B picked Option B
  (confident), raising the verified `MIXED_STOP_EXCLUSIONS` omission in `environment_ui.rs`. After the chair verified
  that finding for round 2, Member C switched to Option B (confident) — also noting that `MIXED_STOP_EXCLUSIONS`
  mentions retired sessions even though retired rows are already filtered out — giving a 2–1 majority for Option B.
  Member A held Option A (confident), making the best argument against the majority: triggering the mixed text requires
  selecting a failed deletion together with another unstoppable session and zero stoppable sessions, the sidebar already
  shows "Delete failed" with a path to Hosts, the plan kept the general text intentionally, and joining up to three
  explanations risks a longer tooltip for a rare case.

## Members' answers

### Q6: A, first answer

#### As the user

I mark fifteen sessions and press Stop. One host has dropped off the network. The bar disappears and I move on,
believing all fifteen stopped. Five agents are still running, perhaps spending money or changing files. If I do find
out, I have to hunt for those five and mark them again. I'd be annoyed, and I'd stop trusting bulk actions.

#### Decision

When a bulk action finishes, only the sessions where it worked lose their marks. The rest stay marked, so the bar says
"5 marked" and I can try again.

#### Why

A partial failure mustn't look like success, and one host being unreachable is an ordinary event. The maintainer called
this a basic principle. Keeping the marks shows the count and saves the selection in one step. A separate notice (D)
would still leave me re-marking by hand.

It also removes a distinction nobody could guess, where some "not started" sessions stay marked and others don't.
Farhelm can already drop individual sessions from the clearing step, so this extends an existing mechanism.

Two details matter:

- A deletion that was accepted and is still running should clear.
- If Replace started the new session but couldn't remove the old one, the old one shouldn't stay marked, because
  retrying could create another copy.

#### What the user would still run into

- The reasons appear only on each row, so I may have to scroll or open a group. A summary would remove this. It's a mild
  inconvenience once the bar shows something is left.
- If I change my selection during the batch, all marks stay as I left them, finished sessions included. That protects my
  newer choice and could be refined later.

#### Doubts

This reverses what the maintainer confirmed on December 20. No reason was recorded, so there may be one I can't see.

Option: C Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

I mark fifteen sessions and press Stop. It takes a while, so I switch to another filter or start marking something else.
Five fail because their host dropped off the network. I want to be told, and I want those five ready to try again.

#### Decision

When a bulk action finishes, only sessions where it worked lose their marks. If any failed or weren't started, a brief
notice also says how many, for example "5 of 15 sessions weren't stopped". If I've changed my selection meanwhile, it's
left alone.

#### Why

Keeping the marks saves me from finding the five again, and it's the more important half. But the marks can't always
tell me about the failure. The bar counts only sessions displayed now, so it can vanish when I change the filter. If I
pressed Clear or marked something else, the failed ones aren't singled out at all. Bulk actions send one request at a
time per host, so moving on before the end is ordinary.

Farhelm already shows a notice counting sessions skipped because the list stopped showing them, so this extends a known
pattern. It should appear only when something went wrong.

A deletion that was accepted and is still running isn't a failure. If Replace started the new session but couldn't
remove the old one, the old one shouldn't stay marked, because retrying could create another copy.

#### What the user would still run into

- The notice gives a count, and the reasons stay on each row. Listing every session and reason would remove this, but
  the notice could get long. The marks or the red lines lead me there, so it's a mild inconvenience.
- If a host disconnects midway, the outcome may be unknown. This is necessary, because Farhelm can't know it.

#### Doubts

This reverses what the maintainer confirmed on December 20, with no reason recorded. If they want only one half, it
should be the marks.

#### What changed

B convinced me that marks alone can still leave a failure unnoticed when I've moved on. I had assumed I'd be watching
the bar. I'd still keep the notice to a count, not a list.

Option: other Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I stop fifteen sessions before leaving for the day. The marked bar disappears. I assume I’m done, although five agents
on another host are still running.

When I discover that, I want to know which five need attention and be able to try again without finding them
individually. If I’ve already started selecting a different group, I want that selection left alone.

#### Decision

Clear marks only for completed successes, preserving newer selection choices. Also give a brief summary of failures,
refusals and skips where I requested the action, with the affected sessions identifiable even when their rows are
hidden.

#### Why

C restores the work of selecting sessions. D tells me the result. Both matter because the marked count includes only
displayed selections, can include unrelated exclusions and may disappear entirely when I change filters. It cannot
reliably serve as a failure count.

I would reverse the December 20 decision on admitted failures. Whether Farhelm put a session in its queue before
discovering it was busy makes no meaningful difference to someone trying to stop it.

The additional complexity is real. Completion handling must distinguish success, refusal and operations still running. A
whole-container deletion can represent several sessions. Stop and suspend can successfully stop sessions while failing
to suspend their host. Report those outcomes separately and retain the selection needed to finish the work. Never retry
automatically.

#### What the user would still run into

A disconnected host may leave the outcome genuinely unknown. Say so, and avoid inviting a duplicate destructive request
while the earlier operation may still be running. A newer selection must remain the user’s choice.

#### Doubts

None.

Option: other Confidence: confident Limits: necessary

### Q6: B, final answer

#### As the user

I stop fifteen sessions across three hosts. While they finish, I switch the sidebar to another host to check something.
Five Stops fail on the host I just hid.

Keeping those five marked is useful when I return. Until then, the marked bar can disappear completely. I might finish
work for the day believing every agent stopped.

#### Decision

Keep failed, refused, busy and skipped sessions marked for retry, preserving newer selection choices. Give a brief
summary when work fails or is unexpectedly skipped, including when the affected rows are hidden.

#### Why

A remaining selection and a completion report answer different questions. The selection tells me what I can act on now.
The report tells me what happened to the batch I started.

The marked bar deliberately excludes hidden rows. A newer selection can also prevent the batch from clearing any marks,
making its count unrelated to the result. Farhelm already posts notices about targets that disappear from view before
confirmation.

This reverses the December 20 clearing rule. Track actual outcomes, including partial successes. An accepted deletion
still running and a Replace that already created its successor should leave the retry selection. Explain the unfinished
part separately. Likewise, distinguish successful Stops from a failed suspension.

#### What the user would still run into

A connection loss can leave the outcome unknown. Report that uncertainty without encouraging a duplicate request. A
newer selection remains untouched even when it contains completed sessions.

#### Doubts

None.

#### What changed

A persuaded me to distinguish partial successes explicitly. Both members’ argument for marks alone works while the
failed rows remain in the displayed selection. Filtering, opening Hosts or making another selection defeats that
assumption. Those are ordinary things to do while waiting, so the summary remains worthwhile.

Option: other Confidence: confident Limits: necessary

### Q6: C, first answer

#### As the user

I mark fifteen sessions across three hosts and click **Stop**. One host drops off the network, so five stops fail while
ten succeed. When the last reply comes back, the marked bar vanishes completely, making it look like all fifteen stopped
cleanly. Those five failures are only printed on their own rows—which may be scrolled out of view—and even when I notice
them telling me to try again, my selection is gone so I have to hunt down and re-mark all five sessions by hand.

#### Decision

Plan a follow-up so a finished bulk batch clears only the marks of sessions whose action succeeded (or whose deletion is
already carrying on), leaving failed, refused, busy, host-change-blocked, and skipped sessions marked so the marked bar
stays visible with the remaining count ready to retry—while still preserving any newer selection changes made while the
batch ran.

#### Why

Making a partial failure vanish like full success violates "don't fail silently", and wiping the exact failed subset
destroys the user's work. Option D's summary notice alone would still force users to hunt down and re-mark failed rows
by hand, and would preserve an inexplicable split where a waiting-skipped row keeps its mark while an adjacent busy or
host-change-blocked row loses its mark. Keeping marks on every uncompleted row gives one clear rule and is a small
change in `session_list/bulk.rs`, which already has `Batch::keep_mark`. This reverses the 2026-12-20 ruling recorded
without a stated rationale and aligns bulk actions with the later `no-silent-failures` decision.

#### What the user would still run into

- If a failure is permanent or you do not want to retry, the failed sessions stay marked until you press Escape or click
  **Clear**. This is a necessary tradeoff of keeping failed marks ready to retry, and costs one keystroke.
- If all remaining marked rows are scrolled out of view, the bar's remaining count ("5 marked") warns you that five
  sessions did not finish, though you still scroll to see each row's failure reason. Adding a summary notice would avoid
  scrolling to confirm why they remained marked, but because the persistent bar already prevents silent failure, this is
  small.

#### Doubts

The maintainer previously confirmed on 2026-12-20 that admitted failures clear marks like successes, so reversing that
rule needs their sign-off in case they prefer clearing marks automatically and using a summary notice instead (Option
D).

Option: C Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

I mark fifteen sessions across three hosts, click **Stop**, and either glance away, scroll elsewhere, or switch to
another host while the batch runs. One host drops off the network, so five stops fail. If all marks vanish, it looks
like full success and I lose my retry selection. Even if the five failed sessions keep their marks, switching hosts or
starting a new selection hides that remaining count, leaving me clueless that five agents are still running.

#### Decision

Clear marks only for sessions whose bulk action succeeded (including deletions that were accepted and are still carrying
on, and partial replacements that already created the new session), leaving failed, refused, busy, host-change-blocked,
and skipped sessions marked while preserving any newer selection changes. Also post a brief summary notice when a bulk
batch finishes with failures or refusals so they cannot go unseen behind a filter, scroll position, or newer selection.

#### Why

Keeping marks on uncompleted rows (Option C) prevents wiping the user's retry selection and removes the arbitrary split
between waiting-skipped rows and busy or host-change-blocked rows. Member B's addition of a brief summary notice closes
a real gap in Option C alone: in ordinary multi-host use, switching host filters or starting a new selection while a
batch runs hides the kept marks completely, reproducing silent failure. Reusing `notices::post` (already used by
`report_skipped` in `bulk.rs`) adds modest complexity once `Batch` already tracks per-row outcomes. Clearing marks on
carrying-on deletes and partial Replaces that already created a replacement (Member A's point) prevents accidental
duplicate actions on retry.

#### What the user would still run into

- If a host disconnects mid-request, whether the action actually ran can remain unknown until it answers; Farhelm cannot
  avoid that uncertainty and should not invite blind duplicate destructive retries.
- Newer selection changes made during a batch stay untouched so Farhelm never overwrites newer user choices (necessary).

#### Doubts

This reverses the December 20, 2026 ruling that admitted failures clear marks like successes, so it needs maintainer
sign-off; the maintainer could also prefer Option C alone if a notice feels noisy when failed rows are already visible.

#### What changed

Changed from Option C to `other` (C plus a brief summary notice on batch failures/refusals). Member B's point that the
marked bar disappears under a filter switch or newer selection showed that Option C alone still allows silent failures
in ordinary multi-host work. I also adopted Member A's guardrail to clear marks after partial Replace failures that
already created a new session.

Option: other Confidence: confident Limits: necessary

### Q7: A, first answer

#### As the user

I delete several sessions and the question tells me it will also remove two sandboxes and a container. I replace a
session whose status was lost, and Farhelm asks first because the agent may still be running, even though I turned
routine questions off. A greyed-out Delete tells me the earlier deletion failed and to open Hosts. Each of these tells
me what I need.

#### Decision

Nothing else needs to happen beyond keeping failed sessions marked, covered above.

#### Why

I read the report, the new wording, and the code that decides when to ask, counts what will be deleted and keeps marks.
The counts cover only machines that will certainly go, each once, and update if a session drops out. The extra question
is rare and justified, which is the condition the maintainer set for asking despite that setting.

With confirmations on, bulk Restart/Replace still leaves out sessions with a lost status and points to their own
Replace. The maintainer decided that, and each such row says what to do.

The landing edit only adds a test's name to a rule.

Three user guide pages are out of date about when Farhelm still asks. The next docs refresh reads the release notes and
written rules, so it should catch them. A short note would make that more certain, but it doesn't need a decision.

#### What the user would still run into

- Until that refresh, the guide is incomplete about these questions. Nothing fundamental requires the delay. The app
  itself explains them when they appear, so a typical user wouldn't be bothered.

#### Doubts

I ran nothing and judged the wording from the code, not on screen.

Option: A Confidence: confident Limits: small

### Q7: A, final answer

#### As the user

I mark a container that failed to delete and a running sandbox. Stop is greyed out, and its help lists several possible
reasons without saying which apply. That's vague. But Stop and suspend is the action the sandbox needs, and the sidebar
already shows "Delete failed" with a way to Hosts.

#### Decision

Nothing else needs to happen beyond keeping failed sessions marked, covered above.

#### Why

I checked B's finding and it's accurate. Mixed reasons get one general explanation without the advice to retry in Hosts.
But it takes a failed deletion marked together with a session that can't be stopped for another reason, and no ordinary
session that can be. One stoppable session enables the button, and pressing it then explains each excluded row.

The general text is true and does mention a failed deletion. Retrying that deletion is also a different job from
stopping sessions. Joining up to three explanations would make a long tooltip for little gain. The plan considered this
mix and kept the general text on purpose.

The user guide is wrong about open terminal tabs in bulk Replace, as B says. That belongs to the next docs refresh. A
short note would help make sure it's caught.

#### What the user would still run into

- With mixed reasons, Stop's help doesn't say which apply. Nothing fundamental requires this, and combining the reasons
  would remove it. A typical user would rarely meet it, and the sidebar names the failed deletion.
- The guide stays wrong until its refresh. The app asks the right questions, so few would be bothered.

#### Doubts

If the maintainer wants every greyed-out button to give its exact reasons, B's change is reasonable and modest.

#### What changed

I hadn't noticed the mixed case. It's real, but too rare and mild to change my answer.

Option: A Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

I mark a session whose container failed to delete and another whose host Farhelm can’t verify. Stop is disabled. Its
help lists several possible reasons, including retirement and needing Stop and suspend. It doesn’t tell me that a
deletion actually failed or where to retry it.

If I select just the first session, I get the useful explanation. Adding a second problem shouldn’t make the first one
harder to diagnose.

#### Decision

Have disabled bulk Stop explain the actual combination of reasons, retaining the failed-deletion advice alongside any
other applicable explanation. Keep the confirmation and waiting-skip changes, and record the outstanding corrections for
the next documentation refresh.

#### Why

The brief overstates how completely the new help distinguishes failed deletions. The plan explicitly retained a generic
explanation when a deletion mixes with an unresolved host or a requirement to suspend. The landed test for a failed
container deletion beside an unresolved host confirms that behavior.

Farhelm already collects the reasons and knows which deletions failed. It can combine a short explanation for each
applicable category without enumerating sessions. This should cover both the marked bar and its menu.

The documentation still incorrectly suggests that open tabs exclude sessions from bulk Replace with confirmations
enabled. That is worth correcting alongside the lost-status exceptions. The separate decision to withdraw obsolete
whole-environment deletion questions after reconnection is already recorded for execution.

#### What the user would still run into

A host whose details cannot be verified may remain unavailable for Stop until Farhelm can establish what kind of host it
is. That uncertainty genuinely limits which action Farhelm can safely offer.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### Q7: B, final answer

#### As the user

I select a session whose container failed to delete alongside a session whose host Farhelm can’t verify. Stop is
disabled. Its explanation lists four possible reasons and gives me no next step.

If I select the container session alone, Farhelm tells me that deletion failed and to open Hosts to retry. I would
expect that useful advice to survive adding another session.

#### Decision

Have disabled bulk Stop explain the reasons that actually apply to the selection, retaining the instruction to open
Hosts when deletion failed. Apply this to both the marked bar and the combined menu.

#### Why

The generic explanation is technically true but leaves me diagnosing a problem Farhelm has already identified. It even
mentions possibilities that need not apply to any selected session.

The plan deliberately retained `MIXED_STOP_EXCLUSIONS` when deletion coincides with an unresolved host or a requirement
to suspend. The landed test for a failed container deletion beside an unresolved host confirms the resulting omission. A
retired session alone does not trigger this problem because Stop excludes those rows before collecting reasons.

The existing calculation already knows each applicable reason and which deletions failed. Combining short explanations
by category should suffice.

The confirmation behavior and kept marks need no further decision here. The inaccurate advice about open tabs belongs in
the dedicated documentation refresh.

#### What the user would still run into

Farhelm cannot safely offer plain Stop for a host whose relevant details it cannot verify. It can explain that
uncertainty while still giving specific advice about the other hosts.

#### Doubts

None.

#### What changed

A and C correctly described the improved explanations when every exclusion concerns deletion. The mixed-reason case
takes a separate path and loses that improvement. The verified example is enough to justify a focused follow-up.

Option: B Confidence: confident Limits: necessary

### Q7: C, first answer

#### As the user

Every row in bulk **Delete**, **Stop**, **Restart/Replace**, and **Stop and suspend** confirmations reads as a complete
sentence with no dangling colons or nested questions, and the header **Restart** prompt tells me the conversation
resumes and terminal tabs stay open. Sessions skipped while waiting in bulk **Restart/Replace** keep their marks so I
can try again. **Replace** asks before acting on a session whose status was permanently lost even with confirmations
skipped, bulk **Delete** names the exact whole sandboxes and containers it will destroy, and greyed-out bulk buttons
distinguish a failed environment deletion from a running one and point me to Hosts to retry.

#### Decision

Nothing else needs to happen beyond the failed-row mark-clearing question already separated into Q6.

#### Why

Reviewing all three landed commits (#6827, #6831, #6839), their integration with #6828 and #6841, and the unreviewed
`enforced_by` citation added to `R-RY01J` in `CONTRACT/session-list.md` turns up no bugs or missing scope.
`BulkStatement` enforces complete statements across every bulk consequence arm; `Batch::keep_mark` cleanly preserves
waiting-skipped marks without clobbering newer selections; `replace::begin` and `DrawnStart::capture` share
`delete::always_asks` for permanently lost status while keeping provisional unknowns and Restart unasked; and
`ProviderCounts` in `environment_ui.rs` exhaustively dispatches per provider, deduplicates whole hosts, and
distinguishes running, failed, and mixed deletions. Keeping lost-status replaces excluded when confirmations are on
(`R-HEN3Y`) matches the maintainer's explicit planning decision, and `website/CONTRACT.md` already maps all three
affected docs pages to `destructive-consent` for the next docs refresh.

#### What the user would still run into

None beyond Q6 and the settled planning choice that, with confirmations on, bulk **Restart/Replace** continues leaving
out permanently lost-status Replace rows and pointing to each session's own **Replace**.

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q7: C, final answer

#### As the user

I mark a session in a container whose deletion failed alongside a session in a billed sandbox (or on a host Farhelm
can't verify). **Stop** is greyed out, so I hover it to see why. Instead of telling me that a container deletion failed
and to open Hosts to retry alongside the other reason, Farhelm shows a generic catch-all sentence mentioning retired
sessions and several possibilities that don't apply—and drops the instruction to open Hosts to retry.

#### Decision

Plan a small follow-up so disabled bulk **Stop** hover help (on the marked bar and in the marked menu) combines only the
exclusion reasons that actually apply to the marked sessions, keeping the "Open Hosts to retry" guidance whenever a
failed deletion is part of a mixed selection. Leave the rest of the landed changes as they are (beyond Q6).

#### Why

Checking `bulk.rs::DrawnAction::unavailable` and `environment_ui.rs::MIXED_STOP_EXCLUSIONS` confirms Member B's
finding—and reveals an extra inaccuracy: retired sessions are filtered out before `unavailable` runs, yet
`MIXED_STOP_EXCLUSIONS` still claims "Each marked session is retired, …" while dropping the failed-deletion retry
guidance that #6839 just added. Marking a failed-deletion container beside a billed sandbox requiring Stop and suspend
is realistic, and `unavailable` already classifies every target into the exact three exclusion categories (`Deleting`,
`RequiresSuspend`, `Unresolved`), so composing only the applicable sentences is roughly twenty lines. Website docs
updates (including the stale bulk-Replace open-tabs wording) belong to the dedicated docs refresh, which
`website/CONTRACT.md` already maps.

#### What the user would still run into

- The button tooltip summarizes the applicable categories rather than listing individual session names, so you still
  check the rows or Hosts to see which session has which issue. Listing every session name in a button tooltip would
  clutter it, so this is small.

#### Doubts

None.

#### What changed

Changed from Option A to Option B. Member B's verified check of `MIXED_STOP_EXCLUSIONS` showed that mixed disabled bulk
Stop help drops the new "Open Hosts to retry" guidance (and mentions retired sessions even though retired rows are
filtered out earlier), and fixing it inside `DrawnAction::unavailable` is tiny.

Option: B Confidence: confident Limits: small
