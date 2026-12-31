# Can a rename make a session look safer?

- Outcome: tentative
- Reserved: yes, work could end without confirmation and permission warnings could disappear
- Asked by: landed-plan review of rename-preserves-status-loss
- Commit: 6fdfdddedc30cc4c378befce52fc265bc1a0d82c
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

Should an old Idle reading or a safer permission reading in a Rename reply clear a newer warning? Should a newly
reported risk count immediately?

## As the user

I rename a session. Farhelm just lost track of its agent, but now I see Idle and a green shield. With routine
confirmations skipped I can delete a working session without being asked.

## Decision

Lost status (confident). Change — A late Rename can show Idle and drop the extra Delete or Replace question. Apply the
title, preserve existing status loss and request a fresh check immediately. Keep asking until it succeeds, even if the
agent really is idle.

Permission shield (confident). Change — A late Rename can turn the shield green. Preserve permission warnings and
refresh promptly as part of the same fix. Resolve the queued shield finding. A temporary warning can linger during the
check. Actual permissions stay unchanged.

New warnings (tentative). Change — Instead of accepting a Rename reply wholesale, also take newly reported status loss
or broader access immediately while waiting for a fresh check. Guard against carrying a previous run’s warning across
Restart.

## Why

A title change proves little about the agent. Updating the title and refreshing promptly avoids trying to put all
reports in order. A stale warning can mean one unnecessary question.

## Where the members differed

A joined B and C on protecting status. B persuaded the others to include the shield. Despite identical letters, C
ultimately opposed taking new warnings directly because an old reply can belong to a previous run.

## Members' answers

### Q5: A, first answer

#### As the user

I can hardly construct this. I rename a chat, and in the moment before the reply arrives, Farhelm permanently loses
track of its agent. Within about 30 seconds I delete it, with confirmations off. It goes without asking.

I turned questions off and asked for a delete. With that setting, Farhelm also deletes a session that is visibly working
without asking, unless it has open tabs or is in a sandbox. So I'd barely notice a difference.

#### Decision

Leave it as landed. Don't add questions for agents Farhelm reports as idle.

#### Why

This needs several unlikely things together: a rename in flight, permanent loss of status in that same instant,
confirmations off, and a delete before the next refresh. Temporary connection trouble doesn't count as permanent loss.

Option B would give people who turned questions off more of them, for agents that really are idle. The maintainer
accepts such exceptions only while they are rare and not annoying.

The maintainer also said the original fix was worthwhile because it was simple, and might not have been otherwise.

#### What the user would still run into

- For up to about 30 seconds after that coincidence, Delete or Replace may not ask. Nothing fundamental requires it. The
  clean fix is for a rename reply to update only the title, since that is all a rename changes. A typical user would
  never meet this case.

#### Doubts

A queued finding, `rename-stale-shield.md`, has the same cause: a late rename reply overwrites newer information. If
that gets fixed, updating only the title would close this gap too, without extra questions.

Option: A Confidence: confident Limits: small

### Q5: A, final answer

#### As the user

I rename a session and expect only its name to change. If Farhelm had lost track of the agent, I still want to be
warned. And if the rename is how Farhelm first learns that it has lost track, I'd want that warning too, not have it
ignored.

#### Decision

A rename updates the title and can add a lost-status warning, but never remove one. Farhelm then checks the status again
at once, and only that check can clear the warning.

#### Why

Taking new evidence of loss is right. Today, a rename reply that reports lost status is recorded. Updating only the
title would throw that away and make one case slightly worse than now.

The rule stays simple:

- Take the title.
- If the reply says the status is lost, record that.
- Ignore any other status in the reply.
- Always request a fresh listing.

I'd request the listing every time, not only when the reply disagrees as C suggests. Recording the title discards any
listing already on its way, so a replacement is needed anyway, and there is no comparison to get wrong.

Tabs don't need the same treatment. If one opened that the list hasn't shown, the host already refuses a Delete that
didn't account for it.

#### What the user would still run into

- One unneeded question is possible until the fresh check arrives, whether the outdated reading was Farhelm's or the
  reply's. This is necessary, because nothing says which is newer.
