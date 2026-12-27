# Two credential rules say Forget sends nothing even though confirmation must contact the host again

Reviewed commit: 0c5a43da32d12729842b34ffd03df7fabd769e77

## TLDR

The specification could mislead an implementer into skipping the final machine check.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `host-2/f8` at `CONTRACT/environments-credentials.md:389`.

CONTRACT/environments-credentials.md:389 (R-42X20) and crates/farhelm-helm/src/credentials/CONTRACT.md:558 (R-S8F1D) say
Forget sends nothing to the host. If a switched-off machine comes back between question and answer, R-S6JK2 requires a
new check which must reach it. environment/forget_host.rs:143-154,231 performs this check. Qualify both statements as
sending nothing for cleanup or credential removal, matching R-S6JK2. The credential retention itself is explicitly
accepted.

Suggested bucket: other, conflicting literal contracts only.

Confidence: confirmed by source, intended narrower meaning inferable from context.

Possible cover: R-S6JK2

Proposed drop: none
