# After a reboot right during launch, should a refused repeat request keep deleting an Interrupted session with no launch record?

- Outcome: tentative
- Reserved: yes, current behavior removes a session entry and keeping all interrupted entries reverses prior maintainer
  rulings
- Asked by: triage of refused-retry-no-launch-sign.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: not reviewed

## The question

An agent or script can ask Farhelm to create a session using a retry key so it can safely repeat the request if
interrupted. If the host reboots right after the session starts—before Farhelm finishes saving confirmation that it
started—the session appears in your session list as **Interrupted** after reboot.

If the script's template or command changes before it retries, or if you rename that **Interrupted** session in Farhelm,
and the script then repeats the create request with the same retry key, Farhelm refuses the repeat because the settings
or title no longer match. Because the entry has no saved running terminal, no captured conversation, and no later
restart on record, Farhelm treats it as never started and removes it from the session list. Project files and managed
checkouts on disk are never deleted, though the session's saved title and launch settings are lost.

The choices were to keep today's behavior and add the reason to Farhelm's written rules; to protect **Interrupted**
sessions that you manually renamed while documenting the remaining unrenamed gap; to keep every **Interrupted** session
on a refused repeat (reversing two prior maintainer acceptances); or to make no change.

## As the user

A script creates a session and the host reboots moments later. After reboot I see an Interrupted entry in my list and
maybe rename it so I remember what it was for. The script then repeats its request with different settings or the old
title, Farhelm refuses, and the entry disappears. If I had renamed it, I would be puzzled to see it vanish—though my
files are untouched, the session had barely run, and if I had already restarted it Farhelm would have kept it.

## Decision

Recommendation: keep today's behavior—removing an **Interrupted** session that has no saved terminal, captured
conversation, or later restart when a conflicting repeat request is refused—and add a modest explanation to Farhelm's
written rules.

What the user would still run into:

- An **Interrupted** session entry from a reboot-interrupted scripted launch can disappear from the session list—even if
  you renamed it—losing its saved title and launch settings (project files and managed checkouts stay intact).

This limit is avoidable—either by keeping every **Interrupted** session on a refused repeat or by remembering manual
renames—and was considered small by the majority because reaching it takes a reboot in the short window before launch
confirmation is saved, a conflicting scripted repeat with the same retry key, and no saved conversation or restart, and
no files are lost.

Keeping every **Interrupted** session was turned down because it reverses two earlier maintainer decisions accepting
this gap, leaves dead never-started entries behind to delete by hand, and prevents Farhelm from marking the script's
retry key as failed so later repeats stay unresolved instead of getting a settled refusal. Tracking manual renames alone
was turned down because it adds new saved state just for a narrow corner case.

## Why

The maintainer already accepted this reboot gap on 2026-12-24 (`#6331`) and again on 2026-12-28 (`#7223`) under
`R-DS43B`. Any session that recorded a terminal address, captured a conversation, was restarted (`generation > 0`), or
has a later launch record is already protected from removal.

On reboot, `store.rs` converts never-started `launching` rows to `Interrupted` in the same way as a session that briefly
started before saving confirmation, so Farhelm cannot tell them apart. Keeping the row on a refused retry leaves the
retry reservation `pending` and replies that the refusal was not recorded (`store.rs:7349-7392`), whereas removing an
untouched row settles the reservation as `Failed`. Tracking manual renames alone (Option B, ~60 to 100 lines) requires
new database state because `rename_session` currently updates only `title`. The written rationale in `R-DS43B` should
stay modest—explaining the reboot ambiguity and reservation settlement rather than claiming dead clutter would pile up.

## Where the members differed

In Round 1, A and C chose keeping today's behavior and documenting why (confident), while B chose keeping every
**Interrupted** session on a refused repeat (unsure). In Round 2, nobody switched options. A and C held Option A after
the chair verified that keeping the row leaves the retry reservation pending with an unrecorded refusal, and C adopted
A's suggestion to keep the written rationale modest rather than overstating clutter. B remained unsure on Option C,
granting that leaving retry requests pending is a real cost for automation while still objecting to silently discarding
a user's rename.

The best argument against the recommendation is B's: because `validate_retry` checks title equality when a retry
supplies a title, manually renaming a visible **Interrupted** session can itself trigger the refusal that deletes it,
and keeping **Interrupted** sessions is a small code change (~30 to 50 lines) that uses a pending-reservation path
Farhelm already supports when other launch evidence exists.

## Members' answers

### A, first answer

#### As the user

A script asks Farhelm for a session, and the host reboots within moments of it starting. Afterwards I see an Interrupted
entry. The script then repeats its request, but something about it has changed. Farhelm refuses, and the entry
disappears.

If I'd only glanced at the entry, I wouldn't miss it. If I'd renamed it, I'd be puzzled, but it had barely run and my
files are untouched. If I cared about it I'd probably have restarted it, and a restarted session is kept.

#### Decision

