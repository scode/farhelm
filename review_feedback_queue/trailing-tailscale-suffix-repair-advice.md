# Host recovery advice can leave a container unreachable

Reviewed commit: 6489c61d1b886eefeaece9c8a224f996b2843aca

## TLDR

If a saved Tailscale address has the wrong network suffix and Farhelm has no machine identity on file, renaming the
machine as suggested can still leave its containers unreachable.

## Details

R-S6JK2 accepts inability to edit without a recorded claim. Its recovery caveat for shared or unverified short names
does not settle incorrect advice for qualified suffixes or absent names. Keep the advice defect. See
`CONTRACT/environments-containers.md` (R-S6JK2: Removing or retargeting a container host).

### Evidence at the reviewed revision

R-S6JK2 accepts inability to edit without a recorded claim. Its recovery caveat for shared or unverified short names
does not settle incorrect advice for qualified suffixes or absent names. Keep the advice defect. See
`CONTRACT/environments-containers.md` (R-S6JK2: Removing or retargeting a container host).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `host-1/l20` at `crates/farhelm-helm/src/hosts.rs:1243–1255`.

Commit `6489c61d1b886eefeaece9c8a224f996b2843aca` (rewrites the message and narrows its use, inherits the first-label
assumption from the removed store/podman.rs helper).

Source only. Under crates/farhelm-helm/src/, ssh/tailscale.rs:606–632 permits a qualified name without checking the
network suffix. Lines 670–691 require full equality for a qualified name and only consider a first-label match for
unqualified input. hosts.rs:1243–1255 offers just the first label and promises recovery if the name is free. With a
saved name on a different suffix, changing the machine label alone cannot restore equality. The no-assigned-names case
is also acknowledged at hosts.rs:1236–1239. Qualify both the advice and CONTRACT/environments-containers.md:366–369
(R-S6JK2) with the matching suffix and assigned-name prerequisites. Verify by comparing qualified lookup with the
proposed label and the full-name expectation at hosts.rs:2328–2355.

Suggested bucket: other. Misleading recovery guidance for legacy references, no new loss.

Confidence: confirmed by source for mismatching suffixes.

Possible cover: R-S6JK2 identifies lack of a supported edit without a claim, but expressly states renaming restores the
route. R-8NGCK defines name resolution. Distinct from ambiguity in tunnels-1/l2.

Proposed drop: none
