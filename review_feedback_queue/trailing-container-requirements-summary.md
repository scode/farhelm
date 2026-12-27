# Container check summaries omit the administrator remedy

Reviewed commit: be0ae95235d55dc8931d12e6512b2c0927355b5f

## TLDR

A reader relying on the container check summaries could miss the command an administrator needs when the host refuses a
change.

## Details

Later partial fix. R-8A4M7 now specifies the account shown and unreadable results. Neither its summary nor R-PD32Z's
names the administrator command as required. The latter still omits the warning fields. See
`CONTRACT/environments-containers.md` (Summary), `crates/farhelm-helm/src/environment/CONTRACT.md` (Summary).

### Evidence at the reviewed revision

Later partial fix. R-8A4M7 now specifies the account shown and unreadable results. Neither its summary nor R-PD32Z's
names the administrator command as required. The latter still omits the warning fields. See
`CONTRACT/environments-containers.md` (Summary), `crates/farhelm-helm/src/environment/CONTRACT.md` (Summary).

### Evidence at the reviewed revision

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `systemd-3/f2` at `CONTRACT/environments-containers.md:43-45`.

Synthesis supplies the exact mismatch. R-8A4M7 in CONTRACT/environments-containers.md:43-45 says “Lingering is not
required, but Farhelm warns when it is off. The container check never turns it on; the user's button does, as may host
setup and Update (R-JHYJ3).” At :276-280 “The button changes it, after verifying the machine and account; if the host
refuses, the warning stays with the command an administrator can run (its account as in R-QS055).” A button acting on an
unverified address with only a generic refusal satisfies the former. R-PD32Z at
crates/farhelm-helm/src/environment/CONTRACT.md:287-288 says “Each local and ssh host's `/api/hosts` entry carries
`container_check`, and a check's start and end bump the fleet feed.” At :1176-1179 it also requires “when a usable
host's account does not linger, the command an administrator can run to turn that on”. Omitting this field loses both
warnings. Include these obligations in the summaries, naming both surfaces and the unknown case. Clarify in both parts
of R-8A4M7 that the account verified is the one shown per R-G9KB0.

Suggested bucket: other, incomplete spec summaries. Actual target behavior is l1.

Confidence: confirmed by source, no execution.

Possible cover: none

Proposed drop: none
