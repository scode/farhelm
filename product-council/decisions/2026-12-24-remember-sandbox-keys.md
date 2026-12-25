# Should Farhelm close the remaining gaps where something of yours is lost, exposed, left running or left billing?

- Outcome: confident
- Reserved: yes, leaving a gap open risks losing the user's data
- Asked by: triage of 16 findings about lost, exposed or still running things, 2026-12-24
- Commit: 230cbcdb142d8aa3223a11827d19fd2810c38fbc
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree (2026-12-24)

## The question

In each of these cases Farhelm loses something, or reports that all is well while something is still running, still
costing money, or readable where you didn't expect it. For example:

- You save a key for a different Tensorlake account. Farhelm decides that your old sandboxes were deleted elsewhere and
  suggests deleting their entries. They keep running and billing in the old account, and Farhelm no longer shows them.
- The agent's own terminal is lost while a dev server runs in a shell tab. A message offering to restart it covers the
  whole session, so you can't reach the tab until you restart the agent.
- You quit in the moment a settings export with credentials is being written. A hidden, partly written copy can stay in
  the folder you chose.
- On a Mac you delete a session in which you ran something with sudo. Farhelm says that everything was stopped, but that
  command can keep running.
- You give a host an alias so that its address doesn't show. When it can't be reached, the card over its sessions can
  show the address anyway.

The address behind an alias shows up in ordinary use. The others are rare or very rare. The largest, switching
Tensorlake accounts while sandboxes exist, takes a deliberate but reasonable step.

The choices were to close all sixteen with the smallest fix for each (A), to close only the seven that aren't very rare
(B), or to leave them (C). For the Tensorlake key, the smallest fix was a warning when you save the new key. After the
council's first answers a fourth choice was added: close all sixteen, and also remember which key each sandbox belongs
to (D).

## As the user

I switch Tensorlake, the service that runs my cloud sandboxes, to my work account. A week later my old sandboxes read
“deleted outside Farhelm”, so I remove the entries. My files are still there and I'm still paying, and I've lost the
only list of them. A warning I clicked away a week ago wouldn't help. If I only replaced an old key with a new one for
the same account, I'd expect nothing to change.

## Decision

Close all sixteen, and make Farhelm remember which key belongs to each sandbox (D). The same goes for the sandbox images
it is building and the ones it has saved, because they cost money too:

- When Tensorlake says that it can't find a sandbox, Farhelm takes that as deleted only if it asked with a key that has
  reached this sandbox before. Otherwise it keeps the entry.
- Farhelm checks sandboxes that already exist once with the saved key, and remembers it if it works.
- Saving a key that can't see some of your sandboxes names them and asks first. A new key for the same account just
  works.
- If the old key is gone for good, you can choose to forget an entry, after a warning that the sandbox may still exist
  and cost money. Farhelm never does that by itself.

In the other examples: shell tabs stay usable when the agent's terminal is lost, a half-written export with credentials
is cleaned up when you quit, Farhelm says when something started with sudo may still be running, and an alias hides the
address everywhere.

What you would still run into:

- Farhelm handles one Tensorlake account at a time. To clean up older sandboxes you normally put the old key back. This
  is avoidable but small, because supporting several accounts is a lot of work for few people.
- A sandbox that was deleted elsewhere before Farhelm had checked the key has to be forgotten by hand. This is
  necessary.
- On a Mac, Farhelm can't stop programs started with sudo, only warn. This is necessary.
- A power cut in the middle of an export can still leave a partial file. This is necessary.

## Why

The worst case is a sandbox full of work that Farhelm calls deleted. A warning on saving the key doesn't prevent that,
because the false answer comes later. Remembering the key does, and it holds however Tensorlake answers for another
account's sandbox, which nobody has tested: a creation that was never confirmed is looked up by name and would be
forgotten either way. All sixteen are roughly 1,350 lines; the share of the key is a rough guess. Farhelm already takes
the same care when it cleans up leftovers after a key change.

## Where the members differed

