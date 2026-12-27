# A placement-only template clears the filter on a typed folder that returns after leaving the environment

Reviewed commit: e299a18f6e1a6bb4f77099d22b5352fe30912a9b

## TLDR

Type a path, apply a template that only switches to a new environment, then return to the host. The typed path returns
but unrelated folders fill the dropdown. Making the same switch by hand keeps filtering.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `folders-1/l14` at `crates/gui/farhelm-gui/src/launcher/view.rs:1251`.

Under crates/gui/farhelm-gui/src, templates/apply.rs:257-262,690-696 and templates/dispatch.rs:280-286 report no folder
assignment. launcher/draft.rs:1611-1621 temporarily swaps the typed folder for home. launcher/view.rs:1222,1251-1254
compares only the visible folder, so view/folder_list.rs:164-166 clears filtering. draft.rs:1214-1228 restores the
original typed folder but not the filter. Compare view/placement.rs:192-208 and view/host_picker.rs:321-329, which leave
filtering alone. Track the existing-host folder through the swap and reserve filter resets for actual folder changes or
explicit assignments. folder_list_tests.rs:728-731 promises that templates setting no folder preserve filtering, but
:769-791 checks only a name-only template for that case. Verify against R-QNDMB and R-ZW3TV at
CONTRACT/launcher-flow.md:255-260,333-337.

Suggested bucket: other, inconsistent dropdown results, correct launch path.

Confidence: confirmed by source only.

Possible cover: none

Proposed drop: none
