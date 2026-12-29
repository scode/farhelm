# Mac loopback approval still omits the promised explanation of separate link permissions

Reviewed commit: 38b53166ee63904b82a55fc32ec96dce89d6cb40

## TLDR

On a Mac, a user who already allowed public links gets no explanation of why Farhelm asks again for a remote localhost
link.

## Details

Review hosts-18/f2 at 38b53166ee63904b82a55fc32ec96dce89d6cb40 (rewrites and tests the branch, retaining a preexisting
omission)

CONTRACT/open-url-and-tunnels.md:40–41 R-FHWR1 explicitly requires this explanation. In
crates/gui/farhelm-gui/src/approvals/model.rs:124–137,173–185 only Linux explains the distinction for a remote loopback
request. card.rs:927–945 draws just that note, model.rs:1457–1479 supplies no extra note and 1569 excludes the grant
explanation. Keep the port, host and Mac destination wording and add the separate permission sentence. Compare the two
platform branches in the wording test and check both painted and spoken text. Provenance correction after checking
history. The Mac sentence dates to ab1e8a4ae9182292256c44a450fc3c0da1a2f506. The per-commit diff shows the Mac assertion
already pinned that sentence. The reviewed commit preserves it alongside the new Linux assertion in
approvals/model_tests.rs:2789–2799 by requiring the permission explanation only in the no-tunnel wording. The retained
Mac assertion would reject a compliant Mac explanation.

Suggested bucket: other, missing explanation, no incorrect action demonstrated. Confidence: confirmed by source.

Possible coverage: R-34JY5 specifies additional Mac wording but no exemption from R-FHWR1.
