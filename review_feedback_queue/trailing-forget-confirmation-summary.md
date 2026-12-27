# Forget host summary leaves the confirmation conditions implicit

Reviewed commit: 0c5a43da32d12729842b34ffd03df7fabd769e77

## TLDR

The summary points to the details without naming when Farhelm must ask again or ignore the preference to remove hosts
without asking.

## Details

Later R-S6JK2 summary points to confirmation and recheck in detail. It still does not itself state the mandatory
question overriding the preference and other named safeguards. R-4PAGG covers initial focus only. See
`CONTRACT/environments-containers.md` (R-S6JK2: Removing or retargeting a container host).

### Evidence at the reviewed revision

Later R-S6JK2 summary points to confirmation and recheck in detail. It still does not itself state the mandatory
question overriding the preference and other named safeguards. R-4PAGG covers initial focus only. See
`CONTRACT/environments-containers.md` (R-S6JK2: Removing or retargeting a container host).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `host-2/f4` at `CONTRACT/environments-containers.md:58-62`.

R-S6JK2 at CONTRACT/environments-containers.md:58-62 ends at offering Forget after the check. An implementation offering
that button and then honoring Remove hosts without asking, or accepting the current list on click after a new container
appears, satisfies this summary but fails lines 357-361. Include the separate default-Cancel question despite the
preference, named resources and risk, mandatory recheck and unchanged list, all-or-none local effect and agent
exclusion. Distinguish answering unclaimed hosts from failed proof of an existing claim. Verify against the changed-list
case in environment/forget_host/tests.rs and the GUI confirmation path. Current implementation does check the list.

Suggested bucket: other, specification defect only.

Confidence: confirmed by comparing summary and detail under .agents/spec-compliance-review.md, Spec edits.

Possible cover: R-S6JK2 detail, R-4PAGG covers default focus.

Proposed drop: none
