# Session errors still suggest retargeting local hosts, sandboxes and containers

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A session action or creation on a host with a changed or missing identity can suggest remedies absent from Hosts.

## Details

### Source from `hosts/l8`

Change under review: d1b1decac116ab156f3c0e1b1bf5261a9e30e831 (pre-existing, adjacent to #6415)

Location: `crates/farhelm-helm/src/sessions.rs:910-921`

Confirmed independently of Update. In crates/farhelm-helm/src/sessions.rs:821-842,1580-1612 any registered offline
target with no client gets the shared reason, including a cached session or a create on the local machine. No kind check
protects the mismatch and unverified arms. As at 929-932 refer to Hosts where the kind is known, or thread through kind
and test the actual remedies as well as the state named in R-85V5V.

Suggested bucket: other, incorrect instruction

Confidence: confirmed (source only)

Possible cover: Related to l7 but separate path. R-NEN0F CONTRACT/hosts-connection.md:463-465.

Proposed drop: none
