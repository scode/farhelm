# Download progress summary omits the open-row wording and return to waiting required by its detail

Reviewed commit: 4b0209cc68b365bec6f477562ec36e049f915c1c

## TLDR

A future change following the short rule could remove the only indication that Farhelm is downloading and still meet
that summary.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `updates-1/f1` at `CONTRACT/hosts-provisioning.md:39–40,224–235`.

R-CTVMY requires only a running step in the summary. A running Upload step with no message throughout download and
revalidation meets that but breaks both the open-row Downloading Farhelm requirement and the return to waiting in the
detail. Include those requirements and distinguish preparation and staged files in the summary. Compare the assertions
in a_download_shows_on_the_step_that_needs_the_files with both texts. Added exact references after checking the range
end. provisioning.rs:6853–6942 separately checks the running text and the return to pending when create-directories
starts. Source only.

Suggested bucket: other, specification gap.

Confidence: confirmed.

Possible cover: none.

Proposed drop: none.