Keep today's behavior and write down why. An interrupted entry with no sign that its agent ever ran is removed when the
repeat request is refused.

#### Why

Three things must coincide: a reboot in the short gap before the start is saved, a script that repeats the same request,
and a changed request or title. The loss is a list entry with its title and launch choices. A saved terminal, a captured
conversation or a later restart each protect the session.

You accepted this gap on 24 December, and it stayed when you approved a related fix on 28 December. Nothing new makes it
worse.

The written reason should be modest. A reboot marks sessions that never started in the same way, so Farhelm can't tell
them apart, and a refused request normally leaves nothing behind. It shouldn't claim that clutter would pile up, since
each leftover also needs a badly timed reboot.

Remembering renames would add saved state for a tiny corner.

#### What the user would still run into

An Interrupted entry can vanish, even one they renamed. Nothing fundamental requires this. Keeping every such entry
would remove the limit, at the cost of some dead entries to delete by hand. A typical user wouldn't run into it.

#### Doubts

Keeping the entry is the safer default and fairly cheap. If you were deciding afresh, it would be a reasonable choice.

Option: A Confidence: confident Limits: small

### A, final answer

#### As the user

A script asks for a session and the host reboots moments after it starts. I see an Interrupted entry and perhaps rename
it. The script repeats its request, is refused, and the entry disappears.

If I'd renamed it, I'd be puzzled and a little annoyed. I'd have lost a title and some launch choices from a session
that had barely run. My files would still be there. If I'd restarted it, Farhelm would have kept it.

#### Decision

Keep today's behavior and write down why. An interrupted entry with no sign that its agent ever ran is removed when the
repeat request is refused.

#### Why

It takes a reboot in the short gap before the start is saved, a script that repeats the same request, and a request or
title that no longer matches. The loss is a list entry, and you've already accepted this gap.

Keeping the entry also has a cost for the script. Today a removed entry gives the script a recorded refusal. If the
entry stayed, the request would stay unresolved and the script would be told its refusal wasn't recorded. Changing that
means deciding what a kept session implies for later repeats, which is more than leaving a row in the list.

The written reason should be modest: a reboot marks sessions that never started in the same way, and removing the entry
lets the refusal be settled. It shouldn't claim that clutter would pile up.

#### What the user would still run into

An Interrupted entry can vanish, even one they renamed. Nothing fundamental requires this. Keeping every such entry
would remove the limit, but would leave dead entries to delete by hand and the script's request unresolved. A typical
user wouldn't run into it.

#### Doubts

The renamed case is hard to defend by itself. If scripts that repeat requests across reboots become common, keeping the
entry would be the better choice.

#### What changed

My answer didn't change. B's best point is that renaming the entry can itself cause the refusal that removes it. I agree
no user would expect that. It still needs the same badly timed reboot and repeated request, and it costs a title and
launch choices, not work. The chair's fact about unresolved requests also makes keeping the entry less simple than I'd
assumed.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

After a reboot I see an interrupted session, recognize what it was for, and rename it so I can come back later. Then a
script repeats an earlier request, gets refused, and my session disappears.

I would never understand why refusing a request authorized deleting something I could already see and edit. Even without
a conversation to resume, its launch choices can save me work.

#### Decision

Keep every Interrupted session when a repeat create request is refused. Explain that the earlier session remains and
whether the retry key can still be used. Let me replace or delete the session myself.

#### Why

A reboot gives the same status to attempts that never started and attempts that ran without leaving sufficient evidence.
That explains the uncertainty. It doesn’t establish that deletion is preferable.

The renamed case is particularly persuasive. A retry supplying a title can fail precisely because I changed it. A retry
omitting the title doesn’t compare it, but another mismatch can still discard my edit.

Protecting only renamed sessions adds another fact to remember and still discards potentially useful settings. Keeping
interrupted entries is simpler. The cleanup decision should stay separate from deciding whether a matching retry can
proceed.

I would reverse the earlier acceptance given this consequence.

#### What the user would still run into

An attempt that never started can remain in the list. Removing that clutter automatically without risking useful entries
would require better evidence of what happened. It takes both an interrupted creation and a refused retry to produce
this leftover, and ordinary Delete resolves it.

#### Doubts

The maintainer twice accepted the existing gap. I’m unsure how much weight they placed on retaining a definitive refusal
for scripts versus cleaning up unused entries.

Option: C Confidence: unsure Limits: small

### B, final answer

#### As the user

After a reboot, I rename an interrupted session to remind myself what I wanted to do with it. Later a script repeats its
original request. Farhelm refuses, and the session disappears.

I’d be surprised that the rename itself could cause the refusal that removes my saved work. I may have renamed it
precisely because I intend to return later.

#### Decision

Keep Interrupted sessions when a repeat create request is refused. Explain that the session remains and that the refusal
hasn’t been recorded against the retry key.

#### Why

The reboot makes a never-started session indistinguishable from one that briefly ran. Either can subsequently acquire a
meaningful title. The existing checks for launch evidence cannot recognize that investment.

