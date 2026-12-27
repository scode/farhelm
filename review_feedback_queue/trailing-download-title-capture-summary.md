# Notice summary leaves session title capture time unspecified despite a click-time requirement

Reviewed commit: 23e5bccaa9747eb5ded4f6ddfc5472e8408f6dc8

## TLDR

A download notice could name a session by its later title even though users are promised the name it had when they
clicked.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `download-1/f6` at `crates/gui/farhelm-gui/src/layers/CONTRACT.md:207-208`.

R-V5WP6 at crates/gui/farhelm-gui/src/layers/CONTRACT.md:207-208 requires only HostText in HostSentence. Rendering the
title at completion after a rename meets that summary and CONTRACT/file-links.md:64-68, but violates
layers/CONTRACT.md:950-951 and would fail terminal/files/tests.rs:2917-2954. Include the capture time in the summary.
Current code already captures it at click.

Suggested bucket: other, spec-only.

Confidence: confirmed by text.

Possible cover: none

Proposed drop: none
