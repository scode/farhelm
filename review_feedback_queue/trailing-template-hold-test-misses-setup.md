# Template hold test misses setup presses between release and presentation

Reviewed commit: 56d651cc75a8eed944f2a566468d53fbadfb136d

## TLDR

The test would still pass if a Restart setup answer became actionable before the launcher showed that saving was
available again.

## Details

Review launch-14/f2 at 56d651cc75a8eed944f2a566468d53fbadfb136d

In crates/gui/farhelm-gui/src/templates/dispatch_tests.rs:3137-3159 all attempted clicks finish while the panel or
catalog wait still blocks the writes. Lines 3161-3179 then end the hold, explicitly present a frame and only check for
automatic replay before a new click. No input crosses release. This cannot detect removal of the new wait_for_frame
calls in launcher/view/save.rs:120-125 and launcher/view.rs:643-650. Even an early input on a newly launchable draft
could be blocked independently by prompt.rs:1739-1743 when shown_launch changes. Cover the R-5BEXS fresh-press guarantee
with a draft that remains unavailable on both sides, a refused batch or panel cancellation, and an answer reaching the
prompt before presentation or a click begun before the new frame. Check that no preference write precedes a fresh press.

Suggested bucket: other. Test coverage only. Confidence: confirmed by static call order, no runtime observation.

Possible coverage: none