The script saw different letters in the first round, but all three already wanted all sixteen and more for the key than
A offered. They differed on how: one only marked entries when a key was replaced, one took it as given that existing
sandboxes stay unprotected, and one asked what happens when the old key is gone. The chair added D and the fact that a
successful answer under the current key proves that it reaches a sandbox. In the second round all three chose D. The
best argument against it is that the main case depends on how Tensorlake answers, which is unknown.

## Members' answers

### A, first answer

#### As the user

I switch Tensorlake from my personal account to my work account. My old sandboxes now read "deleted outside Farhelm",
and I'm told to delete the entries. I do, and Farhelm reports success. My files are still there, still billed, and I've
lost the only list of them. I'd be furious.

I'd also be annoyed to lose sight of a running dev server because the agent beside it died, or to see an address I hid
while sharing my screen.

#### Decision

Close all 16, but do more than warn about the Tensorlake key:

- Saving a key that can't see my existing sandboxes and recipe snapshots names them and asks first.
- If I continue, their entries say they belong to the previous key. Farhelm won't call them deleted or forget them until
  that key is back.

On a Mac, if something started with sudo survives, Farhelm names it instead of claiming everything stopped. Delete still
finishes.

#### Why

A warning I clicked through last week doesn't make today's "deleted" true. Farhelm already refuses to import settings
while sandboxes exist, and already ties leftover cleanup to its original key. Marking the affected entries extends that
without general support for several accounts.

Most of the rest are small and fail silently. Existing rulings favor closing such gaps.

#### What the user would still run into

- **One Tensorlake account at a time:** older sandboxes need their old key back. Supporting several accounts would
  remove this, but few people need it.
- **Programs started with sudo on a Mac:** Farhelm can't end them, only name them. This is necessary, because macOS
  doesn't let it.

#### Doubts

Nobody checked whether Tensorlake answers "not found" for another account's sandbox. If it answers "not allowed",
entries already survive. Whether the low-memory killer would pick Farhelm is also unverified, but that fix is one line.

Option: other Confidence: confident Limits: small

### A, final answer

#### As the user

I switch Tensorlake to my work account. A week later my old sandboxes read "deleted outside Farhelm", so I remove the
entries. My files are still there and still billed, and I've lost the only list of them. I'd be furious, and a warning I
clicked through a week ago wouldn't help.

If I only replaced an old key with a new one for the same account, I'd expect nothing to change.

#### Decision

Option D: fix all 16, and make Farhelm remember which key reaches each sandbox, unfinished build and snapshot. "Not
found" counts as deleted only under a key known to have reached it. Two additions:

- **Existing sandboxes:** after the update, Farhelm asks about each one once with the saved key. If the key reaches it,
  Farhelm records that.
- **When no key can confirm a deletion:** I can choose "Forget this entry". It names what may still exist and be billed.
  Farhelm never does this by itself.

#### Why

1. **Does it hold either way?** Yes. If Tensorlake answers "not found", D prevents a false deletion. If it answers "not
   allowed", entries survive today but can never be removed, and Forget solves that. The lookup by name goes wrong
   either way.
2. **Existing sandboxes** aren't a necessary limit, because a successful answer is the missing proof. The same check
   covers a new key for the same account.
3. **A lost key** is the same dead end as Q5's vanished host, so it gets the same way out.

Farhelm deliberately allows no way around a missing key today, so that nothing bills unseen. An explicit choice that
names the cost respects that reason.

#### What the user would still run into

- **A sandbox deleted elsewhere before Farhelm confirmed the key:** I have to use Forget. This is necessary, because
  nothing shows which account it was in.
- **One account at a time:** older sandboxes need their old key back. Supporting several accounts would remove this, but
  few people need it.
- **Programs started with sudo on a Mac:** Farhelm can only say they may still run. This is necessary.

#### Doubts

The low-memory protection is unproven, but it's one line. The cost of D is a rough guess.

#### What changed

My first answer marked entries only when a key was replaced. B and C are right that recipe snapshots, unfinished builds
and automatic retries need the same protection, and recording the key covers them all. I took the Forget option from C.
I disagree with C that older sandboxes must stay unprotected.

