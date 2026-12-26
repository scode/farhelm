# Should Farhelm check for Git worktrees before trashing a checkout?

- Outcome: tentative
- Reserved: yes, possible loss of work or unintended access
- Asked by: triage of `trashed-checkout-breaks-its-git-worktrees.md`
- Commit: 0ec6dee808d0d9e7eda02aabd11fdcc698bd45f0
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: disagree 2026-12-26

## The question

Should Farhelm check for Git worktrees before trashing a checkout? The existing policy avoids repository inspection.
Later cleanup can permanently erase objects shared by other folders.

## As the user

Moving the main checkout can break Git in a linked folder outside it. Later emptying Trash can remove objects that
folder still needs.

## Decision

Keep the checkout in place for known linked worktrees or a failed check and name the folders. Recheck before permanent
cleanup and ask about known or uncertain links, allowing an informed override. A majority would allow reversible moves
for apparently missing folders.

## Why

A generic warning invites habit. A permanent block would strand stale registrations. An unmounted drive can look like a
deleted folder, so even a reversible move could break work until repaired.

## Where the members differed

The members moved from blocking or warning to keeping active checkouts and allowing informed cleanup. They still
differed over absent folders, so the matching votes conceal a real distinction. The maintainer's options were expanded
after debate to include Protect known dependencies and Keep and recheck.

## Members' answers

### A, first answer

#### As the user

My agent made a second working folder beside the checkout with `git worktree`, and I'm working there in another session.
The first session is finished, so I delete it. Suddenly every Git command in the second folder fails, and nothing links
that to the Delete. If I later empty the trash, commits I made there and never pushed are gone. I'd care a lot. I'd want
Farhelm to leave the checkout alone while something depends on it.

#### Decision

Delete the session, but leave its checkout where it is while another existing folder depends on it, and say which
folder. Permanent deletion from the trash likewise refuses such a checkout and names the folder.

#### Why

Nothing breaks, and there's no new question to answer. A general warning (A) would appear on nearly every checkout
Delete, where it rarely applies, and people would stop reading it. Naming the folders and then proceeding (B) still
offers a choice almost nobody wants.

It should also cost less than B. Git records each linked folder inside the checkout, so Farhelm can read a few small
files without running Git. Delete can already leave a checkout in place and report why. The rule against inspecting
repositories needs a narrow exception, which enforces no Git workflow and changes nothing in the repository. Records of
folders that no longer exist are ignored.

#### What the user would still run into

- A kept checkout doesn't reach the trash later, so the user removes it by hand. This is avoidable by continuing to
  track it, but small: it costs disk space, and the notice gives its location.
- To delete a blocked checkout from the trash, the user must first remove the dependent folder. This is necessary to
  protect its commits.
- A folder can borrow from the checkout without the checkout having any record of it, as with a shared clone. Farhelm
  can't warn about those. This is necessary, because the checkout doesn't hold that fact.

#### Doubts

Jujutsu workspaces can depend on a checkout in the same way. I didn't check whether their locations are recorded
reliably. If they are, they should get the same protection. How often agents create worktrees beside a managed checkout
is also unknown.

Option: other Confidence: confident Limits: small

### A, final answer

#### As the user

I delete a finished session while another agent works in a folder linked to its checkout. I expect that agent to carry
on. Later I want the disk space back without hunting for a forgotten folder, and without destroying commits on a drive
that happens to be unplugged.

#### Decision

**Deleting the session** always succeeds. What happens to its checkout depends on the linked folder:

- **It exists:** the checkout stays, and a notice names both folders.
- **It was deleted:** the checkout moves to the trash as usual. Farhelm assumes this when the place that held the folder
  is still there and Git hasn't marked the folder as protected.
- **Its whole location is missing, as with an unplugged drive, or the check failed:** the checkout stays, and the notice
  says why.

**Kept checkouts** are listed in the Trash window as kept, not trashed, so they can be deleted later.

**Permanent deletion**, including a single row, checks again. If any linked folder exists, is missing or can't be
checked, Farhelm names it, says what it couldn't determine, warns about unpushed commits and asks, starting on Cancel.
The user can go ahead.

#### Why

Moving a checkout loses no commits, so a sensible guess is enough there. Permanent deletion can't be undone, so any
doubt deserves a question. Allowing an informed override keeps old records from making a checkout impossible to delete.

This needs only a narrow, read-only exception to the no-inspection rule. Listing kept checkouts adds some work, but
agents may create linked folders often, and forgotten checkouts are large.

#### What the user would still run into

- An old record of a deleted folder can cause an unnecessary question before permanent deletion. This is necessary,
  because Farhelm can't be sure the folder is gone for good.
- Some unplugged drives leave an empty folder behind, so the checkout may be moved and Git there may need repair. This
  is necessary for the same reason, and no commits are lost.
- Shared clones that the checkout doesn't record go unnoticed. This is necessary, because the checkout doesn't hold that
  fact.
- Older hosts don't check until updated. This is small.

#### Doubts

I didn't check how much work it is to keep tracking a checkout that has no sessions. I also didn't verify whether
Jujutsu records its extra workspaces. If it does, they deserve the same check.

