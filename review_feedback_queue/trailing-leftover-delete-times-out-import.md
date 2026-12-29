# After a leftover Delete times out, import can install a recipe whose base is still being deleted

Reviewed commit: 95f7b4e62682460afab6b6f4314f4dc7f69a8d4d

## TLDR

Settings can accept a configuration that depends on a snapshot while Farhelm is deleting that snapshot. The imported
recipe can then be unusable.

## Details

Review environment-3/l2 at 95f7b4e62682460afab6b6f4314f4dc7f69a8d4d

The new protection leaves a pre-existing import path uncovered. Trace crates/farhelm-helm/src/sessions.rs:4612,4767 and
tensorlake/orphans.rs:301-318,359-378. After 20s a 504 ends the UI wait while sequential vendor calls continue.
crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs:468-505 clears deleting even on failure, so
settings/transfer.rs:977 does not block import on listed Running cleanup. For a leftover with no environment hosts or
recorded recipe artifacts, neither provisioning locks nor recipe admission (config_routes.rs:337-405) cover it. If the
target ID has already been claimed in tensorlake/hosts.rs:1095-1115 and DELETE is pending,
store/config_bundle.rs:877-887,3302-3348,3628-3631 can commit a same-account bundle naming it without checking the
claim. An earlier commit before the claim instead spares the base. A settled claim alone does not prove ongoing work,
though import ignores retained claims too. Check imported base IDs against claims inside the transaction like the recipe
writers. Static only.

Suggested bucket: other, rare stale imported reference. The snapshot deletion itself was requested when no local recipe
referenced it, and the bundle survives. No additional destruction established. Confidence: confirmed by source for this
ordering.

Possible coverage: CONTRACT/environments-recipes.md R-NEGBF explicitly describes this gap but gives no reason for
accepting it. R-CC2S1, R-818J3.

### Related report from launch-2/l4

Import may succeed with a recipe that can no longer use its snapshot.

Review launch-2/l4 at 95f7b4e62682460afab6b6f4314f4dc7f69a8d4d (documented remaining gap, environment-3 l2)

crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs:468,503-509 releases the Delete hold on a timeout reply.
transfer.rs:977 then admits the import. In crates/farhelm-helm/src, sessions.rs:4719-4724 spawns work,
tensorlake/orphans.rs:295-307,358-374 continues after the deadline. environment/recipes.rs:1069-1110 checks stored bases
per snapshot, then tensorlake/hosts.rs:1095-1114 awaits remote deletion outside the store. config_routes.rs:391-418 and
environment/build.rs:458-471,505 check recipe jobs independently from snapshot claims (:287-318). Import before a claim
spares that base. Import after a claim can install a reference while deletion proceeds or after it finishes. Retained
claims block ordinary saves but not import. Check imported bases against claims in the import transaction.

Suggested bucket: other, stale reference. The user already authorized deletion of that leftover and its snapshots. No
extra deletion shown. Confidence: confirmed by source.

Possible coverage: CONTRACT/environments-recipes.md R-NEGBF and tensorlake/CONTRACT.md R-BY75T describe this gap without
an acceptance rationale. Coordinate with environment-3.

### Related report from launch-12/l7

After a cleanup times out, importing a configuration can appear to succeed even as cleanup deletes the base a newly
imported recipe needs.

Review launch-12/l7 at 95f7b4e62682460afab6b6f4314f4dc7f69a8d4d (#6783 partial fix, pre-existing import path, separate
from launch-12).

Static cross-check under crates/farhelm-helm/src. tensorlake/orphans.rs:201–307,358–374 keeps work in orphan_cleanups
and sessions.rs:4763–4785 lets the actual task continue past the response deadline. A sweep can span multiple calls.
Only a snapshot claimed before import is at risk from this ordering, since the loop in tensorlake/hosts.rs:1084–1118
recheck bases before each claim. Compare config_routes.rs:331–418 and environment/build.rs:461–515 with
environment/build.rs:195–313 and environment/recipes.rs:958–983,1460,1506. Neither the running leftover nor active or
retained Deleted/Uncertain snapshot claims are checked on import. store/config_bundle.rs:1476–1498 carries over the
base. A retained claim is evidence of an outcome or uncertainty, not a running task. Ordinary host removal instead holds
provisioning through actual work (hosts.rs:2111–2115,2152–2183), and active recipe work also blocks. Check incoming
bases under the same synchronization as ordinary saves before replacing configuration.

Suggested bucket: other, a broken recipe reference after an already requested deletion, no additional deletion
established. Confidence: confirmed from source for an otherwise admissible import with the same snapshot.

Possible coverage: environment-3 l2. CONTRACT/environments-recipes.md:773–774 R-NEGBF explicitly describes the bypass
without a rationale for accepting it.

GUI reachability confirmed. crates/gui/farhelm-gui/src/settings/tensorlake_sandboxes.rs:461–508 clears deleting on any
reply, including timeout, and delete_active checks only that flag and the question. A refreshed Running row does not
keep settings/transfer.rs:977–983 closed. sessions.rs:4720–4724 spawns the work. Compare the promise to spare recipe
bases in tensorlake_sandboxes.rs:403–406. This narrows c4 to the live GUI operations it describes.

### Additional evidence from settings-1/l4

Set aside as duplicate of environment-3 l2. The request ends at the timeout, so lines 468–505 release transfer.rs:977.
The continuing sweep retains its original key and target (crates/farhelm-helm/src/tensorlake/orphans.rs:295–310,
hosts.rs:1084–1115). Import before claim protects that base, but after claim config_routes.rs:337–411 and
store/config_bundle.rs:3628–3631 lack the check. R-NEGBF describes the overlap without justifying acceptance. No
additional loss established, not highest.
