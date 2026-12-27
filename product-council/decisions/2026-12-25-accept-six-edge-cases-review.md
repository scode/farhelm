# Follow-ups after recording four accepted destructive-action edge cases

- Outcome: tentative
- Reserved: no
- Asked by: landed-plan review of accept-six-edge-cases
- Commit: b24bb245b130766913121d280de04b8a33719322
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Of six rare destructive-action edge cases originally grouped together, two were fixed separately elsewhere and the other
four were recorded as accepted in Farhelm's internal behavior rules without changing any app behavior: a waiting Delete
running after another helm takes control of the same host; an approved agent Stop ending a newer run started while the
approval waited; Stop, Delete, or Replace closing a just-opened terminal tab not yet in the session list when other tabs
were already listed; and a Mac uninstall deleting files under a separate disk mounted inside Farhelm's own program
folder whose mount path contains characters (such as `" on "` or `" ("`) that make macOS's mount list ambiguous to
parse. Two follow-up questions came out of reviewing these changes:

1. **Agent Stop approval dialog does not show whether the target session is busy or how many terminal tabs will close:**
   When an AI agent asks Farhelm for permission to stop another session, the approval dialog always shows the same
   generic heading ("Stop a session's agent and close its terminal tabs") whether the target session is idle with no
   tabs or mid-task with three open terminal tabs. By contrast, clicking Stop yourself in the sidebar counts the open
   terminal tabs for you. The maintainer already accepted that an approved Stop can end a newer run started while the
   dialog waited, leaving open whether the dialog itself should display the target session's status and tab count.
   Should Farhelm leave the dialog as it is, leave the item in the backlog for later review, or plan a follow-up so the
   dialog shows the target session's live status and open terminal tab count?
2. **Anything else needed after these changes:** Beyond that question, does anything else in these changes need a fix,
   follow-up, or decision?

## As the user

1. An AI agent asks to stop another session that I think finished ten minutes ago. I might have started a new task there
   since, or left a build running in one of its terminal tabs. The approval dialog gives me the exact same warning
   whether there is nothing to interrupt or three busy terminal tabs. I want to see whether the session is currently
   working or idle and how many terminal tabs will close right inside the dialog — updating live while it waits —
   without having to hunt for the session in the sidebar, and if it tells me there are zero tabs, I do not want a newly
   opened tab closed silently.
2. Nothing changed in how Farhelm behaves from recording those four accepted cases. If I read the user guides closely —
   for example after turning on Skip session confirmations and selecting several ended sessions at once to replace them
   while some have open terminal tabs — a couple of sentences describe older or slightly oversimplified confirmation
   behavior. And I cannot picture mounting a separate disk with an unusual name inside Farhelm's own program folder in
   normal use.

## Decision

