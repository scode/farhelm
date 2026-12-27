# Forget assigns container and recipe list identities by position in violation of R-SAMRN

Reviewed commit: 0c5a43da32d12729842b34ffd03df7fabd769e77

## TLDR

The same accessibility element ID can stand for different containers or recipes in successive questions.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `host-2/f6` at `crates/gui/farhelm-gui/src/hosts/forget.rs:382-390`.

crates/gui/farhelm-gui/src/hosts/forget.rs:382-390 builds the list item ID from the list prefix and enumeration index.
crates/gui/farhelm-gui/INTERNALS.md R-SAMRN explicitly requires component and domain ID. Inspect hosts/forget/tests.rs's
long-list assertion for host-forget-containers-39, also position-based. Carry the resource name or recipe name to
named_list and key on that stable identifier. Verify with the same resource at different offsets.

Suggested bucket: other, contract violation. Each open question is frozen so no in-place retargeting established.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
