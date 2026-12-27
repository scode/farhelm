# Download status summary omits the requirement to report earlier failures when the host goes away

Reviewed commit: 23e5bccaa9747eb5ded4f6ddfc5472e8408f6dc8

## TLDR

Following only the short rule could leave users with one explanation when several downloads failed together.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `download-1/f2` at `CONTRACT/file-links.md:64-68`.

CONTRACT/file-links.md:64-68 describes moving a failure from the status line. Lines 340-342 additionally require a
notice for every failure replaced there. Two downloads fail before the unreachable card appears. A single-slot
implementation moving only the currently displayed failure meets the summary wording but fails the detailed case. The
implementation at crates/gui/farhelm-gui/src/terminal/files/download.rs:213-225,249-261 correctly retains the earlier
failures. State the multiple-failure requirement in the summary or point explicitly to that case.

Suggested bucket: other, spec-only inconsistency.

Confidence: confirmed from text.

Possible cover: none

Proposed drop: none
