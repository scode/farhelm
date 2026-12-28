# Sandbox cleanup summary omits that only Hosts may offer to forget

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Following the summary could put a forget question on session Delete or Retry, where the user should be directed to
Hosts.

## Details

### Source from `key-storage/f2`

Change under review: 5bb7252716a92fca5b817f111a1d3ab151128818

Location: `CONTRACT/environments-sandbox-sessions.md:166-167`

CONTRACT/environments-sandbox-sessions.md R-XTYXT at 166-167 allows the choice after an unconfirmed deletion with no
route restriction. Its detail at 804-808 restricts the offer to Hosts and requires the other routes to name Delete
sandbox there. R-ZSN74 alone does not provide that restriction. A failed sealed Retry that offers a second question
would satisfy the summary while violating the detail. Add the restriction and remedy to the summary.
crates/farhelm-helm/src/sessions/sandbox.rs:467 correctly passes Keep. Citation extended through line 808 to include the
required remedy.

Suggested bucket: other, spec defect only. Confidence: confirmed from source.

Possible cover: sandbox-keys/f5 is related test coverage, not this summary

Proposed drop: none
