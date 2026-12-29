# How should Farhelm stop deleting a failed Tensorlake sandbox from hitting a forgotten sandbox in another project?

- Outcome: confident
- Reserved: yes, a collision can terminate an unrelated running sandbox and its sessions in another Tensorlake project
- Asked by: triage of cross-project-pending-host-name.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-28

## The question

You have a running Tensorlake sandbox host under one API key. You switch Tensorlake settings to another project's API
key, delete that host from the Hosts list, and choose Forget when Farhelm warns it cannot confirm deletion — leaving
that sandbox running in the first project. Still using the second project's key, you add a new Tensorlake sandbox host
with the same name, and creation times out before Tensorlake replies, so Farhelm never learns the new sandbox's ID.
Later you switch back to the first project's API key and delete the failed host.

Because Farhelm has no sandbox ID for the failed host, it looks up the sandbox by its generated name (which ends in only
four random hexadecimal characters) using the currently saved API key. If the failed creation happened to draw the same
four-character suffix as the forgotten host (a 1-in-65,536 chance per same-named forgotten host), Farhelm finds the
forgotten sandbox in the first project, terminates it and all its sessions, deletes its snapshots, and removes the
failed entry from the Hosts list — leaving any sandbox actually created in the second project untracked and still
billing.

The choices were:

- lengthen the random suffix in generated sandbox names (from 4 to 12 hexadecimal characters) so accidental collisions
  become practically impossible while keeping key rotation within the same project working;
- require the original API key when recovering an unconfirmed sandbox by name (offering Forget instead if the saved key
  changed);
- do both;
- accept this rare collision in Farhelm's written rules;
- change nothing.

## As the user

I switch between two Tensorlake projects and reuse familiar host names. I leave an older sandbox running in one project
after choosing Forget, try to create a same-named sandbox in the second project and hit a timeout, and later switch back
to the first project's key to clear out the failed entry. I expect Farhelm to remove only the failed attempt, never to
destroy my live sandbox and its sessions in the first project. If I simply replaced an expired API key for the same
project, I expect cleanup of that failed sandbox to keep working.

## Decision

Lengthen the random suffix in generated Tensorlake sandbox names from 4 to 12 hexadecimal characters while staying
within Tensorlake's name length limit, and keep name-based recovery working after rotating an API key within the same
project, including for failed creations started before the update.

What remains:

- Long host names lose eight readable characters in Tensorlake's own sandbox list (the readable part caps at 32
  characters instead of 40). This is avoidable only by using a shorter suffix, and it is small because Farhelm still
  displays the full host name everywhere.
- Failed creations left unresolved across the update keep their old 4-character suffix until cleared, and new names
  still carry a roughly 1-in-281-trillion theoretical chance of matching. Both are avoidable by requiring the original
  API key for pre-upgrade entries or for all name-based recovery, and both are small because hitting the pre-upgrade
  case requires an already-unresolved creation spanning the update that already collided with a forgotten same-named
  sandbox in another project.
- When the other project's API key is saved, Farhelm still cannot confirm what happened to the failed sandbox, so the
  user must switch back to the right key or choose Forget. Supporting multiple Tensorlake accounts at once would avoid
  this; the limitation is small, and multi-account support was already judged too much work for too few users.

Requiring the original API key for name-based recovery (alone, with longer names, or only for pre-upgrade entries) was
turned down because it breaks cleanup when a user rotates an expired API key within the same project, which Farhelm is
meant to support.

## Why

Destroying an unrelated running sandbox and its sessions is severe enough to fix even at long odds, and 4 random hex
characters (1 in 65,536 per same-named forgotten host, and worse across forgotten session sandboxes sharing a recipe
name) is too short for a name used as an identity. Twelve hex characters cuts collision odds to roughly 1 in 281
trillion while preserving same-project key rotation, consistent with the 2026-12-24 ruling
(`product-council/decisions/2026-12-24-remember-sandbox-keys.md`).