1. **Agent Stop approval dialog does not show whether the target session is busy or how many terminal tabs will close —
   confident:** Plan a follow-up so the agent Stop approval dialog shows the target session's live status (using the
   same states as the session list, such as working, idle, waiting, or ended) and its live count of open terminal tabs,
   updating both while the dialog waits, saying clearly when that information is unavailable or stale, and briefly
   pausing the answer buttons when those shown facts change. If the dialog showed zero open terminal tabs and a tab
   opened before the stop runs, refuse the stop and explain why (matching what clicking Stop yourself does). Keep the
   dialog's wording clear that clicking Allow stops whatever is running in that session and closes all its tabs, update
   Farhelm's internal behavior rule that currently relies on the dialog showing no status, and consider coordinating
   this work with the similar gap where an agent's Restart approval dialog also omits whether the target session is
   busy. Leaving the dialog unchanged was turned down because it hides the two facts that actually determine whether
   stopping a session will destroy running work; leaving it in the backlog for later review was turned down because the
   maintainer's rule that approvals show the full consequence of clicking Allow already settles the principle. Refusing
   every Stop whenever a new run or extra tab appears after the last update was also turned down because it would
   reverse the maintainer's decision that approving Stop grants session-wide consent.
   - _Limits:_ When a host is unreachable or the target session is not yet in the live list, the dialog can only report
     that its state is unknown or stale (necessary, because Farhelm cannot read live state from an unreachable host). In
     the brief sub-second window between the last live update and execution, the session can still start a new run or
     gain an extra terminal tab beyond the tabs already shown (avoidable by having the host refuse the stop if anything
     changed after the dialog updated, which would overturn the accepted session-wide consent rule; small, because live
     updates eliminate multi-minute staleness, the brief button pause catches last-moment flips, the zero-tab refusal
     prevents closing a surprise tab when none were shown, and an agent's conversation can usually be resumed).
2. **Anything else — tentative (recommendation):** Nothing else needs to happen beyond item 1. The four recorded cases
   accurately match the edge cases the maintainer already accepted without changing behavior. Outdated or oversimplified
   sentences in the user guides (such as how replacing several sessions at once behaves when confirmations are skipped)
   belong in a routine documentation update rather than a separate plan from this review, and the Mac uninstall
   nested-mount decision does not need to be reopened.
   - _Limits:_ Until the next documentation update, the user guides slightly oversimplify confirmation exceptions and
     still describe an older rule for replacing several sessions with open tabs at once (avoidable by updating the
     guides sooner; small, because routine documentation updates already cover guide corrections and the actual app
     behavior asks once for the whole batch rather than skipping sessions unexpectedly). The four previously accepted
     edge cases remain — most notably, a Mac uninstall can still delete files if a separate disk whose mount path makes
     macOS's mount list ambiguous to parse is mounted inside Farhelm's own program folder (avoidable by refusing an
     uninstall only when an ambiguous mount entry actually mentions Farhelm's program folder or something inside it,
     rather than blocking uninstalls over unrelated disks; one member still flags this as an avoidable file-loss limit
     that matters, while the other two treat it as already settled by the maintainer because an ordinary user would not
     create that mount setup). A waiting Delete can still finish after another helm takes control of the same host, and
     a terminal tab opened within about a second before Stop, Delete, or Replace (when other tabs were already listed)
     can still close before appearing in the list (avoidable with extra coordination; accepted by the maintainer).

## Why

1. Showing live target session status and open terminal tab count directly applies the maintainer's rule that approvals
   must show the real consequence of clicking Allow (`2026-12-24-questions-show-what-you-agree-to.md`,
   `2026-12-24-approvals-show-everything.md`). The desktop app already observes the live session store in
   `crates/gui/farhelm-gui/src/approvals/region.rs` and the approval identifies the target session precisely, so live
   updates (keeping the existing agent/shell/unidentified-program heading distinctions, using the session list's status
   vocabulary, and showing "unknown" or stale when unreachable) are straightforward. Adding a brief button pause (e.g.,
   700 ms) on state changes prevents clicking Allow on a last-moment flip, and passing `SessionStopRequest`'s existing
   `refuse_if_tabs_open` guard when the dialog showed zero tabs matches manual Stop and `R-7KJS4` without overturning
   session-wide consent for a newer run (`R-1K60C`). Updating `R-1K60C` is required because its current text states that
   the dialog shows no status, and the companion queue item `restart-card-omits-busy-state.md` has the same shape and
   can be planned together. Scheduling this now avoids bouncing a `high`-priority item
   (`review_feedback_queue/agent-stop-card-omits-running-work.md`) back through triage.
2. All four commits (`87125df7d`, `7e36d74d6`, `0caf14048`, `44da693b0`) faithfully record the maintainer's 2026-12-24
   rulings in `INTERNALS.md`, `CONTRACT/agent-cli-core.md`, `CONTRACT/destructive-consent.md`,
   `crates/farhelm-helm/src/provisioning/CONTRACT.md`, and their history logs, while leaving the two fixed-elsewhere
   findings in their respective plans. Website guides (`website/src/content/docs/docs/using/settings.md`,
   `session-list.mdx`, and host removal) are deliberately updated in dedicated docs refreshes rather than regular plans,
   and the bulk-Replace drift predates this spec-only plan. For the Mac uninstall nested-mount case, the original
   finding (`mac-uninstall-deletes-oddly-named-mount.md`) already proposed the narrower check (refusing an ambiguous
   mount line only when it names `~/.local/lib/farhelm` or a descendant), and the maintainer explicitly accepted leaving
   the code unchanged on 2026-12-24 (as well as earlier in `#3267`). Because mounting a disk with `" on "` or `" ("` in
   its path inside Farhelm's own program folder is not a realistic setup, no new fact justifies reopening it — though
   Member B retained `Limits: avoidable` on the record so the maintainer can see that file-loss limit flagged openly.

## Where the members differed

- **Q6:** All three members chose Option C from round 1, but differed on the residual race window between the last live
  update and execution: Member A called it `necessary`, Member C called it `small` (noting `refuse_if_tabs_open` as an
  optional zero-tab guard and a brief button pause on change), and Member B flagged it as `avoidable` (wondering whether
  showing live state meant revisiting `R-1K60C`'s session-wide consent). In round 2, all three converged confidently on
  Option C with `Limits: small`: A and B adopted the brief button pause and the zero-tab `refuse_if_tabs_open` guard,
  and all three agreed to keep session-wide consent clear in the wording while updating `R-1K60C`'s rationale rather
  than reopening the newer-run ruling. The best argument against keeping session-wide consent is B's round-1 concern
  that users seeing a live status and tab count might still treat the shown number as a strict ceiling.
- **Q7:** In round 1, Members A and C chose Option A (nothing else needed beyond Q6), while Member B chose Option B
  (unsure, `Limits: avoidable`), raising both user-guide drift (especially on Skip session confirmations and bulk
  Replace) and reopening the Mac uninstall nested-mount decision to consider the narrower folder-matching mount check.
  In round 2, B moved to Option A (confident) after verifying that docs refreshes already own the guide fixes and that
  the narrower mount check was already present in the finding the maintainer reviewed on 2026-12-24. However, B kept
  `Limits: avoidable` because the accepted Mac nested-mount risk can still lose files and is technically avoidable,
  which makes Q7 tentative overall rather than confident. The best argument for reopening is B's point that the narrower
  mount check is cheap and guards against file loss.

## Members' answers

### Q6: A, first answer

#### As the user

An agent asks to stop another session. I think that session finished an hour ago, so I press Allow. It was halfway
through a long task, and one of its tabs was running my development server. Both are gone. The dialog said it would stop
the agent and close its tabs, but it says that every time, even when there is nothing to lose.

#### Decision

Show whether the session is working or idle and how many terminal tabs will close, and keep both current while the
dialog waits. If Farhelm doesn't know, it says so.

#### Why

I didn't start this action, so I know less than when I press Stop myself. That makes these facts more important here.
The maintainer has already agreed that approvals show the whole action and what follows from it, so triage would mostly
repeat a settled question.

Farhelm already has both facts in its session list, so this should be modest work. They must stay current, because an
outdated "idle" is worse than nothing.

An approved Stop should still cover a newer run, as the maintainer accepted. The rule that says the dialog shows no
status needs updating. The agent Restart dialog has the same gap and its own queue item, so plan them together.

#### What the user would still run into

- The status can be unknown or old when a host is unreachable. This is necessary, because Farhelm can't ask it.
- Something can change in the instant before I press. This is necessary too.

#### Doubts

The brief's comparison is slightly generous. The app's own Stop counts tabs but doesn't say the agent is working, and it
asks nothing when there are no tabs. That is queued separately.

The cited "accept seven" decision isn't in this copy. I confirmed the maintainer's ruling in the triage archive instead.

Option: C Confidence: confident Limits: necessary

### Q6: A, final answer

#### As the user

An agent asks to stop a session I think is finished. I want to see "working, 3 terminal tabs" before I press Allow. If
it says there are no tabs, I expect that no tab of mine gets closed.

#### Decision

Show whether the session is working or idle and how many terminal tabs will close. Keep both current while the dialog
waits, pause the buttons briefly when they change, and say so when Farhelm doesn't know. If the dialog showed no tabs
and one has opened since, refuse the Stop and say why.

#### Why

These are the facts that decide my answer, and the app already receives them.

The refusal is what the app's own Stop already does, so both would behave alike. It also matches the ruling on
just-opened tabs, which accepts closing an uncounted tab only where other tabs were shown.

The rest is settled. The maintainer accepted that an approved Stop covers a newer run. The dialog will now show more
than when that was decided, which makes the ruling safer. Its written reason needs updating, because it says that no
status is shown. The agent Restart dialog has a similar gap and should be planned with this.

#### What the user would still run into

- The state can be unknown when a host is unreachable. This is necessary.
- The session can start working, or gain another tab beside those shown, in the instant before I press. Stricter checks
  on the host could refuse that. It's small, because the window is about a second, the buttons pause on a change, and
  the agent's conversation can usually be resumed.

#### Doubts

The app has to send along what the dialog showed, which adds some work beyond the display.

#### What changed

I added the refusal for a dialog that showed no tabs, from Member C's suggestion. Member B is right that the remaining
window isn't strictly necessary, so I now call it small. It isn't a reason to reopen the ruling.

Option: C Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

An agent asks to stop a helper session I thought had finished. I've been working elsewhere for ten minutes. I might have
started another task there, or left a build running in a terminal tab. The same warning appears whether there's nothing
left to interrupt or three tabs full of work.

I'd want to see the session's current status and tab count before pressing Allow, without having to find it in the
sidebar.

#### Decision

Show the latest known session status and open terminal tab count, updating them while the approval waits. Make clear
that Allow stops whatever is running in that session and closes all its tabs, including any opened meanwhile.

#### Why

The user is deciding whether the interruption is acceptable. Naming the session and describing Stop's general effect
leaves out the facts most likely to change that decision.

The heading already distinguishes an agent, a shell and an unidentified main program. Keep those distinctions. Use the
same status vocabulary as the session list, including Waiting and Exited, and say when the information is unavailable or
stale.

The app already receives session updates and the approval identifies the target precisely. A frozen copy of the facts
from when the request arrived would be particularly misleading after several minutes.

The written explanation accepting a newer run should change alongside the display. Its current rationale explicitly
relies on showing no status.

#### What the user would still run into

The session can change between the last update and execution. Preventing that would require checking the displayed state
again on the host and sometimes refusing an approved Stop. The maintainer accepted session-wide consent, but this
remaining risk can cost running work.

#### Doubts

I would revisit that consent decision if users reasonably read the new count as a ceiling on what can close.

Option: C Confidence: confident Limits: avoidable

### Q6: B, final answer

#### As the user

An agent asks to stop a session I thought had finished. While the question waits, I restart that session and give it
another task. When I return, I want the dialog to reflect the new work and any terminal tabs I opened.

If I still press Allow after seeing that, I expect the whole session to stop.

#### Decision

Show the latest status and open tab count, identify unavailable information, and briefly pause approval when those facts
change. Keep the existing meaning of Stop, making clear that it ends whatever is running in the session when it takes
effect.

#### Why

The important distinction is between describing current conditions and limiting permission to a particular run. The
dialog should do the former. The maintainer has explicitly accepted session-wide permission.

Live updates address the ordinary problem of an approval waiting for minutes. A brief pause handles a change arriving
just as the user answers. The existing rule's explanation needs updating because it currently relies on showing no
status.

I would also carry the existing no-open-tabs precondition when the dialog showed zero. That avoids closing a newly
appeared first tab without requiring a new consent model for every change in activity.

#### What the user would still run into

Status can be unavailable, and another run or additional tab can appear before execution. Eliminating the latter
possibility would require binding approval to the observed run and tabs, changing the accepted meaning of Stop. With
explicit session-wide wording and live updates, the remaining surprise is small. The scope of the action is deliberate.

#### Doubts

None.

#### What changed

C's proposed pause and the existing zero-tab safeguard address the two most plausible surprises. I no longer think the
residual timing window warrants reopening the newer-run decision.

Option: C Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

I have several sessions open and one agent asks permission to stop another session. The approval dialog tells me the
session's name and says "Stop a session's agent and close its terminal tabs"—the exact same heading whether the agent is
idle with zero tabs or mid-task with three open terminal tabs running builds or shells. Because the wording never
changes, I stop noticing the warning about tabs and can click Allow expecting a harmless cleanup, only to kill active
work and open terminals—even though clicking Stop myself in the sidebar explicitly counts those tabs for me.

#### Decision

Plan a follow-up so the agent Stop approval dialog displays the target session's live status (such as working, idle, or
ended) and live count of open terminal tabs, and briefly pauses the answer buttons if those facts change while the
dialog is open.

#### Why

This directly matches the maintainer's rule against false agreement: an approval dialog must show the real consequence
of clicking Allow. Today the dialog hides the two facts that actually decide whether stopping is safe or destructive,
while the desktop app already observes the live session list right inside
`crates/gui/farhelm-gui/src/approvals/region.rs` and can fall back to the helm's snapshot or "unknown" when a session is
not yet listed or its host is unreachable. Because this is a `high`-severity gap that also needs a small update to
`R-1K60C` (which currently records that the dialog shows no status), scheduling the follow-up now is better than
bouncing it back through triage.

#### What the user would still run into

- If the target host is disconnected or the session has not appeared in the live list yet, the dialog can only show
  "unknown" (necessary: the app does not have live state).
- Work started or a terminal tab opened in the brief moment after clicking Allow (or right before the live list updates)
  can still be stopped. Ending a newer run was already accepted in `R-1K60C`; guarding against a surprise tab when the
  dialog showed zero tabs is avoidable by sending `refuse_if_tabs_open` on Allow, and small if omitted since the dialog
  updates live and pauses on changes.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

An agent asks to stop another session. Right now the approval dialog shows the exact same generic heading whether the
session is idle with no tabs or mid-task with three open terminal tabs. I want to see the session's current status and
open terminal tab count right in the dialog—updating live while it waits—so I can decide whether stopping it will
interrupt active work without hunting for it in the sidebar.

#### Decision

Plan a follow-up so the agent Stop approval dialog shows the target session's live status and open terminal tab count
(updating while it waits, saying when unknown, and briefly pausing the answer buttons when those shown facts change),
while keeping the heading clear that Allow stops whatever is running in the session and closes all its tabs.

#### Why

The dialog must show the real stakes of clicking Allow; `crates/gui/farhelm-gui/src/approvals/region.rs` already
observes the live session store, so live updates are straightforward. The follow-up should also update `R-1K60C`'s
wording (which currently says the dialog shows no status) and can be coordinated with the companion Restart queue item
(`restart-card-omits-busy-state.md`).

On the remaining race after the last update: Member A calls it necessary, which overstates it (`SessionStopRequest`
already has `refuse_if_tabs_open` and `refuse_if_agent_running`, though no `refuse_if_working`). Member B calls it
`avoidable`, which overstates the risk: live updates eliminate multi-minute staleness, and a 700 ms button pause catches
last-moment flips. Only a sub-second transit window remains, where the maintainer already accepted session-wide Stop
consent (`R-1K60C`) and uncounted just-opened tabs (`R-7KJS4`).

#### What the user would still run into

- When a host is unreachable or the session is not yet in the live list, the dialog can only show "unknown" (necessary:
  Farhelm lacks live state).
- State changing in the sub-second transit window between the last live update and execution can still be stopped
  (avoidable for tabs/ended-agent via `SessionStopRequest` guards on Allow; small because live updates plus a button
  pause remove multi-minute staleness and the maintainer already accepted session-wide Stop consent).

#### Doubts

None.

#### What changed

Held Option C and `Limits: small`. Adopted Member B's wording suggestion to keep clear that Allow stops whatever runs in
the session and closes all tabs, and Member A's note to consider coordinating with `restart-card-omits-busy-state.md`.
Explained why the remaining sub-second race is `small` rather than `necessary` (A) or `avoidable` needing to reopen
`R-1K60C` (B).

Option: C Confidence: confident Limits: small

### Q7: A, first answer

#### As the user

Nothing changed for me. These are written explanations of four rare cases. The nearest one I could meet is opening a tab
and pressing Delete within about a second, which closes a tab I hadn't been able to type in yet.

#### Decision

Nothing more is needed beyond Q6.

#### Why

The four texts match what the maintainer accepted, and each gives its reason. No behavior changed.

The report also suggests three small corrections for the next docs refresh. I checked the main one. The guide says the
host refuses a request if more is running than the question showed, which isn't quite true when a second tab has only
just opened. That is a fair general description with a very rare exception, and the guides don't need to list every
exception. If someone is editing that page anyway, they can soften it.

The Mac case can delete files, so it deserves more than "it's rare". It needs a disk mounted inside Farhelm's own
program folder, with an unusual name. A reasonable user wouldn't do that, and refusing every unclear name had blocked
ordinary uninstalls.

#### What the user would still run into

The four accepted cases themselves. The Mac one can lose files, but only in a setup the maintainer has already
considered and accepted. This plan neither adds nor worsens any of them.

#### Doubts

I compared the texts with the plan and the recorded rulings, but didn't retrace the code behind all four cases.

Option: A Confidence: confident Limits: none

### Q7: A, final answer

#### As the user

Nothing changed for me. If I read the guide closely, a sentence or two about confirmations is slightly too simple. I
wouldn't mount a disk inside Farhelm's own program folder.

#### Decision

Nothing more is needed beyond Q6.

#### Why

**Guides:** they are corrected in dedicated refreshes, which read the rules and recent changes themselves. This plan
changed no behavior and made no sentence in them wrong. The next refresh can correct what Member B found without a
decision from us.

**Mac uninstall:** Member B's narrower check is sensible and would take only a few lines. The original finding already
proposed it, and the maintainer accepted the risk with that finding in the queue. No new fact has appeared since. The
case also needs someone to mount a disk inside a folder that belongs to Farhelm, under an unusual name. A reasonable
user wouldn't do that, and our principles say that bad consequences don't change this.

#### What the user would still run into

- Until the next refresh, the guides oversimplify when Farhelm still asks. Nothing fundamental requires that, but few
  users would be affected.
- The Mac case can lose files. I don't call that loss small. It is a risk the maintainer has already accepted, and this
  decision doesn't change it.

#### Doubts

The record doesn't show whether the maintainer was told about the narrower check when answering. If not, mentioning it
costs one sentence. I didn't check Member B's claim about replacing several sessions at once.

#### What changed

The decision stands. Member B's strongest point is that a cheap, narrower fix exists for a loss of files. I'd have
weighed that more heavily if an ordinary user could get into that situation. I now list the guides as a small limit
instead of none.

Option: A Confidence: confident Limits: small

### Q7: B, first answer

#### As the user

I turn on Skip session confirmations and read the guide to find out when Farhelm will still ask. I also want to know
what happens if I select several ended sessions and replace them while some have terminal tabs open.

The guide gives me the wrong expectation about both the extra question and which sessions will be included.

#### Decision

Correct the session, settings and host-removal guides in the next documentation refresh. I would also bring back one
narrow decision about protecting files on a mounted disk during Mac uninstall.

#### Why

The guides promise that the host refuses extra running work, although a question counting open tabs can cover more. They
also omit Replace from the exceptions to skipped confirmations. The session-list guide says a batch skips sessions with
open tabs unless confirmations are off. The current behavior asks once for the whole batch either way.

The four landed rule changes accurately record the decisions. I see no reason to reopen the takeover or tab timing
decisions.

For Mac uninstall, the original finding proposed a narrower alternative than blocking every ambiguous disk name. Refuse
an ambiguous mount listing when it specifically names the folder being removed or a descendant. The existing fixtures
demonstrate both those cases and unrelated disks that should remain harmless. That distinction deserves an explicit
decision given the potential loss of files.

#### What the user would still run into

A pending Delete can still complete after takeover without warning the new owner. A newly opened tab can still close
before appearing. Both are avoidable but require additional coordination. Until the Mac decision changes, an unusually
placed mounted disk can lose files.

#### Doubts

The maintainer has accepted the Mac risk twice. I couldn't establish whether the narrower alternative was considered
separately.

Option: B Confidence: unsure Limits: avoidable

### Q7: B, final answer

#### As the user

I enable Skip session confirmations and consult the guide before replacing several ended sessions. It tells me that
sessions with open tabs may be skipped. In practice, Farhelm asks about the whole batch. That's a useful protection, and
I'd like the guide to explain it correctly.

I can't picture mounting a separate disk inside Farhelm's private program folder in an ordinary installation.

#### Decision

Leave the four accepted behaviors settled. Carry the guide corrections into the ordinary documentation refresh. No
additional implementation plan or council decision is needed.

#### Why

The four landed changes accurately record decisions the maintainer already made.

The documentation issue is more concrete than an omitted rare exception. The session-list guide describes an older rule
for bulk replacement. The current rule asks once about the whole batch when a replacement would close tabs, even with
confirmations skipped. The settings and session guides should agree. The existing report already identifies the
documentation work, and the dedicated refresh is the appropriate place for it.

The narrower Mac mount check is technically plausible. But the original finding already described that alternative, and
the maintainer explicitly accepted the risk after an earlier decision to preserve ambiguous-name handling. I found no
new evidence about realistic installations that would justify reopening it.

#### What the user would still run into

The guides can misstate confirmation behavior until refreshed. Correcting them sooner would remove a minor
inconvenience.

The previously accepted cases remain, including the possibility of losing files on an unusually placed mounted disk.
That risk is real and avoidable, despite the decision to accept it.

#### Doubts

None about whether the landed plan requires further work.

#### What changed

I reconsidered whether either issue needs a new decision. The documentation has an established route, and the narrower
mount proposal was already present in the finding. Neither warrants reopening this plan.

Option: A Confidence: confident Limits: avoidable

### Q7: C, first answer

#### As the user

The four landed changes were purely recording the maintainer's earlier decisions to accept four rare edge cases without
changing app behavior. Nothing users see or rely on changed unexpectedly.

#### Decision

Nothing else needs to happen beyond the Stop approval dialog follow-up in Q6.

#### Why

All four commits (`87125df7d`, `7e36d74d6`, `0caf14048`, `44da693b0`) accurately document the verified code behavior and
the maintainer's 2026-12-24 rationale in `INTERNALS.md`, `CONTRACT/agent-cli-core.md`,
`CONTRACT/destructive-consent.md`, `crates/farhelm-helm/src/provisioning/CONTRACT.md`, and their history logs, while
leaving the two fixed-elsewhere findings (`ctrl-c-interrupts-next-queued-turn.md` and
`recalled-agent-clear-runs-farhelm-clear.md`) in their respective plans. The report's note about adding edge-case
caveats to user-facing docs guides later does not need a follow-up from this review: ordinary guides should describe
normal behavior plainly without enumerating rare corner-case exceptions.

#### What the user would still run into

None beyond the Stop dialog gap already covered in Q6 (which will update `R-1K60C` when implemented).

#### Doubts

None.

Option: A Confidence: confident Limits: none

### Q7: C, final answer

#### As the user

Nothing changed for me from `accept-six-edge-cases`; it only wrote down four rare edge cases the maintainer had already
accepted without altering any app behavior.

#### Decision

Nothing else needs to happen beyond the Stop approval dialog follow-up in Q6.

#### Why

All four commits faithfully record the maintainer's 2026-12-24 rulings in the specs and history. Neither of Member B's
two additions warrants reopening or adding work from this review:

1. **Docs guides:** Website docs are intentionally updated in dedicated docs refreshes, not regular plans. Softening
   "the host refuses extra running work" for a sub-second uncounted tab is unnecessary under the principle of describing
   the product plainly without every rare exception; any pre-existing drift about Replace and bulk Restart/Replace in
   `settings.md` and `session-list.mdx` was not introduced by this spec-only plan and belongs to the next docs refresh.
2. **Mac uninstall nested mount:** The finding itself (`mac-uninstall-deletes-oddly-named-mount.md`) already laid out
   the narrower folder-matching fix, and the maintainer explicitly rejected changing the code on 2026-12-24 (as well as
   earlier in #3267). Mounting a disk with `" on "` or `" ("` in its path inside `~/.local/lib/farhelm` is not a
   realistic setup a reasonable user creates, so there is no reason to reopen a settled decision.

#### What the user would still run into

None beyond Q6 (and the four already-accepted rare cases themselves).

#### Doubts

None.

#### What changed

Held Option A. Verified both of Member B's points against `website/src/content/docs/docs/using/` and
`TRIAGE_OUTCOMES_ARCHIVE.md`: the docs drift on Replace/bulk actions predates this plan and belongs to a regular docs
refresh, and the Mac uninstall case already had its narrower alternative in the finding when the maintainer explicitly
accepted no code change on 2026-12-24.

Option: A Confidence: confident Limits: none
