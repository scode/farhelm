# Movement test requires heading wrapping with fake glyph metrics despite R-VE9DD

Reviewed commit: 015086f96078832e9a9c257523b1b71974ffcbc1

## TLDR

The test for a narrow window moving the answers depends on simulated font widths. It cannot establish that this launch
heading actually wraps with real fonts.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `approval-2/l2` at `crates/gui/farhelm-gui/src/approvals/region_tests.rs:1697`.

crates/gui/farhelm-gui/src/approvals/region_tests.rs:1646-1648 uses gpui::test and open (238-276) with the default
TestAppContext. Lines 1693-1699 require a heading height increase at 340px. This is an explicit wrapping assertion under
crates/gui/farhelm-gui/INTERNALS.md R-VE9DD. Compare line 720 and run the wrap case with with_real_text_system, or
remove the text dependency and use measured changes of button geometry. Source review only.

Suggested bucket: other, test coverage only.

Confidence: confirmed by harness contract and source.

Possible cover: none

Proposed drop: none
