# When should Farhelm stop tracking a snapshot?

- Outcome: confident
- Reserved: yes, deletion can remove another recipe’s base
- Asked by: landed-plan review of recipe-delete-keeps-snapshots
- Commit: 95537137245ec8a82a43cd918d4ca07fcdf79efc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-28

## The question

Should cleanup spare a base copied before a build finishes? Should a refused deletion offer Forget, or an uncertain one
get another warning?

## As the user

I copy a snapshot ID into a second recipe. Later I delete the first recipe and need to know what I can still launch and
what I’m paying for.

## Decision

**Shared base (confident)** Keep refusing known managed snapshots as bases. Accept the rare, avoidable loss of a base
copied before its origin was recorded. Sparing it could leave charges nobody tracks.

**Deletion refused (confident)** Keep a known snapshot and its recipe visible. Don’t offer Forget just because deletion
failed. If a key can read but never delete, help or a different key may be needed. That avoidable inconvenience is
unconfirmed.

**Other changes (confident)** Keep the current failure warning. A lost reply during deletion might leave a launch that
fails without extra warning. That rare gap is avoidable. A deleted preparation has to be made again.

## Why

A visible refusal is safer than hiding a possible continuing charge. Extra checking cannot restore a remote snapshot
already deleted.

## Where the members differed

A and C wanted no changes. B initially favored protecting the second recipe and warning more broadly, then weighed the
billing risk and uncertainty about intermediate states more heavily. All agreed to keep reachable resources visible.

## Members' answers

### Q1: A, first answer

#### As the user

I'm setting up a second recipe while my first is still building. I list my Tensorlake snapshots, see one that Farhelm
made seconds ago, and paste its ID in as the second recipe's base. Weeks later I delete the first recipe, and the second
can't rebuild because its base is gone. I'd be puzzled, but I'd pick another base. I lose no work, because that snapshot
only held software Farhelm installed.

I can barely picture doing this. I'd normally use the first recipe, or a snapshot I took myself.

#### Decision

Leave it as it is. Farhelm keeps refusing its own recorded snapshots as bases and accepts this narrow gap.

#### Why

- **It needs an unusual overlap.** I'd have to copy an ID in the short time before the build records it. After that,
  Farhelm refuses the ID and says which recipe owns it.
- **The harm is small.** The second recipe's settings and its own finished build survive. Only a rebuild needs a new
  base.
- **It's already settled.** The history for 2026-12-26 says the maintainer accepted this gap, and the written rule
  describes it. The snapshot change didn't widen it.
- **A fix has a cost.** Cleanup could check for other recipes using the snapshot before deleting it. Farhelm would then
  have to keep tracking the spared snapshot or leave it costing money unnoticed.

#### What the user would still run into

The second recipe can lose its base. Nothing fundamental requires that. Removing the limit means checking bases in every
recipe cleanup and deciding who owns a spared snapshot. A typical user wouldn't hit it.

#### Doubts

The recipe editor tells people how to list snapshots, so a temporary one can be found. The timing still makes this
unlikely.

Option: A Confidence: confident Limits: small

### Q1: A, final answer

#### As the user

My first recipe is still building. I list my Tensorlake snapshots, copy one Farhelm made seconds ago and use it as
another recipe's base. Weeks later I rebuild or delete the first recipe, and the second can't rebuild. I'd be annoyed,
but I'd choose another base. I'd lose no work, and I can hardly imagine doing it.

#### Decision

Leave it as it is. Farhelm keeps refusing snapshots it knows it built, and the narrow gap stays accepted.

#### Why

- **Nothing new has come up.** The maintainer accepted this gap on 2026-12-26 and it's in the written rule. No report
  shows anyone hitting it, and the change under review didn't widen it.
- **Protection moves the problem.** A spared snapshot keeps costing money. If Farhelm made it for my first recipe and
  then stops tracking it, I could pay for something Farhelm said it would clean up. Tracking it properly means shared
  ownership across recipes.
- **The work is broader than the harm.** Every rebuild, preparation, deletion and retry would need the check. One
  unreadable recipe could then block cleanup of the others.

