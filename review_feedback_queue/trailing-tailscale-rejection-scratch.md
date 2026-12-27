# Rejected Tailscale addresses leave key snapshots and socket directories with no registered owner

Reviewed commit: 6489c61d1b886eefeaece9c8a224f996b2843aca

## TLDR

Trying different reachable Tailscale addresses that fail the machine check leaves files behind for each name, even after
removing the original host.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `host-1/l14` at `crates/farhelm-helm/src/hosts.rs:1293–1319`.

Source only, under crates/farhelm-helm/src/. hosts.rs:1293–1319 prepares sign-in for the proposed destination.
provisioning/setup_sign_in.rs:336–360 and ssh_sign_in.rs:127–132,168–170 resolve it before asking.
ssh/tailscale.rs:126–135,190–200 writes a snapshot and 235–256 persists a socket directory via keep(). The mismatch
branch returns without saving or retiring that route. The only forget_keys call at provisioning/service.rs:3245 takes
the old registered row's files (hosts.rs:1421,1570 and provisioning/service.rs:3109), keyed by destination at
ssh/tailscale.rs:746–749. A different never-registered name thus has no retirement. Check the lifetime through a
mismatch and subsequent removal. Track temporary route use through question and replay, then retire abandoned
destinations after checking other users, or sweep unused entries once idle.

Suggested bucket: other. Small persistent cleanup cost per distinct resolved destination.

Confidence: confirmed by source.

Possible cover: R-YJA56 addresses former registered destinations. R-XRANJ concerns earlier work racing edits,
unnecessary here.

Proposed drop: none
