# Should rebuilding or deleting a Tensorlake recipe check whether another recipe saved its old snapshot as a base?

- Outcome: confident
- Reserved: yes, rebuilding or deleting a recipe can permanently delete a Tensorlake snapshot another recipe saved as
  its base
- Asked by: triage of trailing-later-rebuild-delete-snapshot-already.md
- Commit: 2f226eacbe7a4bb8d9be7f9e9532f71ece920116
- Members: A claude-opus-5-6 high; B gpt-6.3-astra high; C gemini-4-neon high
- Maintainer review: agree 2026-12-28

## The question

Normally, Farhelm refuses to let you use one recipe's finished snapshot as another recipe's base. However, while Recipe
A is still building or preparing its snapshot, you can list snapshots directly in Tensorlake outside Farhelm, copy the
new snapshot's ID before Farhelm finishes recording it on Recipe A, and save Recipe B using that snapshot as its base.
Recipe A then finishes and records that snapshot as its own. Later, when you rebuild or delete Recipe A, Farhelm deletes
Recipe A's old snapshot without checking whether another recipe saved it as a base (unlike sandbox deletion, which does
check saved recipe bases).

That permanently deletes Recipe B's base snapshot from Tensorlake, breaking Recipe B's future builds and launches. The
snapshot is a Farhelm-built recipe image rather than personal files, and Recipe B's settings, existing completed build,
and running sandboxes survive.

The choices were:

- check saved recipe bases before deleting old recipe snapshots, leaving any referenced snapshot intact in Tensorlake;
- keep today's behavior and explicitly state in Farhelm's written rules that this gap is accepted along with its reason;
- change nothing.

## As the user

While Recipe A is still building, I go outside Farhelm to Tensorlake's command-line tool, copy the unfinished build's
snapshot ID, and paste it in as Recipe B's base before Recipe A finishes saving it. Weeks later I rebuild or delete
Recipe A, and Recipe B stops building until I pick another base. On the other hand, if Farhelm spared that snapshot, I
could end up paying Tensorlake indefinitely for a Farhelm-built snapshot that Farhelm no longer tracks even after both
recipes change or are deleted.

## Decision

Keep today's behavior — continue refusing known Farhelm-built recipe snapshots as bases and do not spare one copied
mid-build — and explicitly record in Farhelm's written rules that this gap is accepted because sparing it could leave
untracked Tensorlake charges.

What remains:

- If someone copies an unfinished recipe build's snapshot ID directly from Tensorlake and saves it as another recipe's
  base before the build finishes recording it, rebuilding or deleting the first recipe permanently deletes that snapshot
  and breaks the second recipe's future builds until another base is chosen (and reproducing exact package versions from
  that snapshot could be difficult). This is avoidable by checking saved recipe bases during recipe cleanup or
  coordinating shared ownership across recipes, and it is small because normal use never exposes unfinished build IDs
  inside Farhelm, hitting the window requires reaching outside Farhelm mid-build, and no user files or running sandboxes
  are lost.

Checking saved recipe bases before deleting old recipe snapshots was turned down because once Farhelm spares a snapshot
that another recipe uses as its base, Farhelm treats it as an unmanaged external snapshot and stops cleaning it up —
leaving the user paying for a Farhelm-built snapshot even after both recipes change or are deleted.

## Why

Normal Farhelm use never exposes an unfinished recipe build's snapshot ID, and the lost snapshot is a rebuildable
Farhelm-built image rather than user files. Sparing it would leave a billed Tensorlake resource with no owner unless
Farhelm tracked shared cleanup responsibility across recipes. The maintainer already agreed to this exact tradeoff on
2026-12-28 (`product-council/decisions/2026-12-28-recipe-delete-keeps-snapshots-review.md`).

Extending `claim_tensorlake_snapshot_for_delete` into `delete_retired` and `delete_current`
(`crates/farhelm-helm/src/tensorlake/build.rs`, ~40–70 lines) also interacts with `clean_tensorlake`'s Forget
confirmation and rollback path and allows an unreadable recipe row elsewhere to block ordinary recipe rebuild cleanup.
Today `CONTRACT/environments-recipes.md` `R-9ANMT` states _"One gap remains..."_ without marking it accepted or giving
the billing rationale, and `R-0JKHE` and `R-G6YCY` read as if all recipe snapshot deletions spare bases — causing review
and triage to keep re-raising a settled decision. Adding ~10 lines to the spec closes that loop.