- If the check fails, the warning stays until the next one succeeds. This has the same cause and is the safe direction.

#### Doubts

If this grew into ordering replies generally, I'd stop at the title and the refresh.

#### What changed

I had argued for the title alone, relying on the refresh to bring any new risk. B is right that this could discard the
first report of a loss. Keeping it takes one small rule.

Option: B Confidence: confident Limits: necessary

### Q5: B, first answer

#### As the user

I'm tidying up sessions on a host that's having trouble reporting what its agents are doing. I rename one, see it return
to Idle, and delete it because I think it's safe to stop.

I've chosen to skip routine confirmations. I'd still want the warning if Farhelm actually lost track of that agent and
the Idle reading came from before the trouble started.

#### Decision

Keep asking before Delete or Replace until a fresh status check resolves the loss of status. Accept the new title
immediately and request that check promptly.

#### Why

A definite reading can be just as stale as a missing one. Rename samples the session before finishing its reply, and a
newer listing can reach the helm first. The ordinary fallback refresh is every 30 seconds, although other updates can
arrive sooner.

This is a narrow coincidence, but the existing exception to Skip session confirmations protects against exactly this
uncertainty. It should survive a rename.

The helm already has a way to update just the information a particular operation establishes in both kinds of session
list. Use that for Rename, retain any stronger warning the reply brings, and request a fresh listing. There's no need to
order every reply across the system or change how Restart establishes a new run.

#### What the user would still run into

A genuinely idle agent may require one unnecessary confirmation while the fresh check is outstanding. Avoiding that
safely would require reliable ordering information for the old and new observations. That seems excessive for this
timing window.

Ordinary reconnection after a supervisor restart keeps its existing behavior.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: B, final answer

#### As the user

I rename a session while its agent is having trouble. Farhelm might already know that it has lost track of the agent, or
it might learn that while saving the new name.

Either way, if I immediately choose Delete or Replace, I want the warning. I don't want an older Idle reading to make
the decision for me.

#### Decision

Keep existing evidence of lost status and accept newly reported status loss from Rename itself. Update the title
immediately and request a fresh status check to settle the session's actual condition.

#### Why

A late reply cannot establish that a known problem has cleared. It can nevertheless disclose a problem Farhelm hasn't
heard about yet.

Ignoring that disclosure until another check succeeds creates a window where Farhelm has received an explicit warning
but still permits an unconfirmed deletion. A failed refresh could prolong that window.

Use the existing facility for editing the recorded session. Preserve its current status and related information unless
the reply reports authoritative status loss. Request a refresh after recording the rename, since recording it can
invalidate a listing already underway.

This doesn't require ranking every possible agent status or changing ordinary supervisor restart behavior.

#### What the user would still run into

An outdated report of status loss could temporarily bring back a question for a genuinely idle agent. A successful fresh
check resolves that. Eliminating this possibility would require reliable ordering of the observations. The occasional
extra question is preferable.

#### Doubts

None.

#### What changed

A's title-only proposal is attractive for its simplicity, but an immediate refresh is a request, not a successful
observation. I wouldn't discard an explicit warning already received while waiting for another answer.

Option: B Confidence: confident Limits: small

### Q5: C, first answer

#### As the user

I have Skip session confirmations turned on. Farhelm has lost track of whether an agent is working, so Delete and
Replace still ask before ending it. If I renamed that session right before status was lost, a late rename reply carrying
an older "Idle" status should never erase the warning and let Delete or Replace stop a working agent without asking.
Renaming a session is just changing its title—it should never alter what Farhelm thinks the agent is doing.

#### Decision

Keep asking for confirmation until a fresh status check confirms the agent is idle, by having a rename update only the
session's title rather than overwriting its status, lost-status warning, or open tabs.

#### Why

The root cause is that `do_rename_session` calls `record_session` with the full, unordered `SessionInfo` returned by the
supervisor, even though rename only changes `title`. Because mutation replies and periodic listings are unordered, a
late rename reply carrying `Waiting` (Idle) can overwrite not only a cached `unknown_authoritative` mark, but also
`Running`, `has_background_work`, or newly opened `tabs`, leaving the cache wrong for up to 30 seconds
(`REFRESH_INTERVAL`) because non-unknown replies do not trigger an immediate refresh.

