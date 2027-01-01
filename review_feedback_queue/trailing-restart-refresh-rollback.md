# A refresh during Restart with can roll the session back to older launch settings after a keyed replay

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

While a terminal session restarts, the permission mark can revert to the older launch even after Farhelm has received
the newer settings.

## Details

Review report warnings-2/l6 on 81c7b6274560fb9d4d8b6f1bf25348109df5e3bf

Trace an existing keyed create during Restart with. In
crates/farhelm-supervisor/src/service/core.rs:15393-15423,15474-15499 the store already holds the new command and
generation but the held row still describes the previous generation. A settled replay at :12164-12168,18715,12451-12532
reads that newer store row. core/direct_agents.rs:2827-2833 uses try_claim and returns without waiting for Restart.
crates/farhelm-helm/src/sessions.rs:2564,1821-1837 records the replay and manager.rs:3459-3463 requests a refresh for
its provisional status. If it starts and completes while the row is held, service/listing.rs:142-151 returns the old
generation and both caches replace the newer settings without comparing launch numbers (manager.rs:8173-8188,
store.rs:11559-11579). The epoch only protects against a listing begun before the replay. This contradicts R-B7Q33 and
R-CB51Q. The old full-list overwrite predates this change, but the new ordering contract and field now cover it. Keep
the held row and replay consistent, e.g. serialize the replay read with Restart or identify held rows so they cannot
regress known settings. Check both caches with a replay and subsequent list before publication.

Synthesis: A shorter reaching path avoids all dependence on try_claim. From a fleet agent retry a successful managed
checkout creation with its original key and request while the user runs Restart with on the resulting terminal.
agent_requests.rs:2465-2473 uses inspect. service/core.rs:10642-10649 calls answer_from directly for Created. A
different new command can be stored during the held interval (R-FFRWB explicitly holds the prior generation). The replay
can publish the new command, then an accepted held list can return the old mark and enable old defaults. Missing premise
for visible impact is enough time for the refresh and a UI read before restart publication. No requirement that the
restart fail. R-CB51Q allows fresh lists to replace a warning, but R-B7Q33 requires newest launch settings. Distinguish
this from intentional held status. Neither neighboring review covers cache publication. Their l4 records concern an
existing operation notice or a missing source after dispatch.

Suggested bucket: other, transient misleading launch information until republication, no established further effect

Confidence: likely, source permits the interleaving, actual duration and visible frames unobserved

Possible cover: none

Proposed drop: none
