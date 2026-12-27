# A direct create retry may replace a restarted session when the restored row still shows generation zero and settlement fails

Reviewed commit: 9019ddee2fd83c9f9348f1f447fae64783e14cca

## TLDR

Unverified after investigation. A retry after restoring a backup might lose a restarted session if the supervisor could
not settle the original create request. Actual replacement has not been established.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `restart-2/l5` at `crates/farhelm-supervisor/src/service/core/direct_agents.rs:2220-2243`.

Independent review disagrees with the earlier refutation only for generation zero. Under crates/farhelm-supervisor/src,
store.rs:4695,4959,7213 guard refusal, takeover and rollback for nonzero generations. service/core.rs:9938-9951
serializes the reread and retention, :11351-11420 recognizes a later stored generation, and :17190-17216,17297-17298
protect publication when recording a refusal fails. Those protections hold after the reviewed fix. The earlier
conclusion for a restored generation-zero row assumed that reload successfully settled the pending reservation.
service/core.rs:8003-8017,8265-8320 tolerates failures reading pending reservations or writing settlements. If a retry
then proceeds through service/core.rs:11222-11239,11351-11420, service/core/direct_agents.rs:2220-2243 checks the
published runtime and generation-zero record without checking the known unread later launch. The checks do not establish
whether that retry can complete a takeover or replace the restarted session. Settling this requires establishing whether
the pending key can reach and complete replacement under those conditions.

Suggested bucket: highest, retained by independent decision for unresolved session loss.

Confidence: Unverified after investigation. Source and contract analysis only. Actual replacement remains unestablished.

Possible cover: l8 concerns an incomplete launch listing. Here the later launch is known but unread and reservation
settlement fails.

Proposed drop: none
