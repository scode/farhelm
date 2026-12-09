# A fleet-wide cap of four provisioning runs makes other hosts' work wait behind installs and updates

Reviewed commit: 0707b8918569d7e6cbfe7be26310413179fc1784

## TLDR

With four hosts updating at once (Update all over several remote hosts on slow links, or a few environment sessions
being created), anything else needing a run slot waits until one of those finishes. That includes another host's Update
or Setup and a new sandbox or container session the user or an agent starts. Payload transfers have no overall time
limit, so the wait can be long. Automatic updates alone can fill the cap at every release.

## Details

Bucket: `high`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The section
below is the reviewer's record, copied from its findings log; line numbers are against the reviewed commit.

NOTE: Bare mentions of the old root specs in the copied records are spelled here as their frozen copies' paths
(`spec-lore/frozen/SPEC.md`, `spec-lore/frozen/SPEC_impl.md`), which the repository's spec checker requires; nothing
else in them was changed.

### The helm admits at most four provisioning runs fleet-wide (Setup, Update, Uninstall and new environment session launches), so work on one host waits behind installs and updates on other hosts. R-AHFM9 says other hosts never wait on that, and no rule accepts the cap.

Reviewer record `p06/f3` (finding); location: crates/farhelm-helm/src/provisioning/service.rs:74.

crates/farhelm-helm/src/provisioning/service.rs:74 `const MAX_CONCURRENT_RUNS: usize = 4;` builds `run_slots`
(service.rs:808, 848). launch_claimed_run (service.rs:2690-2755) spawns the accepted run's task, which first awaits
`service.run_slots.acquire_owned()` (service.rs:2745) before revalidate_and_execute. start_run and launch_claimed_run
carry Add/Setup confirmation, manual and automatic Update, and Uninstall runs (callers at service.rs:1706, 2046, 2110,
2606, 2643). The environment session launch, ProvisioningService::start_session_environment
(provisioning/tensorlake_add.rs:346, slot taken at :506), and Tensorlake host setup (tensorlake_add.rs:1029) take the
same semaphore. Planning shares a second fleet-wide cap, MAX_CONCURRENT_PLANS = 4 (`plan_slots`, service.rs:75, acquired
at 965, 1797, 2154 and tensorlake_add.rs:731), which every probe awaits, so Add host discovery for a new host can also
wait behind four other hosts' planning. Spec: CONTRACT/host-operation-waits.md R-AHFM9 'Other hosts never wait on one
host's management operations, install or update, or other slow work' and R-N7GHQ; old source frozen
spec-lore/frozen/SPEC.md 5722-5728 (P0596.1): '... must not wait on any of those operations, on a host install or
update, or on other slow work ...: other hosts'. The only acceptances are same-host queueing (R-EMX7P), busy refusals
(R-V1P6N, R-AJH9F) and automatic updates one host at a time (R-R4XDT); none covers a fleet-wide run or plan cap.
crates/farhelm-helm/src/tensorlake/CONTRACT.md R-DMA03 names a 'fleet-wide run limit' without accepting the cross-host
wait. Literally, R-AHFM9's 'one host's' is met because one install takes one slot. But the frozen text it came from
forbids waiting on any host install or update, and four concurrent slow runs are enough. How to verify: read the code
above. The fix is a decision: either declare the fleet-wide caps as an accepted cross-host wait in host-operation-waits
(with the number, and the UI telling the user the run is queued), or key the cap per host and leave the fleet-wide
budget only for resources that need it. Source analysis only, not reproduced.

Reviewer's suggested bucket: other, leaning high (see the revision note: automatic updates alone can fill the cap at
every release; the consequence is delay, not loss).

Confidence: confirmed for the shared cap and the wait. The length of the wait in practice depends on link speed.

proposed_drop: none.

possible_cover: none known.

### Triage notes

Bucket `high`, uncertain. The reviewer suggested other, leaning high, because automatic updates alone can fill the cap
at every release; recorded at the higher bucket under the unattended rule. Related spec text (R-R4XDT's "one host at a
time") is in trailing-spec-text-product-parts.md.