The change is tiny (~20–40 lines): `sandbox_name` in `crates/farhelm-helm/src/provisioning/tensorlake_add.rs` already
draws from a UUIDv4 for both `farhelm-host-` and `farhelm-sess-` names, so widening the suffix from 4 to 12 hex
characters and trimming the readable slug cap from 40 to 32 bytes stays within Tensorlake's 63-byte limit. Branching
name-recovery paths (`key_check`, setup, Suspend, Resume, Delete in `reach.rs` and `hosts.rs`) on suffix length or
`binding.key` would permanently complicate recovery for a shrinking set of pre-upgrade unresolved entries and strand
legitimate sandboxes after same-project key rotation.

## Where the members differed

In Round 1, A and C chose Option A (lengthen the random suffix), while B chose `other`: widen the suffix for new
sandboxes and require the original API key fingerprint for already-existing pre-upgrade creations that still had old
4-hex names. In Round 2, B moved to Option A after weighing the diminishing pre-upgrade exposure against permanently
complicating every recovery path and breaking same-project key rotation for those entries. The best argument against
Option A alone is that pre-upgrade unresolved creations keep their 4-hex names and `binding.key` is already passed into
`reach.rs`, so those entries remain exposed until cleared.

## Members' answers

### A, first answer

#### As the user

I moved to another Tensorlake project, left an old sandbox running there, and tried to make a new one with the same
name. That failed. Later, back on the old key, I clear out the failed entry. I expect it to remove only the failed
attempt. If it destroyed my old sandbox and its sessions, I'd be furious, and I could never have guessed why.

#### Decision

Give every sandbox Farhelm creates a name that can't realistically match another one, so deleting a failed entry never
reaches a different sandbox. Replacing a key within the same project keeps working as it does today.

#### Why

The harm is severe, but it needs a forgotten sandbox, the same host name, an unanswered creation, a switch back and a
1-in-65,536 match. Normally I'd leave something that unlikely alone. Here the fix is close to one constant, and it
removes the cause: a name used as an identity is too short to be one.

I checked the length limit. Names can already reach 63 characters, so the readable part must shrink from 40 to about 32
characters. Sandboxes made for single sessions use the same naming code, so they benefit too.

Requiring the original key (B or C) adds almost nothing once names are unique. It would also break something the
maintainer's earlier ruling expects to work: replacing a key for the same account.

#### What the user would still run into

- With the old key saved, Farhelm can't confirm what happened to the failed sandbox. I must put the newer key back or
  choose Forget. Supporting several accounts at once would remove this, but that was already judged too much work for
  few people.
- Very long host names are cut slightly shorter in Tensorlake's own list. Few would notice.

#### Doubts

A creation still unanswered during the update keeps its short name. That is negligible.

Option: A Confidence: confident Limits: small

### A, final answer

#### As the user

I moved to another Tensorlake project, left an old sandbox running there, and failed to make a new one with the same
name. Later, back on the old key, I clear out the failed entry. I expect it to remove only the failed attempt, never my
old sandbox and its sessions. If I merely replaced an expired key for the same project, I expect cleanup to keep
working.

#### Decision

Give every new sandbox a name that can't realistically match another one. Replacing a key within the same project keeps
working for every entry, including ones created before the update.

#### Why

The harm is severe, and the fix is close to one constant. Sandboxes made for single sessions use the same naming code,
so they're covered too.

B's extra rule would protect only creations that failed without an answer before the update and are still uncleared.
Each would also need a forgotten sandbox with the same name in another project, a switch back to that key, and the
1-in-65,536 match. That group is tiny and shrinks to nothing.

In return, B adds a rule about old names to setup, Suspend, Resume and Delete, and it would stay in the code long after
anyone needs it. It would also hurt a likelier case: someone who replaced an expired key for the same project could no
longer clean up such an entry normally.

#### What the user would still run into

- With the other project's key saved, Farhelm can't confirm what happened to the failed sandbox. I must put the right
  key back or choose Forget. Supporting several accounts at once would remove this, but that was already judged too much
  work for few people.
- A failed creation from before the update keeps its short name and the old, very small risk until it's cleared. B's
  rule would remove that. A typical user would never meet it.
