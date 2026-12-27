# The Tailscale rename test passes even if the address refusal stops giving the remedy

Reviewed commit: 6489c61d1b886eefeaece9c8a224f996b2843aca

## TLDR

Users whose host was renamed could lose the recovery guidance without the test detecting it.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `host-1/l9` at `crates/farhelm-helm/src/hosts.rs:2312–2357`.

Source only. In crates/farhelm-helm/src/, hosts.rs:2333–2356 adds unreferenced hosts and calls the formatter directly.
It never asks to save or checks the resulting address despite its name. Replacing the formatter call in the no-claim
branch at hosts.rs:1281 (corrected from the formatter body at 1241) with the plain refusal leaves this test green.
provisioning/tests/new_address.rs:502–508,331–342 checks refusal and preservation on the ordinary SSH route only.
Exercise the same route with a referenced Tailscale host lacking a claim and check both the response and saved
destination, retaining the formatter cases.

Suggested bucket: other. Test coverage only.

Confidence: confirmed.

Possible cover: R-S6JK2

Proposed drop: none