Fixing the cause is simpler than adding another merge special case: update only `title` via the existing `edit_session`
path when the row is already cached (falling back to `remember_session` only if absent), matching how Stop, tab
mutations, and live permission changes already avoid making cached safety evidence weaker (`R-86HKJ`). This is roughly
15–20 lines plus tests and a small `R-86HKJ` update, while keeping PR 7274's merge guard for provisional-unknown Restart
replies.

#### What the user would still run into

- If a session whose status was lost genuinely becomes idle right before you rename it, Delete and Replace keep asking
  until the next periodic refresh (up to about 30 seconds), just as if you had not renamed it. Triggering an immediate
  refresh when the rename reply's status differs from cached would avoid that wait; it is avoidable and small because it
  errs on the safe side.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q5: C, final answer

#### As the user

I have Skip session confirmations on, and Farhelm has lost track of whether an agent is working so Delete and Replace
still ask. When I rename that session (or an agent renames it), I expect only its title to change—never for a delayed
rename reply carrying an older "Idle" reading to clear the warning for 30 seconds and let Delete or Replace end active
work unasked. If the agent really did become idle, or if something new went wrong, I expect Farhelm to check promptly
rather than guessing from a rename reply.

#### Decision

Have a rename update only the session's title in Farhelm's cache and immediately request a fresh status check—without
merging status or new risk evidence from the rename reply itself—so lost status stays protected until a fresh check
settles it.

#### Why

`do_rename_session` currently passes the entire unordered `SessionInfo` to `record_session`, so a late definite
`Waiting` reply overwrites `unknown_authoritative` (plus `Running`, background-work flags, and tabs) and bumps
`seed_epoch`—discarding any in-flight `ListSessions` refresh without requesting another.

Updating only `cached.title` via `edit_session` (seeding via `remember_session` only if uncached) and unconditionally
calling `refresh_now(claim.host)` is ~10 lines and strictly cleaner than merging new risk from the rename reply. Merging
`unknown_authoritative` from an unordered rename reply has a real hazard: `creation_seq` and `created_at` stay unchanged
across Restart, so a pre-Restart rename reply can stamp the old run's status loss onto a freshly restarted run and
forces duplicating status-precedence rules (`Error` vs `Unknown`, `restart_settling`, `annotation`, background work).
Leaving status untouched on Rename and immediately calling `refresh_now` avoids all cross-run merge bugs, replaces any
discarded in-flight refresh, and leaves the user no worse off—in fact discovering new status loss faster—than if they
had not renamed.

#### What the user would still run into

- An agent that genuinely became idle right before a rename may ask once until the immediate refresh completes (or
  longer if that refresh fails). That is fundamental because without cross-reply ordering Farhelm cannot tell whether
  the rename reply is newer than the cached loss.

#### Doubts

None.

#### What changed

Kept Option B (`confident`), updated `Limits` from `small` to `necessary`, and adopted Member A's pure title-only +
unconditional `refresh_now` approach over merging new risk evidence from the rename reply. Checking `creation_seq`
showed it does not change on Restart, making partial status merges from an unordered rename reply error-prone compared
to letting `refresh_now` bring authoritative state in one round trip.

Option: B Confidence: confident Limits: necessary

### Q6: A, first answer

#### As the user

I rename a chat that Farhelm has lost track of. The new title appears, and Delete and Replace still warn me. That's all
I'd expect from a rename. At worst I might get one unneeded question soon after a restart, until the list refreshes.

#### Decision

No other work. Renaming no longer hides the warning in the case that was reported.

#### Why

The change is small, matches what the maintainer approved, and covers both ways Farhelm remembers a host's sessions. A
fresh listing can still clear the warning, so it doesn't stick forever.

The only leftover is the definite-status case in Q5, which is too unlikely to justify its own work. The related display
problem, where a late rename briefly shows an older permission shield, is already in the review queue and can be judged
there.

