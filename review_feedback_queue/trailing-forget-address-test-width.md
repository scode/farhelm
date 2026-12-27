# Forget’s address wrapping test uses fake metrics and ignores horizontal clipping

Reviewed commit: 0c5a43da32d12729842b34ffd03df7fabd769e77

## TLDR

The confirmation test can pass while the user cannot see the full address they are agreeing to forget.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `host-2/f9` at `crates/gui/farhelm-gui/src/hosts/forget/tests.rs:136-163`.

crates/gui/farhelm-gui/src/hosts/forget/tests.rs:136-163 uses gpui::test and open_hosts (hosts/remove/tests.rs:48-59),
compares the underlying text and height only and acknowledges a clipped left edge. R-VE9DD in
crates/gui/farhelm-gui/INTERNALS.md:252-256 requires real metrics for wrapping. Even a clipped start or right edge
leaves the source text and vertical extent intact. Use the real text setup as in hosts/tests.rs:1604, render at actual
panel width and check horizontal visibility too.

Suggested bucket: other, test defect only.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