## Where the members differed

In Round 1, A and C chose Option B (explicitly accept the gap in the specification with its rationale), while B chose
Option C (drop without spec changes, citing the 2026-12-28 maintainer review). In Round 2, B moved to Option B after the
chair verified that `R-9ANMT` lacked an explicit acceptance and billing rationale, which prevented triage from
auto-closing the finding. A and C also suggested cross-referencing the exception from the neighboring recipe-cleanup
rules (`R-0JKHE` and `R-G6YCY`). The best argument against Option B is that Option A is modest (~40–70 lines) and would
give every Tensorlake snapshot deletion path one uniform base-protection invariant if untracked billing were acceptable.

## Members' answers

### A, first answer

#### As the user

I'm setting up a second recipe and want to start from what my first recipe produces. Farhelm normally tells me not to,
because it deletes that snapshot when the first recipe is rebuilt. To get past that, I'd have to list snapshots in
Tensorlake while the first recipe is finishing, copy the new ID and save before Farhelm records it. I can picture
someone doing this once by accident, but hardly ever.

If it happened, my second recipe would stop building after I rebuilt the first. I'd be puzzled, then pick another base.
I'd lose no work of my own.

#### Decision

Leave the behavior as it is, and write down why it's accepted. Farhelm's own recipe snapshots aren't meant to be
starting points for other recipes, and it already refuses them in every ordinary case.

#### Why

The spec already describes this exact gap but gives no reason for accepting it. Adding the reason stops it from being
reported again.

The lost snapshot is something Farhelm built from a recipe, so its contents can be built again. Sandbox deletion
deserves its stricter check because those snapshots can be the user's own.

A fix could reuse that check. But it would have to decide who owns a spared snapshot, and it would quietly support a
setup that Farhelm otherwise refuses.

#### What the user would still run into

The second recipe can lose its base and fail to build until I choose another. Nothing fundamental requires this.
Removing it takes about 40–70 lines. A typical user wouldn't meet it, because it needs an ID copied from another tool
within a short window.

#### Doubts

The recipe editor itself tells people to list snapshots with Tensorlake's command, and I couldn't measure how long the
window lasts. If large snapshots take many minutes to finish, A becomes more attractive.

Option: B Confidence: confident Limits: small

### A, final answer

#### As the user

I'm setting up a second recipe while the first is still building. I list my Tensorlake snapshots, see a new one, paste
its ID in as the second recipe's base, and save before Farhelm has recorded it as its own. Weeks later I rebuild the
first recipe, and the second can't build any more. I'd be puzzled, then pick another base. I'd lose no work of my own. I
can barely picture doing this.

#### Decision

Keep today's behavior, and write down that it's accepted and why: keeping such a snapshot could leave me paying for
something Farhelm no longer tracks.

#### Why

The maintainer already agreed to this outcome on 2026-12-28, so the behavior is settled. What's left is whether the
written rule says so, and it doesn't. It describes the gap without accepting it or giving the reason.

That matters in practice. The triage instructions say a rule that only describes a behavior doesn't accept it, so this
will keep coming back until the text changes. Dropping it again costs the maintainer more than a sentence does.

The neighboring rules on recipe cleanup also say, without exception, that a snapshot used as a recipe's base is kept.
They should point to this exception, as C suggests.

#### What the user would still run into

The second recipe can lose its base and need another before its next build. Nothing fundamental requires this. Removing
it means checking for other users of a snapshot in every recipe cleanup, and deciding who tracks and pays for one that
is kept. A typical user wouldn't meet it, because the ID must be copied from another tool in a short window.

#### Doubts

None. The earlier ruling settles my question about how long the window lasts.

#### What changed

My choice is the same, but the reason is better. I had missed the 2026-12-28 ruling that B found. It supports B on the
behavior, but it's also why the rule should finally say "accepted". The billing reason is stronger than the ones I gave.