#### What the user would still run into

- The brief gap described in Q5. It is avoidable by having a rename update only the title, but a typical user wouldn't
  encounter it.
- Possibly one extra question after a restart until the next refresh, which Farhelm requests immediately. It errs on the
  safe side and is minor.
- After a supervisor restart, a lost session counts as merely waiting until it is checked again. Remembering the loss
  across restarts would avoid that, but it was already considered and turned down.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: A, final answer

#### As the user

The shield tells me whether an agent might be running with broad permissions. A rename shouldn't turn it green. If the
rename brings news that the agent has broader access than I knew, I'd want to see that straight away.

#### Decision

Treat the shield as in Q5, in the same correction: a rename can add a permission warning but never remove one, and the
immediate fresh check settles it. Do nothing beyond Rename.

#### Why

Farhelm already has exactly this policy for replies to a permission change. It adds warnings, never restores a safer
reading, and asks for a fresh listing. Reusing it for Rename costs almost nothing and gives both actions one rule. A
title-only version would be a second, weaker rule for the same information.

The work is one shared correction with Q5, plus tests for both ways Farhelm stores a host's sessions. It should also
close `rename-stale-shield.md`.

Other actions don't need it. Stop, tab changes and permission changes already record only what they prove, while Create
and Restart describe a new run.

#### What the user would still run into

- An outdated warning can appear or linger until the fresh check returns. This is necessary, because only a current
  listing can show that it no longer applies.
- After a supervisor restart, a lost session counts as merely waiting until it is checked again. Remembering the loss
  across restarts would avoid this, but it was considered and turned down. A typical user wouldn't act within that gap.

#### Doubts

None.

#### What changed

I had said merging warnings from the rename reply wasn't needed. C pointed to the existing permission-change handling,
which already does it. Reusing that is simpler than explaining why Rename differs, and it doesn't ignore a warning
Farhelm has in hand.

Option: B Confidence: confident Limits: small

### Q6: B, first answer

#### As the user

I see a warning that an agent has requested broader permissions. A rename finishes and its shield turns green again. I
could easily take that to mean the request was withdrawn or the agent is operating with checks again.

I'd expect changing a session's name to leave its permission warnings alone.

#### Decision

Make the Rename correction in Q5 preserve newer permission warnings as well. A rename must never make an agent appear
more restricted than Farhelm already knows it might be.

#### Why

The same delayed reply can replace the permission information alongside the status. That can temporarily remove a
pending warning or even one meant to last for the entire run. It changes what the user sees, although it grants no
additional permissions.

This is already recorded separately in the feedback queue. It shares the underlying cause and can be addressed in the
same correction. The helm already handles permission-change replies conservatively and requests a fresh listing before
showing a safer state. Reuse that approach when recording a rename, with coverage for both kinds of session list.

I wouldn't extend this into a general project to sequence all session updates.

#### What the user would still run into

A warning that really has become obsolete may remain briefly until the fresh listing arrives. Removing it sooner would
require proof that the rename carried the latest permission information. A warning about unrestricted access already
observed during the current run should remain even after switching back.

#### Doubts

None.

Option: B Confidence: confident Limits: small

### Q6: B, final answer

#### As the user

I rename a chat while changing its permissions. If Farhelm learns that the agent may have unrestricted access, I want
the shield to warn me straight away. If it already warned me, I don't want the rename to turn it green again.

I'd be particularly concerned if the host became unreachable before Farhelm could check again.

#### Decision

Include permission warnings in the same Rename correction. Preserve existing warnings and accept newly reported evidence
of broader access immediately. Keep the work confined to Rename.

#### Why

The shield communicates what Farhelm knows about risk. A rename reply containing an unrestricted-access observation is
relevant evidence even if some other information in that reply is old.

Farhelm already has a conservative way to combine permission warnings when processing permission changes. Reuse that
handling for Rename, respecting the lifetime of warnings belonging to a particular run. Request a fresh listing to
settle temporary uncertainty.

This addresses the queued shield finding without introducing general ordering machinery or changing how new runs
establish their permissions. The shield itself grants no access.

