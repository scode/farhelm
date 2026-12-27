# A lost transfer reply after a successful save produces a persistent download failure notice

Reviewed commit: 23e5bccaa9747eb5ded4f6ddfc5472e8408f6dc8

## TLDR

After switching sessions, the app can say a download failed even when the file is already saved and may have opened.
Retrying creates another copy.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `download-1/l8` at `crates/gui/farhelm-gui/src/terminal/files/download.rs:325-328`.

Trace crates/farhelm-helm/src/downloads.rs:192-224 through publication and the opener, then a lost response body on the
separate transfer connection. crates/farhelm-helm-client/src/transfers.rs:481-482,655-663,710-713 returns Lost, or
BadReply on decode failure. The main channel need not reset (CONTRACT/helm-connection.md:168-170 R-HTCR3). Under
crates/gui/farhelm-gui/src/, terminal/files/download.rs:149-156,325-328 treats these as definite failures and
notices.rs:269-270,302-306 reports “Downloading … failed”. The visible status wording predates the change, the
persistent background report is new. Distinguish a result that cannot be confirmed from a refusal and suggest checking
Downloads before retrying. This is an answered GUI task, independent of reset.

Suggested bucket: other, misleading outcome and possible duplicate.

Confidence: confirmed by source conditional on response loss. No execution.

Possible cover: R-HTCR3 requires reporting transfer failures separately but does not prescribe a definite claim about
the save.

Proposed drop: none
