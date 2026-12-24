# Two spec statements about a host's Retry are false

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The host module's contract says only Retry restarts a host connection task that died, and that Retry writes nothing. In
the code, adding or editing any host also restarts it, and Retry clears a saved sign-in wait. The code looks right;
someone relying on the text could remove working recovery code.

## Details

Bucket: `other`. Specification accuracy; no harm to the user was found, and the statements could not lead a reader into
a security or data-loss mistake.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `helm-manager-1/f1`, `helm-manager-4/f3`. Source and contract analysis only,
unless the text says otherwise.

Location: `crates/farhelm-helm/src/manager/CONTRACT.md:98`

(1) `crates/farhelm-helm/src/manager/CONTRACT.md:98-99` (R-2K0SM summary) says retrying a retired host respawns its
actor and 'nothing else restarts a retired actor'. `sync_registry` respawns every dead actor it meets
(`crates/farhelm-helm/src/manager.rs:2244-2290`), and runs after any host add, retarget, alias edit or configuration
import, so changing host B's alias revives host A. R-PM4WD (`crates/farhelm-helm/src/manager/INTERNALS.md`) depends on
that: its enforcing test `registry_sync_preserves_a_retired_hosts_removal_hold` (`tensorlake/hosts_tests.rs:4542`) has a
registry sync replace a retired actor.

(2) `crates/farhelm-helm/src/manager/CONTRACT.md:298` (R-VW8VG) says 'Retry writes nothing and only converges the
actor'. `nudge_now` clears the persisted sign-in freeze in the store before nudging (`manager.rs:3874-3878`), as does
revive (3952-3957), which R-K0SBY and R-MX1T3 need so that a retry's lift survives a hold or a restart. The code looks
right in both cases.

How to verify: read those lines.

Fix: say in R-2K0SM that a registry sync also respawns a retired actor (no timer does), and in R-VW8VG that Retry writes
no registry configuration but lifts the persisted sign-in freeze.

The registry routes call `sync_registry` after a change (`hosts.rs:1035`, 1187, 1329, 1419), as do configuration import
(`config_routes.rs:466`) and provisioning (`provisioning/service.rs:1613`). So adding host B redials crashed host A. Its
comment says leaving a dead actor dead "would be no better". `replacing_a_dead_actor_retires_its_unretired_client`
(`manager.rs:16382`) relies on that respawn. The doc of `retry_now` has the accurate version: nothing restarts an actor
on its own, and `sync_registry` "respawns only when it is called". R-2K0SM's detail section neither mentions nor accepts
the difference.

Confidence: confirmed from source.
