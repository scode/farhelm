# The lifecycle refusal list omits host entries with no sandbox request

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The documented list would allow a future change to contact Tensorlake for a host that has never asked for a sandbox.

## Details

### Source from `sandbox-build/f3`

Change under review: 1a92454fa21d405e95d7561b58870afeee42d803

Location: `crates/farhelm-helm/src/environment/CONTRACT.md:676`

The edited R-865W8 detail in crates/farhelm-helm/src/environment/CONTRACT.md:674-682 still enumerates only busy, wrong
host kind and missing key as local refusals. tensorlake/lifecycle.rs:182-187 also refuses an entry with neither ID nor
pending create before reading the key, even if a same-name sandbox exists. The neighboring R-A4G88 already cites
lifecycle_refuses_a_reserved_name_without_sandbox_ownership. Add that case to the list and cite the same test.
Pre-existing omission in the sentence revised to distinguish the new status-dependent refusal.

Suggested bucket: other, inaccurate contract enumeration, implementation correct as confirmed by
hosts_tests.rs:2516-2543

Confidence: confirmed by source

Possible cover: none

Proposed drop: none
