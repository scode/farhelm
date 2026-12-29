# A keyed create replay can expose a backup’s hidden tracking reason during Restart

Reviewed commit: 37a77aae3ea3f7aa40e42ca731ce79102f4e653a

## TLDR

During recovery a retry can blame an old launch for missing tracking even though a later launch was found.

## Details

Review launch-11/l1 at 37a77aae3ea3f7aa40e42ca731ce79102f4e653a

Refined reachability after checking the probe and locks. service/core/host_handover.rs:869,1372 hides the backup skip in
memory, retaining it on disk. An unavailable terminal initially blocks Restart (hosts/terminal.rs:958).
crates/farhelm/tests/e2e/host_relaunches.rs:1426-1454 shows the reachable state after re-adoption removes the newest
placeholder with another later host still present. Use a backup agent row with a skip and no capture, and named Restart
with (service/core.rs:14566,14688). Restart drops directory admission at 14362. While it proceeds, settled checkout
inspection (10221,10345-10352,18387) can read the backup at 12154 then await notifications. Restart settles the
surviving host (14748, core/host_restart.rs:673), claims the generation and removes the entry at 15192. Replay resuming
at 12190-12194 now passes is_none_or despite recovery uncertainty. The old reason was suppressed before removal and
would be suppressed by generation mismatch after publication. This violates R-F9K19. Check the interleaving above.
Suppress the reason when a held restart row replaces the entry or synchronize replay with the generation check.
Synthesis confirmed a shipped caller and cache path. A keyed agent create for a Ready managed checkout calls
inspect_github_checkout at crates/farhelm-helm/src/agent_requests.rs:2464-2472 and records the returned session.
service/handlers.rs:3471-3501 sends this result. service/core.rs:10022-10054 takes intent and directory locks only, so
inspection can start after Restart released directory admission but before the generation transaction at 15064. The old
skip can therefore reach the helm cache, even if only until refresh.

Suggested bucket: other, diagnostic inconsistency only. Confidence: confirmed by source, no runtime observation.

Possible coverage: none
