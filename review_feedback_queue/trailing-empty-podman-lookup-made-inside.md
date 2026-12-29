# An empty Podman lookup made inside the settling window can still make Hosts forget a newly created container

Reviewed commit: 56659839785691f76da3af5d8f51b511cff4ba8b

## TLDR

Delete can remove a pending container from Hosts even if it appeared within the promised 15 minutes. The user may have
to find and remove it as a leftover.

## Details

Review environment-5/l5 at 56659839785691f76da3af5d8f51b511cff4ba8b introduced this ordering. Corrected after inspecting
the original body, since 6c5a9fda6427c52be0afa939af812b15d75fe3a5 only renamed the constant path. Reviewed
3a918aaa2f405afd72525a654aec8c319137af17 added the R-S1AE1 promise, test and retry text. The implementation defect
predates this patch.

Static source analysis. CONTRACT/environments-containers.md R-S1AE1 explicitly says an empty lookup during those 15
minutes does not establish absence. In crates/farhelm-helm/src/environment/podman.rs:397-399,1845-1869 Podman can report
absent before the cutoff, the outstanding creation can complete, then the SSH result arrives after the cutoff. Only then
does now() get sampled and destruction attested without removing anything. hosts.rs:2321-2351 consumes that proof to
delete the row. The repeat-create guard in podman.rs:1573-1598 has the same ordering. Check the start time of the
lookup, or require a fresh lookup after expiry. podman/tests.rs:750-799 checks two fixed ages and misses a lookup
straddling the cutoff. Discovery 2 correction to the proposed fix (l14). A fresh lookup after the stored deadline alone
is insufficient for the full interval from the request. podman.rs:1608-1632 samples whole seconds (recipes.rs:990-994)
before awaiting the durable intent write, run then awaits the registry namespace (:233-236,659) and place resolution
(:487-505, podman_probe.rs:1734) before submitting the command. If those steps take several seconds, a lookup wholly
after the stored deadline can still be inside 15 minutes from submission. This too predates #6984 (blame :1608).
Preserve crash recovery by retaining the pre-send record, but account conservatively for pre-dispatch delays and
rounding when establishing the earliest acceptable negative. The fixed-age test bypasses that send path.

Suggested bucket: other, cleanup and loss of the ordinary Hosts retry path. Confidence: confirmed by source, timing not
exercised.

Possible coverage: distinct from environment-7 l3. This case needs a real negative result and occurs even when the host
identity is verified (podman_probe.rs:1859-1871). It requires no failed SSH startup.
