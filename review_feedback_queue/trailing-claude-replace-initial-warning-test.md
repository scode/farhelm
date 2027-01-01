# Claude replacement test never checks that the original frame already warns about draft loss

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The regression test can stay green if it stops exercising the extra message arriving when a warning is already showing.

## Details

Review report launch-6/f1 on 8a609aff58a320743a42720e738552d83c95797a

crates/gui/farhelm-gui/src/launcher/replace_with_tests.rs:310–17 writes a draft directly and presents a frame but does
not assert the draft warning before Launch. At 326–41 a refusal and retry yield the same results if the initial draft
was absent and only the old boolean check at launcher/view.rs:2462 fired. Check the displayed source warning includes
DRAFT_LOSS_WARNING before clicking, then check the additional prompt is newly at risk while that warning remains
present. This distinguishes the specific loss-set guard from false-to-true protection.

Suggested bucket: other, test premise only. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
