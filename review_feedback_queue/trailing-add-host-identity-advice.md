# Add host recommends using a different machine when only its installation ID matches

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Adding a clone can direct the user to work on the original computer or redirect its existing host entry to the clone.

## Details

Review report identity-1/l1 on 4076009910f843f6dab39e12a37e36db1e8aeb9e

Source confirms this survives #7504. For a new SSH destination the registry checks the ID at
crates/farhelm-helm/src/store.rs:9655-9667. The error at 2947-2952 recommends using that host instead, or editing its
destination. Matching IDs do not establish machine equivalence (CONTRACT/hosts-connection.md:568-581).
crates/farhelm-helm/src/provisioning/service.rs:1874-1887 only intercepts existing-row errors. The pre-registration
conflict reaches the Add dialog via crates/farhelm-helm/src/lib.rs:1856 and
crates/gui/farhelm-gui/src/hosts/add.rs:40-50. Check the expectations at store.rs:27805-27809 and 27850-27855. Explain
that a clone may share an ID and ask users to confirm the intended machine before using or retargeting an entry. There
is no new row to Retry.

Suggested bucket: other. Incorrect recovery advice on a rare conflict. No automatic retarget or loss established.

Confidence: confirmed by source.

Possible cover: R-JWFRY, R-0JSSM.

Proposed drop: none
