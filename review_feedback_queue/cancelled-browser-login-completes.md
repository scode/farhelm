# SSH can complete a browser sign-in after Farhelm accepts Cancel

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Pressing Cancel while the browser check finishes can still connect the host without an explicit retry.

## Details

### Source from `ssh/l4`

Change under review: 183f3b1673eaedf8edeaf231b60823998df37356

Location: `crates/farhelm-helm/src/ssh_sign_in.rs:822-835`

Confirmed by the reply path. Under crates/farhelm-helm/src/, askpass.rs:109-131 removes the pending notice and returns
success as soon as Cancel enters the channel. If SSH exits before the next poll, ssh_sign_in.rs:822-835 prioritizes exit
over the queued Cancel and :351-362 accepts a live master. This violates CONTRACT/hosts-connection.md:859-862,876-881.
ssh_sign_in/tests.rs:861-874 chooses cancellation or completion separately. Serialize revocation of the notice against
accepting a cancellation, honoring any accepted cancellation before declaring success.

Suggested bucket: other, close timing and browser approval required. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
