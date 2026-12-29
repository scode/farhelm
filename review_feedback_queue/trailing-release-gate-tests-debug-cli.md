# The release gate tests a debug CLI on CentOS while the provisioning spec promises the shipped artifact

Reviewed commit: 46c3a05b56ef8972914c9964aca6638ea86b20ef

## TLDR

Passing the CentOS check does not show that the program users receive can provision and run on CentOS. A failure
specific to the optimized release can escape that check.

## Details

Review release-2/l5 at 46c3a05b56ef8972914c9964aca6638ea86b20ef makes the separated candidate gate authoritative for
tags. The debug fixture predates this commit and also ran in the old gate.

crates/farhelm-helm/src/provisioning/INTERNALS.md:128,512-518 (R-V1DGV) promises testing the shipped artifact. Compare
.github/workflows/release-candidate.yml:67-89,161-169,376-384 and releasing/payloads.py:133-138 with
scripts/test-provision-centos.sh:272-278,502-517. The independent test runner builds and stages debug/farhelm without
the release mark. --kind release selects test packages only. The candidate instead uses profile dist, explicit linker
flags and a release mark. The native CLI probes in releasing/payloads.py:81-88 do not exercise CentOS provisioning. Feed
the checked x86 builder archive into a separate CentOS test job and bind its result to the candidate hash, or reconcile
the spec if only debug musl coverage is intended. Synthesis update after checking interrupted recovery. The override is
mandatory when supplied (crates/farhelm/tests/provisioning_real.rs:18-38,788), and Update appends bytes to a copy of
that same debug build (1099-1111). Reaping stale containers, cleaning SSH entries and using a fresh staging path
(scripts/test-provision-centos.sh:80-84,217-255,379-403) never selects the candidate. Rerunning the Linux builder can
reuse a passing linux_tests result because those jobs depend only on preflight
(.github/workflows/release-candidate.yml:67-69,161-168,562-563). The verdict compares the new archive to the builder but
has no CentOS digest (releasing/candidate.py:164-176). Make CentOS depend directly on the x86 builder and check its
digest in the verdict so a retry cannot reuse stale coverage. This is independent of shared Cargo target replacement and
session admission retries. Source inspection only.

Suggested bucket: other, a release coverage gap with no demonstrated shipped failure. Confidence: confirmed.

Possible coverage: releasing/.agents/workflow.md:21-25 describes test builds but R-V1DGV does not accept that exception.
This is a retained discrepancy in the replacement gate, not a regression in the script.