Option: D Confidence: confident Limits: small

### B, first answer

#### As the user

I replace a cloud key because I'm moving projects. A week later, Farhelm tells me my old sandboxes have disappeared. I
remove their entries, then discover on my bill that they're still running.

I would also be furious if losing an agent's terminal meant losing access to a perfectly healthy shell where I had a
server running.

#### Decision

Close all sixteen gaps, with one change to A. Warn about affected cloud resources before changing keys, and keep
tracking them until Farhelm can establish that cleanup succeeded in the right account.

#### Why

A warning at Save won't help when cleanup retries automatically after I reopen the app. Nor does naming sandboxes cover
recipe snapshots and unfinished builds that can also cost money.

Farhelm already checks which key authorized cleanup of some leftover resources. Extend that protection to ordinary
deletion and recipe cleanup. Allow replacement keys that can establish access to the same resources.

The other fixes deserve the same scrutiny, including preserving accepted messages and history, keeping surviving tabs
usable, protecting exports and reporting incomplete process cleanup. The consequences justify modest fixes even where
the trigger is unlikely.

#### What the user would still run into

If the original account is inaccessible, Farhelm may be unable to verify cleanup. Say what might still be billing and
how to regain access.

Farhelm cannot always stop a program running with greater privileges. It should report that uncertainty. Linux can still
kill processes under severe memory pressure.

#### Doubts

The repository doesn't establish how Tensorlake answers requests for another project's resources, or how effectively the
proposed Linux service setting would protect sessions. I wouldn't promise either outcome without checking.

Option: other Confidence: unsure Limits: necessary

### B, final answer

#### As the user

I replace an expired Tensorlake key. I expect everything to keep working if the new key reaches the same account. If I
accidentally paste my work key instead, I want to find out before Farhelm loses track of my personal sandboxes.

If I've permanently lost access to the old account, I still need a way to clear those entries.

#### Decision

Choose D. Accept a replacement key that demonstrably reaches the existing resources, and provide an explicit Forget
action when cleanup cannot be verified, warning that the named resources may still exist and cost money.

#### Why

The decision holds regardless of how Tensorlake answers requests from another account. The unresolved creation case
already demonstrates why absence under a different key is insufficient evidence.

For existing installations, establish the association through successful lookups of recorded resource IDs. Do the same
when rotating keys. A matching name alone is insufficient. Keep resources whose ownership remains uncertain until access
is established or the user explicitly forgets them.

Apply the same rule to automatic retries after reopening Farhelm. Saving a different key must never silently authorize
abandoning earlier resources.

#### What the user would still run into

Without access to the original account, Farhelm cannot establish whether an unseen resource still exists. Forgetting it
cannot stop billing.

Managing two accounts simultaneously would avoid switching keys, but that adds substantial complexity for people
deliberately dividing their work between accounts.

Farhelm may also lack permission to stop privileged programs. It must report incomplete cleanup.

#### Doubts

The effectiveness of the Linux memory-pressure protection remains unverified. Its modest cost justifies trying it.

#### What changed

The pending creation case settles my concern about Tensorlake's precise response. Successful lookups also give existing
installations and rotated keys a practical recovery path. C's explicit Forget action closes the remaining dead end.

Option: D Confidence: confident Limits: small

### C, first answer

#### As the user

If I switch my Tensorlake API key to another account while sandboxes exist, and Farhelm later tells me they were
"deleted outside Farhelm" and forgets them when I click Delete—or silently forgets them on an automatic startup
retry—those sandboxes and snapshots keep running and billing invisibly. Similarly, if an agent terminal dies while my
dev server is still running in a shell tab, covering the whole session with a recovery card locks me out of my live tab.
And if Farhelm reports a session stopped, uninstalled, or exported cleanly while `sudo` commands keep running, tunnel
ports stay open, credentials spill to shared temp storage, or a host's real address appears behind my alias, I lose
trust in it.

#### Decision