#### What the user would still run into

The second recipe can lose its base and need a new one. This isn't fundamental. Removing it takes the checks above and a
rule for who pays for and removes the spared snapshot. A typical user wouldn't hit it.

#### Doubts

The recipe editor does tell people how to list snapshots, so a temporary one can be found.

#### What changed

Nothing. B's narrower fix would work, but B also calls the earlier decision defensible and offers no new evidence. The
leftover charge is a real cost of that fix.

Option: A Confidence: confident Limits: small

### Q1: B, first answer

#### As the user

I list my Tensorlake snapshots, copy the ID of a new one and save it as the starting point for another recipe. Farhelm
accepts it. Weeks later I delete the original recipe, or simply rebuild it. The next time I build the second recipe, its
starting snapshot is gone. Nothing when I saved it suggested that another recipe could take it away.

#### Decision

Protect every snapshot already saved as a recipe base on this helm, including ones Farhelm subsequently discovers it
built. Keep refusing new attempts to use snapshots Farhelm already knows it manages.

#### Why

The maintainer explicitly accepted this timing gap in December. I would revisit it because the existing protection for
sandbox cleanup gives us a narrower solution than tracking every snapshot from the moment creation starts.

Check saved bases before deleting current and retired snapshots, including during rebuilds, preparation and cleanup
retries. When a base must be spared, relinquish cleanup responsibility as Farhelm already does for other snapshots
supplied by ID. Cover existing records and both orders of saving and recording ownership.

That requires coordinating several deletion paths and updating the ownership rules. It avoids introducing a second
system for tracking shared snapshots.

#### What the user would still run into

Spared snapshots can continue costing money after the last recipe stops using them. Explain that manually supplied bases
remain the user's responsibility. Automatic cleanup would require lasting ownership tracking. The additional burden here
is small because the user deliberately obtained and supplied the snapshot ID.

Farhelm cannot know which recipes on other helms depend on it.

#### Doubts

The overlap requires deliberate copying during an unfinished build. The maintainer's earlier judgment that this is too
uncommon to justify the work remains defensible.

Option: C Confidence: unsure Limits: small

### Q1: B, final answer

#### As the user

I list my Tensorlake snapshots while a recipe is building, copy the newest ID and save it as another recipe's base.
Later I rebuild or delete the first recipe. The second recipe keeps its settings and any completed build, but its next
rebuild fails because its starting snapshot is gone.

I'd be surprised that Farhelm accepted the ID. I'd have to choose another base.

#### Decision

Leave the existing exception in place. Continue refusing snapshots Farhelm already knows it manages and protecting
ordinary recipe bases during cleanup.

#### Why

The recipe editor tells users how to list snapshots, so discovering one this way is plausible. Choosing precisely the
snapshot another recipe is still finishing takes an unusual overlap.

The maintainer explicitly accepted this case on December 26. The recent deletion change neither widened the gap nor
revealed a more serious consequence.

Protecting these snapshots would require checking other recipes before deleting current and retired snapshots across
rebuilds, preparation and deletion. It would also turn a snapshot Farhelm normally cleans up into one the user must
remember to delete in Tensorlake, unless Farhelm takes on continuing responsibility for tracking it.

#### What the user would still run into

The second recipe can lose its starting point. This is avoidable through the coordinated checks above. The snapshot
contains a generated software environment, and the second recipe's own settings and completed build survive. A typical
user is unlikely to encounter the overlap.

#### Doubts

A recipe whose original software environment is difficult to reproduce could be more troublesome to repair.

#### What changed

I previously underestimated the consequence of transferring billing responsibility for a snapshot Farhelm created.
Combined with the narrow overlap and the maintainer's explicit acceptance, that outweighs the benefit of reopening this
decision.

Option: A Confidence: confident Limits: small

### Q1: C, first answer

#### As the user

