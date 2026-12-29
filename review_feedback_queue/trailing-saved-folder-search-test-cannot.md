# Saved-folder search test cannot detect losing the command when leaving checkout mode

Reviewed commit: d6763a0fb1f4d98720025e5fc120f3722deb6199

## TLDR

The test would pass even if choosing the folder erased the command the user had entered.

## Details

Review launch-9/f1 at d6763a0fb1f4d98720025e5fc120f3722deb6199

Static inspection. crates/gui/farhelm-gui/src/launcher/search_view_tests.rs:2672-2685 explicitly claims command
preservation but starts with a fresh draft and only selects the Command tab. Lines 2698-2705 check destination, folder
and tab. Seed distinct command text and assert it survives Enter as well as the tab.

Suggested bucket: other, test coverage only. Confidence: confirmed for the missing assertion. No product loss inferred.

Possible coverage: none