#### What the user would still run into

An old report of a pending permission change could temporarily restore an amber warning that has since cleared.
Resolving that immediately would require knowing which observation came first. The fresh check should ordinarily settle
it promptly.

Actual unrestricted access observed during the current run remains relevant even after the agent switches back.

#### Doubts

None.

#### What changed

A's proposal would prevent existing warnings from disappearing, but could leave a green shield in place after Farhelm
receives contradictory evidence. Since permission changes already have a way to handle that uncertainty, accepting
stronger evidence costs little and gives the user a more trustworthy display.

Option: B Confidence: confident Limits: small

### Q6: C, first answer

#### As the user

With Skip session confirmations turned on, renaming a session whose status was permanently lost no longer hides that
warning when the rename reply arrives without status. Delete and Replace continue asking for confirmation across both
saved and in-memory host lists, while a supervisor restart still clears the old refusal so the restarted supervisor can
re-check the session from scratch.

#### Decision

No other work beyond Q5.

#### Why

PR 7274 cleanly preserves `unknown_authoritative` across provisional-unknown mutation replies in the shared
`merge_cached_session` helper used by both durable and in-memory caches, leaves `retain_provisional_status` unchanged so
fresh whole-host listings after a supervisor restart still clear it, and updates the specs and tests for both caches and
reconnects. Once Q5 stops rename from overwriting cached status with a stale definite status, no other gaps remain in
this change.

#### What the user would still run into

- After an actual supervisor restart, a previously lost-status session briefly looks temporarily unknown until the new
  supervisor checks it again. Persisting permanent refusal across supervisor restarts would avoid that, but was already
  accepted as a small, separate limit on 2026-12-28.
- A Restart reply carrying no status can leave Farhelm asking once until the immediate background refresh it triggers
  finishes. That is brief, safe, and inherent to waiting for fresh evidence.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q6: C, final answer

#### As the user

I change a session's permissions so its shield warns that the agent has requested or used broader access. Around the
same time the session is renamed, and a delayed rename reply briefly flips the shield back to green, making it look like
the warning cleared. Renaming a session should leave its permission warnings completely untouched.

#### Decision

Address permission warnings in the exact same title-only Rename fix as Q5—leaving cached permission warnings untouched
on Rename and relying on the immediate refresh for any new or cleared warnings—and do no work beyond Rename.

#### Why

`review_feedback_queue/rename-stale-shield.md` has the exact same cause in `do_rename_session`, and switching Rename to
update only `cached.title` plus `refresh_now(claim.host)` fixes both Q5 and the stale shield together with zero extra
merge code (just a regression test and removing the queue item).

As in Q5, I would not call `record_permission_warning` on the rename reply either. Because `creation_seq` and
`created_at` are session-level and do not change on Restart, folding warnings from a delayed rename reply can stamp a
prior run's `observed_unrestricted` or resolved `pending_elevation` onto a newly restarted run. Leaving permission
warnings untouched on Rename and calling `refresh_now` avoids that cross-run corruption and surfaces any genuinely new
warning in one round trip—faster than without the rename.

No work beyond Rename is needed: `Stop`, tab edits, and `change_permission` already use `edit_session`, while `Create`
and `Restart` legitimately start new runs whose replies belong in `remember_session` (with PR 7274 already guarding
provisional-unknown Restart replies).

#### What the user would still run into

- A newly cleared or newly raised permission warning waits one round trip for the immediate `refresh_now` to settle
  (necessary without protocol-level reply ordering).
- The already-accepted supervisor-restart window from 2026-12-28 remains (avoidable and small).

#### Doubts

None.

#### What changed

Kept Option B (`confident`, `Limits: small`), aligning with Member A to leave permission warnings completely untouched
on Rename rather than merging via `record_permission_warning`. Verifying that `creation_seq`/`created_at` persist across
Restart showed that merging warnings from an unordered rename reply risks carrying an old run's warning onto a restarted
run, while title-only + `refresh_now` solves `rename-stale-shield.md` cleanly with zero merge rules.

Option: B Confidence: confident Limits: small
