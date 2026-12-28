# Deadline summary grants replacement browser links fresh time despite the shared two-minute limit

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Following the summary alone could leave a sign-in waiting indefinitely when the host keeps changing links.

## Details

### Source from `ssh/f1`

Change under review: 183f3b1673eaedf8edeaf231b60823998df37356

Location: `crates/farhelm-helm/src/client/CONTRACT.md:127`

crates/farhelm-helm/src/client/CONTRACT.md:127-129 R-CGPVE says two minutes per SSH question. Its detail at 431-436
excepts replacement links. CONTRACT/hosts-connection.md:852-864 R-REZPK counts these as questions but its summary only
mentions showing a link. A new link at second 119 must get one second, not another 120. Mention this exception in the
deadline summary and point the product summary to the link replacement, opening and warning requirements. Further check
of comments: crates/gui/farhelm-gui/src/hosts/setup_sign_in.rs:28-31 also restates the helm's deadline incorrectly as
two minutes for each question. Keep the local inactivity rationale and cite R-CGPVE for the actual policy. Spec and
comment defect only.

Suggested bucket: other, misleading implementation guidance. Confidence: confirmed by text.

Possible cover: none

Proposed drop: none
