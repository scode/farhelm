# Restart can leave background work in the newer terminal’s Linux scope when its host is gone

Reviewed commit: ce34ed330b554dad3045233265511efb223fe243

## TLDR

After restoring an old backup, Restart can leave a background server running even with a healthy Linux user manager.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `restart-2/l13` at `crates/farhelm-supervisor/src/service/core/host_restart.rs:641`.

Source only, under crates/farhelm-supervisor/src. Take a backup at generation zero. A later terminal launch leaves a
detached daemon in its scope without inherited markers and the terminal host ends on the same boot.
service/core/host_handover.rs:1176-1186 passes over the gone launch. service/core/host_restart.rs:181-186,635-643
discards that later record without passing its generation to cleanup. service/core.rs:14048-14061 sweeps only
entry.scope, which :8050 derives from generation zero. No root remains and the marker scan cannot find this daemon. Thus
the sweep reports success before any replacement is attempted, even if the replacement later fails. Delete can still
reach it via scope.rs:237-247. Include settled later scope names in the terminal sweep before retiring their records,
analogous to service/core/direct_agents.rs:2932-2955. Verify with a later gone host and a scope still populated, without
any manager failure. Pre-existing omission remains on the new gone-host branch.

Suggested bucket: other, missed cleanup of a scoped descendant.

Confidence: confirmed by source, conditional on a daemon remaining inside its original scope.

Possible cover: R-KSHJ6, R-TMNM3, R-YQ043. The daemon did not leave its scope and the manager answers. The Delete
exception and unscoped limitations do not apply.

Proposed drop: none