Close all 16 gaps, keeping shell tabs reachable when an agent's terminal dies. For Tensorlake keys, go further than
Option A: warn and name existing sandboxes and recipes when saving a different key, and also remember which key created
each sandbox and recipe artifact so a "not found" answer under another key never counts as proof of deletion (including
on automatic startup retries), while a rotated key for the same account still works on live sandboxes and an explicit
Forget option handles ones already deleted there.

#### Why

Every item involves lost prompts/history, credential exposure, silent cloud billing, or processes left running after
Farhelm claimed they stopped; the nine very-rare fixes add only ~480 lines total. Option A's warn-only Tensorlake fix
leaves an avoidable trap: once you proceed past the warning, Farhelm's own "deleted outside Farhelm" prompt, Delete,
recipe cleanup, and automatic startup seal retries (`finish_sealed_environment`) still accept 404 as deletion and drop
the record. Leftover cleanup (`orphans.rs`) already stores a 32-byte key digest for this exact reason; reusing that hash
on `TensorlakeBinding` and recipe artifacts fixes the root cause without building a multi-account system.

#### What the user would still run into

- On a Mac or unscoped Linux session, Farhelm cannot kill root-owned `sudo` processes and can only warn that they may
  still be running (necessary: OS permissions).
- A sudden power loss or force-kill mid-export can still leave a private partial export file on disk (necessary: no
  shutdown handler runs).
- Sandboxes created before key-hash tracking lack a stored hash until recreated (necessary: historical records don't
  have it).

#### Doubts

Whether Tensorlake returns 404 or 401/403 for another project's sandbox ID is still unverified live, though leftover
cleanup and pending-create name lookups already assume 404, and checking the key hash is cheap and safer either way.

Option: other Confidence: confident Limits: necessary

### C, final answer

#### As the user

I switch my Tensorlake API key to another account while sandboxes exist. Later Farhelm tells me they were "deleted
outside Farhelm", and Delete—or an automatic startup retry—removes them while they keep running and billing in the old
account. I also lose access to a live dev server in a shell tab when the agent beside it dies, see a hidden host address
behind an alias, or am told everything stopped while `sudo` commands or local tunnel ports remain.

#### Decision

Close all 16 gaps (Option D). For Tensorlake keys: record which key created each sandbox, unfinished build, and snapshot
(backfilling existing ones whenever the current key reaches them, and before a key swap), warn and name affected
resources before saving a key that can't see them, and never treat "not found" under another key as deletion. A rotated
key for the same account still works on live sandboxes. If an old key is gone for good—or a rotated key can't confirm an
already-deleted sandbox—an explicit "Forget" confirmation removes the local entry after warning that Farhelm did not
stop billing in Tensorlake.

#### Why

This holds whichever way Tensorlake answers for another project's ID: even if Tensorlake returns 401/403 for saved IDs,
pending creates looked up by name after 15 minutes still get an empty answer and are forgotten under another key, and
without key tracking and Save-time warnings users still get stranded without a clear explanation. Recording a key digest
extends `orphans.rs`'s existing check to `TensorlakeBinding` and recipe artifacts without adding multi-account support.
Backfilling pre-existing entries on successful checks removes the upgrade gap. Adding an explicit Forget path avoids
stranding users whose old key is revoked.

#### What the user would still run into

- **One Tensorlake account at a time:** cleaning up older sandboxes normally requires restoring the previous key (small:
  multi-account support would remove this, at high complexity for few users).
- **Programs started with `sudo` on a Mac:** Farhelm can only detect and warn about them (necessary: OS permissions).
- **Hard crash mid-export:** a power cut or force-kill can still leave a private partial export file (necessary: no
  shutdown handler runs).

#### Doubts

None.

#### What changed

Adopted the chair's Option D, dropped my claim that pre-existing sandboxes lacking a recorded key are a necessary limit
(the chair rightly noted Farhelm can backfill them on any successful check under the current key), spelled out the
explicit Forget escape hatch when an old key is gone for good, and changed Limits to `small` because Member A rightly
flagged one-account-at-a-time as an avoidable small limit.

Option: D Confidence: confident Limits: small

## Maintainer review

The maintainer agreed and gave no reason.

In triage the maintainer chose to close them all and remember which key each sandbox belongs to.
