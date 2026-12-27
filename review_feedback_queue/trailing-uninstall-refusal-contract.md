# The container Uninstall rule promises a dependency check and names even where the broken-host refusal takes precedence

Reviewed commit: cddcbedda861e2b8bc4c3e5d9f7c8030e26c5b41

## TLDR

The two contracts give different expectations for what Uninstall checks and tells the user when an incompatible host
still holds containers.

## Details

R-RZVT2 explicitly prioritizes broken states. R-765KA permits narrow exceptions to general statements, but R-S6JK2’s two
checks are specific, and ownership refusal precedence remains unspecified. Keep that clarification. See
`CONTRACT/hosts-provisioning.md` (R-RZVT2: Remove is the way out), `CONTRACT/global.md` (R-765KA: General statements
describe ordinary operation).

### Evidence at the reviewed revision

R-RZVT2 explicitly prioritizes broken states. R-765KA permits narrow exceptions to general statements, but R-S6JK2’s two
checks are specific, and ownership refusal precedence remains unspecified. Keep that clarification. See
`CONTRACT/hosts-provisioning.md` (R-RZVT2: Remove is the way out), `CONTRACT/global.md` (R-765KA: General statements
describe ordinary operation).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `containers-1/l23` at `CONTRACT/environments-containers.md:347-351`.

R-S6JK2 says Uninstall checks references at planning and confirmation and the refusal names environments or recipes.
CONTRACT/hosts-provisioning.md:520-524 R-RZVT2 instead requires a broken host's own refusal even when it holds
containers. Trace VersionSkew with a registered container. crates/farhelm-helm/src/provisioning/service.rs:2645-2668
returns before the dependency read, with only version advice and Remove from provisioning/uninstall_refusal.rs:38-75.
The changed test provisioning.rs:9908-9915 pins identical identity-mismatch advice before and after adding a container.
This confirms the omission is deliberate for broken states. Also clarify the precedence for OwnedElsewhere
(uninstall_refusal.rs:86-92), which R-QPEP8 requires refusing but which R-RZVT2's broken-state list omits. Qualify
R-S6JK2's summary and detail with the broken-state precedence and scope the check to otherwise eligible plans. Keep the
prohibition on uninstalling intact.

Suggested bucket: other, inconsistent specification of refusal behavior.

Confidence: confirmed by source and contracts. No execution.

Possible cover: R-RZVT2 explicitly sets precedence. Unlike l5 this case concerns a listed broken state and the spec
wording, not a retired actor.

Proposed drop: none