I'm building a cloud recipe in Farhelm. While Farhelm is still finishing the snapshot, I open Tensorlake's own console,
spot the unfinished snapshot from Farhelm's temporary build machine, copy its ID, and paste it as the base of a second
recipe in Farhelm before the first build finishes. Later, when I rebuild or delete the first recipe, Farhelm deletes
that snapshot and breaks future builds of the second recipe. Honestly, this is barely realistic: Farhelm never shows the
snapshot ID until the build finishes recording it, and once recorded Farhelm refuses to let another recipe use it as a
base.

#### Decision

Leave the behavior as it stands.

#### Why

No ordinary workflow hits this gap. You have to go outside Farhelm during a build's brief snapshot-completion window,
pull an internal builder's snapshot ID straight from Tensorlake, and save it into another recipe before Farhelm records
the build result. Even then, existing sandboxes keep running and no user work is lost—only future builds of the second
recipe fail, and using a Farhelm-managed recipe snapshot as another recipe's base is unsupported anyway.

Closing the gap cleanly isn't trivial. Recording an in-progress snapshot ID before completion still leaves the HTTP
round-trip window open while adding new build/preparation state. Checking recipe bases inside `delete_current` and
`delete_retired` via `claim_tensorlake_snapshot_for_delete` would close it, but adds full recipe-spec reads and a new
unreadable-recipe failure mode to every rebuild and deletion, plus awkward interactions with `R-9ANMT` and
partial-delete restoration.

#### What the user would still run into

- Copying an in-progress Farhelm build snapshot ID from Tensorlake into another recipe before the build finishes can
  leave that second recipe's base deleted when the first recipe is rebuilt or deleted. Avoidable by checking recipe
  bases before deleting a recipe's own snapshots, but a typical user won't hit it because Farhelm never exposes the ID
  early.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q1: C, final answer

#### As the user

I'm setting up a second cloud recipe while my first recipe is still building. I go into Tensorlake's console, copy the
unfinished snapshot ID from Farhelm's temporary build machine, and paste it as the second recipe's base before the first
build finishes. Later, when I rebuild or delete the first recipe, that snapshot disappears and rebuilding the second
recipe fails. I lose no work or running sandboxes, and I can barely picture doing this—Farhelm never shows the snapshot
ID until the build finishes recording it, and once recorded it refuses to let another recipe use it as a base.

#### Decision

Leave the behavior as it stands.

#### Why

The maintainer already accepted this narrow timing gap on 2026-12-26 (`spec-lore/HISTORY.md`, `R-9ANMT`), and
`recipe-delete-keeps-snapshots` neither widened it nor produced new evidence to revisit it.

Member B's alternative—checking saved bases in `delete_current` and `delete_retired` and relinquishing ownership when
spared—creates a worse billing problem. Farhelm's rule is that every snapshot it records building is cleaned up by
Farhelm so nothing bills unseen. If Recipe A silently hands a Farhelm-built snapshot over to Recipe B (which treats a
supplied base snapshot as external and never deletes it, even when Recipe B is edited or deleted), Farhelm quietly drops
responsibility for an ongoing charge the user may never notice. It also adds full recipe-spec reads and a new
unreadable-recipe blocker to every recipe rebuild and deletion, for a race that requires scraping an unfinished builder
snapshot outside Farhelm.

#### What the user would still run into

- Copying an unfinished Farhelm build snapshot ID from Tensorlake into another recipe before the build finishes can
  leave that second recipe's base deleted when the first recipe is rebuilt or deleted. Avoidable by checking recipe
  bases before deleting a recipe's own snapshots, but a typical user wouldn't hit it.

#### Doubts

None.

#### What changed

Nothing changed. Member B's proposal to spare bases and drop ownership would quietly leave ongoing Tensorlake charges
untracked, and `spec-lore/HISTORY.md` confirms the maintainer already accepted this exact gap with no new evidence
since.

Option: A Confidence: confident Limits: small

### Q2: A, first answer

#### As the user

I delete a recipe and Farhelm says Tensorlake refused. I try again and get the same answer. I'd want to know why, and to
have some way out.

This only happens if my key can see a snapshot but not delete it. I can't describe how I'd get such a key.

#### Decision

Leave it as it is. Farhelm shows Tensorlake's refusal and keeps the recipe. It shouldn't offer to forget a snapshot it
can see still exists and costs money.

