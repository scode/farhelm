# Host create summary omits atomic recording of the key with the request

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A restart between two writes could leave a new pending sandbox impossible to settle as absent even with its original
key.

## Details

### Source from `sandbox-keys/f9`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `crates/farhelm-helm/src/tensorlake/INTERNALS.md:74`

Relative to crates/farhelm-helm/src/tensorlake/. R-ATE0W at INTERNALS.md:74-75 requires only recording the outstanding
request before sending. Lines 476-478 additionally require the fingerprint in the same write. Recording the timestamp
first and the fingerprint separately before sending would obey the summary but permit interruption with a senderless
pending row. reach.rs:146-152 would then reject even the original key's 404. Include the atomic pairing and ID-write
requirement in the summary. ../store.rs:8851,8899,8924 already pairs the fields.

Suggested bucket: other, limited to test or contract coverage unless noted.

Confidence: confirmed by source

Possible cover: none

Proposed drop: none
