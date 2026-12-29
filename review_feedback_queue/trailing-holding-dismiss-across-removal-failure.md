# Holding Dismiss across a removal failure can dismiss the new failure banner

Reviewed commit: 635570c77df3dcb808811e04e69a8a364dd20fd6

## TLDR

Pressing Dismiss on progress and releasing after the host reports failure can remove the new alert without a separate
press.

## Details

Review hosts-15/l4 at 635570c77df3dcb808811e04e69a8a364dd20fd6 (guard in 5a560158f98c3eb2b8e7182dc8b9b3c56ea8cc75 does
not cover this)

crates/gui/farhelm-gui/src/main_view.rs:823-827,905-923 keys Dismiss by host and supplies the current frame's sequence.
components/button.rs:1592 and components/mod.rs:564 delegate to vendor/gpui/src/elements/div.rs:3130-3155,3272-3308.
Only the down event persists, and release over the same button runs the replacement frame's listeners. Therefore
hosts/status.rs:868 checks the new post against itself. hosts/notice_tests.rs:828 invokes the old callback directly and
misses this ordering. Check press, replacement frame, then release inside the overlapping button. Bind the press to its
post number or separate pointer state by sequence while preserving keyboard focus.

Suggested bucket: other, a rare lost warning, reason still in Hosts. Confidence: likely, requires overlapping button
position through redraw. Static analysis only.

Possible coverage: none
