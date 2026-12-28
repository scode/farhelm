# Key check serializes legacy record writes after its 20-second deadline

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Checking a replacement key can keep Settings waiting beyond the promised bound when one lookup stalls.

## Details

### Source from `sandbox-keys/l7`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/farhelm-helm/src/tensorlake/key_check.rs:146`

Paths relative to crates/farhelm-helm/src/tensorlake/. key_check.rs:45-80,129-154,163-171 waits on all lookups up to the
reply deadline, then awaits one store write per saved-key success (190-216). One stalled typed lookup and many reachable
legacy IDs puts all these writes after the deadline. R-E34X2 and R-VT9RJ count from handler start.
build_key_tests.rs:982-1000 hangs the API with already fingerprinted entries so it exercises no writes. Persist saved
answers as they arrive with a bounded or server-owned completion path. The GUI watchdog has margin per
../sessions/CONTRACT.md:200-204, so a reset is not established.

Suggested bucket: other because the proven consequence is extra wait

Confidence: confirmed by source

Possible cover: none

Proposed drop: none