#### Why

- **I found no sign of such keys.** Tensorlake's docs say each key gets project-member permissions, and they describe no
  read-only keys. They don't list snapshot deletion explicitly. A third-party report says every key can delete
  snapshots.
- **Forget is for things Farhelm can't check.** Here it knows the snapshot exists, so forgetting it would leave a known
  charge behind. The approved rule keeps reachable snapshots out of that question. A later change (#7092) also withholds
  Forget when a container host answers.
- **There is a way out.** I can save a key that can delete, delete the snapshot in Tensorlake, or clear the key and
  accept the offer to forget.

#### What the user would still run into

With such a key, Delete fails every time and doesn't mention those ways out. Nothing fundamental requires that. Removing
the limit takes a sentence of advice, or a new confirmation for known snapshots. A typical user wouldn't run into it.

#### Doubts

Tensorlake's permission table lets keys "view" but not "manage" project resources, without mentioning snapshots. If it
restricts deletion later, add advice to save a different key first.

Option: A Confidence: confident Limits: small

### Q2: A, final answer

#### As the user

I delete a recipe, and Tensorlake refuses to remove its snapshot. I want to know I may still be paying for it, and I
want a way out. I can't describe how I'd get a key that sees snapshots but can't delete them.

#### Decision

Leave it as it is. Farhelm shows the refusal, keeps the recipe, and doesn't offer to forget a snapshot it knows exists.

#### Why

The uncertainty is about whether these keys exist. It doesn't change the answer:

- **If they don't exist,** there's nothing to fix.
- **If they do,** keeping the recipe is still the safer default. Forgetting it would drop the reminder of a known
  charge. The user can save another key, delete the snapshot in Tensorlake, or clear the key and accept the offer to
  forget.

One refusal also doesn't prove that every later attempt will fail. B is right that asking after deletion has started is
awkward, because the prepared copy may already be gone and Cancel couldn't bring it back.

#### What the user would still run into

With such a key, Delete keeps failing without listing those ways out. This isn't fundamental. Removing it takes a line
of advice, or a separate choice to abandon a known snapshot. A typical user wouldn't run into it, since nobody has found
that such keys exist.

#### Doubts

Tensorlake's documentation doesn't settle snapshot permissions. A real report should reopen this.

#### What changed

Nothing. B rates the limit as avoidable because it would bother someone who hit it. I agree it would, but the test is
whether a typical user plausibly would hit it, and nothing suggests that.

Option: A Confidence: confident Limits: small

### Q2: B, first answer

#### As the user

I delete an old recipe. Tensorlake lets Farhelm see its snapshot but refuses to remove it. I want to know whether I'm
still paying for it and how to finish cleaning up. If I genuinely no longer have permission, I would also want to remove
the recipe without disturbing the key I use for everything else.

#### Decision

Keep the recipe and surviving snapshots after a deletion refusal. Don't add an offer to forget a reachable snapshot on
the evidence available.

#### Why

Forgetting would remove Farhelm's reminder about a resource it knows exists and that may keep costing money. A refused
request doesn't establish that trying again with the same key can never work.

Tensorlake's [authentication documentation](https://docs.tensorlake.ai/platform/authentication) says API keys inherit
project member permissions. Its [access control documentation](https://docs.tensorlake.ai/platform/access-control)
doesn't establish separate read and delete permissions for sandbox snapshots. I couldn't verify the proposed permanent
refusal.

Offering Forget after deletion has started also raises a new problem. The prepared snapshot may already be gone when
deleting the build is refused. Cancel at that point cannot deliver the protection the maintainer requested.

#### What the user would still run into

If persistent read-only access exists, the user could get stuck unless someone deletes the snapshot in Tensorlake or
they change or clear the shared key. That's an avoidable and potentially bothersome workaround. Removing it would
require a distinct, explicit choice to abandon cleanup, with the continuing charges and any already completed deletions
explained.

#### Doubts

I would reconsider if Tensorlake confirms this permission arrangement or a user encounters it. The available
documentation doesn't settle it.

Option: A Confidence: unsure Limits: avoidable

### Q2: B, final answer

#### As the user

I delete a recipe, and Tensorlake refuses to remove its snapshot. I want to know what went wrong and stop paying for it.
If my access has permanently changed, I'd also want to remove the recipe without disturbing my other sandboxes.

#### Decision

Keep the recipe and surviving snapshots when Tensorlake refuses deletion. Don't offer to forget a reachable snapshot
after that refusal.

#### Why

Farhelm knows the snapshot exists. Forgetting it would leave a known resource potentially costing money. A refusal alone
doesn't establish that access has permanently changed.

Tensorlake's [authentication documentation](https://docs.tensorlake.ai/platform/authentication) assigns API keys project
member permissions. Its [permission table](https://docs.tensorlake.ai/platform/access-control) doesn't establish
separate permissions for reading and deleting sandbox snapshots.

Even if such keys exist, the safer first response is to preserve the recipe and report the refusal. Offering another
confirmation after deletion has started could also leave the user cancelling after the prepared snapshot has already
been removed.

#### What the user would still run into

Someone with permanently restricted access could need another key, help deleting the snapshot in Tensorlake, or to clear
the shared key before forgetting the recipe. The refusal doesn't explain every route.

A separate abandonment choice could remove that inconvenience. It would need to explain continuing charges and any
deletions already completed. The circumstances require a previously created snapshot and usable but insufficient access
to it, a combination we haven't established occurs.

#### Doubts

The service's exact permission policy remains unverified. The recommendation holds either way.

#### What changed

I previously treated the unanswered permissions question as grounds for uncertainty about the decision. The others
persuaded me that preserving a known resource remains the appropriate default even if restricted keys exist. Evidence of
recurring permanent refusals would justify revisiting the recovery options.

Option: A Confidence: confident Limits: small

### Q2: C, first answer

#### As the user

I have a cloud recipe with a built snapshot, and I click Delete. Farhelm checks Tensorlake, sees the snapshot exists,
tries to delete it, and Tensorlake refuses because my saved API key lacks permission to delete snapshots. Farhelm tells
me Tensorlake rejected my saved API key and keeps the recipe. If I pasted a limited key by mistake, I'd want Farhelm to
stop and let me fix the key so I don't keep paying for a live snapshot. Only if I truly lost delete access permanently
would I want a way to drop the recipe locally.

#### Decision

Leave the behavior as it stands: keep rejecting deletion when Tensorlake refuses to delete a snapshot that the saved key
can still see, and don't offer to forget it automatically.

#### Why

We don't know whether Tensorlake even issues read-only keys. Even if it does, Farhelm needs write permission to create
sandboxes and build recipes, so hitting this requires building a recipe with a full key and later replacing it with a
read-only key for the same project. Refusing deletion with Tensorlake's HTTP 403 message is the safer default: it
prompts the user to fix the key and actually stop billing instead of abandoning a snapshot Farhelm just proved is alive.
If delete access is truly gone, clearing the key in Settings still unlocks **Delete recipe anyway?**.

Offering Forget on a reachable snapshot would complicate `clean_tensorlake` and `delete_current`, breaking the clean
separation between non-destructive checks and destructive deletes, and would remain inconsistent unless
`sweep_owned_sandbox` and `hosts.rs::sweep_sandbox_snapshots` changed too.

#### What the user would still run into

- If Tensorlake issues keys that can read snapshots but cannot delete them, forgetting a recipe without restoring a
  delete-capable key requires clearing the key in Settings first. Avoidable by offering Forget after a 403 on
  `delete_snapshot`, but typical users won't run Farhelm with a read-only key.

#### Doubts

Whether Tensorlake actually issues read-only keys remains unverified, though the decision holds either way.

Option: A Confidence: confident Limits: small

### Q2: C, final answer

#### As the user

I delete a cloud recipe and Tensorlake refuses because my saved API key can see the snapshot but lacks permission to
delete it. Farhelm shows Tensorlake's refusal and keeps the recipe. If I pasted a limited key by mistake, I want Farhelm
to stop so I fix the key and stop paying for a live snapshot, not offer to forget a snapshot it just confirmed is still
there.

#### Decision

Leave the behavior as it stands: keep refusing deletion with Tensorlake's error and don't offer to forget a snapshot the
saved key can still reach.

#### Why

Neither Tensorlake's documentation nor our checks establish that Tensorlake issues keys that can read a snapshot while
refusing to delete it—API keys inherit project-member permissions, and snapshot-delete restrictions aren't documented.

That uncertainty doesn't change the recommendation or my confidence, because Option A is the right call even if such
keys exist. Farhelm requires write access to create sandboxes and build recipes, so a read-only key only enters the
picture if someone swaps one in later or has a role downgraded. Offering Forget for a snapshot Farhelm just proved
exists abandons a confirmed continuing charge, conflicts with the approved rule keeping reachable snapshots out of
**Delete recipe anyway?** (and `#7092`, which withholds Forget when a container host answers), and introduces
partial-delete complications if the prepared snapshot was deleted before the built one was refused. Meanwhile, saving a
working key, deleting the snapshot in Tensorlake, or clearing the key in Settings already provide ways out.

#### What the user would still run into

- If Tensorlake issues keys that can read snapshots without deleting them, forgetting a recipe without restoring delete
  access requires clearing the key in Settings first (or deleting the snapshot in Tensorlake). Avoidable by offering
  Forget after a 403 on `delete_snapshot`, but typical users won't run Farhelm with a read-only key.

#### Doubts

Whether Tensorlake actually issues read-only snapshot keys remains unverified, though the decision holds either way.

#### What changed

Nothing changed. I disagree with Member B's `unsure` and `avoidable`: even assuming such keys exist, withholding Forget
on a confirmed live charge is the safer default, and typical Farhelm users need write keys anyway.

Option: A Confidence: confident Limits: small

### Q3: A, first answer

#### As the user

I delete a recipe and the connection drops partway. Farhelm says deletion failed and keeps the recipe. I'd expect to
press Delete again and have it finish, and it does.

If I start a sandbox instead, it might fail because the snapshot was already on its way out. I wouldn't be surprised,
having just tried to delete it.

#### Decision

Nothing else needs doing.

#### Why

The report's other loose end is a snapshot that Tensorlake still lists while deleting it. Farhelm would treat it as
usable and leave out the warning that starting a sandbox may fail. That takes a lost reply, a slow deletion, and a user
who launches from the recipe they were deleting. Nobody knows whether Tensorlake ever shows a snapshot in that state,
and its snapshot guide doesn't say. Handling it now would mean guessing.

The other consequences are reasonable:

- If the build survives but its prepared copy doesn't, the next launch takes longer.
- A crash during deletion can leave cleanup for the next Delete.
- The first Delete can still cancel a running build, which I asked for.

#### What the user would still run into

- **A launch could fail without the extra warning.** This isn't fundamental. Removing it means learning how Tensorlake
  reports such snapshots, or always adding the warning after a lost reply. A typical user wouldn't meet it.
- **The next launch may have to prepare again.** This is necessary once Tensorlake has deleted the prepared copy.

#### Doubts

I read the code but didn't test against Tensorlake.

Option: A Confidence: confident Limits: small

### Q3: A, final answer

#### As the user

I delete a recipe, lose my connection, and see that deletion failed. I'd normally press Delete again. If I changed my
mind and started a sandbox from it, the start might fail. Having just tried to delete the recipe, I'd have a good idea
why.

#### Decision

Nothing else needs doing. Don't change the warning on its own.

#### Why

Adding the warning would be easy: show it whenever the follow-up check doesn't report a finished snapshot. It would
still give the user very little:

- They have already been told that deletion failed.
- Pressing Delete again settles it.
- If they start a sandbox instead, that start fails and they find out then. No work is lost.

Tensorlake's documentation says a restart can be refused while a snapshot "is being deleted", so that state exists. It
doesn't say what a lookup returns during it, so the new wording might never appear.

#### What the user would still run into

- **A start can fail without the earlier warning.** This isn't fundamental. Removing it takes the small check above. A
  typical user wouldn't meet it, because it needs a lost reply, a deletion still in progress, and a launch from the
  recipe being deleted.
- **A deleted prepared copy must be made again.** This is necessary, because Farhelm can't restore it.

#### Doubts

If someone is already editing this message, adding the check would be reasonable.

#### What changed

I said a fix would mean guessing how Tensorlake reports these snapshots. B showed that it wouldn't: anything not known
to be usable can get the warning. The documentation B found also makes the state more plausible. I still don't think one
extra sentence on an already failed Delete merits its own change.

Option: A Confidence: confident Limits: small

### Q3: B, first answer

#### As the user

I try to delete a recipe, lose my connection and get an error. The recipe still looks ready. I decide to keep using it,
but starting a sandbox fails because Tensorlake was actually finishing the deletion. I'd want the earlier error to tell
me that could happen.

#### Decision

After an uncertain deletion, warn that starting a sandbox may fail whenever Tensorlake's reply doesn't establish that
the snapshot is usable. Keep the snapshot details for recovery and retry.

#### Why

Farhelm currently treats any successful follow-up lookup as evidence that the snapshot survived, regardless of its
reported status. It already has a warning for inconclusive lookups and understands which snapshot states are usable.

Tensorlake
[documents a conflict when restarting from a snapshot being deleted](https://docs.tensorlake.ai/api-reference/v2/sandboxes/restart).
That establishes a real distinction between existence and usability, although it doesn't establish exactly what a
simultaneous snapshot lookup returns.

Applying the warning to ambiguous answers is a small correction. I wouldn't add background polling or attempt to
recreate deleted snapshots automatically. A replacement preparation or build can cost money.

#### What the user would still run into

A snapshot can disappear after a successful check. No check guarantees future availability. A lost reply followed by an
outage can also leave the result unknowable until Tensorlake responds.

The warning can be missed after reopening Farhelm. Persisting a separate uncertainty indicator would address that, but
the user must have experienced an inconclusive deletion and returned before another operation settled it.

A preparation already deleted before another failure may need repeating. Farhelm cannot undo that deletion.

#### Doubts

Tensorlake might never return an intermediate snapshot status here. The correction is inexpensive even if it never does.

Option: B Confidence: confident Limits: small

### Q3: B, final answer

#### As the user

I try to delete a recipe and the connection drops. Farhelm reports that deletion failed and keeps the recipe. Normally
I'd retry Delete. If I change my mind and start a sandbox instead, I'd appreciate knowing that its snapshot might still
be disappearing.

#### Decision

Leave the existing failure handling and warning in place. Don't add another warning condition solely for the possible
intermediate deletion state.

#### Why

Farhelm checks Tensorlake after an uncertain deletion and already warns when that check fails. A successful lookup
currently preserves the snapshot regardless of status.

Tensorlake
[documents a restart conflict involving a snapshot being deleted](https://docs.tensorlake.ai/api-reference/v2/sandboxes/restart),
but that doesn't establish what a snapshot lookup returns during deletion. A status check might miss the proposed case
entirely.

The missing warning would matter after an uncertain deletion, a successful but misleading lookup, and a subsequent
attempt to use the recipe. The user already received a deletion error. There's no evidence of additional lost work or
hidden charges from the missing sentence.

#### What the user would still run into

A launch could fail without the extra warning. Farhelm could warn after every uncertain deletion or interpret documented
transitional statuses if those become available. Persisting uncertainty across restarts would require additional saved
state. Both limitations are small given the circumstances required.

A successfully deleted preparation may need repeating. A crash or failed local write can leave cleanup pending. Farhelm
cannot undo a completed remote deletion or guarantee a successful local write.

#### Doubts

The service's behavior during deletion remains unverified.

#### What changed

I originally favored the inexpensive status check. The stronger objection is that its effectiveness depends on an
unverified response. Given the existing failure message and limited consequence, I no longer think a standalone
correction is worthwhile.

Option: A Confidence: confident Limits: small

### Q3: C, first answer

#### As the user

After this change, cancelling **Delete recipe anyway?** leaves my working recipe snapshots intact, and an ordinary
network failure during deletion keeps any surviving build usable instead of forcing a paid rebuild. In the rare case
where Tensorlake drops a deletion reply while still deleting the snapshot in the background, Delete already fails and
tells me there was a problem, though it might not add a warning that launching a sandbox from the recipe could fail
before I retry Delete.

#### Decision

Leave everything else as it stands.

#### Why

Beyond Q1 and Q2, the report's only remaining leftover is that if Tensorlake still lists a snapshot with an in-progress
deleting status right after a dropped delete reply, Farhelm keeps the snapshot without adding "Starting a sandbox from
this recipe may fail." Hitting that requires an unverified Tensorlake status during a lost-reply race, followed by
keeping the recipe and launching from it instead of retrying Delete. No data is lost, nothing bills unseen, and the next
Delete settles it. Guarding `Ok(Settled::Reached(info))` on `info.status == SnapshotStatus::Completed` in
`delete_current` would be small, but isn't worth a standalone change for a speculative API status that only tweaks one
sentence on an already-failed Delete.

The other behaviors noted in the report—deleting the prepared snapshot before the built one, keeping snapshot records
across restarts after an inconclusive check, and needing retry after a crash or failed local write—are either the safest
ordering or inherent limits.

#### What the user would still run into

- After a lost delete reply, if Tensorlake reports a transitional deleting status, the error omits the extra launch
  warning until the next Delete (avoidable by checking snapshot status, but speculative and minor).
- After an inconclusive lost-reply check, restarting Farhelm leaves the recipe looking normal until you launch or retry
  Delete (avoidable with a new persisted flag, but small).
- A crash or failed disk write mid-delete still leaves cleanup pending, and a surviving build may need re-preparing if
  only the prepared copy was deleted (necessary).

#### Doubts

None.

Option: A Confidence: confident Limits: small

### Q3: C, final answer

#### As the user

I delete a cloud recipe and the connection drops partway through. Farhelm tells me deletion failed and keeps the recipe.
I'd normally press Delete again and let it finish. If I instead ignore the failure and try to start a sandbox from that
recipe while Tensorlake is finishing the deletion in the background, starting the sandbox fails—not surprising right
after a failed Delete, and none of my work is lost.

#### Decision

Leave everything else as it stands.

#### Why

Member B notes that Tensorlake's `restart` API documents a conflict when a snapshot is being deleted, showing Tensorlake
can have an in-progress deletion state. However, nobody has verified what `GET /snapshots/{id}` returns during that
state—it may return 404 or still report `completed`, in which case checking `info.status == SnapshotStatus::Completed`
in `delete_current` wouldn't even trigger.

Even though adding that guard in `delete_current` is only a few lines (`SnapshotStatus::Unknown` already catches
unrecognized status strings), it isn't worth a standalone follow-up change. It alters no persisted state, no retry
behavior, and no billing safety; the entire payoff is appending "Starting a sandbox from this recipe may fail" to an
error message that already told the user Delete failed, in the narrow case where a dropped DELETE reply hits an
unverified transitional status and the user then chooses to launch from the recipe instead of retrying Delete.

#### What the user would still run into

- After a lost delete reply, if Tensorlake reports a non-completed transitional status, the Delete failure omits the
  extra launch warning until the next Delete (avoidable by checking `info.status`, but speculative and minor).
- After an inconclusive lost-reply check, restarting Farhelm leaves the recipe looking normal until launched or deleted
  again (avoidable with a new persisted flag, but small).
- A crash or failed disk write mid-delete still leaves cleanup pending, and a surviving build may need re-preparing if
  the prepared copy was already deleted (necessary).

#### Doubts

None.

#### What changed

Nothing changed. Member B's Tensorlake `restart` citation shows a deleting state exists internally, but doesn't
establish what `GET /snapshots/{id}` returns, and tweaking one sentence on an already-failed Delete doesn't justify a
separate change.

Option: A Confidence: confident Limits: small

## Maintainer review

No reason given.