Keeping the session leaves the request pending, so another retry can produce a different answer. That’s a real cost for
automation, but Farhelm already handles this outcome when other evidence protects a session.

Tracking renames separately introduces persistent state to distinguish two cases that can reasonably receive the same
treatment.

#### What the user would still run into

A never-started session may need deleting by hand, and a script may lack a definitive recorded refusal. Both are
avoidable with more elaborate tracking or separate handling of retained sessions and refused requests. Neither seems
likely to trouble typical users given the narrow interruption and conflicting-retry window.

#### Doubts

The maintainer accepted the launch-evidence threshold twice. A definitive answer for automation may deserve more weight
than I’ve given it.

#### What changed

A makes a good point that the same rare sequence limits both the loss and the potential clutter. C identifies the
stronger objection about pending requests. Neither persuades me that refusing a request should silently discard an
acknowledged rename.

Option: C Confidence: unsure Limits: small

### C, first answer

#### As the user

An automation script asks Farhelm to create a session with a retry key, and the host reboots right before Farhelm
finishes saving launch confirmation. After reboot, that session appears in my list as Interrupted with no conversation
and no restart. Before the script retries with the same key, its template changes or I rename that Interrupted entry;
the script's repeat is refused and removes the entry from my list, leaving project files and checkouts untouched.
Reaching this takes a rare reboot timing plus a conflicting scripted retry, and at most loses an empty session's title
and launch settings.

#### Decision

Keep today's behavior—removing an unconfirmed interrupted session on a refused repeat—and document the reason in
Farhelm's rules.

#### Why

The maintainer already accepted this reboot gap twice (`2026-12-24` and `2026-12-28`, `R-DS43B`). Any session that
captured a conversation, recorded a terminal address, or was restarted (`generation > 0` or a later launch record) is
already kept. Keeping all interrupted sessions on a refused repeat (Option C) reverses both rulings, strands dead rows
from never-started creates, and prevents settling a refusal proof (`R-FVQNC`). Tracking manual renames alone (Option B,
~60–100 lines) requires new database persistence (`rename_session` currently only updates `title`) to protect a title on
a conversationless, never-restarted entry in a quadruple-coincidence race.

#### What the user would still run into

An unconfirmed, never-restarted, conversationless Interrupted session from a reboot-interrupted keyed create can
disappear (losing its title and launch settings, never files or checkouts) if a script repeats the same retry key with a
changed template or after a rename. Avoidable via Option B or C, but small given the narrow reboot window,
scripted-retry requirement, and minimal loss.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### C, final answer

#### As the user

An automation script asks Farhelm to create a session with a retry key, and the host reboots right before Farhelm
finishes saving launch confirmation. After reboot, the session appears as Interrupted with no conversation and no
restart. Before the script retries with the same key, its template changes or I rename that entry; the refused repeat
removes the entry from my list while leaving project files and checkouts untouched. If I cared about the session I would
usually restart it—which keeps it—and losing only an empty entry's title and launch choices in this narrow race is
minor.

#### Decision

Keep today's behavior—removing an unconfirmed interrupted session on a refused repeat—and record a modest explanation in
Farhelm's rules.

#### Why

On reboot, Farhelm converts never-started `launching` rows to `Interrupted` in the same transaction (`store.rs`), so it
cannot distinguish them from a session that briefly ran without leaving a terminal address, conversation report, or
later restart—any of which already protects the row (`R-DS43B`). The maintainer accepted this reboot gap on 2026-12-24
and again on 2026-12-28. Keeping every `Interrupted` row (Option C) reverses both rulings and leaves the reservation
`pending` with an unrecorded refusal instead of settling it `Failed`, while tracking manual renames alone (Option B)
adds new database state (`rename_session` only updates `title`) for a quadruple coincidence. Per Member A's note, the
spec's `Why:` should stay modest rather than claiming dead clutter would pile up.

#### What the user would still run into

An unconfirmed, never-restarted, conversationless Interrupted entry from a reboot-interrupted keyed create can
vanish—even if renamed—when a script sends a conflicting retry with the same key (project files and checkouts stay
intact). Avoidable via Option B or C, but small given the narrow reboot window, scripted-retry requirement, and minimal
loss.

#### Doubts

Keeping the entry is fairly cheap in code, and if deciding afresh without the reservation-settlement tradeoff, a
sensible person could prefer Option C.

#### What changed

Held Option A, adopting Member A's refinement to keep the spec's rationale modest rather than overstating clutter.
Member B's strongest point—that renaming a visible Interrupted session can itself trigger the mismatch that deletes it,
and that keeping Interrupted entries is small (~30–50 lines)—is fair. It did not change my mind because the maintainer
twice accepted this exact gap (including on 2026-12-28), keeping the row leaves the retry reservation unsettled
(`pending`) under `R-DS43B`, any restarted or conversation-bearing session is already preserved, and the worst-case loss
is an empty entry's title and launch settings.

Option: A Confidence: confident Limits: small
