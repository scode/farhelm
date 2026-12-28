# Lifecycle reads of a known sandbox ID fail to remember a working key

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Farhelm can ask to forget a sandbox after the same key successfully suspended it and the sandbox subsequently
disappeared.

## Details

### Source from `sandbox-keys/l8`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/farhelm-helm/src/tensorlake/lifecycle.rs:249`

Paths relative to crates/farhelm-helm/src/tensorlake/. R-A9HEB includes pre-upgrade records with no fingerprint until
reached. lifecycle.rs:242-263 reads by ID successfully but saves the key only on name recovery. A connected host can
stay connected across a key replacement (INTERNALS.md R-W1SVV), then Suspend under a second working key. If the sandbox
disappears before another status check, hosts.rs:969-1042 and reach.rs:143-149 treat that key's 404 as unconfirmed and
skip snapshot cleanup. No successful actor recheck is required before removal. Remember the key on a matching ID before
returning or changing state, as hosts.rs:869-895 does. hosts_key_tests.rs:687-707 tests only recovery without an ID.

Suggested bucket: other because the unnecessary warning and missed cleanup require a narrow sequence

Confidence: confirmed by source

Possible cover: none

Proposed drop: none