- Long host names are cut slightly shorter in Tensorlake's own list.

#### Doubts

None.

#### What changed

Nothing in the decision. B is right that old names stay exposed, and I now list that as a limit. The number of people
affected doesn't justify a lasting special case that also makes ordinary key replacement worse.

Option: A Confidence: confident Limits: small

### B, first answer

#### As the user

I switch between work and personal Tensorlake projects and reuse familiar host names. If I delete a host that failed to
start, I expect my other project's running sandbox to be safe. If I replace an expired key for the same project, I
expect to be able to finish cleaning up.

#### Decision

Give new sandboxes much longer random names and keep recovery working across key rotations. For existing failed
creations with the old short names and no known sandbox ID, require the original key for recovery.

#### Why

Losing an unrelated running sandbox is serious enough to fix even at long odds. More randomness makes accidental
collisions negligible without penalizing ordinary key replacement. Shortening the readable portion of the generated name
makes room within Tensorlake's length limit.

A alone leaves existing outstanding creations exposed. Their names cannot be changed retrospectively. Farhelm already
remembers which key sent a creation request, when known. Use that evidence for old short names consistently across key
checks, setup, Suspend, Resume and deletion. Otherwise another operation can establish the wrong sandbox ID before
Delete.

#### What the user would still run into

Someone who lost the original key to an outstanding old creation, or whose creation predates key recording, might have
to inspect Tensorlake themselves and explicitly forget the entry. Removing that inconvenience would require independent
evidence of the originating project. It affects a limited upgrade population with unresolved creations.

New random names still offer probabilistic protection against accidental collision. With sufficiently long names that
risk is negligible.

#### Doubts

None.

Option: other Confidence: confident Limits: small

### B, final answer

#### As the user

I switch between personal and work Tensorlake projects and reuse familiar host names. Deleting a failed attempt to
create a work sandbox should never destroy my personal sandbox. Equally, replacing an expired key for the same project
shouldn't strand a sandbox I'm still paying for.

#### Decision

Use substantially longer random suffixes for new sandboxes. Keep recovery working across key rotations, including for
outstanding creations from before the upgrade.

#### Why

The consequences of a collision justify making generated names much more distinctive. Twelve random hex characters
reduce the chance of a match to roughly one in 281 trillion per otherwise identical name. Both standalone and session
sandboxes benefit.

The extra protection I originally proposed would apply only to creations already outstanding at upgrade. It would
complicate every operation that can recover their identities and could strand legitimate sandboxes after a key rotation.

#### What the user would still run into

An outstanding creation from before the upgrade retains its original collision risk. Avoiding that would require
checking the original key for those entries. The exposure requires an unresolved creation spanning the upgrade, a
matching forgotten sandbox in another project and a switch back to that project.

New names retain a negligible collision risk. Long host names also lose eight readable characters in Tensorlake's
generated names. Farhelm's display names remain unchanged.

#### Doubts

None.

#### What changed

A persuaded me to weigh the remaining exposure against the inconvenience of refusing legitimate recovery. The old naming
scheme stops producing new collisions immediately. Special handling would permanently complicate recovery for a
diminishing population of unresolved creations.

Option: A Confidence: confident Limits: small

### C, first answer

#### As the user

I use Tensorlake sandboxes across two accounts or projects. I switch keys, forget an older sandbox that still runs in
project A, then try to add a same-named sandbox in project B and creation times out before finishing. Later I switch
back to project A's key and delete the failed host from project B. I expect Farhelm to fail to confirm deletion and
offer Forget—never to kill my live sandbox and its running sessions in project A. On the other hand, if I simply
replaced an expired key with a new key for the same project, I expect deleting that failed sandbox to keep working
normally.

#### Decision

Widen the random suffix in generated Tensorlake sandbox names (for example from 4 to 12 hex characters) while keeping
them within Tensorlake's length limit, so name-based recovery keeps working after rotating a key in the same project
while accidental cross-project collisions become practically impossible.

#### Why

