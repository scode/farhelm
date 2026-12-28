# A replacement browser link is lost when SSH prints both Tailscale addresses on one line

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The user can be left with the old browser check even though SSH printed a newer one.

## Details

### Source from `ssh/l7`

Change under review: 183f3b1673eaedf8edeaf231b60823998df37356

Location: `crates/farhelm-helm/src/ssh_sign_in.rs:630-636`

Confirmed against CONTRACT/hosts-connection.md:856-866 R-REZPK. A different link must replace the earlier one. On a
short complete line with an old URL followed by its replacement, crates/farhelm-helm/src/ssh_sign_in.rs:630-636 finds
only the first matching word, and :691-698 suppresses it if already displayed. The later URL never reaches the notice.
ssh_sign_in/tests.rs:907 and :975-978 cover separate lines or only one matching URL. Select the last complete valid
matching word on each line while preserving the existing deadline.

Suggested bucket: other, uncommon formatting. Confidence: confirmed by source for that input, no claim about prevalence.

Possible cover: none

Proposed drop: none