#### What changed

B persuaded me that a notice alone leaves forgotten folders behind, so kept checkouts now stay listed. B's point about
removable drives also changed the Delete step: a missing location now keeps the checkout, where I previously moved it.

I don't go as far as B on every missing folder. Agents often delete these folders without telling Git, and keeping each
checkout would pile up clutter. I disagree with C on ignoring missing folders before permanent deletion, because a
mistake there destroys commits.

Option: other Confidence: confident Limits: small

### B, first answer

#### As the user

I have an agent working on a feature in a second Git worktree. I delete the finished session that originally created the
checkout. The feature folder is still there, so I expect the other agent to keep working.

If Git suddenly stops working there, I'd have little reason to connect that with deleting another session. I might even
empty Trash while trying to free space, destroying commits I thought belonged to the feature folder.

#### Decision

Detect linked worktrees and name the affected folders before moving a checkout or permanently deleting it. Require
confirmation when either action threatens those folders, including when deleting one checkout from Trash.

#### Why

A general warning makes me remember which folders share a repository, including worktrees an agent created without my
involvement. Farhelm can get substantially better information from Git's worktree records.

The current rule against inspecting repository state should make a narrow exception here. Reading the links requires no
branch management, repair or changes to the repository.

The report understates one risk. Deleting an individual checkout from Trash is immediate. Only bulk cleanup already
asks. Check again at cleanup, including for checkouts trashed before this protection existed.

#### What the user would still run into

A stale registration or an unavailable drive could produce a warning about a folder that no longer needs the repository.
Explain the uncertainty and allow proceeding. Farhelm cannot reliably distinguish a temporarily inaccessible worktree
from one abandoned for good.

If I knowingly proceed with the move, Git may still need repair. Automatically rewriting another folder's Git
connections would go beyond what I asked Farhelm to do.

#### Doubts

None.

Option: B Confidence: confident Limits: necessary

### B, final answer

#### As the user

I delete a finished session while another agent works in a linked folder. I expect that agent to continue working. If
the linked folder is on a drive I've disconnected, I expect it to work when I reconnect the drive, too.

I also want to clean up abandoned checkouts eventually, without hunting through folders Farhelm stopped tracking.

#### Decision

Delete the session but retain its checkout in place whenever an external Git worktree exists, its registered folder is
absent, or the check fails. Explain which happened, name the known paths and keep the checkout available for later
cleanup.

Recheck before cleanup. Allow an explicit override after explaining the consequences, starting on Cancel. Apply this to
permanent deletion from Trash, including individual entries, and warn that unpushed commits can be lost.

#### Why

An absent folder tells us less than it appears to. An unmounted drive can look exactly like a deleted folder. A failed
inspection provides even less information. Neither justifies automatically breaking the link.

A narrow read-only exception to the repository inspection policy is worthwhile. Retaining management of the checkout
also gives the user a straightforward way to resolve stale registrations later.

#### What the user would still run into

An abandoned registration can cause an unnecessary warning or leave a checkout occupying space until explicitly cleaned
up. Farhelm cannot reliably distinguish abandonment from temporary absence.

An informed override can break the worktree or destroy its history. That is inherent in allowing deliberate disposal of
the shared repository.

#### Doubts

None.

#### What changed

A distinguishes absence from inspection failure more clearly, but I disagree that moving a checkout while its drive is
disconnected is necessary. Keeping it in place avoids that repair entirely. C's proposal to ignore missing folders has
the same problem. Both now support informed permanent deletion, which resolves my concern about permanently blocked
cleanup.

Option: other Confidence: confident Limits: necessary

### C, first answer

#### As the user

In a managed checkout, an agent or I create a sibling Git worktree (`../feature`) and work there in another session.
When the first session ends, I delete it—reading that its folder moves to the trash and no files are deleted (or seeing
no prompt at all for an ended session). Every Git command in `../feature` immediately breaks with no clue why. Later,
when I empty the trash—or click Delete on a single trash row with no confirmation—all unpushed commits in `../feature`
are permanently destroyed.

#### Decision

Check for live external Git worktrees before moving a managed checkout to the trash or permanently deleting it. When
deleting a session whose checkout still has live external worktrees, delete the session cleanly, leave the checkout in
place rather than trashing or discarding it, and show a notice naming the checkout and its linked worktree folders. When
permanently deleting a trashed checkout (single-row or bulk), detect any live external worktrees, name those folders,
and require confirmation before removing it.

#### Why

A generic disclaimer (Option A) becomes boilerplate on checkouts without worktrees and never appears on ended-session
row Deletes, skipped confirmations, or single-row Trash deletes (`R-HVZFM`). Reading `.git/worktrees/*/gitdir` at
last-reference teardown and in Trash listing/deletion narrowly relaxes `R-05NVN` without spawning `git`, polling
`ListSessions`, or adding a worktree workflow (`R-A06K5`). Leaving the checkout intact with the `R-74JV4` notice honors
`R-0H21T` (archiving never blocks Delete), covers CLI and agent Deletes (`R-3SVK0`), and avoids breaking active
worktrees. Checking that target folders exist on disk avoids false alarms from deleted-but-unpruned worktrees.

