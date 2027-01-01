# Recipe failure times can be minutes late because the helm dates the failure after cleanup

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Settings can say preparation failed just now when the step failed two minutes ago. Snapshot builds can show the wrong
local minute in Settings and New sandbox.

## Details

Review report recipes-2/l6 on 1c22e4615365b64b833b31c41207660812464b5b (new display of existing fields).

At range end crates/farhelm-helm/src/tensorlake/build.rs:774–804 and 2326–2351 already know the failed step and message,
then await sandbox cleanup before sampling now_secs(). Synthesis confirmed the delay can include waiting for termination
and listing snapshots (lines 1538–1563). Line 233 sets a 120-second sweep budget. For preparation the limit covers
resource work, excluding ownership writes (lines 1519–1527). environment/build.rs:373–377,410–414 passes these times
through. crates/gui/farhelm-gui/src/settings/recipes.rs:410–420 and settings/recipes/prepared.rs:96–104 label the result
as the time of failure. Trace a failed step with a recorded builder or preparer and a cleanup crossing a minute
boundary. The formatter tests inject final timestamps and cannot catch this ordering. Capture the time on entering each
failure arm before cleanup and persist that value afterwards. No wire change is needed.

Suggested bucket: other, inaccurate diagnostics only. Confidence: confirmed by source for the timing discrepancy. This
interprets failure as the failed step, as the displayed message says, rather than completion of cleanup.

Possible cover: R-1927H and R-P2A7C require the failure time and age. R-DKE2D in
crates/farhelm-helm/src/tensorlake/INTERNALS.md:192–193,975–980 separates the failed step from the subsequent sweep and
recording. No rule here identifies completion of cleanup as the failure instant.

Proposed drop: none.
