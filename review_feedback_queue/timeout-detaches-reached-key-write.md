# A sweep timeout can release exclusion with the reached-key write still pending

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

**Unverified after investigation.** A retry can be told that the key cannot confirm a machine the previous cleanup just
reached.

## Details

### Source from `sandbox-build/l9`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/farhelm-helm/src/tensorlake/build.rs:1534`

Interaction with 633f8b1e01d719c2732b2df1422dd6bb045206ad, primarily sandbox-keys. In
crates/farhelm-helm/src/tensorlake/build.rs:1525-39 the write after a successful termination under a different key is
inside the timeout at 1575-80. Unlike the final write at 1581-88 it can lose its waiter and source lock.
environment/recipes.rs:649-654,685-690 and crates/farhelm-common/src/db.rs:332-339 spawn blocking work without ordering
it against a later call until it acquires the mutex. A delayed worker can therefore commit after the retry reads the old
fingerprint for a now missing machine. The write is detached, not necessarily lost. Build cleaning at build.rs:945-963
also races whole reconciliation against cancellation (814-825, R-A4JWA). Keep writes awaited under exclusion and time
only provider waits against the shared deadline. Check ordering with a delayed DB worker after termination.

Suggested bucket: other, temporary misleading refusal or forget prompt

Confidence: likely, the worker must be delayed before taking the mutex and overtaken by a retry

Possible cover: sandbox-keys/f6 confirms the same detachment boundary in another write. Synthesis checked the store
transaction, blocking mutex and cleanup timeout. The source establishes loss of ordering, but showing the specific stale
prompt requires a retry overtaking the queued worker before it takes the connection lock. A worker scheduling trace
across the timeout and retry would settle that timing.

Proposed drop: none

Coverage check against crates/farhelm-helm/src/tensorlake/INTERNALS.md R-A4JWA. Exclusion can end before storage
completes. A stale retry prompt additionally requires worker reordering.