Option: B Confidence: confident Limits: small

### B, first answer

#### As the user

I'm setting up two similar environments. The recipe editor tells me how to list Tensorlake snapshots, so I might find
the first environment's snapshot there and use it for the second. If Farhelm accepts it, I'd be surprised when
rebuilding the first breaks the second.

I'd be equally surprised to keep paying for a snapshot after deleting both recipes.

#### Decision

Keep the existing behavior. Continue refusing known Farhelm-built snapshots as bases and accept the gap when somebody
selects one before Farhelm finishes recording it.

#### Why

The maintainer agreed to this exact tradeoff in
`product-council/decisions/2026-12-28-recipe-delete-keeps-snapshots-review.md`. The earlier acceptance is also recorded
in `spec-lore/HISTORY.md`.

I see no new consequence that warrants reversing it. Obtaining the ID externally is reasonable, but the user must also
select and save that particular snapshot during the interval before publication. The lost snapshot is a generated
environment. Existing sandboxes and the second recipe's own completed build survive.

A leaves a billing problem. Farhelm stops tracking snapshots it spares as externally supplied bases. Deleting the second
recipe later wouldn't clean up that snapshot. Doing this well requires tracking responsibility for it across both
recipes, including rebuilds and preparation.

#### What the user would still run into

The second recipe can need a replacement base before its next build. Reproducing particular software versions could be
difficult. Coordinated ownership and cleanup would avoid this, but the timing and source of the ID make it unlikely in
ordinary use.

#### Doubts

None.

Option: C Confidence: confident Limits: small

### B, final answer

#### As the user

I'm setting up two similar environments. The recipe editor tells me how to list Tensorlake snapshots, so I might find
the first environment's snapshot there and use it for the second. If Farhelm accepts it, I'd be surprised when
rebuilding the first breaks the second.

I'd also be surprised to keep paying for a snapshot after deleting both recipes.

#### Decision

Keep refusing known Farhelm-built snapshots as recipe bases. Explicitly record why Farhelm accepts the risk of deleting
a snapshot copied before its build finishes.

#### Why

The maintainer already agreed to this tradeoff on December 28. The existing specification describes what happens but
omits the billing consequence that justified accepting it.

Simply sparing the snapshot would leave Farhelm responsible for creating a billed resource that it subsequently stops
tracking. Closing the gap properly requires deciding who remains responsible for cleanup when either recipe changes or
disappears.

The second recipe's settings, completed build and running sandboxes survive. The user can choose another base for future
builds.

#### What the user would still run into

The second recipe can lose its base permanently. Reproducing particular software versions could be difficult.
Coordinated ownership and cleanup would avoid this, but selecting and saving another recipe's unfinished snapshot before
Farhelm records it requires an unusual coincidence.

#### Doubts

None.

#### What changed

A and C identified a useful distinction between recording a known gap and recording the decision to accept it. The chair
confirmed that the missing rationale already caused repeated review work. Adding it is worthwhile.

Option: B Confidence: confident Limits: small

### C, first answer

#### As the user

I would have to start building or preparing Recipe A in Farhelm, leave Farhelm while that build is still mid-flight, run
Tensorlake's own command-line tool to list checkpoints, pick Farhelm's unfinished internal build snapshot instead of my
own snapshot, paste that ID into Recipe B as its base before Recipe A finishes saving, and later rebuild or delete
Recipe A. Even if I somehow did all of that, no personal files or hand-built machine images are lost—only a
Farhelm-built recipe snapshot that Farhelm explicitly does not allow as another recipe's base.

#### Decision

Accept this corner case in Farhelm's specification with its reason, and align the recipe deletion rules so they clearly
note that snapshots built for a recipe are not meant to be copied mid-build as another recipe's base.

#### Why

