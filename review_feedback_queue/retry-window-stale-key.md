# Connection retries ignore a working key just recorded earlier in the same retry window

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

After a sandbox disappears, Hosts can tell the user to change a working key and keep trying to connect until the next
background check.

## Details

Independent check. FILTER.md:138-157 requires upgrade-dependent state. Tensorlake/hosts.rs:874-895 replaces any
differing fingerprint after a successful lookup, including ordinary key rotation. Manager.rs:5149-5171,5728-5734 reuses
the earlier row, so hosts.rs:248-255 can misjudge absence under the replacement key. Reloading later repairs the
discrepancy, but the same-window failure requires no upgrade.

### Source from `key-storage/l12`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/farhelm-helm/src/manager.rs:5730`

In crates/farhelm-helm/src/, consider an upgraded host with an ID and no fingerprint. manager.rs:5064-5068,5149-5171
loads the row once per connection window. Each attempt at 5728-5734,5867-5870,6066-6106 uses that same row. A matching
Running answer at tensorlake/hosts.rs:871-880 writes the key via store.rs:8877-8885 but never updates that row. If the
dial fails and the sandbox disappears during backoff, subsequent 404s under the same key take
tensorlake/hosts.rs:248-255's unknown-key path. Installed hosts dial again and unfinished hosts can get change-key
advice (manager.rs:6208-6214). Compare CONTRACT/tensorlake-hosts.md R-BPR6W and tensorlake/INTERNALS.md:651-654,690-692.
Refresh key evidence for the same host and sandbox ID between attempts or recheck the persisted fingerprint before
treating an unmatched 404 as uncertain. Verify with successive status answers within one active window. Follow-up
verified six active retries (manager.rs:124-131,271), cloning of the saved binding (store.rs:1737-1747), and provider
forwarding without another read (tensorlake/hosts.rs:585-592). The unfinished case needs no SSH failure because
setup_refusal is itself Failed (manager.rs:4556-4563).

Suggested bucket: other, transient until the outer loop reads the registry again. Confidence: confirmed by source for
that timing.

Possible cover: none

Proposed drop: none
