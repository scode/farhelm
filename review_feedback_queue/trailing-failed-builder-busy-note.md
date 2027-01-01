# A failed builder or preparer still shows the new busy startup note throughout cleanup

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

After Tensorlake has already reported that a snapshot sandbox terminated, Farhelm can spend another two minutes telling
users it is waiting for the sandbox to start because Tensorlake may be busy.

## Details

Review report provision-2/l5 on 33d4dd79d463c78c8000cdfbb2b84495d5f077ac

In crates/farhelm-helm/src/tensorlake/build.rs:1355–1376 and 2459–2476 a termination ends Starting. At :778–814 and
:2329–2362 cleanup runs before failure publication, with a two-minute allowance (:233), without changing the active
step. The watch subscribers at :685–698 and :2180–2192 keep the wait note for this interval. Recipes derives it from the
same step at crates/gui/farhelm-gui/src/settings/recipes.rs:403–408 and recipes/prepared.rs:82–94. Trace a terminal
status into a slow sweep. The new tests check final failure text or even expect the last progress callback to remain a
busy note. Publish cleanup progress at failure before awaiting the sweep, retaining the original failed step for the
final record and the existing admission lock. Check both the active recipe and its waiting launch at the cleanup
boundary.

Synthesis revision: recipes-2/l6 identifies the same failure interval but a separate consequence. At
crates/farhelm-helm/src/tensorlake/build.rs:803,2350 the saved timestamp is sampled after cleanup. Moving that sample
earlier would leave this live display issue intact. The producers at :395–401 and :2078–2085 publish only phase changes.
No transition precedes the wait for the source mutex, termination and snapshot listing (:1539–1561). Even a fresh query
during that wait gives the active Starting step precedence over failure records at
crates/farhelm-helm/src/environment/build.rs:358–386,400–414,720–740. The waiting launch retains its copy via
tensorlake/hosts.rs:516–526 and provisioning/tensorlake_add.rs:118–123. Fix both at failure entry, separately retaining
the real failure instant and replacing live progress. The preparation limit covers resource work, excluding ownership
writes (:1519–1527).

Suggested bucket: other, transient misleading progress with eventual accurate failure.

Confidence: confirmed by source only.

Possible cover: none. R-DKE2D requires the sweep but does not require showing startup during it.

Proposed drop: none