#### What the user would still run into

- Other VCS workspaces (such as Jujutsu, which doesn't store secondary workspace paths in the main repo) are not
  detected (necessary).
- A checkout with live external worktrees stays unmanaged on disk until removed manually (avoidable by letting you
  confirm moving it anyway, which breaks the worktree; small since the notice names the paths).
- A worktree inside the checkout itself (with no session in it) still moves with it until repaired, though its commits
  stay in Trash (avoidable; small).
- Older hosts won't run this check until updated (avoidable by updating; small).

#### Doubts

The maintainer may prefer warning and letting the user confirm moving the checkout on Delete rather than always leaving
it in place, or prefer keeping `R-05NVN` strictly inspection-free.

Option: B Confidence: confident Limits: small

### C, final answer

#### As the user

In a managed checkout, an agent or I create a sibling Git worktree (`../feature`)—possibly even on an external drive—and
work there in another session. When I delete the finished first session, I expect `../feature` to keep working, not
suddenly fail every Git command. And later in Trash—including when clicking Delete on a single row—I never want unpushed
commits in `../feature` wiped out without an explicit warning naming that folder.

#### Decision

- **Deleting a session (moving to Trash):** check for linked external Git worktrees. If a linked folder exists, or if
  Farhelm cannot complete the check, delete the session cleanly, leave the checkout in place, and show a lasting notice
  naming the checkout and any known or unverifiable worktree paths. If a registered folder is absent, allow the move to
  Trash because moving to Trash is reversible and loses no commits. (For irreversible container/sandbox discard that
  skips Trash, treat an absent folder like an uncertain check and leave the checkout in place with a notice.)
- **Permanent deletion from Trash (single-row or bulk):** check again before removing. If a linked folder exists, if a
  registered folder is absent (warning that it may be deleted or on a disconnected drive), or if the check fails, name
  the paths, explain the risk or uncertainty, and require explicit confirmation starting on Cancel—permitting an
  informed override rather than blocking cleanup forever. Single-row Delete stays immediate only when no linked worktree
  records are found.

#### Why

Unmounted external drives return `ENOENT` (`NotFound`), identical to a deleted-but-unpruned worktree. Allowing the
reversible move to Trash on `NotFound` avoids noisy false positives on ordinary Deletes while keeping commits intact
(`git worktree repair` recovers if the drive returns), whereas requiring an informed-override confirmation before
permanent Trash deletion protects commits on disconnected drives without trapping users with an undeletable Trash entry.
Leaving the checkout in place on Delete honors `R-0H21T`, reuses `R-74JV4` and `R-3SVK0`, avoids `ListSessions` polling,
and is much simpler than adding a new tracked-unmanaged-checkouts queue (B). Reading `.git/worktrees/*/gitdir` needs
only a narrow exception to `R-05NVN`.

#### What the user would still run into

- A checkout left in place on Delete must be removed by hand later (avoidable by adding a new tracking list as B
  suggests; small because it costs only disk space and the notice gives the paths).
- A deleted-but-unpruned worktree triggers an extra confirmation before permanent Trash deletion, and a disconnected
  drive returning after a move to Trash needs Git repair (both necessary: the OS reports absent and unmounted paths the
  same way, and no commits are lost).
- Dependents not recorded in the checkout (Jujutsu secondary workspaces, shared clones) go undetected (necessary: the
  main checkout holds no record of their paths).
- An internal worktree inside the checkout with no open session still moves with it until repaired, though its commits
  stay in Trash (avoidable; small).
- Older hosts won't run this check until updated (avoidable by updating; small).

#### Doubts

The maintainer may prefer tracking kept checkouts for later cleanup (B) rather than releasing them with a notice.

#### What changed

Kept `other`, `confident`, and `Limits: small`, adopting A and B's key correction on unmounted drives: because an
unmounted drive looks identical to an absent folder (`NotFound`), absent registrations now still require an
informed-override confirmation on permanent Trash deletion (and keep the checkout on irreversible container/sandbox
discard), while still allowing the reversible move to Trash on ordinary Delete. I kept releasing kept checkouts with a
notice over B's new tracked-cleanup queue to avoid extra ongoing state and UI complexity.

Option: other Confidence: confident Limits: small

## Maintainer review

> This is a non-issue, and we need to update the spec to say so. Otherwise, we could have a nearly infinite number of
> random things that agents can concoct as problems to fix. Git worktrees is just one example. You could have some tree
> of files somewhere that puts a symlink into the tree, right? You can invent a bunch of things, or you can start some
> process and demonize it, and that process is assuming some file, blah blah blah. This is not our responsibility. It is
> our responsibility to serve up the working copy for the duration of the session, and if it's a managed checkout, it
> gets deleted at the end. That is simply the behavior, and the user needs to use it appropriately. This applies to any
> other resources like this.

The maintainer chose to document the lifetime of managed resources. Keep existing checkout cleanup without checking for
linked worktrees, adding warnings or blocking deletion.