A 1-in-65,536 collision chance per same-named forgotten sandbox—and worse across forgotten session sandboxes sharing a
recipe name—is far too high when the consequence is terminating an unrelated live sandbox and deleting its snapshots.
Widening the suffix in `sandbox_name` (`tensorlake_add.rs`, which already generates a UUIDv4 and covers both
`farhelm-host-` and `farhelm-sess-`) from 4 to 12 hex characters while trimming the readable slug cap from 40 to 32
stays within the 63-byte limit, takes ~20–40 lines, and cuts collision odds to ~1 in 281 trillion. Requiring the exact
original API key (Options B and C) would break cleanup after rotating a key within the same project, going against the
2026-12-24 ruling that a new key for the same account should keep working seamlessly.

#### What the user would still run into

- **Slightly shorter readable names in Tensorlake:** The readable part of the generated sandbox name caps at 32
  characters instead of 40. Avoidable only by using a shorter suffix; small, since Farhelm shows the full host name
  everywhere.
- **Theoretical 1-in-281-trillion collision (or a pre-upgrade pending create already colliding with a forgotten 4-hex
  sandbox):** Avoidable by Option B/C (refusing name recovery under another key), at the cost of breaking same-project
  key rotation; small.

#### Doubts

None.

Option: A Confidence: confident Limits: small

### C, final answer

#### As the user

I use Tensorlake sandboxes across two accounts or projects. I switch keys, forget an older sandbox that still runs in
project A, then try to add a same-named sandbox in project B and creation times out before finishing. Later I switch
back to project A's key and delete the failed host from project B. I expect Farhelm to fail to confirm deletion and
offer Forget—never to kill my live sandbox and its running sessions in project A. On the other hand, if I simply
replaced an expired key with a new key for the same project, I expect deleting that failed sandbox to keep working
normally.

#### Decision

Widen the random suffix in generated Tensorlake sandbox names (for example from 4 to 12 hex characters) while staying
within Tensorlake's length limit, so name-based recovery keeps working after rotating a key in the same project while
accidental cross-project collisions become practically impossible.

#### Why

A 1-in-65,536 collision chance per same-named forgotten sandbox—and worse across forgotten session sandboxes sharing a
recipe name—is far too high when the consequence is terminating an unrelated live sandbox. Widening the UUIDv4 suffix in
`sandbox_name` (`tensorlake_add.rs`, shared by `farhelm-host-` and `farhelm-sess-`) from 4 to 12 hex characters while
trimming the slug cap from 40 to 32 bytes stays within Tensorlake's 63-byte limit, takes ~20–40 lines, and cuts
collision odds to ~1 in 281 trillion. Requiring the original key for all name recovery (Options B and C) breaks cleanup
after same-project key rotation, contrary to the 2026-12-24 ruling.

#### What the user would still run into

- **Slightly shorter readable names in Tensorlake:** The readable slug caps at 32 characters instead of 40. Avoidable
  with a shorter suffix; small, since Farhelm shows the full host name.
- **Pre-upgrade unresolved creations keep their 4-hex names (plus the 1-in-281-trillion theoretical match):** Avoidable
  via Member B's legacy key-matching branch or Options B/C; small, because hitting the pre-upgrade case requires an
  already-collided, unresolved creation sitting across the upgrade.

#### Doubts

None.

#### What changed

Held Option A. Member B's strongest point is that pre-upgrade unresolved creations keep their old 4-hex names and
`binding.key` is already passed into `reach.rs`. That doesn't justify branching every name-recovery path (`key_check`,
setup, Suspend, Resume, Delete) on suffix length forever: hitting it requires an already-unresolved creation that
already suffered a 1-in-65,536 collision before upgrading, and branching breaks same-project key rotation for those
entries.

Option: A Confidence: confident Limits: small

## Maintainer review

The maintainer agreed and wrote: "Simple fix, and the short length of this thing has been bothering me for quite a
while." In triage they chose "Lengthen the random suffix (4 → 12 hex chars)", matching the council's decision with
nothing left out.
