# Setup can finish while its sessions browser question is still waiting for the user

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A Tailscale setup that finds Farhelm running can finish after 30 seconds while the user still has time to confirm the
browser check.

## Details

### Source from `ssh/l5`

Change under review: 5d00c45d6e339ba501c4e76c2f8e60f2dbce6476

Location: `crates/farhelm-helm/src/provisioning/service.rs:4717-4733`

Confirmed the timing issue under crates/farhelm-helm/src/. As in l3, ownership can change after
provisioning/service.rs:3616 during discovery and registration (:3620-3659,1752-1772). A sessions refusal then remains
visible on retry. manager.rs:5816-5825,5941-5950 suppresses WaitingForSignIn while OwnedElsewhere, even for a new
two-minute browser check. service.rs:68,4674,4717-4733 pauses the attach timeout only for that visible stage. At 30
seconds :4209-4222 can even convert the timeout into success on the earlier peer.
provisioning/CONTRACT.md:274-275,577-583 R-SWJ9D requires waiting through the question. Track pending questions for
Attach independently of the displayed host state. Related to l3, but fixing refusal freshness alone would leave this
timeout.

Suggested bucket: other, narrow concurrent ownership change and sign-in timing. Confidence: confirmed by source.

Possible cover: l3 shares the ownership transition

Proposed drop: none