Normal use never exposes an unfinished Farhelm build's snapshot ID inside Farhelm, and once recorded, Farhelm explicitly
refuses using any recipe's built snapshot as another recipe's base. This is a rare leftover from recently landed cleanup
work with small consequences: the snapshot is a rebuildable Farhelm recipe image, not user data. Extending
`claim_tensorlake_snapshot_for_delete` into `delete_retired` and `delete_current` (`tensorlake/build.rs`) is not free of
side effects—it interacts with `clean_tensorlake`'s Forget confirmation and rollback path, makes an unreadable recipe
row elsewhere block ordinary recipe rebuild cleanup, and can leave a spared Farhelm-built snapshot untracked and billing
indefinitely. Updating the spec (`CONTRACT/environments-recipes.md`, clarifying `R-9ANMT` alongside `R-0JKHE` and
`R-G6YCY`) avoids that complexity for a scenario users will not plausibly hit.

#### What the user would still run into

- **Mid-build snapshot copied via Tensorlake's CLI is still deleted later:** If someone grabs an unfinished Recipe A
  snapshot from Tensorlake and saves it as Recipe B's base before Recipe A records it, rebuilding or deleting Recipe A
  breaks Recipe B's future builds. Avoidable via Option A (running the existing saved-base check in `delete_retired` and
  `delete_current`); small, because a typical user would never perform that sequence.

#### Doubts

Option A is modest (~40–70 lines) and would make every Tensorlake snapshot deletion path enforce one uniform
base-protection invariant; if the maintainer prefers uniform invariants over accepting a documented gap, A is
reasonable.

Option: B Confidence: confident Limits: small

### C, final answer

#### As the user

I would have to start building or preparing Recipe A in Farhelm, leave Farhelm while that build is still mid-flight, run
Tensorlake's command-line tool to list checkpoints, copy Farhelm's unfinished internal build snapshot instead of my own
snapshot, paste that ID into Recipe B as its base before Recipe A finishes saving, and later rebuild or delete Recipe A.
Even if I did all of that, no personal files or hand-built machine images are lost—only a rebuildable Farhelm recipe
snapshot that Farhelm explicitly does not allow as another recipe's base.

#### Decision

Keep today's behavior—refusing known Farhelm-built snapshots as recipe bases and not sparing one copied before its build
finishes—and state explicitly in Farhelm's specification that this corner case is accepted and why.

#### Why

The maintainer already agreed to this tradeoff in `2026-12-28-recipe-delete-keeps-snapshots-review.md`: sparing a
snapshot copied mid-build leaves a Farhelm-built snapshot untracked and billing even after both recipes move on, while
normal use never exposes unfinished build snapshot IDs and no user data is lost. Today
`CONTRACT/environments-recipes.md` `R-9ANMT` states _"One gap remains..."_ without marking it accepted or recording the
billing rationale, and `R-0JKHE`/`R-G6YCY` read as if all recipe snapshot deletions spare bases—causing review and
triage to keep re-raising a settled decision. Adding ~10 lines to `R-9ANMT` (Option B) closes the loop permanently.

#### What the user would still run into

- **Mid-build snapshot copied via Tensorlake's CLI is still deleted later:** If someone grabs an unfinished Recipe A
  snapshot from Tensorlake and saves it as Recipe B's base before Recipe A records it, rebuilding or deleting Recipe A
  breaks Recipe B's future builds until another base is chosen. Avoidable via Option A (running the existing base check
  before deleting retired/current recipe snapshots, at the cost of untracked billing); small, because typical users
  won't hit this window.

#### Doubts

None.

#### What changed

Held Option B. All three of us agree not to change code, and Member B's citation of the 2026-12-28 maintainer review
confirms our reasoning. Member B's choice to drop without editing the spec leaves `R-9ANMT` stating an unaccepted gap
without its billing rationale, which is why triage could not auto-close this finding; ten lines of spec clarification
prevent it from being filed again.

Option: B Confidence: confident Limits: small

## Maintainer review

The maintainer left the council rating pill unselected and wrote this supporting comment in the council feedback box:
"Also, this is a user doing random things on their own on the side to find this sandbox snapshot. This is not a
supported path. This is the user going under the hood and doing things we don't support them doing." In triage they
chose "Explicitly accept this gap in the specification with its billing rationale", matching the council's decision. A
and C's extra suggestion to cross-reference the exception from the neighboring recipe-cleanup rules (`R-0JKHE` and
`R-G6YCY`) was not explicitly named in the chosen triage option.
