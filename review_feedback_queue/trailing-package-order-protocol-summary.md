# The container recipe protocol summary leaves package reordering unspecified despite a mandatory no-warning case

Reviewed commit: 03db2e1dffc47e280bd84b372b99d63ab0fd5181

## TLDR

Following just the protocol summary could make the app recommend rebuilding an unchanged image after the user rearranges
two package names. The current code handles this correctly.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `containers-1/l28` at `crates/farhelm-proto/CONTRACT.md:226-228,792-794`.

R-NKEZ1 says the fact reports whether packages differ, without qualifying equality for the ordered package vectors
(crates/farhelm-proto/src/recipes.rs:209,378). Saving preserves order at
crates/farhelm-helm/src/environment/recipes.rs:209-223. Ordinary equality on the saved vectors would report a difference
for git, ripgrep versus ripgrep, git, contrary to the explicit exception at CONTRACT.md:794. Compare the reordered case
in crates/farhelm-helm/src/environment/podman/tests.rs:2119-2143 and sorting at environment/recipes.rs:128-133. Add
‘ignoring package order’ to the container part of the summary. Source and contract only.

Suggested bucket: other, a summary-only contract defect with a working implementation and regression test.

Confidence: confirmed.

Possible cover: none.

Proposed drop: none.
